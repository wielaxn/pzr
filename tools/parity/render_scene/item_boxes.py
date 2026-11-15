#!/usr/bin/env python3
"""The floor-item boxes of the render_scene harness (spec/render/items-on-surfaces.md, Harness).

    python3 tools/parity/render_scene/item_boxes.py --golden RUN --ours DIR [--ours-without DIR] [--limit 4.0] SCENE...

For every floor item the stock run's sidecar lists (`WorldInventoryItem#it=..;wx=..;wy=..;wz=..`, the objinfo key of the screens oracle), the box of
40 by 30 pixels round the point the projection gives for it (I2: the square's place plus the fractions, 192 pixels a level) is cut out of the stock
picture and of ours; the share of the box's pixels whose luma differs by more than 16 of 255 after a 3 by 3 blur is the box's changed share. The
boxes of a scene are scored together (the union of their pixels). With `--ours-without` the same score of a render that draws no items is printed
beside it, so the gain of the items shows. With `--ours-without` each box also gets the overlap of the two pictures' item pixels: the pixels that differ by more than
`ITEM_PIXEL_LEVELS` of 255 from our picture without items, in the stock picture and in ours (the stock's ground is ours to within the lighting, which the threshold
ignores): their intersection over union, a measure of shape and place that the lighting of the item does not move. Exit status 1 when a scene's share is above `--limit`
percent.
"""
import argparse
import json
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"
BOX_WIDTH, BOX_HEIGHT = 40, 30
CHANGED_LUMA = 16.0
ITEM_PIXEL_LEVELS = 40
ITEM = re.compile(r"WorldInventoryItem:[\d.]+:[\d.]+#it=([^;|]+);wx=([\d.]+);wy=([\d.]+);wz=([\d.]+)(?:;rot=([\d.]+))?")


def items_of(sidecar):
    """[(full type, x, y, z, wx, wy, wz, rot or None)] the sidecar lists."""
    found = []
    for row in sidecar["visibility"]["squares"]:
        for match in ITEM.finditer(row[7]):
            kind, wx, wy, wz, rot = match.groups()
            found.append((kind, row[0], row[1], row[2], float(wx), float(wy), float(wz), None if rot is None else float(rot)))
    return found


def point_of(sidecar, item):
    """The screen point of an item by the sidecar's own linear fit of the projection plus the height (I2)."""
    fit = sidecar["projection"]["fit"] if "fit" in sidecar["projection"] else sidecar["projection"]
    _, x, y, _, wx, wy, wz, _ = item
    ex, ey = x + wx, y + wy
    return (fit["x"]["per_square_x"] * ex + fit["x"]["per_square_y"] * ey + fit["x"]["offset"],
            fit["y"]["per_square_x"] * ex + fit["y"]["per_square_y"] * ey + fit["y"]["offset"] - 192 * wz)


def blurred_luma(path):
    rgb = np.asarray(Image.open(path).convert("RGB")).astype(float)
    luma = 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]
    padded = np.pad(luma, 1, mode="edge")
    return sum(padded[dy:dy + luma.shape[0], dx:dx + luma.shape[1]] for dy in range(3) for dx in range(3)) / 9.0


def box_mask(shape, points):
    mask = np.zeros(shape, dtype=bool)
    for px, py in points:
        left, top = int(round(px - BOX_WIDTH / 2)), int(round(py - BOX_HEIGHT / 2))
        mask[max(top, 0):max(top + BOX_HEIGHT, 0), max(left, 0):max(left + BOX_WIDTH, 0)] = True
    return mask


def changed_share(stock, ours, mask):
    differs = np.abs(stock - ours) > CHANGED_LUMA
    return 100.0 * (differs & mask).sum() / max(1, mask.sum())


def rgb(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(int)


def overlap_of_item_pixels(stock_rgb, ours_rgb, without_rgb, point):
    """Intersection over union of the pixels that differ from the picture without items, inside the item's box."""
    box = box_mask(stock_rgb.shape[:2], [point])
    stock_item = (np.abs(stock_rgb - without_rgb).max(axis=2) > ITEM_PIXEL_LEVELS) & box
    ours_item = (np.abs(ours_rgb - without_rgb).max(axis=2) > ITEM_PIXEL_LEVELS) & box
    union = (stock_item | ours_item).sum()
    return None if union == 0 else (stock_item & ours_item).sum() / union


def score(scene, golden, ours_dir, without_dir):
    sidecar = json.loads((GOLDEN / golden / f"{scene}.json").read_text())
    items = items_of(sidecar)
    points = [point_of(sidecar, item) for item in items]
    stock = blurred_luma(GOLDEN / golden / f"{scene}.png")
    mask = box_mask(stock.shape, points)
    result = {"scene": scene, "items": len(items), "ours": changed_share(stock, blurred_luma(Path(ours_dir) / f"{scene}.png"), mask)}
    if without_dir:
        result["without"] = changed_share(stock, blurred_luma(Path(without_dir) / f"{scene}.png"), mask)
    if without_dir:
        stock_rgb, ours_rgb = rgb(GOLDEN / golden / f"{scene}.png"), rgb(Path(ours_dir) / f"{scene}.png")
        without_rgb = rgb(Path(without_dir) / f"{scene}.png")
        overlaps = [overlap_of_item_pixels(stock_rgb, ours_rgb, without_rgb, p) for p in points]
        known = [o for o in overlaps if o is not None]
        result["overlap"] = (float(np.mean(known)) if known else None, sum(o >= 0.5 for o in known), len(known))
    result["boxes"] = [(item[0], round(changed_share(stock, blurred_luma(Path(ours_dir) / f"{scene}.png"), box_mask(stock.shape, [p])), 1))
                       for item, p in zip(items, points)]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("scenes", nargs="+")
    parser.add_argument("--golden", required=True, help="the golden run of the scenes' sidecars (a folder of .local/golden/screens)")
    parser.add_argument("--ours", required=True, help="the folder of our pictures (vanilla_offscreen --out)")
    parser.add_argument("--ours-without", help="the folder of our pictures drawn without items")
    parser.add_argument("--limit", type=float, default=4.0, help="the most percent changed in a scene's boxes")
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()
    failed = False
    for scene in args.scenes:
        result = score(scene, args.golden, args.ours, args.ours_without)
        without = f", without items {result['without']:.1f} percent" if "without" in result else ""
        shape = ""
        if result.get("overlap") and result["overlap"][0] is not None:
            mean, good, known = result["overlap"]
            shape = f"; item pixels overlap {mean:.2f} (at least 0.5 for {good} of {known})"
        print(f"{scene}: {result['items']} items, {result['ours']:.2f} percent of the boxes changed{without}{shape}")
        if args.verbose:
            for kind, share in result["boxes"]:
                print(f"    {kind}: {share} percent")
        failed |= result["ours"] > args.limit
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
