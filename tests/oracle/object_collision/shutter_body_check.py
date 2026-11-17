#!/usr/bin/env python3
"""The played character in front of a shuttered window, stock against ours (spec/sim/object-collision.md, "Window shutters and porch posts"; owner report 2026-11-15:
the shutter looks drawn over the character's head). Reads the pictures of the scenarios `shutbody_grid_<x>_<y>` (the character standing at six places along the
house front, three depths each; `tools/parity/player_motion/scripts.py`, group `shutbody`):

    python3 tests/oracle/object_collision/shutter_body_check.py --stock .local/golden/player_motion/shutgrid-stock/shots --ours .local/golden/player_motion/shutgrid-ours

A frame and its `_bg` partner (the same frame without the character) differ where the character and its shadow are drawn. The body pixels are those that differ
and are not the soft shadow (pixels that darken the background by the same factor on all channels, within SHADOW_TOLERANCE). For each place the share of the body that
stands against the window front is `shown / reference`, where `reference` is the body's pixel count at the third depth of the same column (0.9 tile south of the wall,
nothing in front of it). The rows of the two sides must agree within SHARE_TOLERANCE (an agreement of draw order, not of pixels: the stock's character is another
person). Exit code 1 when a place disagrees. Python 3.11+, PIL.
"""
import argparse
import sys
from pathlib import Path

from PIL import Image, ImageChops

SHADOW_TOLERANCE = 0.06
SHARE_TOLERANCE = 0.12
DEPTH_REFERENCE = 9
CHANNEL_MIN_CHANGE = 12


def body_pixels(frame, background):
    """The set of pixels where the frame differs from its background by more than a soft shadow."""
    diff = ImageChops.difference(frame, background)
    mask = set()
    width, height = frame.size
    f, b, d = frame.load(), background.load(), diff.load()
    for y in range(height):
        for x in range(width):
            if max(d[x, y]) < CHANNEL_MIN_CHANGE:
                continue
            ratios = [f[x, y][c] / b[x, y][c] for c in range(3) if b[x, y][c] > 20]
            if ratios and max(ratios) - min(ratios) < SHADOW_TOLERANCE and max(ratios) < 1.0:
                continue
            mask.add((x, y))
    return mask


def read_ours(folder, name):
    base = Path(folder) / name
    return Image.open(base / "30.png").convert("RGB"), Image.open(base / "30_bg.png").convert("RGB")


def read_stock(folder, name):
    base = Path(folder)
    return Image.open(base / f"{name}_30.png").convert("RGB"), Image.open(base / f"{name}_30_bg.png").convert("RGB")


def shares(reader, folder, columns, depths):
    counts = {(c, d): len(body_pixels(*reader(folder, f"shutbody_grid_{c}_{d}"))) for c in columns for d in depths}
    return {(c, d): counts[(c, d)] / max(1, counts[(c, DEPTH_REFERENCE)]) for c in columns for d in depths}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", required=True, type=Path)
    ap.add_argument("--ours", required=True, type=Path)
    args = ap.parse_args()
    columns, depths = (2, 6, 10, 14, 18, 22), (2, 5, 9)
    stock, ours = shares(read_stock, args.stock, columns, depths), shares(read_ours, args.ours, columns, depths)
    worst = 0.0
    print("column depth  stock share  ours share  difference")
    for column in columns:
        for depth in depths:
            a, b = stock[(column, depth)], ours[(column, depth)]
            worst = max(worst, abs(a - b))
            print(f"{column:6d} {depth:5d}  {a:11.3f}  {b:10.3f}  {a - b:+10.3f}{'  <-- differs' if abs(a - b) > SHARE_TOLERANCE else ''}")
    print(f"largest difference {worst:.3f} (tolerance {SHARE_TOLERANCE})")
    return 1 if worst > SHARE_TOLERANCE else 0


if __name__ == "__main__":
    sys.exit(main())
