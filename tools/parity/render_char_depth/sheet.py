#!/usr/bin/env python3
"""A picture of the stock's frames above ours for one class: a crop round the feet at every place of the object.

    python3 tools/parity/render_char_depth/sheet.py STOCK_RUN_DIR OURS_DIR CLASS OUT.png [--mode vis]

CLASS is a scene without the `r_char_` prefix: `ar_hedge`, `rm_fence_n_a`.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import body_profile as P  # noqa: E402

CROP_WIDTH, CROP_HEIGHT = 200, 220
CROP_LEFT, CROP_TOP = P.FEET_COLUMN - 100, P.FEET_ROW - 160
SCALE = 1


def crop(folder, scene, tag, mode):
    path = Path(folder) / f"{scene}__{tag}_{mode}.png"
    if not path.exists():
        return Image.new("RGB", (CROP_WIDTH, CROP_HEIGHT), (60, 0, 60))
    return Image.open(path).convert("RGB").crop((CROP_LEFT, CROP_TOP, CROP_LEFT + CROP_WIDTH, CROP_TOP + CROP_HEIGHT))


def main(argv):
    stock_dir, ours_dir, name, out = argv[1:5]
    mode = argv[argv.index("--mode") + 1] if "--mode" in argv else "vis"
    scene = f"r_char_{name}"
    spots = [(label, "", tag) for label, tag in P.tags_of(stock_dir, scene)]
    columns = 6
    rows_of_pairs = (len(spots) + columns - 1) // columns
    sheet = Image.new("RGB", (columns * CROP_WIDTH, rows_of_pairs * 2 * CROP_HEIGHT), (0, 0, 0))
    draw = ImageDraw.Draw(sheet)
    for index, (label, _, tag) in enumerate(spots):
        left, top = (index % columns) * CROP_WIDTH, (index // columns) * 2 * CROP_HEIGHT
        sheet.paste(crop(stock_dir, scene, tag, mode), (left, top))
        sheet.paste(crop(ours_dir, scene, tag, mode), (left, top + CROP_HEIGHT))
        draw.text((left + 4, top + 4), f"{name} {label} stock", fill=(255, 255, 0))
        draw.text((left + 4, top + CROP_HEIGHT + 4), "ours", fill=(0, 255, 255))
    sheet.save(out)
    print(out)


if __name__ == "__main__":
    main(sys.argv)
