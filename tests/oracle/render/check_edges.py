#!/usr/bin/env python3
"""Tests the edge rules of spec/render/edges-and-shadows.md (E1 to E6) against golden frames, and against our frames.

    python3 tests/oracle/render/check_edges.py alpha  [RUN]                    E1: straight alpha at sprite edges (default fresh-sprites)
    python3 tests/oracle/render/check_edges.py shift  GOLDEN_PNG OURS_PNG      E3: blocks of the frame that fit a vertical sub-pixel shift
    python3 tests/oracle/render/check_edges.py shift-fit GOLDEN_PNG OURS_PNG X0 Y0 X1 Y1   best vertical shift over a rectangle
    python3 tests/oracle/render/check_edges.py outline GOLDEN_PNG OURS_PNG SPRITE LEFT TOP  E5: tree outline strength per model value

Method: the stock frame is the scene picture put through the final pass (final-pass.md F2 then F1). Both are inverted
exactly (F1 per pixel; F2 by a recursion from the right and top edges, which is stable: the error shrinks by 5 per step), so
the comparison is made on the scene picture, before the filter and the curve. Python 3.11+, numpy, Pillow. Reads the user's
install through common.py; nothing here is committed game material.
"""
import sys

import numpy as np
from PIL import Image

from common import Run, Sprites

LUMA = np.array([0.2126, 0.7152, 0.0722])
MIX = 0.9 * np.eye(3) + 0.1 * np.outer(np.ones(3), LUMA)
MIX_INVERSE = np.linalg.inv(MIX)
NEAR, FAR = 5 / 6, 1 / 6
BLOCK = 12
SHIFT_FIT_Y = 0.44          # measured, E3
OUTLINE_STRENGTH = 0.8      # measured, E5
OUTLINE_GREY = 25.5         # 0.1 of 255, measured, E5


def undo_curve(frame):
    out = frame / 255.0
    desaturated = (out - 0.4) / 1.2 + 0.4
    return desaturated @ MIX_INVERSE.T


def undo_filter(picture):
    picture = picture.copy()
    height, width, _ = picture.shape
    for x in range(width - 2, -1, -1):
        picture[:, x] = (picture[:, x] - picture[:, x + 1] * FAR) / NEAR
    for y in range(1, height):
        picture[y] = (picture[y] - picture[y - 1] * FAR) / NEAR
    return picture


def scene_picture(frame):
    """The scene picture (0 to 255 per channel) that the final pass turned into `frame`."""
    return undo_filter(undo_curve(frame.astype(float))) * 255


def load_scene(path):
    return scene_picture(np.asarray(Image.open(path).convert("RGB")))


def shift_down(picture, dy, dx=0.0):
    """Bilinear: out[y, x] = picture[y - dy, x - dx], edges clamped by wrap (callers keep a margin)."""
    fy, fx = int(np.floor(dy)), int(np.floor(dx))
    ry, rx = dy - fy, dx - fx
    out = 0
    for wy, sy in ((1 - ry, fy), (ry, fy + 1)):
        for wx, sx in ((1 - rx, fx), (rx, fx + 1)):
            out = out + wy * wx * np.roll(np.roll(picture, sy, 0), sx, 1)
    return out


def check_alpha(run_id="fresh-sprites"):
    run, sprites = Run(run_id), Sprites()
    empty = scene_picture(run.image("r_sprites__empty"))
    print("sprite, edge pixels, mean abs error straight alpha, premultiplied colour (wrong model), opaque pixels error")
    for name in sorted(run.names("r_sprites__")):
        sprite = name.split("__", 1)[1]
        got = None if sprite == "empty" or sprite.startswith(("floors", "e_")) else sprites.get(sprite)
        if got is None:
            continue
        rgba, ox, oy, _, _ = got
        p = run.point(name, "grid:1,1")
        left, top = int(round(p[8])) - 64 + ox, int(round(p[9])) - 192 + oy
        h, w = rgba.shape[:2]
        background = empty[top:top + h, left:left + w]
        observed = scene_picture(run.image(name))[top:top + h, left:left + w]
        a = rgba[..., 3:4].astype(float) / 255
        colour = rgba[..., :3].astype(float)
        edge = ((a > 0) & (a < 1))[..., 0]
        opaque = (a == 1)[..., 0]
        straight = a * colour + (1 - a) * background
        premultiplied = colour + (1 - a) * background
        if edge.any():
            print(f"{sprite:34s} {edge.sum():6d} {np.abs(straight - observed).max(2)[edge].mean():6.2f} "
                  f"{np.abs(premultiplied - observed).max(2)[edge].mean():6.2f} {np.abs(straight - observed).max(2)[opaque].mean():6.2f}")


def block_table(golden_png, ours_png):
    stock, ours = load_scene(golden_png), load_scene(ours_png)
    shifted = shift_down(ours, SHIFT_FIT_Y)
    rows = []
    for by in range(stock.shape[0] // BLOCK):
        for bx in range(stock.shape[1] // BLOCK):
            sl = (slice(by * BLOCK, by * BLOCK + BLOCK), slice(bx * BLOCK, bx * BLOCK + BLOCK))
            rows.append((bx, by, np.abs(ours[sl] - stock[sl]).mean(), np.abs(shifted[sl] - stock[sl]).mean()))
    return rows


def check_shift(golden_png, ours_png):
    rows = block_table(golden_png, ours_png)
    big = [r for r in rows if r[2] > 2]
    fits = [r for r in big if r[3] < 0.6 * r[2]]
    energy = sum(r[2] for r in fits) / max(1e-9, sum(r[2] for r in big))
    print(f"{len(rows)} blocks of {BLOCK} by {BLOCK}; {len(big)} differ by more than 2 levels; {len(fits)} of them fit a shift of "
          f"{SHIFT_FIT_Y} pixel down ({100 * energy:.0f} percent of that error); error of those blocks "
          f"{np.mean([r[2] for r in fits]):.2f} -> {np.mean([r[3] for r in fits]):.2f}")


def check_shift_fit(golden_png, ours_png, x0, y0, x1, y1):
    stock, ours = load_scene(golden_png), load_scene(ours_png)
    region = (slice(y0, y1), slice(x0, x1))
    for dy in np.arange(-0.2, 0.81, 0.1):
        print(f"dy {dy:4.2f}: mean abs error {np.abs(shift_down(ours, dy)[region] - stock[region]).mean():.3f}")


def check_outline(golden_png, ours_png, sprite, left, top):
    stock, ours = load_scene(golden_png), load_scene(ours_png)
    rgba = Sprites().get(sprite)[0]
    alpha = rgba[..., 3].astype(float) / 255
    padded = np.pad(alpha, 1)
    laplacian = 4 * padded[1:-1, 1:-1] - padded[:-2, 1:-1] - padded[2:, 1:-1] - padded[1:-1, :-2] - padded[1:-1, 2:]
    model = np.clip(OUTLINE_STRENGTH * laplacian, 0, 1)
    h, w = alpha.shape
    ys, xs = slice(max(top, 0), min(top + h, stock.shape[0])), slice(max(left, 0), min(left + w, stock.shape[1]))
    m = model[ys.start - top:ys.stop - top, xs.start - left:xs.stop - left]
    background, observed = ours[ys, xs], stock[ys, xs]
    strength = ((background - observed) / (background - OUTLINE_GREY + 1e-9)).mean(2)
    for lo, hi in ((0.01, 0.2), (0.2, 0.4), (0.4, 0.6), (0.6, 0.79), (0.79, 0.81), (0.81, 0.99), (0.99, 1.01)):
        sel = (m >= lo) & (m < hi)
        if sel.sum() > 20:
            print(f"model {lo:.2f} to {hi:.2f}: {sel.sum():6d} pixels, stock darkening median {np.median(strength[sel]):.3f}")


if __name__ == "__main__":
    command, args = (sys.argv[1] if len(sys.argv) > 1 else "alpha"), sys.argv[2:]
    if command == "alpha":
        check_alpha(*args)
    elif command == "shift":
        check_shift(*args)
    elif command == "shift-fit":
        check_shift_fit(args[0], args[1], *map(int, args[2:6]))
    elif command == "outline":
        check_outline(args[0], args[1], args[2], int(args[3]), int(args[4]))
    else:
        sys.exit(__doc__)
