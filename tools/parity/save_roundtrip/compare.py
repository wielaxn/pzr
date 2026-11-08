#!/usr/bin/env python3
"""Compare step of the save_roundtrip harness: reads the report the Rust round-trip test wrote (see README.md).

    python3 tools/parity/save_roundtrip/compare.py [--clear]

Exit status 0: every counted file re-encoded byte for byte and the spec's counts were reached. 1: a file differs,
or the report is missing or unreadable. 3: BLOCKED (golden worlds missing, or fewer files than the spec counts).
The last line printed starts with "result: " and is shown by the runner next to PASS, FAIL or BLOCKED.
Python 3.11+, standard library only.
"""
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "save"
REPORT = engine_out(ROOT) / "save" / "save_roundtrip_report.json"
WORLDS = ("s1", "s2", "s2a", "s3", "s4", "s5", "s5b", "s6", "s7", "s8")
OK, FAILED, BLOCKED = 0, 1, 3

# Report kind -> the least number of files the spec counts (spec/save/layout.md L1, L5 to L7; chunk-files.md C1;
# 4,416 chunk files, 10 player rows and 71 vehicle rows in the ten golden worlds). The database rows are read with the
# sqlite3 command line tool; without it they are not counted and the run is BLOCKED.
EXPECTED = {
    "chunk files": 4416,
    "player rows": 10,
    "vehicle rows": 71,
    "world dictionaries": 69,
    "gos files": 310,
    "global mod data": 62,
    "id manager files": 60,
}
# Counted as well, with no spec minimum.
EXTRA_KINDS = ("empty list files",)


def input_problems():
    """Reasons the check cannot run here; empty when it can."""
    problems = [f"no golden world at {GOLDEN / w / 'world'}" for w in WORLDS if not (GOLDEN / w / "world").is_dir()]
    if shutil.which("sqlite3") is None:
        problems.append("the sqlite3 command line tool is not installed (player and vehicle rows are read with it)")
    if not (GOLDEN / "item_classes.tsv").is_file():
        problems.append(f"{GOLDEN / 'item_classes.tsv'} is missing (make it with tools/save/item_kinds.py)")
    return problems


def blocked(reasons):
    print("BLOCKED: nothing was compared")
    for reason in reasons:
        print(f"  {reason}")
    print(f"result: {reasons[0]}")
    return BLOCKED


def read_report():
    """The parsed report. Raises ValueError if it is missing or unreadable."""
    if not REPORT.exists():
        raise ValueError(f"{REPORT} does not exist: the Rust test did not write its report")
    try:
        return json.loads(REPORT.read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"cannot read the report at {REPORT}: {error!r}") from error


def judge(kinds):
    """(table rows, differing-file lines, short-count lines)."""
    rows, problems, short = [], [], []
    for name in (*EXPECTED, *EXTRA_KINDS):
        record = kinds.get(name)
        if record is None:
            if name in EXPECTED:
                short.append(f"{name}: no file counted (the spec counts {EXPECTED[name]})")
            continue
        total, identical = record["total"], record["identical"]
        rows.append((name, identical, total))
        problems += [f"{name} DIFFERS {line}" for line in record.get("failures", [])]
        if identical != total and not record.get("failures"):
            problems.append(f"{name}: {total - identical} files differ")
        if name in EXPECTED and total < EXPECTED[name]:
            short.append(f"{name}: {total} files counted, the spec counts {EXPECTED[name]}")
    return rows, problems, short


def check():
    reasons = input_problems()
    if reasons:
        return blocked(reasons)
    try:
        report = read_report()
    except ValueError as error:
        print(f"FAIL: {error}")
        print(f"result: no report, {error}")
        return FAILED
    if report.get("skipped"):
        return blocked([f"the Rust test skipped everything: {report['skipped']}"])
    rows, problems, short = judge({k["kind"]: k for k in report.get("kinds", [])})
    width = max((len(name) for name, *_ in rows), default=0)
    for name, identical, total in rows:
        mark = "ok" if identical == total else "DIFFER"
        print(f"  {name:<{width}}  {identical:>5} of {total:>5} byte-identical  {mark}")
    print(f"  items whose extras are kept as bytes: {report.get('kept_items', 0)}")
    census = report.get("census", {})
    print("  census: " + ", ".join(f"{name} {count}" for name, count in census.items()))
    summary = ", ".join(f"{name} {identical}/{total}" for name, identical, total in rows)
    for problem in problems:
        print(f"  {problem}")
    if problems:
        print(f"result: {summary}; {len(problems)} problem lines above")
        return FAILED
    if short:
        print("BLOCKED: fewer files than the spec counts were available")
        for line in short:
            print(f"  {line}")
        print(f"result: {short[0]}")
        return BLOCKED
    print(f"result: {summary}")
    return OK


def main(argv):
    if argv == ["--clear"]:
        if REPORT.exists():
            REPORT.unlink()
        return OK
    if argv:
        print("usage: compare.py [--clear]", file=sys.stderr)
        return 2
    return check()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
