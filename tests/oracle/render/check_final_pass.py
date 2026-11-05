#!/usr/bin/env python3
"""Tests the final pass of spec/render/final-pass.md (rules F1 to F4, S1) against golden frames.

    python3 tests/oracle/render/check_final_pass.py rend-g1 [rend-h1]

rend-g1 (`r_sprites`): each sprite of the pack is placed by projection S1 on the empty frame; the pixels inside the sprite's opaque
area (eroded by 3) are compared with the pack's pixels put through the colour curve F1 (with and without the filter F2).
rend-h1 (`r_depth_pairs`, optional): the 3 by 3 least-squares kernel of the luminance of a wall piece placed at 24 places in the
window, with the colour curve undone.
"""
import sys

import numpy as np
from PIL import Image, ImageFilter

from common import Run, Sprites, GOLDEN

LUMA = np.array([0.2126, 0.7152, 0.0722])
DESATURATE, CONTRAST, GREY = 0.1, 1.2, 0.4
KERNEL_NEAR, KERNEL_FAR = 5 / 6, 1 / 6
EROSION = 3
FLAT_SPRITES_SKIPPED = ("floors", "vegetation", "e_")       # floors and plants: placement noise of the grass around them


def colour_curve(c):
    """F1 on an array of colours in 0..1."""
    y = (c @ LUMA)[..., None]
    d = c * (1 - DESATURATE) + y * DESATURATE
    return np.clip(CONTRAST * (d - GREY) + GREY, 0, 1)


def resample(a):
    """F2: right and upper neighbour leak in with 1/6 each, the pixel keeps 5/6 in both directions."""
    r = np.pad(a, ((0, 0), (0, 1), (0, 0)), mode="edge")
    a = KERNEL_NEAR * a + KERNEL_FAR * r[:, 1:]
    r = np.pad(a, ((1, 0), (0, 0), (0, 0)), mode="edge")
    return KERNEL_NEAR * a + KERNEL_FAR * r[:-1]


def erode(mask, k):
    return np.asarray(Image.fromarray((mask * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(2 * k + 1))) > 0


def sprite_pixels(run, sprites, name):
    sprite = name.split("__", 1)[1]
    got = sprites.get(sprite)
    if got is None or sprite == "empty" or sprite.startswith(FLAT_SPRITES_SKIPPED):
        return None
    rgba, ox, oy, _, _ = got
    p = run.point(name, "grid:1,1")
    left, top = int(round(p[8])) - 64 + ox, int(round(p[9])) - 192 + oy
    h, w = rgba.shape[:2]
    img = run.image(name)
    if left < 2 or top < 2 or left + w > img.shape[1] - 2 or top + h > img.shape[0] - 2:
        return None
    mask = erode(rgba[..., 3] == 255, EROSION)
    if mask.sum() < 200:
        return None
    pad = np.zeros((h + 4, w + 4, 3))       # the sprite with a 2 pixel border of the real frame, so the filter sees its true neighbours
    pad[:] = img[top - 2:top + h + 2, left - 2:left + w + 2] / 255.0
    pad[2:h + 2, 2:w + 2][rgba[..., 3] == 255] = rgba[..., :3][rgba[..., 3] == 255] / 255.0
    return pad, mask, img[top:top + h, left:left + w]


def check_sprites(run_id):
    run, sprites = Run(run_id), Sprites()
    rows = []
    for name in sorted(run.names("r_sprites__")):
        got = sprite_pixels(run, sprites, name)
        if got is None:
            continue
        pad, mask, stock = got
        h, w = mask.shape
        for label, fn in (("curve", lambda a: colour_curve(a)), ("filter+curve", lambda a: colour_curve(resample(a)))):
            pred = fn(pad)[2:h + 2, 2:w + 2] * 255
            err = pred[mask] - stock[mask]
            rows.append((name.split("__", 1)[1], label, err.mean(0), np.median(err, axis=0), np.abs(err).mean()))
    for sprite, label, mean, median, mae in rows:
        print(f"  {sprite:34s} {label:13s} mean error {np.round(mean, 1)} median {np.round(median, 1)} MAE {mae:5.2f}")
    for label in ("curve", "filter+curve"):
        sel = [r for r in rows if r[1] == label]
        print(f"{label:13s}: {len(sel)} sprites, mean of MAE {np.mean([r[4] for r in sel]):.2f}, "
              f"worst |median error| {max(np.abs(r[3]).max() for r in sel):.2f}")


def fit_kernel(img, rgba, left, top):
    """3 by 3 least squares of the curve-undone luminance of the stock frame on the pack luminance, interior pixels only."""
    h, w = rgba.shape[:2]
    mask = erode(rgba[..., 3] == 255, 4)
    yp = (rgba[..., :3] / 255.0) @ LUMA
    ys = (img[top:top + h, left:left + w] / 255.0) @ LUMA
    yx = (ys - (1 - CONTRAST) * GREY) / CONTRAST          # undo F1 on the luminance (the desaturation keeps Y)
    rows, targets = [], []
    for i, j in np.argwhere(mask):
        if i < 2 or j < 2 or i >= h - 2 or j >= w - 2 or not 0.03 < ys[i, j] < 0.97:
            continue
        rows.append(yp[i - 1:i + 2, j - 1:j + 2].ravel())
        targets.append(yx[i, j])
    if len(targets) < 300:
        return None
    a, y = np.array(rows), np.array(targets)
    k, *_ = np.linalg.lstsq(a, y, rcond=None)
    return k.reshape(3, 3), (y - a @ k).std(), len(y)


def check_kernel(run_id):
    from check_depth_pairs import Frames
    run, sprites = Frames(run_id), Sprites()
    rgba, ox, oy, _, _ = sprites.get("walls_exterior_wooden_01_1")
    corner0 = (640, 384)
    print("kernel weights (rows: up, same, down; columns: left, same, right) of the wooden wall piece B at (dx, dy):")
    clean = []
    for dx in range(-2, 3):
        for dy in range(-2, 3):
            name = f"r_depth_pairs__AN_BN_{dx:+d}_{dy:+d}"
            if (dx, dy) == (0, 0) or name not in run:
                continue
            c = (corner0[0] + 64 * (dx - dy), corner0[1] + 32 * (dx + dy))
            got = fit_kernel(run.image(name), rgba, c[0] - 64 + ox, c[1] - 192 + oy)
            if got is None:
                continue
            k, sd, n = got
            if sd < 0.002:
                clean.append(k)
            print(f"  ({dx:+d},{dy:+d}) residual {sd:.4f} centre {k[1, 1]:.3f} right {k[1, 2]:.3f} up {k[0, 1]:.3f} up-right {k[0, 2]:.3f} sum {k.sum():.3f}")
    if clean:
        m = np.mean(clean, axis=0)
        print(f"{len(clean)} placements with residual below 0.002: mean kernel\n{np.round(m, 3)}")
        print(f"model F2: centre {KERNEL_NEAR ** 2:.3f} right {KERNEL_NEAR * KERNEL_FAR:.3f} up {KERNEL_NEAR * KERNEL_FAR:.3f} up-right {KERNEL_FAR ** 2:.3f}")


if __name__ == "__main__":
    check_sprites(sys.argv[1])
    if len(sys.argv) > 2:
        check_kernel(sys.argv[2])
