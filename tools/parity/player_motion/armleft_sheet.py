#!/usr/bin/env python3
"""A contact sheet of the stock's pictures of an `armleft_pose_*` scenario: the player cut out (the picture with the player against the same picture with the
player hidden, `_bg`), one cell per shot update, cropped round the character and scaled up, the update and the aim state under each cell.

    python3 tools/parity/player_motion/armleft_sheet.py armleft_pose_b600_a_walk_z25_tosprint --stock .local/golden/player_motion/armleft-b --out .local/armleft/sheets/x.png
    python3 tools/parity/player_motion/armleft_sheet.py NAME --stock DIR --ours-shots .local/armleft/ours-live-a/NAME.shots --out SHEET.png     # ours as a second row

Ours is the display's whole picture (`armleft_live.py`, taken by the wall clock, no mask); it is cropped round the same screen place as the stock's character
when `--ours-centre X,Y` is given. Python 3.11+, numpy and Pillow.
"""
import argparse
import re
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

CELL = 420
SCALE = 1
MASK_THRESHOLD = 12


def character_box(with_img, without_img):
    diff = np.abs(with_img.astype(int) - without_img.astype(int)).max(axis=2) > MASK_THRESHOLD
    ys, xs = np.nonzero(diff)
    if len(xs) == 0:
        return None
    return (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max()))


def crop(img, centre):
    half = CELL // 2
    x, y = centre
    return Image.fromarray(img).crop((x - half, y - half, x + half, y + half)).resize((CELL * SCALE, CELL * SCALE))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("scenario")
    ap.add_argument("--stock", required=True, type=Path)
    ap.add_argument("--ours-shots", type=Path)
    ap.add_argument("--ours-centre", help="X,Y: the screen place of the character in ours (the crop's centre)")
    ap.add_argument("--out", required=True, type=Path)
    args = ap.parse_args()
    shots = sorted({int(m.group(1)) for p in (args.stock / "shots").glob(f"{args.scenario}_*.png") if (m := re.search(rf"{args.scenario}_(\d+)\.png$", p.name))})
    cells = []
    for u in shots:
        with_img = np.array(Image.open(args.stock / "shots" / f"{args.scenario}_{u}.png").convert("RGB"))
        without = np.array(Image.open(args.stock / "shots" / f"{args.scenario}_{u}_bg.png").convert("RGB"))
        box = character_box(with_img, without)
        centre = ((box[0] + box[2]) // 2, (box[1] + box[3]) // 2) if box else (960, 540)
        cells.append((u, crop(with_img, centre), None))
    width = CELL * SCALE
    rows = 2 if args.ours_shots else 1
    sheet = Image.new("RGB", (width * len(cells), (width + 24) * rows), (40, 40, 40))
    draw = ImageDraw.Draw(sheet)
    for i, (u, cell, _) in enumerate(cells):
        sheet.paste(cell, (i * width, 0))
        draw.text((i * width + 6, width + 4), f"stock update {u}", fill=(255, 255, 255))
        if args.ours_shots and (args.ours_shots / f"{u}.png").exists() and args.ours_centre:
            ours = np.array(Image.open(args.ours_shots / f"{u}.png").convert("RGB"))
            cx, cy = (int(v) for v in args.ours_centre.split(","))
            sheet.paste(crop(ours, (cx, cy)), (i * width, width + 24))
            draw.text((i * width + 6, 2 * width + 28), f"ours update {u}", fill=(255, 255, 255))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(args.out)
    print(f"{args.out}: {len(cells)} cells")


if __name__ == "__main__":
    main()
