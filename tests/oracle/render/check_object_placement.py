#!/usr/bin/env python3
"""Where each object's sprite really lands (spec/render/objects.md), from a frame and its sidecar object listing.

    python3 tests/oracle/render/check_object_placement.py RUN SHOT [--other PNG] [--only TEXT] [--min-pixels N]

For every object of every listed square (level 0) the sprite's pack pixels are put through the colour curve F1 and compared
with the frame over the sprite's opaque pixels (eroded by 2, F2 blur ignored by using the median error) at whole-pixel shifts
-3..3 from the rule S1 position. The shift with the smallest median error is printed with its error and the error at shift 0.
Another picture of the same scene (our render) can be read with --other, so the stock and our shifts are listed side by side.
Sprites hidden by others show a large error at every shift and are left out (error at the best shift above 12 of 255).
"""
import argparse
import sys

import numpy as np
from PIL import Image, ImageFilter

from common import Run, Sprites

LUMA = np.array([0.2126, 0.7152, 0.0722])
SEARCH = 3
MAX_ERROR = 12.0


def curve(c):
    c = c / 255.0
    y = (c @ LUMA)[..., None]
    d = c * 0.9 + y * 0.1
    return np.clip(1.2 * (d - 0.4) + 0.4, 0, 1) * 255.0


def erode(mask, k):
    return np.asarray(Image.fromarray((mask * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(2 * k + 1))) > 0


def best_shift(img, rgba, left, top, mask):
    h, w = rgba.shape[:2]
    ref = curve(rgba[..., :3].astype(float))
    out = {}
    for sy in range(-SEARCH, SEARCH + 1):
        for sx in range(-SEARCH, SEARCH + 1):
            x0, y0 = left + sx, top + sy
            if x0 < 0 or y0 < 0 or x0 + w > img.shape[1] or y0 + h > img.shape[0]:
                continue
            err = np.abs(img[y0:y0 + h, x0:x0 + w] - ref).max(axis=2)[mask]
            out[(sx, sy)] = float(np.median(err))
    if not out:
        return None
    best = min(out, key=out.get)
    x0, y0 = left + best[0], top + best[1]
    got = img[y0:y0 + h, x0:x0 + w][mask] @ LUMA
    want = ref[mask] @ LUMA
    return best, out[best], out.get((0, 0)), float(want.mean()), float(got.mean())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("shot")
    ap.add_argument("--other")
    ap.add_argument("--only", default="")
    ap.add_argument("--no-filter", action="store_true", help="also list sprites whose colours differ a lot from the pack (brighter, other state)")
    ap.add_argument("--min-pixels", type=int, default=60)
    args = ap.parse_args()
    run, sprites = Run(args.run), Sprites()
    side = run.sidecars[args.shot]
    cam = side["projection"]["camera"]
    stock = run.image(args.shot).astype(float)
    other = np.asarray(Image.open(args.other).convert("RGB")).astype(float) if args.other else None
    print(f"{'sprite':<46}{'square':<18}{'stock shift':<12}{'err':>6}{'err0':>7}{'sprite':>8}{'frame':>7}" + (f"  {'ours shift':<12}{'err':>6}" if other is not None else ""))
    for x, y, z, flags, _, _, _, objs in side["visibility"]["squares"]:
        if z != 0:
            continue
        cx, cy = 64 * (x - y) - cam["offX"], 32 * (x + y) - cam["offY"]
        for o in objs.split("|"):
            name = o.split(":")[0]
            if args.only not in name or name.startswith(("floors_", "blends_", "e_", "walls_", "roofs", "ceilings", "vegetation", "fencing", "f_bushes", "d_plants")):
                continue
            tex = sprites.get(name)
            if tex is None:
                continue
            rgba, ox, oy, _, _ = tex
            mask = erode(rgba[..., 3] == 255, 2)
            if mask.sum() < args.min_pixels:
                continue
            left, top = int(round(cx - 64 + ox)), int(round(cy - 192 + oy))
            a = best_shift(stock, rgba, left, top, mask)
            if a is None or (a[1] > MAX_ERROR and not args.no_filter):
                continue
            line = f"{name:<46}{f'{x},{y}':<18}{str(a[0]):<12}{a[1]:>6.1f}{a[2]:>7.1f}{a[3]:>8.1f}{a[4]:>7.1f}"
            if other is not None:
                b = best_shift(other, rgba, left, top, mask)
                line += f"  {str(b[0]):<12}{b[1]:>6.1f}" if b else ""
            print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
