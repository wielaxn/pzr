#!/usr/bin/env python3
"""Compares the moodle panel of our engine with the stock's captures, slot by slot (task DANGER-6, spec/ui/body-and-moodles.md section 6).

    python3 tools/parity/moodle_panel_compare.py STOCK.png OURS.png --slots N [--pictures STEM,STEM,...] [--size 32] [--install DIR] [--top 120] [--left 1238] [--max-wiggle 12]

Both are whole-screen pictures of the same size. Only the pixels that are opaque in the panel's own pictures are compared (the corners of a slot show the world
behind it, which differs between the two games): the pixels where the background picture or the border picture has alpha 255. For each slot and for all slots
the script prints the pixels compared, the root-mean-square difference in percent of 255, the share of pixels that differ by more than 16 of 255 in any channel,
and the largest channel difference. A slot that wiggles is moved sideways by up to 15.6 pixels, so ours is also tried shifted by up to `--max-wiggle` pixels and the
shift with the smallest difference is the one reported (`shift`: how far the stock's slot stood from its rest place; 0 when none). With `--pictures` (the file stems of the slots' own pictures, top to bottom) a second line per slot leaves out the pixels where the own picture is translucent
(its alpha is neither 0 nor 255): the stock's edge pixels there are darker than ours (QUESTIONS `ui.body.moodle.edgeblend.001`). Exit status 0 when every slot is within `--max-rmse` (default 3 percent) and `--max-changed` (default 5 percent).
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SLOT_GAP = 10
FIRST_TOP = 120
FIRST_LEFT = 1238
PIXEL_TOLERANCE = 16
OPAQUE = 255


def install_folder():
    import tomllib
    config = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(config["install"]["oracle"])


def opaque_mask(install, size):
    folder = Path(install) / "media" / "ui" / "Moodles" / str(size)
    solid = np.asarray(Image.open(folder / "_Moodles_BGsolid.png").convert("RGBA"))[:, :, 3]
    outline = np.asarray(Image.open(folder / "_Moodles_BGoutline.png").convert("RGBA"))[:, :, 3]
    return (solid == OPAQUE) | (outline == OPAQUE)


def solid_texel_mask(install, size, stem):
    """The pixels where the moodle's own picture is fully opaque or fully transparent."""
    path = Path(install) / "media" / "ui" / "Moodles" / str(size) / f"{stem}.png"
    alpha = np.asarray(Image.open(path).convert("RGBA"))[:, :, 3]
    return (alpha == 0) | (alpha == OPAQUE)


def compare_slot(stock, ours, mask, left, top, shift=0):
    """Our slot at its rest place against the stock's slot `shift` pixels to the right of it, over the opaque pixels."""
    height, width = mask.shape
    a = stock[top:top + height, left + shift:left + shift + width].astype(int)
    b = ours[top:top + height, left:left + width].astype(int)
    delta = np.abs(a - b)[mask]
    rmse = 100.0 * np.sqrt(np.mean(delta ** 2)) / 255.0
    changed = 100.0 * np.mean(np.max(delta, axis=1) > PIXEL_TOLERANCE)
    return int(mask.sum()), rmse, changed, int(delta.max())


def best_shift(stock, ours, mask, left, top, reach):
    """The shift in -reach..reach with the smallest difference, and that difference."""
    room = stock.shape[1] - left - mask.shape[1]
    tries = [(compare_slot(stock, ours, mask, left, top, shift), shift) for shift in range(-reach, min(reach, room) + 1)]
    return min(tries, key=lambda found: found[0][1])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--slots", type=int, required=True)
    parser.add_argument("--size", type=int, default=32)
    parser.add_argument("--install")
    parser.add_argument("--top", type=int, default=FIRST_TOP)
    parser.add_argument("--left", type=int, default=FIRST_LEFT)
    parser.add_argument("--pictures")
    parser.add_argument("--max-wiggle", type=int, default=12)
    parser.add_argument("--max-rmse", type=float, default=3.0)
    parser.add_argument("--max-changed", type=float, default=5.0)
    args = parser.parse_args()
    stock = np.asarray(Image.open(args.stock).convert("RGB"))
    ours = np.asarray(Image.open(args.ours).convert("RGB"))
    if stock.shape != ours.shape:
        print(f"sizes differ: {stock.shape} against {ours.shape}", file=sys.stderr)
        return 2
    install = args.install or install_folder()
    mask = opaque_mask(install, args.size)
    pictures = args.pictures.split(",") if args.pictures else []
    step = SLOT_GAP + args.size
    worst_rmse = worst_changed = 0.0
    for slot in range(args.slots):
        (pixels, rmse, changed, largest), shift = best_shift(stock, ours, mask, args.left, args.top + slot * step, args.max_wiggle)
        print(f"slot {slot}: {pixels} pixels, shift {shift}, rmse {rmse:.2f} percent, changed {changed:.2f} percent, largest {largest}")
        if slot < len(pictures):
            strict = mask & solid_texel_mask(install, args.size, pictures[slot])
            (pixels, rmse_s, changed_s, largest_s) = compare_slot(stock, ours, strict, args.left, args.top + slot * step, shift)
            print(f"        without translucent picture pixels: {pixels} pixels, rmse {rmse_s:.2f} percent, changed {changed_s:.2f} percent, largest {largest_s}")
            rmse, changed = rmse_s, changed_s
        worst_rmse, worst_changed = max(worst_rmse, rmse), max(worst_changed, changed)
    ok = worst_rmse <= args.max_rmse and worst_changed <= args.max_changed
    print(f"worst rmse {worst_rmse:.2f} percent, worst changed {worst_changed:.2f} percent: {'within' if ok else 'OUTSIDE'} the limits")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
