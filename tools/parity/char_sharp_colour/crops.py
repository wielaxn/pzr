#!/usr/bin/env python3
"""Magnified side-by-side crops of the body of the stock's picture and ours (character only: the crop is the body's box), one row per zoom.

    python3 tools/parity/char_sharp_colour/crops.py --stock DIR --ours DIR --scene NAME --out FILE.png [--magnify N]
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure  # noqa: E402

ZOOMS = ("z100", "z075", "z050", "z025")
BOX_HEIGHT = {"z100": 150, "z075": 200, "z050": 300, "z025": 600}


def crop(directory, scene, zoom, magnify):
    visible = measure.load(Path(directory) / f"{scene}__{zoom}_visible.png")
    hidden = measure.load(Path(directory) / f"{scene}__{zoom}_hidden.png")
    x0, x1, y0, y1 = (measure.body_mask(visible, hidden).nonzero()[1].min(), measure.body_mask(visible, hidden).nonzero()[1].max(),
                      measure.body_mask(visible, hidden).nonzero()[0].min(), measure.body_mask(visible, hidden).nonzero()[0].max())
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    h = BOX_HEIGHT[zoom]
    w = h * 2 // 3
    # the box is the body's own, cut out at the head and the chest so the magnification stays readable
    top = y0 - 4
    box = visible[top:top + h // 2 + 8, cx - w // 2:cx + w // 2]
    image = Image.fromarray(box.astype(np.uint8))
    scale = max(1, magnify * 100 // BOX_HEIGHT[zoom] // 2) if zoom != "z100" else magnify
    return image.resize((image.width * scale, image.height * scale), Image.NEAREST)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--stock", required=True)
    parser.add_argument("--ours", required=True)
    parser.add_argument("--scene", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--magnify", type=int, default=5)
    parser.add_argument("--zoom", action="append")
    args = parser.parse_args()
    rows = []
    for zoom in args.zoom or ZOOMS:
        a, b = crop(args.stock, args.scene, zoom, args.magnify), crop(args.ours, args.scene, zoom, args.magnify)
        row = Image.new("RGB", (a.width + b.width + 8, max(a.height, b.height)), (255, 0, 255))
        row.paste(a, (0, 0))
        row.paste(b, (a.width + 8, 0))
        rows.append(row)
    sheet = Image.new("RGB", (max(r.width for r in rows), sum(r.height for r in rows) + 8 * len(rows)), (255, 0, 255))
    y = 0
    for row in rows:
        sheet.paste(row, (0, y))
        y += row.height + 8
    sheet.save(args.out)


if __name__ == "__main__":
    main()
