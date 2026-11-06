#!/usr/bin/env python3
"""Finds the places where the furniture order switch makes a picture worse: pixels that the picture with the switch on shows further from the stock
than the same picture with the switch off (`fix-furniture-in-ordinary-pass`, Q115).

    python3 tools/parity/render_scene/furniture_strays.py OFF_DIR ON_DIR [--golden-root DIR] [--margin N] [--json OUT] [--check]
    python3 tools/parity/render_scene/furniture_strays.py --self-test

OFF_DIR and ON_DIR hold the offscreen example's pictures of the same scene list (`--profile faithful-cosmetic` with the switch set `false` and `true`). A pixel is
"worse" when its largest channel difference to the stock is more than `--margin` (default 24 of 255) above the one of the picture with the switch off, and
"better" in the opposite case. Worse pixels are grouped into clusters (pixels within two of each other) and listed with their box. With `--check` the exit status
is 1 when `[furniture_order.<scene>]` limits of `scenario.toml` are exceeded (`max_worse_px`, only tightened, measured with the switch on).
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"
SCENARIO = HERE / "scenario.toml"
DEFAULT_MARGIN = 24
CLUSTER_GAP_PX = 2
PATCH_TOLERANCE = 40


def rgb(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(int)


def worse_and_better(stock, off, on, margin):
    """Boolean masks (worse, better) of the pixels the switch moved away from, and towards, the stock."""
    error_off = np.abs(off - stock).max(axis=2)
    error_on = np.abs(on - stock).max(axis=2)
    return error_on > error_off + margin, error_off > error_on + margin


def clusters(mask, gap=CLUSTER_GAP_PX):
    """[(count, (x0, y0, x1, y1))] of the groups of set pixels that lie within `gap` pixels of each other, largest first."""
    points = list(zip(*np.nonzero(mask)))
    seen, found = set(), []
    index = {p: True for p in points}
    for start in points:
        if start in seen:
            continue
        stack, members = [start], []
        seen.add(start)
        while stack:
            y, x = stack.pop()
            members.append((y, x))
            for dy in range(-gap, gap + 1):
                for dx in range(-gap, gap + 1):
                    near = (y + dy, x + dx)
                    if near in index and near not in seen:
                        seen.add(near)
                        stack.append(near)
        ys, xs = zip(*members)
        found.append((len(members), (min(xs), min(ys), max(xs) + 1, max(ys) + 1)))
    return sorted(found, reverse=True)


def stock_picture_of(shot, golden_root, golden_for, runs):
    """The stock picture of a shot: the run the scenario names for its scene, else the first run that has the shot."""
    scene = shot.split("__")[0]
    named = golden_for.get(scene)
    for run in ([named] if named else runs):
        path = Path(golden_root) / run / f"{shot}.png"
        if path.exists():
            return path
    return None


def survey(off_dir, on_dir, golden_root, margin, extra_runs=()):
    table = tomllib.loads(SCENARIO.read_text())
    golden_for = table["compare"].get("golden_for", {})
    runs = list(table["compare"]["runs"]) + list(extra_runs)
    rows = []
    for on_png in sorted(Path(on_dir).glob("*.png")):
        shot = on_png.stem
        off_png = Path(off_dir) / on_png.name
        stock_png = stock_picture_of(shot, golden_root, golden_for, runs)
        if stock_png is None or not off_png.exists():
            continue
        stock, off, on = rgb(stock_png), rgb(off_png), rgb(on_png)
        if stock.shape != on.shape:
            continue
        worse, better = worse_and_better(stock, off, on, margin)
        rows.append({"shot": shot, "worse_px": int(worse.sum()), "better_px": int(better.sum()),
                     "worse_clusters": [(n, list(map(int, box))) for n, box in clusters(worse)[:8]]})
    return rows


def check(table, golden_root, engine):
    """(lines, failures) of the `[furniture_order]` table of scenario.toml: the pictures rendered with the switch on (`on_folder`,
    `cut_on_folder`, next to the main engine folder, `--profile faithful` with only the switch set) against the faithful ones.

    A shot fails when more than `max_worse_px` (its own entry of `[furniture_order.limits]`, else `default_max_worse_px`) of its pixels are
    worse than with the switch off. Places that went wrong once are `[furniture_order.patches.<scene>]` entries `name = {rect, max_wrong_px}`:
    pixels of the switch-on picture that differ from the stock by more than 40 levels."""
    spec = table.get("furniture_order")
    if not spec:
        return [], []
    lines, failures = [], []
    root = Path(engine).parent
    limits = spec.get("limits") or {}
    cut_runs = spec.get("cut_runs", [])
    for off_dir, on_folder, runs in ((Path(engine), spec["on_folder"], ()), (root / spec["cut_off_folder"], spec["cut_on_folder"], cut_runs)):
        on_dir = root / on_folder
        if not on_dir.is_dir():
            failures.append((f"furniture_order/{on_folder}", f"no picture folder {on_dir} (its probe did not run)"))
            continue
        rows = survey(off_dir, on_dir, golden_root, spec.get("margin", DEFAULT_MARGIN), runs)
        for row in rows:
            limit = limits.get(row["shot"], spec["default_max_worse_px"])
            if row["worse_px"] > limit:
                failures.append((f"furniture_order/{row['shot']}", f"{row['worse_px']} pixels worse than with the switch off (limit {limit}): {row['worse_clusters'][:3]}"))
        worst = max(rows, key=lambda r: r["worse_px"], default=None)
        lines.append(f"furniture order {on_folder}: {len(rows)} shots, worse pixels at most {worst['worse_px'] if worst else 0} ({worst['shot'] if worst else '-'}), "
                     f"{sum(r['worse_px'] for r in rows)} in all against {sum(r['better_px'] for r in rows)} better")
    for scene, patches in (spec.get("patches") or {}).items():
        got, bad = patch_failures_on(scene, patches, golden_root, root / spec["on_folder"], table["compare"].get("golden_for", {}))
        lines += got
        failures += bad
    return lines, failures


def patch_failures_on(scene, patches, golden_root, on_dir, golden_for):
    stock_png = Path(golden_root) / golden_for[scene] / f"{scene}.png"
    stock, ours = rgb(stock_png), rgb(Path(on_dir) / f"{scene}.png")
    lines, failures = [], []
    for name, patch in patches.items():
        x, y, w, h = patch["rect"]
        wrong = int((np.abs(stock[y:y + h, x:x + w] - ours[y:y + h, x:x + w]).max(axis=2) > PATCH_TOLERANCE).sum())
        lines.append(f"furniture order patch {scene}/{name}: {wrong} pixels off by more than {PATCH_TOLERANCE} with the switch on (limit {patch['max_wrong_px']})")
        if wrong > patch["max_wrong_px"]:
            failures.append((f"furniture_order/{scene}/{name}", f"{wrong} wrong pixels (limit {patch['max_wrong_px']})"))
    return lines, failures


def self_test():
    stock = np.zeros((20, 20, 3), int)
    off = stock.copy()
    on = stock.copy()
    on[5:8, 5:8] = 100
    off[12, 12] = 100
    worse, better = worse_and_better(stock, off, on, DEFAULT_MARGIN)
    assert int(worse.sum()) == 9 and int(better.sum()) == 1
    assert clusters(worse) == [(9, (5, 5, 8, 8))]
    assert clusters(np.zeros((4, 4), bool)) == []
    print("furniture_strays self-test ok")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("off_dir", nargs="?")
    parser.add_argument("on_dir", nargs="?")
    parser.add_argument("--golden-root", default=str(GOLDEN_ROOT))
    parser.add_argument("--margin", type=int, default=DEFAULT_MARGIN)
    parser.add_argument("--run", action="append", default=[], help="another golden run to look the stock picture up in (the cut-away scenes: cut-g5a, cut-g5b, cut-g4)")
    parser.add_argument("--json")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    rows = survey(args.off_dir, args.on_dir, args.golden_root, args.margin, args.run)
    limits = tomllib.loads(SCENARIO.read_text()).get("furniture_order", {})
    failed = 0
    for row in rows:
        limit = (limits.get(row["shot"]) or {}).get("max_worse_px")
        flag = ""
        if args.check and limit is not None and row["worse_px"] > limit:
            flag, failed = f"  FAIL (limit {limit})", failed + 1
        if row["worse_px"] or row["better_px"]:
            print(f"{row['shot']:28} worse {row['worse_px']:5}  better {row['better_px']:5}  {row['worse_clusters'][:3]}{flag}")
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
