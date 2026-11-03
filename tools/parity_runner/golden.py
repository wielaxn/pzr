"""Golden runs: finding the latest valid oracle run for the pinned build, and starting a new one on request.

Run folders are <golden root>/<scenario>/<run id>/ with meta.json and snapshots.jsonl, written by
tools/oracle/run.py. Runs it discarded live under discarded/ and are never used.
"""
import fcntl
import json
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

from .processes import run_logged

DISCARDED = "discarded"
# Patterns for processes that mean a game server or client is already running. The bracket keeps pgrep from
# matching its own command line.
GAME_PROCESS_PATTERNS = ("zombie/network/[G]ameServer", "[P]rojectZomboid64")


@dataclass(frozen=True)
class GoldenRun:
    run_id: str
    path: Path


@dataclass(frozen=True)
class GoldenCheck:
    run: GoldenRun | None
    problem: str | None


def golden_folder(repo, harness):
    if harness.golden_dir:
        return repo.root / harness.golden_dir
    return repo.golden_root / harness.oracle_scenario


def _is_valid_for_build(run_dir, scenario, pinned):
    try:
        meta = json.loads((run_dir / "meta.json").read_text())
    except (OSError, json.JSONDecodeError):
        return False
    return (meta.get("valid") is True and meta.get("scenario") == scenario
            and str(meta.get("build_id")) == pinned.build_id and meta.get("jar_sha256") == pinned.jar_sha256
            and (run_dir / "snapshots.jsonl").is_file())


def valid_runs(repo, harness, pinned):
    """Valid golden runs for the pinned build, oldest first (run ids start with a UTC timestamp)."""
    folder = golden_folder(repo, harness)
    if not folder.is_dir():
        return []
    candidates = sorted(p for p in folder.iterdir() if p.is_dir() and p.name != DISCARDED)
    return [GoldenRun(p.name, p) for p in candidates if _is_valid_for_build(p, harness.oracle_scenario, pinned)]


def check_golden(repo, harness, pinned):
    """The golden run a harness compares, or why there is none. A harness without an oracle scenario has none."""
    if not harness.needs_oracle:
        return GoldenCheck(None, None)
    runs = valid_runs(repo, harness, pinned)
    if len(runs) < harness.runs_required:
        problem = (f"{len(runs)} of {harness.runs_required} required valid golden runs of "
                   f"{harness.oracle_scenario!r} for build {pinned.build_id}")
        return GoldenCheck(runs[-1] if runs else None, problem)
    return GoldenCheck(runs[-1], None)


def running_game_processes(pgrep="pgrep"):
    """Command lines of running game servers or clients (empty when none, or when pgrep is unavailable)."""
    found = []
    for pattern in GAME_PROCESS_PATTERNS:
        try:
            done = subprocess.run([pgrep, "-af", pattern], capture_output=True, text=True, check=False)
        except OSError:
            continue
        found.extend(line[:120] for line in done.stdout.splitlines() if line.strip())
    return found


class OracleBusy(RuntimeError):
    """Another game process or another runner holds the oracle."""


class OracleLock:
    """Exclusive, non-blocking lock so two runner processes never start oracle servers together."""

    def __init__(self, path):
        self.path = Path(path)
        self._handle = None

    def __enter__(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self._handle = open(self.path, "w")
        try:
            fcntl.flock(self._handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as error:
            self._handle.close()
            raise OracleBusy("another parity runner is running an oracle server") from error
        return self

    def __exit__(self, *exc):
        fcntl.flock(self._handle, fcntl.LOCK_UN)
        self._handle.close()


def oracle_command(repo, harness):
    """The oracle runner command line for one more run of the harness's scenario."""
    script = repo.root / "tools" / "oracle" / "run.py"
    return [sys.executable, str(script), "--scenario", harness.oracle_scenario, *harness.oracle_args]


def runs_to_start(repo, harness, pinned):
    """How many oracle runs bring the harness's scenario up to its required count (at least one if none)."""
    return max(1, harness.runs_required - len(valid_runs(repo, harness, pinned)))


def refuse_if_game_running(find=running_game_processes):
    """Raises OracleBusy naming the processes when a game server or client already runs."""
    running = find()
    if running:
        raise OracleBusy("a game process is already running: " + "; ".join(running[:3]))


def run_oracle(repo, harness, pinned, log_path, find=running_game_processes, command=oracle_command):
    """Starts the oracle runner until the scenario has its required valid runs. Returns (ok, detail).

    Only called when the user passed --oracle. Refuses (OracleBusy) if a game process or another runner is active.
    """
    refuse_if_game_running(find)
    with OracleLock(repo.state_dir / "oracle.lock"):
        for number in range(runs_to_start(repo, harness, pinned)):
            argv = command(repo, harness)
            code = run_logged(argv, repo.root, log_path, harness.oracle_timeout_s, append=number > 0)
            if code != 0:
                return False, f"oracle run for {harness.oracle_scenario!r} failed (exit {code}); see {log_path}"
    return True, "oracle run finished"
