#!/usr/bin/env python3
"""Compares the drawing of the interface of the engine with the recorded runs of the stock client (harness ui_draw; interface step U2).

    python3 tools/parity/ui_draw/compare.py --engine DIR [--engine-1080 DIR] [--expected FILE] [--ui-runs DIR]
    python3 tools/parity/ui_draw/compare.py --self-test

DIR is the folder `ui_draw_probe` wrote (README): `mod_output.jsonl` in the format of the stock probe mod and `shots/*.png`. The stock side is the recorded
runs under `.local/ui` (never committed): the newest run that holds each probe script or picture, and the stock's menu runs. Three checks:

1. the verdict of every row of `tests/oracle/ui/check_B.py` that the engine run observes (PASS or FAIL) against the same row on the merged stock runs,
   and of the two rows of `check_A.py` that need pictures (`ui.tree.clip.001`, `ui.tree.draw.002`);
2. every picture the engine wrote for a probe against the stock's picture of the same name (RMSE, SSIM and changed pixels of `tools/imgdiff.py`, with the
   limits below);
3. the main menu at 1280 by 720 and at 1920 by 1080: the engine paints the menu over the stock's picture of its menu with the interface hidden
   (`main_menu_background.png`), so only the interface layer can differ; the numbers are compared with the limits below.

`--expected FILE` (default `expected.txt` beside this script) lists rows and pictures the harness cannot judge yet, one per line:
`<ledger id or "shot NAME"> | until <what>`. A listed entry that matches the stock now is stale and fails the run. Exit status 0: no unexcused difference;
1: differences; 3: engine files or stock runs missing (blocked). Python 3.11+ with Pillow and numpy (tools/imgdiff.py needs them).
"""
import argparse
import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
UI_RUNS = ROOT / ".local" / "ui"
CHECKER = ROOT / "tests" / "oracle" / "ui" / "check_B.py"
TREE_COMPARE = ROOT / "tools" / "parity" / "ui_tree" / "compare.py"
IMGDIFF = ROOT / "tools" / "imgdiff.py"
BLOCKED = 3
SHOT_PREFIX = "shot "
MENU_SHOT = "main_menu_over_background"
STOCK_MENU_SHOT = "main_menu"
# The stock client draws an ERROR box in the bottom right corner while a Lua error is on its list; it is not content.
STOCK_ERROR_BOX = (1180, 684, 100, 36)
# The limits of the pictures of the draw probes, in percent of the full range (RMSE, changed pixels with a channel difference above 16) and SSIM. The
# measured numbers of the probes are 0 to 0.75 RMSE and 0 to 0.15 percent changed pixels; the limits are the next round number above them.
SHOT_LIMITS = {"max_rmse_percent": 2.0, "max_changed_percent": 0.2, "min_ssim": 0.998}
# The limits of the main menu over the stock's background. Measured at 1280 by 720: RMSE 0.73, SSIM 0.986, 0.10 percent changed pixels; at 1920 by 1080:
# 1.07, 0.971 and 0.53. What is left is the stock's background video, which moves between the picture of its menu and the picture of its background (both
# are the stock's): the interface layer (logo, buttons, corner boxes, version line) is within 16 of 255 everywhere.
MENU_LIMITS = {"max_rmse_percent": 2.0, "max_changed_percent": 1.0, "min_ssim": 0.96}
# The picture of the static on the stock's television changes from frame to frame: left out of the menu comparison. By window size.
MENU_IGNORE = {(1280, 720): [(610, 330, 140, 120)], (1920, 1080): [(915, 495, 210, 180)]}
# The rows of the element tree's checker that need pictures of the drawing step (the harness ui_tree leaves them out).
TREE_ROWS = ("ui.tree.clip.001", "ui.tree.draw.002")
LINE = re.compile(r"^(PASS|FAIL|NOT-OBSERVED)\s+(.+?)\s+\[(.+?)\]\s+(.*)$")


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def checker_lines(folder):
    """{(ledger id, rule): [status]} from the checker run on a probe run folder."""
    done = subprocess.run([sys.executable, str(CHECKER), str(folder)], capture_output=True, text=True, check=False)
    rows = {}
    for line in done.stdout.splitlines():
        found = LINE.match(line)
        if found:
            status, rule, ledger, _text = found.groups()
            rows.setdefault((ledger, rule), []).append(status)
    return rows, done


def merged_stock_folder(tree, runs, scratch):
    """The rows of every script of the stock runs (the newest run of each) and the newest picture of each name, in one folder for the checker."""
    folder = tree.merged_stock_folder(runs, scratch)
    shots = Path(scratch) / "shots"
    shots.mkdir(exist_ok=True)
    for run, _rows in runs:
        for picture in (run / "shots").glob("*.png"):
            link = shots / picture.name
            if not link.exists():
                link.symlink_to(picture)
    return folder


def compare_verdicts(ours, stock, expected):
    differences, excused_seen = [], set()
    for key, statuses in ours.items():
        observed = [s for s in statuses if s != "NOT-OBSERVED"]
        if not observed:
            continue
        ledger, rule = key
        if ledger in expected:
            excused_seen.add(ledger)
            continue
        want = [s for s in stock.get(key, []) if s != "NOT-OBSERVED"]
        # A line the stock has not observed (a probe version of the engine's run that the recorded stock runs predate) is not a difference.
        if want and observed[: len(want)] != want:
            differences.append(f"verdict {ledger} {rule}: stock {want}, engine {observed}")
    return differences, excused_seen


def newest_stock_shot(runs, name):
    for run, _rows in runs:
        path = run / "shots" / f"{name}.png"
        if path.is_file():
            return path
    return None


def picture_difference(imgdiff, stock, ours, limits, ignore, out_root, run_id):
    result = imgdiff.compare(stock, ours, out_root=out_root, run_id=run_id, ignore_rects=ignore)
    metrics = result["metrics"]
    numbers = f"rmse {metrics['rmse_percent']:.3f}, ssim {metrics['ssim']:.4f}, changed {metrics['changed_percent']:.3f} percent"
    failed = (
        metrics["rmse_percent"] > limits["max_rmse_percent"]
        or metrics["changed_percent"] > limits["max_changed_percent"]
        or metrics["ssim"] < limits["min_ssim"]
    )
    return failed, numbers


def compare_shots(imgdiff, runs, engine, expected, out_root):
    differences, excused_seen, lines = [], set(), []
    for picture in sorted((engine / "shots").glob("*.png")):
        name = picture.stem
        if name.startswith("main_menu"):
            continue
        stock = newest_stock_shot(runs, name)
        if stock is None:
            lines.append(f"  {name}: no stock picture")
            continue
        failed, numbers = picture_difference(imgdiff, stock, picture, SHOT_LIMITS, [STOCK_ERROR_BOX], out_root, name)
        lines.append(f"  {name}: {numbers}")
        key = SHOT_PREFIX + name
        if key in expected:
            excused_seen.add(key)
            if not failed:
                lines.append(f"  stale expected entry (the picture matches the stock): {key}")
                differences.append(f"stale expected entry {key}")
        elif failed:
            differences.append(f"picture {name}: {numbers} beyond {SHOT_LIMITS}")
    return differences, excused_seen, lines


def compare_menu(imgdiff, ui_runs, engine, size, out_root):
    ours = engine / "shots" / f"{MENU_SHOT}.png"
    prefix = f"menu-{size[0]}x{size[1]}-"
    runs = sorted((p for p in ui_runs.glob(prefix + "*") if (p / "shots" / f"{STOCK_MENU_SHOT}.png").is_file()), reverse=True)
    if not ours.is_file() or not runs:
        return [f"menu {size[0]}x{size[1]}: the engine picture {ours} or a stock menu run is missing"], ""
    stock = runs[0] / "shots" / f"{STOCK_MENU_SHOT}.png"
    failed, numbers = picture_difference(imgdiff, stock, ours, MENU_LIMITS, MENU_IGNORE.get(size, []), out_root, f"menu_{size[0]}x{size[1]}")
    line = f"menu {size[0]}x{size[1]} over the stock's background ({runs[0].name}): {numbers}"
    return ([f"{line} beyond {MENU_LIMITS}"] if failed else []), line


def self_test():
    assert LINE.match("PASS          D8                      [ui.draw.colour.001] a text [with brackets]").groups()[2] == "ui.draw.colour.001"
    ours = {("a", "D1"): ["PASS"], ("b", "D2"): ["NOT-OBSERVED"], ("c", "D3"): ["FAIL"]}
    stock = {("a", "D1"): ["PASS"], ("c", "D3"): ["PASS"]}
    differences, _ = compare_verdicts(ours, stock, {})
    assert differences == ["verdict c D3: stock ['PASS'], engine ['FAIL']"], differences
    assert compare_verdicts(ours, stock, {"c": "until x"})[0] == []
    assert compare_verdicts({("a", "D1"): ["PASS", "PASS"]}, {("a", "D1"): ["PASS"]}, {})[0] == []
    assert compare_verdicts({("a", "D1"): ["PASS"]}, {}, {})[0] == []
    print("self-test ok")
    return 0


def read_expected(tree, path):
    return tree.read_expected(path)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--engine", type=Path)
    parser.add_argument("--engine-1080", type=Path)
    parser.add_argument("--expected", type=Path, default=Path(__file__).with_name("expected.txt"))
    parser.add_argument("--ui-runs", type=Path, default=UI_RUNS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    tree = load_module("ui_tree_compare", TREE_COMPARE)
    runs = tree.stock_runs(args.ui_runs)
    rows_file = args.engine / "mod_output.jsonl" if args.engine else None
    if not rows_file or not rows_file.is_file() or not runs:
        print(f"BLOCKED: the engine rows {rows_file} or the stock runs under {args.ui_runs} are missing")
        return BLOCKED
    imgdiff = load_module("pzr_imgdiff", IMGDIFF)
    scratch = ROOT / ".local" / "parity-runner" / "ui_draw_stock"
    out_root = ROOT / ".local" / "parity-runner" / "ui_draw_imgdiff"
    try:
        expected = read_expected(tree, args.expected)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    ours, _ = checker_lines(args.engine)
    stock, _ = checker_lines(merged_stock_folder(tree, runs, scratch))
    differences, excused_seen = compare_verdicts(ours, stock, expected)
    tree_checker = tree.load_checker()
    ours_tree = tree.verdicts(tree_checker, args.engine)
    stock_tree = tree.verdicts(tree_checker, merged_stock_folder(tree, runs, scratch))
    for ledger in TREE_ROWS:
        got, want = ours_tree.get(ledger, ("NOT-OBSERVED", ""))[0], stock_tree.get(ledger, ("NOT-OBSERVED", ""))[0]
        print(f"element tree row {ledger}: stock {want}, engine {got}")
        if got != want:
            differences.append(f"verdict {ledger}: stock {want}, engine {got}")
    judged = sum(1 for statuses in ours.values() if any(s != "NOT-OBSERVED" for s in statuses))
    failed_rows = sum(1 for statuses in ours.values() if "FAIL" in statuses)
    print(f"engine rows observed by check_B: {judged} ({failed_rows} FAIL)")
    shot_differences, shot_excused, shot_lines = compare_shots(imgdiff, runs, args.engine, expected, out_root)
    differences += shot_differences
    excused_seen |= shot_excused
    print("pictures against the stock's:")
    print("\n".join(shot_lines))
    menu_lines = []
    for size, folder in (((1280, 720), args.engine), ((1920, 1080), args.engine_1080)):
        if folder is None:
            continue
        menu_differences, line = compare_menu(imgdiff, args.ui_runs, folder, size, out_root)
        differences += menu_differences
        menu_lines.append(line)
        print(line)
    print(f"{len(differences)} differences and {len(excused_seen)} entries excused as expected")
    for line in differences[:40]:
        print("  " + line)
    for key in sorted(excused_seen):
        print(f"  EXCUSED {key} {expected[key]}")
    stale = sorted(set(expected) - excused_seen)
    for key in stale:
        print(f"  stale expected entry (nothing to judge any more, remove it): {key}")
    print(f"result: {len(differences)} differences; {judged} rows and {len(shot_lines)} pictures; " + "; ".join(menu_lines))
    return 1 if differences or stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
