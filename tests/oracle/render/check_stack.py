#!/usr/bin/env python3
"""Draw order of two objects on the same tile, from golden frames of scene r_order_stack (spec/render/draw-order.md, O7).

    python3 tests/oracle/render/check_stack.py RUN_ID

Each phase adds two sprites to one tile in a given order (first added, second added). Both sprites' opaque pixels are
placed with rule S1 of spec/render/projection.md; in the region where both are opaque, every pixel of the frame is
compared with the sprites' own pixel colours. Prints the share of those pixels that show the second-added sprite.
"""
import sys

import numpy as np

from common import Run, Sprites

PAIRS = {  # phase: (first sprite, second sprite)
    "table_then_chair": ("furniture_tables_low_01_0", "furniture_seating_outdoor_01_16"),
    "chair_then_table": ("furniture_seating_outdoor_01_16", "furniture_tables_low_01_0"),
    "bed_then_chair": ("furniture_bedding_01_0", "furniture_seating_outdoor_01_16"),
    "chair_then_bed": ("furniture_seating_outdoor_01_16", "furniture_bedding_01_0"),
    "table_then_wallN": ("furniture_tables_low_01_0", "walls_exterior_house_01_1"),
    "wallN_then_table": ("walls_exterior_house_01_1", "furniture_tables_low_01_0"),
}


def place(sprites, name, left, top, shape):
    rgba, ox, oy, _, _ = sprites.get(name)
    full = np.zeros(shape + (4,), dtype=np.int16)
    h, w = rgba.shape[:2]
    y0, x0 = top + oy, left + ox
    full[y0:y0 + h, x0:x0 + w] = rgba
    return full


def main(argv):
    run, sprites = Run(argv[0]), Sprites()
    for phase, (first, second) in PAIRS.items():
        name = f"r_order_stack__{phase}"
        if name not in run.sidecars:
            continue
        p = run.point(name, "grid:0,0")
        left, top = int(round(p[8] - 64)), int(round(p[9] - 192))
        img = run.image(name)
        a = place(sprites, first, left, top, img.shape[:2])
        b = place(sprites, second, left, top, img.shape[:2])
        both = (a[:, :, 3] == 255) & (b[:, :, 3] == 255)
        apart = np.abs(a[:, :, :3] - b[:, :, :3]).max(axis=2) > 40
        sel = both & apart
        da = np.abs(img - a[:, :, :3]).sum(axis=2)[sel]
        db = np.abs(img - b[:, :, :3]).sum(axis=2)[sel]
        n = int(sel.sum())
        print(f"{phase}: overlap {n} px, shows second-added {float((db + 30 < da).mean()):.2f}, "
              f"shows first-added {float((da + 30 < db).mean()):.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
