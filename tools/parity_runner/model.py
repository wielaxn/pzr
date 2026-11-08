"""Harness description: the scenario.toml schema the runner reads, and the runner.toml configuration.

A harness lives in tools/parity/<name>/ and is described by its scenario.toml. The runner reads these fields
(everything else in the file belongs to the harness's own compare script):

    [harness]   name (must equal the folder name), tier ("exact", "statistical" or "free"), spec (optional)
    [oracle]    scenario (golden scenario id; absent when the harness needs no golden run),
                golden_dir (optional override), runs_required (default 1), args (optional extra arguments for
                tools/oracle/run.py), timeout_s (optional, default 900)
    [runner]    crates   package names the engine side exercises
                inputs   extra files, folders or globs (relative to the repository root) that affect the result
                probes   shell-style command lines run first, in order, from the repository root
                compare  the command line that compares the outputs; exit status 0 means pass, 3 means BLOCKED
                timeout_s  limit per command (default 1800)
                resources  names of shared resources (a UDP port, the stock server); harnesses that name one run one at a time

Command lines may use {golden} (the golden run folder), {golden_id}, {root} and {engine_out}
(the engine output folder, .local/engine/new; compare scripts read it from PZR_ENGINE_OUT).
"""
import shlex
import tomllib
from dataclasses import dataclass
from pathlib import Path

TIERS = ("exact", "statistical", "free")
COMMANDS = ("list", "status", "run")
DEFAULT_COMMAND_TIMEOUT_S = 1800
DEFAULT_ORACLE_TIMEOUT_S = 900


class SchemaError(ValueError):
    """A scenario.toml or runner.toml that does not follow the documented schema."""


@dataclass(frozen=True)
class Harness:
    name: str
    folder: Path
    tier: str
    spec: str | None
    oracle_scenario: str | None
    oracle_args: tuple[str, ...]
    oracle_timeout_s: int
    runs_required: int
    golden_dir: str | None
    crates: tuple[str, ...]
    inputs: tuple[str, ...]
    probes: tuple[tuple[str, ...], ...]
    compare: tuple[str, ...]
    timeout_s: int
    resources: tuple[str, ...] = ()

    @property
    def needs_oracle(self):
        return self.oracle_scenario is not None


@dataclass(frozen=True)
class RunnerConfig:
    """known_flaky and named_only: harness name -> reason."""
    known_flaky: dict
    named_only: dict


def _string_list(table, key, where):
    value = table.get(key, [])
    if not isinstance(value, list) or not all(isinstance(v, str) and v for v in value):
        raise SchemaError(f"{where}: {key} must be a list of non-empty strings")
    return tuple(value)


def _command(text, where):
    try:
        argv = tuple(shlex.split(text))
    except ValueError as error:
        raise SchemaError(f"{where}: cannot split command {text!r}: {error}") from error
    if not argv:
        raise SchemaError(f"{where}: empty command")
    return argv


def _relative_path(text, where):
    path = Path(text)
    if path.is_absolute() or ".." in path.parts:
        raise SchemaError(f"{where}: input {text!r} must be a path inside the repository")
    return path.as_posix()


def _positive_int(table, key, default, where):
    value = table.get(key, default)
    if not isinstance(value, int) or isinstance(value, bool) or value < 1:
        raise SchemaError(f"{where}: {key} must be a positive integer")
    return value


def parse_harness(folder, data):
    """Builds a Harness from the parsed scenario.toml of `folder`; raises SchemaError on any schema problem."""
    where = f"{folder.name}/scenario.toml"
    head, oracle, runner = data.get("harness", {}), data.get("oracle", {}), data.get("runner")
    name = head.get("name")
    if name != folder.name:
        raise SchemaError(f"{where}: [harness] name {name!r} must equal the folder name {folder.name!r}")
    if name in COMMANDS:
        raise SchemaError(f"{where}: {name!r} is a runner command and cannot be a harness name")
    if head.get("tier") not in TIERS:
        raise SchemaError(f"{where}: [harness] tier must be one of {', '.join(TIERS)}")
    if not isinstance(runner, dict) or not isinstance(runner.get("compare"), str):
        raise SchemaError(f"{where}: needs a [runner] table with a compare command line (a string)")
    scenario = oracle.get("scenario")
    if scenario is not None and not (isinstance(scenario, str) and scenario):
        raise SchemaError(f"{where}: [oracle] scenario must be a non-empty string")
    return Harness(
        name=name, folder=folder, tier=head["tier"], spec=head.get("spec"),
        oracle_scenario=scenario, oracle_args=_string_list(oracle, "args", where),
        oracle_timeout_s=_positive_int(oracle, "timeout_s", DEFAULT_ORACLE_TIMEOUT_S, where),
        runs_required=_positive_int(oracle, "runs_required", 1, where), golden_dir=oracle.get("golden_dir"),
        crates=_string_list(runner, "crates", where),
        inputs=tuple(_relative_path(p, where) for p in _string_list(runner, "inputs", where)),
        probes=tuple(_command(c, where) for c in _string_list(runner, "probes", where)),
        compare=_command(runner["compare"], where),
        timeout_s=_positive_int(runner, "timeout_s", DEFAULT_COMMAND_TIMEOUT_S, where),
        resources=_string_list(runner, "resources", where),
    )


def discover(parity_dir):
    """Reads every parity_dir/*/scenario.toml. Returns ({name: Harness}, [problem text])."""
    harnesses, problems = {}, []
    for scenario in sorted(Path(parity_dir).glob("*/scenario.toml")):
        try:
            harness = parse_harness(scenario.parent, tomllib.loads(scenario.read_text()))
        except (SchemaError, tomllib.TOMLDecodeError, OSError) as error:
            problems.append(str(error) if isinstance(error, SchemaError) else f"{scenario}: {error}")
            continue
        harnesses[harness.name] = harness
    return harnesses, problems


def _reasoned_list(data, key, where):
    entries = {}
    for entry in data.get(key, []):
        name, reason = entry.get("name"), entry.get("reason")
        if not name or not reason:
            raise SchemaError(f"{where}: every [[{key}]] entry needs a name and a reason")
        entries[name] = reason
    return entries


def load_runner_config(path):
    """tools/parity/runner.toml: [[known_flaky]] and [[named_only]] entries, each with a name and a reason."""
    path = Path(path)
    if not path.exists():
        return RunnerConfig({}, {})
    try:
        data = tomllib.loads(path.read_text())
    except tomllib.TOMLDecodeError as error:
        raise SchemaError(f"{path}: {error}") from error
    return RunnerConfig(_reasoned_list(data, "known_flaky", path.name), _reasoned_list(data, "named_only", path.name))
