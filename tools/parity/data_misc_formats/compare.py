#!/usr/bin/env python3
"""Comparison of the engine's small-format readers with the oracle (harness data_misc_formats).

    python3 tools/parity/data_misc_formats/compare.py [--engine FILE] [--show N] [--only ID,ID]
    python3 tools/parity/data_misc_formats/compare.py --self-test

Exact against explore runs: the profanity check (3,748 inputs and the 8 inputs with a mod's black list; flagged and
message), the workshop tag list. Against the install's own files read here as data and the values the spec states
(no oracle can see them on the dedicated server): the 24 numbers of the 8 bullet tracer files and the stock and default
sprite padding values. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN = ROOT / ".local" / "golden" / "explore"
INSTALL = ROOT / ".local" / "oracle-install" / "media"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_misc_formats.jsonl"
# spec misc-formats T3: key, min, max, default (default is source only; used for keys a file lacks)
TRACER_KEYS = [
    ("ProjectileRed", 0, 1, 1.0), ("ProjectileGreen", 0, 1, 0.84), ("ProjectileBlue", 0, 1, 0.53), ("ProjectileAlpha", 0, 1, 0.81),
    ("ProjectileLength", 0.01, 1, 0.2475), ("ProjectileStartThickness", 0.01, 5, 0.8982), ("ProjectileEndThickness", 0.01, 5, 0.9481),
    ("ProjectileFadeRate", 0, 1, 0.06), ("ProjectileTrailRed", 0, 1, 1.0), ("ProjectileTrailGreen", 0, 1, 0.84),
    ("ProjectileTrailBlue", 0, 1, 0.61), ("ProjectileTrailAlpha", 0, 1, 0.36), ("ProjectileTrailLength", 0.01, 5, 0.8982),
    ("ProjectileTrailStartThickness", 0.01, 5, 0.0499), ("ProjectileTrailEndThickness", 0.01, 5, 1.1477),
    ("ProjectilePathRed", 0, 1, 1.0), ("ProjectilePathGreen", 0, 1, 1.0), ("ProjectilePathBlue", 0, 1, 1.0),
    ("ProjectilePathAlpha", 0, 1, 0.44), ("ProjectilePathStartThickness", 0.01, 5, 0.01), ("ProjectilePathEndThickness", 0.01, 5, 0.55),
    ("ProjectilePathFadeRate", 0, 2, 0.86), ("ProjectilePathTime", 0, 10, 5.0), ("ProjectileSpeed", 1, 4000, 1679.58),
]
# spec misc-formats S1 (stock) and S3 (built-in defaults); per zoom: IsoPadding pairs, FloorDeDiamond and AttachedSprites quads.
STOCK_PADDING = ("0.15 0.0 | 0.2 0.0 | 0.5 0.0 | 2.0 1.0 2.0 0.01 | 2.0 1.0 2.0 0.01 | 2.0 0.0 2.5 0.0 | "
                 "0.75 0.25 0.65 0.0 | 0.0 0.0 0.0 0.0 | 0.0 0.0 0.0 0.0")
DEFAULT_PADDING = ("1.0 0.99 | 1.0 0.99 | 2.0 0.01 | 2.0 1.0 2.0 0.01 | 2.0 1.0 2.0 0.01 | 2.0 0.0 2.5 0.0 | "
                   "2.0 1.0 3.0 0.01 | 2.0 1.0 3.0 0.01 | 2.0 0.0 2.5 0.0")


def golden_out(run):
    rows = []
    for raw in (GOLDEN / run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out" and row["text"] != "done":
            rows.append(row["text"])
    return rows


def reference_tracer(path):
    """Values of one tracer file read here as plain text (spec O1, T3, T4)."""
    given = {}
    for line in path.read_text().splitlines():
        line = line.strip()
        if line and not line.startswith("#") and "=" in line:
            name, value = line.split("=", 1)
            given[name] = value
    values = []
    for name, low, high, default in TRACER_KEYS:
        value = default
        if name in given:
            try:
                number = float(given[name])
                if low <= number <= high:
                    value = number
            except ValueError:
                pass
        values.append(value)
    return values


def read_cases(path):
    cases = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t") + [""] * 4
            cases.append(dict(id=cells[0], kind=cells[1], golden=cells[3]))
    return cases


def compare_case(case, rows):
    """Returns (checked, differences)."""
    kind = case["kind"]
    if kind in ("profanity_index", "profanity_text", "workshop_tags"):
        golden = golden_out(case["golden"])
        if kind == "workshop_tags":
            golden = [line for line in golden if line.startswith("TAGS ")]
        diffs = [(f"line {i}", m, g) for i, (m, g) in enumerate(zip(rows, golden)) if m != g]
        if len(rows) != len(golden):
            diffs.append(("line count", len(rows), len(golden)))
        return len(golden), diffs
    if kind == "tracer":
        files = sorted(p for p in (INSTALL / "effects").iterdir() if p.name.startswith("bullet_tracer_effect_"))
        diffs = []
        if len(rows) != len(files):
            diffs.append(("file count", len(rows), len(files)))
        for row, path in zip(rows, files):
            _, name, numbers = row.split("\t")
            if name != path.name:
                diffs.append(("file name", name, path.name))
            mine = [float(x) for x in numbers.split()]
            if mine != reference_tracer(path):
                diffs.append((path.name, mine, reference_tracer(path)))
        return len(files) * len(TRACER_KEYS), diffs
    if kind == "sprite_padding":
        expected = {"stock": STOCK_PADDING, "defaults": DEFAULT_PADDING, "broken": DEFAULT_PADDING}
        mine = dict(row.split("\t", 1) for row in rows)
        return 3, [(k, mine.get(k), v) for k, v in expected.items() if mine.get(k) != v]
    raise ValueError(kind)


def compare(cases, engine, only=None):
    checked, problems = 0, []
    for case in cases:
        if only and case["id"] not in only:
            continue
        rows = engine.get(case["id"])
        if rows is None or (rows and rows[0].startswith("PROBE ERROR")):
            problems.append((case["id"], "case", rows[:1] if rows else "missing", "ok"))
            continue
        n, diffs = compare_case(case, [r for r in rows if r != "done"])
        checked += n
        problems += [(case["id"], *d) for d in diffs]
    return checked, problems


def self_test():
    cases = read_cases(HERE / "cases.tsv")
    assert len({c["id"] for c in cases}) == len(cases)
    assert len(compare(cases, {})[1]) == len(cases)
    assert len(TRACER_KEYS) == 24
    print(f"self-test OK: {len(cases)} cases listed; missing engine lines are differences")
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
        print(f"DIFF {case}: {what}: engine {mine!r} golden {theirs!r}"[:400])
    print(f"{checked} values compared, {len(problems)} differences")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
