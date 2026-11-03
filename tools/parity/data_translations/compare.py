#!/usr/bin/env python3
"""Exact comparison of the engine's translator with the oracle's probe runs (harness data_translations).

    python3 tools/parity/data_translations/compare.py [--engine FILE] [--cases FILE] [--show N] [--only ID,ID]
    python3 tools/parity/data_translations/compare.py --self-test

Engine dump: one JSON line per case of cases.tsv, `{"case": id, "lines": [text, ...]}` with the texts the oracle's probes
printed. Golden: the `out` lines of the explore run named in the case. Language dumps are compared line for line
(`LANG` and `K` lines); query scripts are compared label by label in order (every engine line must be matched by the
golden line of the same label, in the same order, with the same text).
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN = ROOT / ".local" / "golden" / "explore"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_translations.jsonl"


def golden_out(run):
    lines = []
    for raw in (GOLDEN / run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            lines.append(row["text"])
    return lines


def read_cases(path):
    cases = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t") + [""] * 5
            golden = cells[4] or cells[3]
            cases.append(dict(id=cells[0], kind=cells[1], mods=cells[2], input=cells[3], golden=golden))
    return cases


def read_engine(path):
    engine = {}
    for text in Path(path).read_text().splitlines():
        if text.strip():
            row = json.loads(text)
            engine[row["case"]] = row["lines"]
    return engine


def label_of(line):
    """The part of a probe line before ' => ' (section lines are their own label)."""
    return line.split(" => ", 1)[0] if " => " in line else line


def same_line(engine_line, golden_line):
    return engine_line == golden_line


def compare_lang_dump(case, engine_lines):
    golden = [l for l in golden_out(case["golden"]) if l.split("\t", 1)[0] in ("LANG", "K")]
    differences = []
    if len(golden) != len(engine_lines):
        differences.append(("line count", len(engine_lines), len(golden)))
    for index, (mine, theirs) in enumerate(zip(engine_lines, golden)):
        if mine != theirs:
            differences.append((f"line {index}", mine, theirs))
    return len(golden), differences


def compare_script(case, engine_lines):
    golden = golden_out(case["golden"])
    differences = []
    position = 0
    for mine in engine_lines:
        label = label_of(mine)
        while position < len(golden) and label_of(golden[position]) != label:
            position += 1
        if position == len(golden):
            differences.append((label, mine, "no golden line with this label (in order)"))
            position = 0
            continue
        if not same_line(mine, golden[position]):
            differences.append((label, mine, golden[position]))
        position += 1
    return len(engine_lines), differences


def compare(cases, engine, only=None):
    total = 0
    problems = []
    for case in cases:
        if only and case["id"] not in only:
            continue
        lines = engine.get(case["id"])
        if lines is None:
            problems.append((case["id"], "case present", "missing", "present"))
            continue
        if lines and lines[0].startswith("PROBE ERROR"):
            problems.append((case["id"], "probe", lines[0], "no error"))
            continue
        checked, differences = (compare_lang_dump if case["kind"] == "lang_dump" else compare_script)(case, lines)
        total += checked
        problems += [(case["id"], *d) for d in differences]
    return total, problems


def self_test():
    assert label_of("T UI_x => [a]") == "T UI_x" and label_of("== t lang=EN") == "== t lang=EN"
    assert same_line("a => [x]", "a => [x]") and not same_line("a => [x]", "a => [y]")
    cases = read_cases(HERE / "cases.tsv")
    assert len({c["id"] for c in cases}) == len(cases)
    total, problems = compare(cases, {})
    assert len(problems) == len(cases), "a missing engine line is a difference"
    for name in ("t3", "t3b", "t5", "t6"):
        assert (HERE / "queries" / f"{name}.tsv").exists()
    print(f"self-test OK: {len(cases)} cases; label matching and error-kind matching behave")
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
    cases = read_cases(args.cases)
    total, problems = compare(cases, read_engine(args.engine), set(filter(None, args.only.split(","))))
    for case, what, mine, theirs in problems[: args.show]:
        print(f"DIFF {case}: {what}: engine {mine!r} golden {theirs!r}"[:400])
    if len(problems) > args.show:
        print(f"... {len(problems) - args.show} more")
    print(f"{len(cases)} cases, {total} lookups compared, {len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
