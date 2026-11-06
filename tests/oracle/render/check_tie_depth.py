#!/usr/bin/env python3
"""Depth ties along the eave of r_doorway: a numeric model of the stock's depth values (spec/render/draw-order.md O4b (d) and O4f; question R-tieorder, Q082).

    python3 tests/oracle/render/check_tie_depth.py

For the sprite `roofs_accents_01_22` on the squares (10700, 9379 to 9386) of `fresh-doorway`, finds every pixel where the tile and the tile one step south have
equal depth in the idealised model (64 depth levels per step, draw-order.md O2a), reads from the stock which of the two shows, and scores variants of a float32 model of
the stock's own depth numbers against it (per-tile near and far value computed from the camera character's chunk, a 16 or 24 bit buffer, rounding or truncation, equal depth passing
or not, which tile is drawn first, a per-chunk offset of 0 or 1e-4).
Result at the time of writing (spec O4f): the real numbers are not ties (one tile step is 63.75 grey levels = 0.00144335 of depth, so the idealised tie pairs differ by a quarter of a
grey level, 5.66e-6 of depth, about 95 steps of a 24-bit buffer, the northern tile nearer in every pair); every 24-bit variant says "northern shows" for all 56 labelled pixels
and fits 32 (the northern count); no variant reproduces the stock's 19 southern and 9 northern faint pixels. The best variants use 16 bits (a fit, not a fact) and fit 40 of 56 and 23 of 28.
"""
import collections
import math

import numpy as np

from check_edges import scene_picture
from check_translucent_order import Depth
from common import Run, Sprites

f32 = np.float32
CAMERA_SQUARE = (10700, 9383)
SPRITE = "roofs_accents_01_22"
COLUMN = 10700
ROWS = range(9379, 9386)
LEVEL_STEP = 0.0028867084
CHUNK_STEP = 0.46187335


def min_level(level):
    if level >= 0:
        return level // 2 * 2
    return -(abs(level + 1) // 2 + 1) * 2


def chunk_depth(centre_wx, centre_wy, wx, wy, level):
    index_x = (20 - (wx - (centre_wx - 10))) * 8
    index_y = (20 - (wy - (centre_wy - 10))) * 8
    start = f32(f32(f32(index_x + index_y) / f32(8.0)) / f32(40.0))
    start = f32(start * f32(CHUNK_STEP))
    return f32(start - f32(min_level(level)) * f32(LEVEL_STEP))


def square_term(x, y, z):
    x_mod = f32(8.0) - f32(x - math.floor(x / 8.0) * 8)
    y_mod = f32(8.0) - f32(y - math.floor(y / 8.0) * 8)
    z_off = f32(f32(2.0) - f32(z - min_level(math.floor(z)))) * f32(LEVEL_STEP)
    return f32(f32(f32(f32(x_mod + y_mod) / f32(16.0)) * f32(0.023093667)) + z_off)


def square_depth(x, y, z):
    cw = (math.floor(CAMERA_SQUARE[0] / 8.0), math.floor(CAMERA_SQUARE[1] / 8.0))
    return f32(chunk_depth(cw[0], cw[1], math.floor(x / 8.0), math.floor(y / 8.0), math.floor(z)) + square_term(x, y, z))


def tile_depth(tile, grey, fused, offset):
    x, y, z = tile
    far, front = square_depth(x, y, z), square_depth(x + 1, y + 1, z + 1)
    chunk = chunk_depth(CAMERA_SQUARE[0] // 8, CAMERA_SQUARE[1] // 8, math.floor(x / 8.0), math.floor(y / 8.0), math.floor(z))
    chunk = f32(chunk - f32(offset)) if offset else chunk
    far, front = f32(far - chunk), f32(front - chunk)
    d = f32(grey) / f32(255.0)
    if fused:
        return f32(np.float64(far - front) * np.float64(d) + np.float64(front))
    return f32(f32(f32(far - front) * d) + front)


def quantise(value, bits, mode):
    scaled = float(value) * (2 ** bits - 1)
    return int(math.floor(scaled + 0.5)) if mode == "round" else int(math.floor(scaled))


def tie_pixels(run, sprites, depth):
    shot = "r_doorway"
    cam = run.sidecars[shot]["projection"]["camera"]
    stock = scene_picture(run.image(shot))
    rgba, ox, oy, _, _ = sprites.get(SPRITE)
    grey, drawn = depth.cell(SPRITE)
    h, w = rgba.shape[:2]

    def place(y):
        cx, cy = 64 * (COLUMN - y) - cam["offX"], 32 * (COLUMN + y) - cam["offY"]
        return int(round(cx - 64 + ox)), int(round(cy - 192 + oy))

    out = []
    for y in ROWS:
        ln, tn = place(y)
        ls, ts = place(y + 1)
        for j in range(h):
            for i in range(w):
                if rgba[j, i, 3] == 0 or not drawn[j + oy, i + ox]:
                    continue
                px, py = ln + i, tn + j
                i2, j2 = px - ls, py - ts
                if not (0 <= i2 < w and 0 <= j2 < h) or rgba[j2, i2, 3] == 0 or not drawn[j2 + oy, i2 + ox]:
                    continue
                gn, gs = int(grey[j + oy, i + ox]), int(grey[j2 + oy, i2 + ox])
                if 64 * (COLUMN + y) + 255 - gn != 64 * (COLUMN + y + 1) + 255 - gs:
                    continue
                cn, cs = rgba[j, i, :3].astype(int), rgba[j2, i2, :3].astype(int)
                shown = stock[py, px]
                d_s, d_n = np.abs(shown - cs).sum(), np.abs(shown - cn).sum()
                faint = rgba[j, i, 3] < 255
                if faint:
                    label = "S" if d_s < 40 else "N"
                elif np.abs(cn - cs).sum() >= 60 and abs(d_s - d_n) > 20:
                    label = "S" if d_s < d_n else "N"
                else:
                    continue
                out.append((y, gn, gs, label, faint))
    return out


def score(pixels, bits, mode, fused, equal_passes, first, offset):
    right = 0
    for y, gn, gs, label, _ in pixels:
        dn = quantise(tile_depth((COLUMN, y, 0), gn, fused, offset), bits, mode)
        ds = quantise(tile_depth((COLUMN, y + 1, 0), gs, fused, offset), bits, mode)
        if first == "N":
            second = (ds <= dn) if equal_passes else (ds < dn)
            shown = "S" if second else "N"
        else:
            second = (dn <= ds) if equal_passes else (dn < ds)
            shown = "N" if second else "S"
        right += shown == label
    return right


def main():
    run, sprites, depth = Run("fresh-doorway"), Sprites(), Depth()
    pixels = tie_pixels(run, sprites, depth)
    faint = [p for p in pixels if p[4]]
    print(f"idealised ties with a clear stock winner: {len(pixels)} {dict(collections.Counter(p[3] for p in pixels))}; "
          f"faint northern pixels: {len(faint)} {dict(collections.Counter(p[3] for p in faint))}")
    y, gn, gs = pixels[0][:3]
    a, b = float(tile_depth((COLUMN, y, 0), gn, False, 0)), float(tile_depth((COLUMN, y + 1, 0), gs, False, 0))
    print(f"depth of the northern and southern pixel of one tie: {a:.9f} {b:.9f}, difference {a - b:.3e} = {(a - b) / (0.0057734 / 255):.3f} grey levels")
    rows = []
    for bits in (16, 24):
        for mode in ("round", "floor"):
            for fused in (False, True):
                for equal_passes in (False, True):
                    for first in ("N", "S"):
                        for offset in (0.0, 1e-4):
                            rows.append((score(pixels, bits, mode, fused, equal_passes, first, offset),
                                         score(faint, bits, mode, fused, equal_passes, first, offset),
                                         bits, mode, fused, equal_passes, first, offset))
    rows.sort(reverse=True)
    print(f"best variants (all {len(pixels)}, faint {len(faint)}): bits, rounding, fused multiply-add, equal depth passes, first drawn, chunk offset")
    for r in rows[:6]:
        print("  ", r)
    print("24-bit variants:", sorted({r[0] for r in rows if r[2] == 24}), "of", len(pixels))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
