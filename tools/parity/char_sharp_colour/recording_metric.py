#!/usr/bin/env python3
"""The sharpness numbers of a screen recording, taken on pictures of any window size, so ours and the stock's pictures at 2560 by 1440 can be set beside the owner's recording
(`recdiff.py` of the lead's analysis of 2026-11-17): per picture the high-pass energy (mean absolute Laplacian of the gray picture) of the world area, of a crop round the character
and their ratio.

    python3 tools/parity/char_sharp_colour/recording_metric.py --dir DIR [--scene NAME] [--kind visible] [--json FILE]

The areas are the recording's at 2560 by 1440 (world x 700 to 2500, y 200 to 1300, away from the interface; character x 1050 to 1500, y 620 to 1000, a fixed box round the
middle of the window), scaled by the picture's width over 2560 for another size. The gray picture is the video range of the luma (16 to 235), like a decoded video's Y plane.
Pictures are named `<scene>__zNNN[m]_<kind>.png` (`levels_window.py`, the stock's `screens.py` frames with `--stock` naming `<scene>__zNNN[m]_<kind>.png` too).
"""
import argparse
import json
import re
import sys
from pathlib import Path

import numpy as np

RECORDING_SIZE = (2560, 1440)
WORLD_AREA = (700, 2500, 200, 1300)       # x0, x1, y0, y1 of the recording
CHARACTER_AREA = (1050, 1500, 620, 1000)
LUMA = np.array([0.2126, 0.7152, 0.0722])
LEVELS = (2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25)


def gray(path):
    from PIL import Image
    rgb = np.asarray(Image.open(path).convert("RGB")).astype(np.float32)
    return 16.0 + (rgb @ LUMA) * (219.0 / 255.0)


def high_pass(a):
    return float(np.mean(np.abs(a[1:-1, 1:-1] * 4 - a[:-2, 1:-1] - a[2:, 1:-1] - a[1:-1, :-2] - a[1:-1, 2:])))


def scaled(area, size):
    sx, sy = size[0] / RECORDING_SIZE[0], size[1] / RECORDING_SIZE[1]
    x0, x1, y0, y1 = area
    return round(x0 * sx), round(x1 * sx), round(y0 * sy), round(y1 * sy)


def numbers(path):
    g = gray(path)
    size = (g.shape[1], g.shape[0])
    wx0, wx1, wy0, wy1 = scaled(WORLD_AREA, size)
    cx0, cx1, cy0, cy1 = scaled(CHARACTER_AREA, size)
    world, char = high_pass(g[wy0:wy1, wx0:wx1]), high_pass(g[cy0:cy1, cx0:cx1])
    return {"world": round(world, 2), "char": round(char, 2), "ratio": round(char / world, 3)}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--dir", required=True)
    parser.add_argument("--scene", default="r_charlook_levels_fence_lit")
    parser.add_argument("--kind", default="visible")
    parser.add_argument("--json")
    args = parser.parse_args()
    table = {}
    print(f"{'level':>6}  still: world  char  ratio | moving: world  char  ratio   ({args.dir}, {args.kind})")
    for zoom in LEVELS:
        tag = f"z{round(zoom * 100):03d}"
        row = {}
        for suffix in ("", "m"):
            path = Path(args.dir) / f"{args.scene}__{tag}{suffix}_{args.kind}.png"
            if path.exists():
                row[suffix or "still"] = numbers(path)
        if not row:
            continue
        table[tag] = row
        s, m = row.get("still"), row.get("m")
        fmt = lambda r: f"{r['world']:6.2f} {r['char']:6.2f} {r['ratio']:5.2f}" if r else "     -      -     -"
        print(f"{zoom:6.2f}  {fmt(s)} | {fmt(m)}")
    if args.json:
        Path(args.json).write_text(json.dumps(table, indent=1))


if __name__ == "__main__":
    sys.exit(main())
