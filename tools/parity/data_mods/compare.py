#!/usr/bin/env python3
"""Exact comparison of the engine's mod reader with the oracle's mod probe rows (harness data_mods).

    python3 tools/parity/data_mods/compare.py [--engine FILE] [--show N] [--only ID,ID]
    python3 tools/parity/data_mods/compare.py --self-test

Engine dump: `{"case": id, "lines": [row, ...]}` with the rows of the oracle's probe (`MOD dir | ...`, `DIR dir -> nil`,
`ACTIVE ids`, `LOG markers`). Golden: the `out` lines of the explore run named in cases.tsv (the sets `main` and `edge`
of tests/oracle/misc/mods_gen.py, 38 and 29 invented mods). The oracle's own mod (`pzr_oracle`, always first in the
enabled list) is left out on both sides. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN_DIRS = [ROOT / ".local" / "golden" / "explore", ROOT / ".local" / "golden" / "explore" / "discarded"]
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_mods.jsonl"
ORACLE_MOD = "pzr_oracle"
ROW_PREFIXES = ("MOD ", "DIR ", "ACTIVE ", "LOG ")


def golden_rows(run):
    for base in GOLDEN_DIRS:
        path = base / run / "snapshots.jsonl"
        if path.exists():
            rows = []
            for raw in path.read_text().splitlines():
                row = json.loads(raw)
                if row.get("kind") == "out" and row["text"].startswith(ROW_PREFIXES):
                    rows.append(row["text"])
            return rows
    raise FileNotFoundError(run)


def normalised(rows):
    """Rows by key (the mod folder, or ACTIVE / LOG) without the oracle's own mod."""
    keyed = {}
    for row in rows:
        if row.startswith(("MOD ", "DIR ")):
            key = row.split(" ", 2)[1]
            if key == ORACLE_MOD:
                continue
        elif row.startswith("ACTIVE "):
            key = "ACTIVE"
            ids = [i for i in row[len("ACTIVE "):].split(",") if i != ORACLE_MOD]
            row = "ACTIVE " + ",".join(ids)
        else:
            key = "LOG"
        keyed[key] = row
    return keyed


def read_cases(path):
    cases = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t") + [""] * 4
            cases.append(dict(id=cells[0], golden=cells[3]))
    return cases


def compare(cases, engine, only=None):
    checked, problems = 0, []
    for case in cases:
        if only and case["id"] not in only:
            continue
        mine_rows = engine.get(case["id"])
        if mine_rows is None:
            problems.append((case["id"], "case present", "missing", "present"))
            continue
        if mine_rows and mine_rows[0].startswith("PROBE ERROR"):
            problems.append((case["id"], "probe", mine_rows[0], "no error"))
            continue
        mine, theirs = normalised(mine_rows), normalised(golden_rows(case["golden"]))
        for key in sorted(set(mine) | set(theirs)):
            checked += 1
            if mine.get(key) != theirs.get(key):
                problems.append((case["id"], key, mine.get(key), theirs.get(key)))
    return checked, problems


def self_test():
    rows = ["MOD pzr_oracle | x", "MOD a | id=[a]", "DIR b -> nil", "ACTIVE pzr_oracle,a", "LOG a"]
    keyed = normalised(rows)
    assert sorted(keyed) == ["ACTIVE", "LOG", "a", "b"] and keyed["ACTIVE"] == "ACTIVE a"
    cases = read_cases(HERE / "cases.tsv")
    checked, problems = compare(cases, {})
    assert len(problems) == len(cases)
    print(f"self-test OK: {len(cases)} cases; rows are keyed by mod folder and the oracle's own mod is left out")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", default=str(DEFAULT_ENGINE))
    ap.add_argument("--cases", default=str(HERE / "cases.tsv"))
    ap.add_argument("--show", type=int, default=30)
    ap.add_argument("--only", default="")
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    engine = {}
    for text in Path(args.engine).read_text().splitlines():
        if text.strip():
            row = json.loads(text)
            engine[row["case"]] = row["lines"]
    checked, problems = compare(read_cases(args.cases), engine, set(filter(None, args.only.split(","))))
    for case, what, mine, theirs in problems[: args.show]:
        print(f"DIFF {case}: {what}:\n  engine {mine!r}\n  golden {theirs!r}"[:900])
    print(f"{checked} rows compared, {len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
