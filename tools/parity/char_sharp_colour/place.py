#!/usr/bin/env python3
"""The place of the body: the best whole-pixel shift of ours onto the stock's mask (overlap) and the difference of the masks' centroids, per zoom.

    python3 tools/parity/char_sharp_colour/place.py --stock DIR --ours DIR --scene NAME
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure  # noqa: E402

ZOOMS = ("z100", "z075", "z050", "z025")


def masks(directory, scene, zoom):
    visible = measure.load(Path(directory) / f"{scene}__{zoom}_visible.png")
    hidden = measure.load(Path(directory) / f"{scene}__{zoom}_hidden.png")
    return measure.body_mask(visible, hidden)


def best_shift(stock, ours, reach):
    best = None
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            moved = np.roll(np.roll(ours, dy, 0), dx, 1)
            overlap = (stock & moved).sum() / max((stock | moved).sum(), 1)
            if best is None or overlap > best[0]:
                best = (overlap, dx, dy)
    return best


def centroid(mask):
    ys, xs = np.nonzero(mask)
    return xs.mean(), ys.mean()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--stock", required=True)
    parser.add_argument("--ours", required=True)
    parser.add_argument("--scene", required=True)
    args = parser.parse_args()
    for zoom in ZOOMS:
        stock, ours = masks(args.stock, args.scene, zoom), masks(args.ours, args.scene, zoom)
        # compare only the body above the feet row (the shadow differs): the upper 80 percent of the stock's mask rows
        ys = np.nonzero(stock.any(1))[0]
        cut = int(ys.min() + 0.8 * (ys.max() - ys.min()))
        stock_body, ours_body = stock.copy(), ours.copy()
        stock_body[cut:] = False
        ours_body[cut:] = False
        reach = int(round(3 / float(zoom[1:]) * 100)) if False else 6
        overlap, dx, dy = best_shift(stock_body, ours_body, reach)
        (sx, sy), (ox, oy) = centroid(stock_body), centroid(ours_body)
        print(f"{args.scene} {zoom}: best shift of ours (x {dx:+d}, y {dy:+d}) overlap {overlap:.3f}; centroid ours - stock (x {ox - sx:+.2f}, y {oy - sy:+.2f}); pixels stock {stock_body.sum()} ours {ours_body.sum()}")


if __name__ == "__main__":
    main()
