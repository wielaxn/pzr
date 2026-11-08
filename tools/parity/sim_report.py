"""Shared compare logic of the sim_items and sim_body harnesses (see each harness's README).

The engine side is a Rust test that runs the committed sim case files (tests/sim/cases/) against the engine's rules
and the recorded oracle results (.local/golden/sim/). It writes a JSON report with one record per case file when the
environment variable PZR_SIM_REPORT is set. This module checks the inputs exist, reads the report, prints the count
per case file and per area, and gives the exit status of the parity runner (docs/parity/runner.md):

    0  every case of every file agrees with the oracle
    1  a case differs, a count does not match the committed case file, or the report is missing or unreadable
    3  BLOCKED: the golden runs, the install or another input is missing, so nothing was compared

The last line printed starts with "result: " and is shown by the runner next to PASS, FAIL or BLOCKED.
Python 3.11+, standard library only.
"""
import importlib.util
import json
import shutil
import sys
from dataclasses import dataclass, replace
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import regen_tables  # noqa: E402  (makes the generated case files that are not committed)
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN_SIM = ROOT / ".local" / "golden" / "sim"
CASES = ROOT / "tests" / "sim" / "cases"
OK, FAILED, BLOCKED = 0, 1, 3
SHOWN_DIFFERENCES = 5


@dataclass(frozen=True)
class Group:
    name: str          # the name the Rust test puts in its report
    cases: str         # case file under tests/sim/cases/, without .jsonl
    golden: str        # golden run folder under .local/golden/sim/
    area: str          # the label counts are rolled up under


@dataclass(frozen=True)
class Harness:
    name: str
    groups: tuple
    expected_cases: int                # the spec's total, checked against the committed case files
    report_is_folder: bool             # sim_body writes one file per group into a folder, sim_items one file
    extra_inputs: tuple = ()           # other golden folders (relative to the repository root) that must exist


def engine_variant(older_compare_script, name):
    """The harness of an older runner's compare script, with the engine path's name.

    The engine runners (sim_body_engine, sim_items_engine) read the same case files and goldens as sim_body and
    sim_items, so they take the older definition (groups, spec case count, extra inputs) and change only the name and
    the report shape (the engine tests write one file per case file into a folder).
    """
    spec = importlib.util.spec_from_file_location("older_compare", older_compare_script)
    older = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(older)
    return replace(older.HARNESS, name=name, report_is_folder=True)


def pinned_build():
    lock = json.loads((ROOT / "research-lock.json").read_text())
    return str(lock["steam_build_id"]), lock["jar"]["sha256"]


def committed_cases(group):
    """Number of case lines in the committed case file (blank and # lines are not cases)."""
    path = CASES / f"{group.cases}.jsonl"
    regen_tables.require(path, ROOT)
    lines = path.read_text().splitlines()
    return sum(1 for line in lines if line.strip() and not line.startswith("#"))


def newest_run(folder):
    """The newest run folder (names start with the UTC date), or None; `discarded/` is not a run."""
    if not folder.is_dir():
        return None
    runs = sorted(p for p in folder.iterdir() if p.is_dir() and p.name.startswith("20"))
    return runs[-1] if runs else None


def golden_problem(group, build, jar):
    """Why the group has no usable golden run, or None."""
    run = newest_run(GOLDEN_SIM / group.golden)
    if run is None:
        return f"no golden run of {group.golden!r} under {GOLDEN_SIM}"
    try:
        meta = json.loads((run / "meta.json").read_text())
    except (OSError, json.JSONDecodeError):
        return f"{run.name} of {group.golden!r} has no readable meta.json"
    if meta.get("valid") is not True or str(meta.get("build_id")) != build or meta.get("jar_sha256") != jar:
        return f"newest golden run {run.name} of {group.golden!r} is not valid for the pinned build"
    if not (run / "out.jsonl").is_file():
        return f"{run.name} of {group.golden!r} has no out.jsonl"
    return None


def input_problems(harness):
    """Reasons the check cannot run here (missing goldens or other inputs); empty when it can."""
    build, jar = pinned_build()
    problems = [p for g in harness.groups if (p := golden_problem(g, build, jar))]
    for extra in harness.extra_inputs:
        if newest_run(ROOT / extra) is None:
            problems.append(f"no run under {extra}")
    return problems


def report_path(harness):
    suffix = "" if harness.report_is_folder else ".json"
    return engine_out(ROOT) / "sim" / f"{harness.name}_report{suffix}"


def clear_report(harness):
    path = report_path(harness)
    if path.is_dir():
        shutil.rmtree(path)
    elif path.exists():
        path.unlink()


def read_report(harness):
    """{group name: record}, plus the reason everything was skipped (or None). Raises ValueError if unreadable."""
    path = report_path(harness)
    if not path.exists():
        raise ValueError(f"{path} does not exist: the Rust test did not write its report")
    try:
        if harness.report_is_folder:
            records = [json.loads(p.read_text()) for p in sorted(path.glob("*.json"))]
            return {r["group"]: r for r in records}, None
        data = json.loads(path.read_text())
        return {r["group"]: r for r in data["groups"]}, data.get("skipped")
    except (OSError, json.JSONDecodeError, KeyError) as error:
        raise ValueError(f"cannot read the report at {path}: {error!r}") from error


def judge(harness, records):
    """(rows, problems, skipped reasons): one row per group (group, area, total, agree, committed)."""
    rows, problems, skipped = [], [], []
    for group in harness.groups:
        record = records.get(group.name)
        if record is None:
            problems.append(f"{group.name}: missing from the report")
        elif record.get("skipped"):
            skipped.append(f"{group.name}: {record['skipped']}")
        else:
            committed = committed_cases(group)
            rows.append((group, record["total"], record["agree"], committed))
            if record["total"] != committed:
                problems.append(f"{group.name}: the test ran {record['total']} cases, the case file has {committed}")
            for line in record.get("differences", [])[:SHOWN_DIFFERENCES]:
                problems.append(f"{group.name} DIFFERS {line}")
    return rows, problems, skipped


def print_table(rows):
    width = max((len(g.name) for g, *_ in rows), default=0)
    for group, total, agree, _committed in rows:
        mark = "ok" if agree == total else "DIFFER"
        print(f"  {group.name:<{width}}  {agree:>4} of {total:>4} agree  [{group.area}]  {mark}")
    areas = {}
    for group, total, agree, _committed in rows:
        done, whole = areas.get(group.area, (0, 0))
        areas[group.area] = (done + agree, whole + total)
    return areas


def result_text(areas, rows, expected):
    agree = sum(r[2] for r in rows)
    total = sum(r[1] for r in rows)
    by_area = ", ".join(f"{area} {done}/{whole}" for area, (done, whole) in areas.items())
    return f"{agree} of {total} cases agree (spec counts {expected}); {by_area}"


def check(harness):
    problems = input_problems(harness)
    if problems:
        print("BLOCKED: nothing was compared")
        for problem in problems:
            print(f"  {problem}")
        print(f"result: {problems[0]}")
        return BLOCKED
    try:
        records, everything_skipped = read_report(harness)
    except ValueError as error:
        print(f"FAIL: {error}")
        print(f"result: no report, {error}")
        return FAILED
    if everything_skipped:
        print(f"BLOCKED: the Rust test skipped every case: {everything_skipped}")
        print(f"result: {everything_skipped}")
        return BLOCKED
    rows, problems, skipped = judge(harness, records)
    areas = print_table(rows)
    if skipped:
        print("BLOCKED: the Rust test skipped some case files")
        for line in skipped:
            print(f"  {line}")
        print(f"result: {skipped[0]}")
        return BLOCKED
    agreeing, ran, committed = (sum(r[i] for r in rows) for i in (2, 1, 3))
    if committed != harness.expected_cases:
        problems.append(f"the committed case files hold {committed} cases, the spec counts {harness.expected_cases}")
    for problem in problems:
        print(f"  {problem}")
    print(f"result: {result_text(areas, rows, harness.expected_cases)}" + (f"; {len(problems)} problem lines above" if problems else ""))
    return FAILED if problems or agreeing != ran else OK


def main(harness, argv):
    """argv: [] to compare, ["--clear"] to remove the old report before the engine side runs."""
    if argv == ["--clear"]:
        clear_report(harness)
        return OK
    if argv:
        print("usage: compare.py [--clear]", file=sys.stderr)
        return 2
    return check(harness)
