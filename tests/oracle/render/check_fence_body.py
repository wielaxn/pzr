#!/usr/bin/env python3
"""Checks rule FD3 of spec/render/char-fence-depth.md: the played character's body drawn over a held canvas (the window's pass, while the camera moves)
is the same picture as the body drawn in the canvas (at rest), pixel for pixel, at every place of the scenes of the harness `render_char_depth`; and
reports, per class, the bands the body's rows differ from the stock's under the harness's own limits for the second set of pictures.

    python3 tests/oracle/render/check_fence_body.py --canvas DIR_A --over-canvas DIR_B [--stock-root .local/golden/screens] [--bands]

DIR_A holds the pictures of the scenes with the body in the canvas, made through the window's pass (the final pass colours every pixel, so both sets go through it):
`vanilla_offscreen --profile faithful --seed pzr --scene-list tools/parity/render_char_depth/scenes.txt --through-window-pass --out DIR_A/render_char_depth`, files
`<scene>__<tag>_<hid|vis>.png`. DIR_B holds the same names made with `--body-over-canvas` instead: the canvas leaves the body out and the window's pass lays it over the
part, hidden by the canvas's nearer sprites (rules FD1 to FD4). A pair of files that differs in any pixel, and a name only one folder has, is a failure; the exit status is
1 then, 3 when a folder is missing. State of 2026-11-12: 67 of the 180 pictures with the body differ (44,002 pixels), see deviation D221: a sprite drawn after the body is
blended over it in the canvas and here only hides it by its depth. With `--bands` the band profiles of DIR_B (the share of each band of ten rows of the body that the frame
shows) are compared with the stock's goldens by tools/parity/render_char_depth/compare.py's own function, so the limits of limits.tsv apply to the new pictures too (the
final pass itself moves the mean difference of six classes over their limits: run `compare.py --engine DIR_A/render_char_depth` for the same pictures with the body in the canvas).
Python 3.11+, numpy and Pillow.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def names(folder):
    return {p.name for p in Path(folder).glob("*__*.png")}


def differing_pixels(a, b):
    ia, ib = np.asarray(Image.open(a).convert("RGBA"), dtype=np.int16), np.asarray(Image.open(b).convert("RGBA"), dtype=np.int16)
    if ia.shape != ib.shape:
        return -1
    return int((ia != ib).any(axis=2).sum())


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--canvas", required=True, type=Path)
    ap.add_argument("--over-canvas", required=True, type=Path)
    ap.add_argument("--bands", action="store_true")
    ap.add_argument("--stock-root", type=Path, default=ROOT / ".local" / "golden" / "screens")
    args = ap.parse_args()
    for folder in (args.canvas, args.over_canvas):
        if not folder.is_dir():
            print(f"missing folder {folder}")
            return 3
    a, b = names(args.canvas), names(args.over_canvas)
    failures = [f"only in {args.canvas}: {n}" for n in sorted(a - b)] + [f"only in {args.over_canvas}: {n}" for n in sorted(b - a)]
    compared = 0
    for name in sorted(a & b):
        compared += 1
        count = differing_pixels(args.canvas / name, args.over_canvas / name)
        if count != 0:
            failures.append(f"{name}: {'sizes differ' if count < 0 else str(count) + ' pixels differ'}")
    for line in failures:
        print("FAIL", line)
    print(f"{compared} pictures compared, {len(failures)} failures")
    status = 1 if failures else 0
    if args.bands:
        sys.path.insert(0, str(ROOT / "tools" / "parity" / "render_char_depth"))
        sys.path.insert(0, str(ROOT / "tools"))
        import compare
        compare.GOLDEN_ROOT = args.stock_root
        sys.argv = ["compare.py", "--engine", str(args.over_canvas)]
        status |= compare.main() or 0
    return status


if __name__ == "__main__":
    sys.exit(main())
