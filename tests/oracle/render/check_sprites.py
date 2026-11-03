#!/usr/bin/env python3
"""Where a sprite lands on screen (spec/render/projection.md, rules S1 to S3), measured on a golden run of r_sprites.

    python3 tests/oracle/render/check_sprites.py RUN_ID [--scene r_sprites] [--dx 1 --dy 1]

Each phase of the scene adds one sprite to the square (PX+dx, PY+dy) of an otherwise empty frame. The changed pixels
between the empty frame and the phase's frame are compared with the opaque pixels of the sprite's texture placed at
  left = corner_x - 64 + offset_x,  top = corner_y - 192 + offset_y   (corner = north corner of the square, pixels)
and the best whole-pixel shift in +-6 is searched. Prints the shift (0,0 expected) and the overlap of the two masks.
"""
import argparse
import sys

import numpy as np

from common import Run, Sprites, changed_mask

SEARCH = 6


def placed_mask(shape, tex, left, top):
    rgba, _, _, _, _ = tex
    mask = np.zeros(shape, dtype=bool)
    h, w = rgba.shape[:2]
    x0, y0 = max(left, 0), max(top, 0)
    x1, y1 = min(left + w, shape[1]), min(top + h, shape[0])
    if x1 > x0 and y1 > y0:
        mask[y0:y1, x0:x1] = rgba[y0 - top:y1 - top, x0 - left:x1 - left, 3] > 8
    return mask


def best_shift(diff, tex, left, top):
    best = None
    for sy in range(-SEARCH, SEARCH + 1):
        for sx in range(-SEARCH, SEARCH + 1):
            m = placed_mask(diff.shape, tex, left + sx, top + sy)
            inter = np.logical_and(m, diff).sum()
            union = np.logical_or(m, diff).sum()
            score = inter / union if union else 0
            if best is None or score > best[0]:
                best = (score, sx, sy)
    return best


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--scene", default="r_sprites")
    ap.add_argument("--dx", type=int, default=1)
    ap.add_argument("--dy", type=int, default=1)
    args = ap.parse_args()
    run, sprites = Run(args.run), Sprites()
    base = run.image(f"{args.scene}__empty")
    label = f"grid:{args.dx},{args.dy}"
    for name in run.names(args.scene + "__"):
        sprite = name.split("__", 1)[1]
        if sprite == "empty":
            continue
        tex = sprites.get(sprite)
        if tex is None:
            print(f"{sprite}: no sub-texture")
            continue
        p = run.point(name, label)
        cam = run.camera(name)
        corner_x, corner_y = p[8], p[9]
        diff = changed_mask(base, run.image(name))
        _, ox, oy, fw, fh = tex
        score, sx, sy = best_shift(diff, tex, int(round(corner_x - 64 + ox)), int(round(corner_y - 192 + oy)))
        print(f"{sprite}: frame {fw}x{fh} trim {tex[0].shape[1]}x{tex[0].shape[0]} offset {ox},{oy} "
              f"changed {int(diff.sum())} best shift {sx},{sy} overlap {score:.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
