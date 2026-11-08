#!/usr/bin/env python3
"""The data gate (docs/design/data-split.md section 6, step S0): proves a change to the data layer altered no dump and lost no test.

    python3 tools/parity/data_gate.py capture NAME [--only NAME ...] [--keep] [--no-tests] [--test-crates CRATE ...] [--jobs N]
    python3 tools/parity/data_gate.py compare BASELINE NEW [--allow-new] [--no-tests]
    python3 tools/parity/data_gate.py twice NAME [--only NAME ...] [--with-tests]   # capture NAME-a and NAME-b, require them equal
    python3 tools/parity/data_gate.py --self-test

`capture` runs, for every data and map harness, the probe commands its `scenario.toml` declares (the same commands the parity runner
runs, read from the file, never copied here) and stores the sha256 of every engine dump the harness names under `[engine]`
(`output` or `outputs`) in `.local/engine/data_gate/NAME/gate.json`. The harnesses are those whose `crates` list `pz-data` or another
crate of the split (DATA_CRATES), plus
`data_items` (its probe runs in `pz-items` but reads the item scripts through `pz-data-items`). A harness with no probe (`mods_load_baseline`:
the engine side is not built yet) is listed as skipped. A few probe subcommands no harness runs, but whose code the split moves, are
run as extras (EXTRA_PROBES). Then it runs `cargo test -p CRATE --lib` for the crates the split touches and records
passed, failed and ignored counts. `--keep` also copies the dumps into the capture, so `compare` can show the first differing line.

`compare` lists every dump whose hash differs or that is in only one capture, and every crate whose test count differs. Exit status 0
only when no dump differs, no test was lost (the sum over the recorded crates must not drop: a split moves tests between crates), and
no test failed. `--allow-new` lets NEW hold dumps that BASELINE lacks (a step that adds a probe file); every BASELINE dump must remain.
`--baseline-count CRATE=N` gives the baseline the count of a crate it did not record (measured before the step), for a step that moves a
test into such a crate.

The probes write fixed files under `.local/engine/`, the same ones `tools/parity.py run` writes: do not run the two at once. Cargo
builds run with CARGO_BUILD_JOBS=--jobs (default 4) and wait while less than --min-available-gb of memory is free.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from parity_runner.execute import fill_placeholders  # noqa: E402
from parity_runner.golden import check_golden  # noqa: E402
from parity_runner.hashing import digest_file, files_under  # noqa: E402
from parity_runner.model import discover  # noqa: E402
from parity_runner.processes import run_logged  # noqa: E402
from parity_runner.repo import Repo  # noqa: E402

GATE_ROOT = ROOT / ".local" / "engine" / "data_gate"
GATE_FILE = "gate.json"
FORMAT = "pzr-data-gate/1"
DUMPS_FOLDER = "dumps"
LOGS_FOLDER = "logs"
# A harness belongs to the data layer when its `crates` name one of these. The split adds a name here with each crate that
# takes a harness away from `pz-data` (C1: `pz-content`, C2: `pz-data-text`, C3: `pz-data-options`, C4: `pz-data-appearance`, C7: `pz-data-characters`, C8: `pz-data-entity-scripts`, C9: `pz-data-tiles`, C10: `pz-data-maps`, C11: `pz-data-items`), so the harness keeps being gated.
DATA_CRATES = ("pz-data", "pz-content", "pz-data-text", "pz-data-options", "pz-data-appearance", "pz-data-characters", "pz-data-entity-scripts", "pz-data-maps", "pz-data-tiles", "pz-data-items")
# Harnesses that do not declare one of them but belong to the data layer, with the reason.
EXTRA_HARNESSES = {
    "data_items": "its probe runs in pz-items, which reads every item script through pz-data-items (load_item_world)",
}
# The crates the split touches (design section 5): the one split, the homes of the moved rules, and every caller.
DEFAULT_TEST_CRATES = ("pz-data", "pz-content", "pz-data-text", "pz-data-options", "pz-data-appearance", "pz-data-presentation", "pz-data-vehicles", "pz-data-characters", "pz-data-entity-scripts", "pz-data-maps", "pz-data-tiles", "pz-data-items", "pz-core", "pz-items", "pz-world", "pz-actors", "pz-erosion", "pz-render-shared",
                       "pz-vehicles", "pz-save", "pz-assets")
DEFAULT_JOBS = 4
DEFAULT_MIN_AVAILABLE_GB = 4.0
MEMORY_POLL_S = 30
MEMORY_WAIT_LIMIT_S = 3600
TEST_TIMEOUT_S = 3600
DIFF_LINE_WIDTH = 160
TEST_RESULT = re.compile(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored")


@dataclass(frozen=True)
class ExtraProbe:
    """A probe subcommand no harness runs, gated because the split moves the code it exercises."""
    name: str
    command: tuple
    outputs: tuple
    reason: str


EXTRA_PROBES = (
    ExtraProbe("moveable_weights", ("cargo", "run", "--manifest-path", "crates/Cargo.toml", "-p", "pz-items", "--release", "--example", "items_probe", "--",
                                    "moveable-weights", "--items", "Base.Antlers_Wall"), (".local/engine/moveable_weights.jsonl",),
               "step A3 moves the moveable weight rule; no harness runs this subcommand"),
)

# Dumps with a value that differs between two runs of the same tree. Each entry is key -> (function on bytes, reason). Keys are
# "owner:path". `twice` is what finds them; nothing is listed here without a measured reason.
NORMALISERS = {}
# Dumps left out of the hash comparison, key -> reason. They are still run and must exist.
EXCLUDED_DUMPS = {}


class GateError(Exception):
    """A capture that cannot be taken (a probe failed, a dump is missing, the tree changed)."""


# ----------------------------------------------------------------------------------------------------------------------------
# what to run


def engine_outputs(scenario_file):
    """The dump files a scenario names under `[engine]`: `output` (one) or `outputs` (several)."""
    engine = tomllib.loads(Path(scenario_file).read_text()).get("engine", {})
    return [engine["output"]] if "output" in engine else list(engine.get("outputs", []))


@dataclass(frozen=True)
class Job:
    """One owner of dumps: a harness or an extra probe, with the commands that write them."""
    name: str
    kind: str
    commands: tuple
    outputs: tuple
    timeout_s: int
    harness: object = None


def data_jobs(harnesses):
    """(jobs, skipped) for the harnesses of the data layer; skipped is [(name, reason)] for those with nothing to run."""
    jobs, skipped = [], []
    for name, harness in sorted(harnesses.items()):
        if not set(DATA_CRATES) & set(harness.crates) and name not in EXTRA_HARNESSES:
            continue
        outputs = tuple(engine_outputs(harness.folder / "scenario.toml"))
        if not harness.probes or not outputs:
            skipped.append((name, "no probe command or no named dump in its scenario.toml (the engine side is not built yet)"))
            continue
        jobs.append(Job(name, "harness", harness.probes, outputs, harness.timeout_s, harness))
    for extra in EXTRA_PROBES:
        jobs.append(Job(extra.name, "extra", (extra.command,), extra.outputs, TEST_TIMEOUT_S))
    return jobs, skipped


def select(jobs, only):
    chosen = [job for job in jobs if not only or job.name in only]
    unknown = sorted(set(only) - {job.name for job in jobs})
    if unknown:
        raise GateError(f"unknown name(s) {', '.join(unknown)}; known: {', '.join(job.name for job in jobs)}")
    return chosen


# ----------------------------------------------------------------------------------------------------------------------------
# machine and tree


def available_gb():
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) / (1024 * 1024)
    return float("inf")


def wait_for_memory(minimum_gb):
    waited = 0
    while available_gb() < minimum_gb:
        if waited >= MEMORY_WAIT_LIMIT_S:
            raise GateError(f"less than {minimum_gb} GB of memory stayed available for {MEMORY_WAIT_LIMIT_S} s")
        print(f"waiting for memory: {available_gb():.1f} GB available, {minimum_gb} wanted", flush=True)
        time.sleep(MEMORY_POLL_S)
        waited += MEMORY_POLL_S


def source_tree_sha256():
    """One hash over every file of crates/ and the workspace build files, so a capture says which code it ran."""
    digest = hashlib.sha256()
    paths = files_under(ROOT / "crates") + [ROOT / "crates" / "Cargo.toml", ROOT / "crates" / "Cargo.lock"]
    for path in sorted(paths):
        digest.update(path.relative_to(ROOT).as_posix().encode() + b"\0" + digest_file(path).encode() + b"\n")
    return digest.hexdigest()


def git_state():
    def git(*args):
        done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else ""

    return {"head": git("rev-parse", "HEAD"), "changed_files": len(git("status", "--porcelain").splitlines())}


# ----------------------------------------------------------------------------------------------------------------------------
# capture


def dump_record(owner, relative, keep_to):
    """The stored facts of one dump file: hash (after any listed normalisation), size and line count."""
    path = ROOT / relative
    if not path.is_file():
        raise GateError(f"{owner}: the probes did not leave the dump {relative}")
    key = f"{owner}:{relative}"
    data = path.read_bytes()
    record = {"bytes": len(data), "lines": data.count(b"\n"), "excluded": EXCLUDED_DUMPS.get(key), "normalised": None}
    if key in NORMALISERS:
        function, reason = NORMALISERS[key]
        data, record["normalised"] = function(data), reason
    record["sha256"] = hashlib.sha256(data).hexdigest()
    if keep_to is not None:
        target = keep_to / owner / relative.replace("/", "__")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    return record


def modified_times(paths):
    return {path: (ROOT / path).stat().st_mtime_ns if (ROOT / path).exists() else None for path in paths}


def run_job(job, repo, target, env, keep):
    """Runs the job's commands in order and returns its record. Raises GateError when a command fails or a dump is stale."""
    golden_run = None
    if job.harness is not None:
        check = check_golden(repo, job.harness, repo.pinned_build())
        golden_run = check.run
        if check.problem and any("{golden" in word for command in job.commands for word in command):
            raise GateError(f"{job.name}: a probe needs the golden run, but {check.problem}")
    before = modified_times(job.outputs)
    started = time.time()
    log = target / LOGS_FOLDER / f"{job.name}.log"
    for command in job.commands:
        argv = fill_placeholders(list(command), ROOT, golden_run)
        status = run_logged(argv, ROOT, log, job.timeout_s, append=True, env=env)
        if status != 0:
            raise GateError(f"{job.name}: `{' '.join(argv)}` exited {status}; see {log}")
    stale = [path for path, mtime in before.items() if modified_times([path])[path] == mtime]
    if stale:
        raise GateError(f"{job.name}: the probes exited 0 but did not rewrite {', '.join(stale)} (a stale dump would be hashed)")
    keep_to = target / DUMPS_FOLDER if keep else None
    dumps = {path: dump_record(job.name, path, keep_to) for path in job.outputs}
    return {"kind": job.kind, "seconds": round(time.time() - started, 1), "dumps": dumps}


def parse_test_counts(text):
    """Passed, failed and ignored of a `cargo test --lib` output, or None when it printed no result line."""
    results = TEST_RESULT.findall(text)
    if not results:
        return None
    return {"passed": sum(int(r[1]) for r in results), "failed": sum(int(r[2]) for r in results),
            "ignored": sum(int(r[3]) for r in results)}


def count_tests(crate, target, env):
    log = target / LOGS_FOLDER / f"test_{crate}.log"
    status = run_logged(["cargo", "test", "--manifest-path", "crates/Cargo.toml", "-p", crate, "--lib"], ROOT, log, TEST_TIMEOUT_S, env=env)
    counts = parse_test_counts(log.read_text(errors="replace"))
    if counts is None:
        raise GateError(f"{crate}: cargo test --lib printed no result (exit {status}); see {log}")
    return counts


def prepare_target(name):
    """The folder of a new capture. A capture that finished is never overwritten; an unfinished one may be replaced."""
    target = GATE_ROOT / name
    gate = target / GATE_FILE
    if target.exists():
        if gate.exists() and json.loads(gate.read_text()).get("complete"):
            raise GateError(f"{target} exists: choose a new name (a baseline is never overwritten)")
        shutil.rmtree(target)
    (target / LOGS_FOLDER).mkdir(parents=True)
    return target


def capture(name, only=(), keep=False, with_tests=True, test_crates=DEFAULT_TEST_CRATES, jobs=DEFAULT_JOBS,
            min_available_gb=DEFAULT_MIN_AVAILABLE_GB):
    repo = Repo(ROOT)
    harnesses, problems = discover(repo.parity_dir)
    if problems:
        raise GateError("scenario problems: " + "; ".join(problems))
    selected, skipped = data_jobs(harnesses)
    selected = select(selected, set(only))
    target = prepare_target(name)
    env = dict(os.environ, CARGO_BUILD_JOBS=str(jobs))
    tree_before = source_tree_sha256()
    gate = {"format": FORMAT, "name": name, "complete": False, "created": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "git": git_state(), "source_tree_sha256": tree_before, "skipped": dict(skipped), "harnesses": {}, "tests": None}
    try:
        for job in selected:
            wait_for_memory(min_available_gb)
            gate["harnesses"][job.name] = run_job(job, repo, target, env, keep)
            record = gate["harnesses"][job.name]
            print(f"{job.name}: {len(record['dumps'])} dump(s) in {record['seconds']} s", flush=True)
        if with_tests:
            gate["tests"] = {}
            for crate in test_crates:
                wait_for_memory(min_available_gb)
                gate["tests"][crate] = count_tests(crate, target, env)
                print(f"tests {crate}: {gate['tests'][crate]}", flush=True)
        if source_tree_sha256() != tree_before:
            raise GateError("crates/ or the workspace build files changed while the capture ran; the capture is not of one tree")
        gate["complete"] = True
    finally:
        (target / GATE_FILE).write_text(json.dumps(gate, indent=1) + "\n")
    print(f"captured {dump_count(gate)} dumps into {target}; skipped: {', '.join(n for n, _ in skipped) or 'none'}")
    return target


def dump_count(gate):
    return sum(len(record["dumps"]) for record in gate["harnesses"].values())


# ----------------------------------------------------------------------------------------------------------------------------
# compare


def resolve(name_or_path):
    path = Path(name_or_path)
    return path if path.is_dir() else GATE_ROOT / name_or_path


def load_gate(name_or_path):
    folder = resolve(name_or_path)
    try:
        gate = json.loads((folder / GATE_FILE).read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise GateError(f"{folder}: no readable {GATE_FILE} ({error})") from error
    if gate.get("format") != FORMAT:
        raise GateError(f"{folder}: unknown gate format {gate.get('format')!r}")
    if not gate.get("complete"):
        raise GateError(f"{folder}: the capture did not finish")
    gate["folder"] = str(folder)
    return gate


def flat_dumps(gate):
    return {(owner, path): record for owner, entry in gate["harnesses"].items() for path, record in entry["dumps"].items()}


def first_difference(file_a, file_b):
    """(line number, text in a, text in b) of the first line that differs between two files, or None when they are equal."""
    with open(file_a, "rb") as a, open(file_b, "rb") as b:
        number = 0
        while True:
            line_a, line_b = a.readline(), b.readline()
            number += 1
            if line_a != line_b:
                shown = lambda line: line.decode(errors="replace").rstrip("\n")[:DIFF_LINE_WIDTH] if line else "(end of file)"
                return number, shown(line_a), shown(line_b)
            if not line_a:
                return None


def kept_copy(gate, owner, path):
    candidate = Path(gate["folder"]) / DUMPS_FOLDER / owner / path.replace("/", "__")
    return candidate if candidate.is_file() else None


def dump_findings(base, new, allow_new):
    """(compared, findings): one sentence per dump that differs, is missing, or is new (new ones fail unless allow_new)."""
    dumps_a, dumps_b = flat_dumps(base), flat_dumps(new)
    findings, compared = [], 0
    for key in sorted(dumps_a.keys() | dumps_b.keys()):
        owner, path = key
        label = f"{owner}:{path}"
        if key not in dumps_b:
            findings.append((True, f"{label}: only in the baseline"))
        elif key not in dumps_a:
            findings.append((not allow_new, f"{label}: only in the new capture" + (" (allowed)" if allow_new else "")))
        else:
            compared += 1
            a, b = dumps_a[key], dumps_b[key]
            if a["excluded"] or b["excluded"]:
                continue
            if a["sha256"] != b["sha256"]:
                findings.append((True, f"{label}: hash {a['sha256'][:12]} -> {b['sha256'][:12]}, bytes {a['bytes']} -> {b['bytes']}, "
                                       f"lines {a['lines']} -> {b['lines']}" + where_it_differs(base, new, owner, path)))
    return compared, findings


def where_it_differs(base, new, owner, path):
    copy_a, copy_b = kept_copy(base, owner, path), kept_copy(new, owner, path)
    if copy_a is None or copy_b is None:
        return " (no kept copies: capture with --keep to see the line)"
    found = first_difference(copy_a, copy_b)
    return "" if found is None else f"\n        first difference at line {found[0]}:\n          - {found[1]}\n          + {found[2]}"


def test_findings(base, new):
    """(findings, notes) for the per-crate test counts."""
    tests_a, tests_b = base.get("tests"), new.get("tests")
    if tests_a is None or tests_b is None:
        return [], ["test counts not compared: " + ("both captures" if tests_a is None and tests_b is None else
                                                    "the baseline" if tests_a is None else "the new capture") + " have none"]
    findings, notes = [], []
    for crate in sorted(tests_a.keys() | tests_b.keys()):
        a, b = tests_a.get(crate), tests_b.get(crate)
        if a != b:
            notes.append(f"tests {crate}: {a and a['passed']} -> {b and b['passed']} passed"
                         f" (failed {a and a['failed']} -> {b and b['failed']}, ignored {a and a['ignored']} -> {b and b['ignored']})")
        if b and b["failed"]:
            findings.append((True, f"tests {crate}: {b['failed']} failed in the new capture"))
    total_a, total_b = (sum(c["passed"] + c["ignored"] for c in tests.values()) for tests in (tests_a, tests_b))
    notes.append(f"tests in all recorded crates (passed + ignored): {total_a} -> {total_b}")
    if total_b < total_a:
        findings.append((True, f"tests lost: {total_a - total_b} fewer in the recorded crates"))
    elif total_b > total_a:
        notes.append(f"{total_b - total_a} more tests than the baseline (new tests, not moved ones)")
    return findings, notes


def compare_captures(base, new, allow_new=False, with_tests=True):
    """Returns (compared, failures, notes): failures decide the exit status; notes are printed only."""
    compared, findings = dump_findings(base, new, allow_new)
    notes = []
    if with_tests:
        test_failures, test_notes = test_findings(base, new)
        findings += test_failures
        notes += test_notes
    same_tree = base["source_tree_sha256"] == new["source_tree_sha256"]
    notes.append("source tree: " + ("the same" if same_tree else "different (expected after a step)"))
    return compared, [text for fails, text in findings if fails], notes + [text for fails, text in findings if not fails]


def add_baseline_counts(base, counts):
    """Gives the baseline the passed-test count of crates it did not record (`--baseline-count CRATE=N`): a step that moves a
    test into a crate outside the baseline's list measures that crate's count before the step and passes it here, so the
    totals compare like with like."""
    recorded = base.setdefault("tests", {})
    for crate, passed in counts.items():
        if crate in recorded:
            raise GateError(f"--baseline-count {crate}: the baseline already records it")
        recorded[crate] = {"passed": passed, "failed": 0, "ignored": 0}


def parse_baseline_counts(texts):
    counts = {}
    for text in texts:
        crate, _, number = text.partition("=")
        if not crate or not number.isdigit():
            raise GateError(f"--baseline-count wants CRATE=N, got {text!r}")
        counts[crate] = int(number)
    return counts


def run_compare(baseline, new, allow_new=False, with_tests=True, baseline_counts=None):
    base, other = load_gate(baseline), load_gate(new)
    add_baseline_counts(base, baseline_counts or {})
    compared, failures, notes = compare_captures(base, other, allow_new, with_tests)
    for text in failures:
        print(f"DIFF {text}")
    for text in notes:
        print(f"note {text}")
    print(f"{'IDENTICAL' if not failures else 'DIFFERENT'}: {compared} dumps compared, {len(failures)} finding(s)")
    return 0 if not failures else 1


def run_twice(name, only, with_tests, **options):
    first = capture(f"{name}-a", only, True, with_tests, **options)
    second = capture(f"{name}-b", only, True, with_tests, **options)
    base, other = load_gate(str(first)), load_gate(str(second))
    if base["source_tree_sha256"] != other["source_tree_sha256"]:
        print("the source tree changed between the two captures: the comparison proves nothing")
        return 1
    compared, failures, notes = compare_captures(base, other, False, with_tests)
    for text in failures:
        print(f"NON-DETERMINISTIC {text}")
    print(f"{'DETERMINISTIC' if not failures else 'NOT DETERMINISTIC'}: {compared} dumps compared, {len(failures)} differ")
    return 0 if not failures else 1


# ----------------------------------------------------------------------------------------------------------------------------
# self test


def fake_gate(folder, hashes, tests, tree="tree-one"):
    folder.mkdir(parents=True)
    record = {"bytes": 10, "lines": 1, "excluded": None, "normalised": None}
    harnesses = {"h": {"kind": "harness", "seconds": 0.0, "dumps": {f"out/{key}.jsonl": dict(record, sha256=value)
                                                                    for key, value in hashes.items()}}}
    gate = {"format": FORMAT, "name": folder.name, "complete": True, "source_tree_sha256": tree, "harnesses": harnesses,
            "tests": {crate: {"passed": n, "failed": 0, "ignored": 0} for crate, n in tests.items()}}
    (folder / GATE_FILE).write_text(json.dumps(gate))
    return load_gate(str(folder))


def self_test():
    sample = "running 3 tests\ntest result: ok. 770 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out\n"
    assert parse_test_counts(sample) == {"passed": 770, "failed": 0, "ignored": 2}, "the cargo result line must be read"
    assert parse_test_counts("error: could not compile") is None, "no result line means no counts"
    with tempfile.TemporaryDirectory() as temp:
        temp = Path(temp)
        hashes, tests = {"a": "aa" * 32, "b": "bb" * 32}, {"pz-data": 770, "pz-world": 100}
        base = fake_gate(temp / "base", hashes, tests)
        same = fake_gate(temp / "same", hashes, tests, tree="tree-two")
        _, failures, _ = compare_captures(base, same)
        assert not failures, "an unchanged capture must compare identical (a different source tree is only a note)"
        tampered = fake_gate(temp / "tampered", dict(hashes, b="cc" * 32), tests)
        _, failures, _ = compare_captures(base, tampered)
        assert len(failures) == 1 and "h:out/b.jsonl" in failures[0], "one tampered hash must be the one finding"
        shutil.copytree(temp / "base", temp / "edited")
        edited = json.loads((temp / "edited" / GATE_FILE).read_text())
        edited["harnesses"]["h"]["dumps"]["out/a.jsonl"]["sha256"] = "00" * 32
        (temp / "edited" / GATE_FILE).write_text(json.dumps(edited))
        assert run_compare(str(temp / "base"), str(temp / "edited")) == 1, "a hash edited in a copy must fail the comparison"
        assert run_compare(str(temp / "base"), str(temp / "same")) == 0, "an unchanged comparison must pass"
        moved = fake_gate(temp / "moved", hashes, {"pz-data": 700, "pz-world": 100, "pz-data-text": 70})
        _, failures, _ = compare_captures(base, moved)
        assert not failures, "tests moved to a new crate (equal total) are not lost"
        unrecorded = fake_gate(temp / "unrecorded", hashes, {"pz-data": 769, "pz-world": 100, "pz-nav": 2})
        counted = json.loads((temp / "base" / GATE_FILE).read_text())
        add_baseline_counts(counted, {"pz-nav": 1})
        _, failures, _ = compare_captures(counted, json.loads((temp / "unrecorded" / GATE_FILE).read_text()))
        assert not failures, "a baseline count of an unrecorded crate must balance a test moved into it"
        _, failures, _ = compare_captures(base, json.loads((temp / "unrecorded" / GATE_FILE).read_text()))
        assert not any("lost" in text for text in failures), "an unrecorded crate adds tests, it never loses them"
        lost = fake_gate(temp / "lost", hashes, {"pz-data": 769, "pz-world": 100})
        _, failures, _ = compare_captures(base, lost)
        assert any("tests lost" in text for text in failures), "a lost test must fail the comparison"
        _, failures, _ = compare_captures(base, lost, with_tests=False)
        assert not failures, "--no-tests must skip the test comparison"
        fewer = fake_gate(temp / "fewer", {"a": hashes["a"]}, tests)
        _, failures, _ = compare_captures(base, fewer)
        assert any("only in the baseline" in text for text in failures), "a missing dump must fail"
        _, failures, _ = compare_captures(fewer, base)
        assert any("only in the new capture" in text for text in failures), "a new dump must fail by default"
        _, failures, _ = compare_captures(fewer, base, allow_new=True)
        assert not failures, "--allow-new must accept a new dump"
        (temp / "x").write_text("one\ntwo\n")
        (temp / "y").write_text("one\nTWO\n")
        assert first_difference(temp / "x", temp / "y")[0] == 2 and first_difference(temp / "x", temp / "x") is None
    print("data_gate self-test: ok")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")

    def add_run_options(sub):
        sub.add_argument("--only", nargs="*", default=[], help="harness or extra-probe names to run (default: all)")
        sub.add_argument("--test-crates", nargs="*", default=list(DEFAULT_TEST_CRATES))
        sub.add_argument("--jobs", type=int, default=DEFAULT_JOBS, help="CARGO_BUILD_JOBS for the probes and tests")
        sub.add_argument("--min-available-gb", type=float, default=DEFAULT_MIN_AVAILABLE_GB)

    capture_parser = commands.add_parser("capture")
    capture_parser.add_argument("name")
    capture_parser.add_argument("--keep", action="store_true", help="also keep a copy of every dump (for a line-level diff)")
    capture_parser.add_argument("--no-tests", action="store_true")
    add_run_options(capture_parser)
    twice_parser = commands.add_parser("twice")
    twice_parser.add_argument("name")
    twice_parser.add_argument("--with-tests", action="store_true", help="also run the test counts in both captures")
    add_run_options(twice_parser)
    compare_parser = commands.add_parser("compare")
    compare_parser.add_argument("baseline", help="a capture name under .local/engine/data_gate/ or a folder")
    compare_parser.add_argument("new")
    compare_parser.add_argument("--allow-new", action="store_true")
    compare_parser.add_argument("--no-tests", action="store_true")
    compare_parser.add_argument("--baseline-count", nargs="*", default=[], metavar="CRATE=N",
                                help="passed-test count before the step of a crate the baseline did not record")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.command in ("capture", "twice"):
            options = {"test_crates": tuple(args.test_crates), "jobs": args.jobs, "min_available_gb": args.min_available_gb}
            if args.command == "capture":
                capture(args.name, args.only, args.keep, not args.no_tests, **options)
                return 0
            return run_twice(args.name, args.only, args.with_tests, **options)
        if args.command == "compare":
            return run_compare(args.baseline, args.new, args.allow_new, not args.no_tests,
                               parse_baseline_counts(args.baseline_count))
    except GateError as error:
        print(f"data_gate: {error}", file=sys.stderr)
        return 1
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
