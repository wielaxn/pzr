#!/usr/bin/env python3
"""Compares the text, the translations, the colours and the textures of the interface of the engine with the recorded runs of the stock client
(harness ui_text; interface step U3).

    python3 tools/parity/ui_text/compare.py --engine DIR [--engine-cn DIR] [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_text/compare.py --self-test

DIR is the folder `ui_draw_probe` wrote: `mod_output.jsonl` in the format of the stock probe mod and `shots/*.png`. The stock side is the recorded runs under
`.local/ui` (never committed). Checks:

1. the verdict of every row of `tests/oracle/ui/check_B.py` that the engine run observes (PASS or FAIL) against the same row on the merged stock runs
   (English): the fonts and the line heights, the measures, wrapping, the text object, the colour objects, the texture lookup and its properties, the
   language object and the translated strings;
2. the same for the engine run with the option `language` CN against the stock's recorded CN run (`*-langCN-*`): the font files of that language, which
   characters it shows, `isUsingNonEnglishFonts`, the text of its interface;
3. every picture the engine wrote against the stock's picture of the same name (the glyph placement, the characters a font lacks, the text object).

`--expected FILE` lists rows and pictures the harness cannot judge yet, one per line: `<ledger id or "shot NAME"> | until <what>`. A listed entry that
matches the stock now is stale and fails the run. Exit status 0: no unexcused difference; 1: differences; 3: files or stock runs missing (blocked).
"""
import argparse
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
UI_RUNS = ROOT / ".local" / "ui"
UI_DRAW_COMPARE = ROOT / "tools" / "parity" / "ui_draw" / "compare.py"
TREE_COMPARE = ROOT / "tools" / "parity" / "ui_tree" / "compare.py"
IMGDIFF = ROOT / "tools" / "imgdiff.py"
BLOCKED = 3


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def newest_run(ui_runs, pattern):
    runs = sorted((p for p in ui_runs.glob(pattern) if (p / "mod_output.jsonl").is_file()), reverse=True)
    return runs[0] if runs else None


def compare_runs(draw, ours_folder, stock_folder, expected, label):
    """The verdict differences of the rows the engine run observes against a stock folder."""
    ours, _ = draw.checker_lines(ours_folder)
    stock, _ = draw.checker_lines(stock_folder)
    differences, excused = draw.compare_verdicts(ours, stock, expected)
    judged = sum(1 for statuses in ours.values() if any(s != "NOT-OBSERVED" for s in statuses))
    failed = sum(1 for statuses in ours.values() if "FAIL" in statuses)
    print(f"{label}: {judged} rows observed by check_B ({failed} FAIL)")
    return [f"{label}: {line}" for line in differences], excused


def self_test():
    draw = load_module("ui_draw_compare", UI_DRAW_COMPARE)
    assert draw.LINE.match("PASS          F15                     [ui.text.wrap.001] 13 WrapText cases").groups()[2] == "ui.text.wrap.001"
    print("self-test ok")
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--engine-cn", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    draw = load_module("ui_draw_compare", UI_DRAW_COMPARE)
    tree = load_module("ui_tree_compare", TREE_COMPARE)
    runs = tree.stock_runs(args.ui_runs)
    rows = args.engine / "mod_output.jsonl" if args.engine else None
    if not rows or not rows.is_file() or not runs:
        print(f"BLOCKED: the engine rows {rows} or the stock runs under {args.ui_runs} are missing")
        return BLOCKED
    try:
        expected = draw.read_expected(tree, args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    scratch = ROOT / ".local" / "parity-runner" / "ui_text_stock"
    out_root = ROOT / ".local" / "parity-runner" / "ui_text_imgdiff"
    differences, excused_seen = compare_runs(draw, args.engine, draw.merged_stock_folder(tree, runs, scratch), expected, "English")
    if args.engine_cn:
        stock_cn = newest_run(args.ui_runs, "*-langCN-*")
        if stock_cn is None:
            print("BLOCKED: no recorded stock run with the language CN under", args.ui_runs)
            return BLOCKED
        more, seen = compare_runs(draw, args.engine_cn, stock_cn, expected, f"CN ({stock_cn.name})")
        differences += more
        excused_seen |= seen
    imgdiff = draw.load_module("pzr_imgdiff", IMGDIFF)
    shot_differences, shot_excused, shot_lines = draw.compare_shots(imgdiff, runs, args.engine, expected, out_root)
    differences += shot_differences
    excused_seen |= shot_excused
    print("pictures against the stock's:")
    print("\n".join(shot_lines))
    print(f"{len(differences)} differences and {len(excused_seen)} entries excused as expected")
    for line in differences[:40]:
        print("  " + line)
    for key in sorted(excused_seen):
        print(f"  EXCUSED {key} {expected[key]}")
    stale = sorted(set(expected) - excused_seen)
    for key in stale:
        print(f"  stale expected entry (nothing to judge any more, remove it): {key}")
    print(f"result: {len(differences)} differences; {len(shot_lines)} pictures")
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
