"""Light specks on dark ground: a single bright pixel in a dark neighbourhood, such as a wall pixel that shows through a one pixel
hole between two roof or gutter sprites.

A speck is a pixel whose luma is `SPECK_RISE` or more above the median of its 5 by 5 neighbourhood, where that median is below
`DARK_MEDIAN`. `extra_specks` counts the specks of our picture that the stock picture does not have within `NEAR_PX` pixels: the
stock's own isolated pixels (a one pixel hole it really has) are not counted against us.

    python3 tools/parity/render_scene/specks.py OURS.png STOCK.png [x0,y0,x1,y1,half]
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import seams  # noqa: E402

SPECK_RISE = 40.0
DARK_MEDIAN = 100.0
NEAR_PX = 2
MEDIAN_RADIUS = 2


def speck_mask(luma):
    """Pixels that are light specks on dark ground."""
    median = seams.median_filter(luma, MEDIAN_RADIUS)
    return (luma - median > SPECK_RISE) & (median < DARK_MEDIAN)


def grown(mask, pixels):
    """The mask grown by `pixels` in every direction (a square neighbourhood)."""
    padded = np.pad(mask, pixels)
    out = np.zeros_like(mask)
    height, width = mask.shape
    for dy in range(2 * pixels + 1):
        for dx in range(2 * pixels + 1):
            out |= padded[dy:dy + height, dx:dx + width]
    return out


def band_mask(shape, band):
    """Pixels within `half` rows of the line from (x0, y0) to (x1, y1), for x between the two ends; band = (x0, y0, x1, y1, half)."""
    x0, y0, x1, y1, half = band
    rows, columns = np.mgrid[0:shape[0], 0:shape[1]]
    line = y0 + (y1 - y0) * (columns - x0) / (x1 - x0)
    return (columns >= min(x0, x1)) & (columns <= max(x0, x1)) & (np.abs(rows - line) <= half)


def extra_specks(ours, stock, bands=None):
    """The coordinates (x, y) of our specks that have no stock speck within NEAR_PX pixels, inside the `bands` (see band_mask) if given."""
    missing = speck_mask(ours) & ~grown(speck_mask(stock), NEAR_PX)
    if bands is not None:
        inside = np.zeros_like(missing)
        for band in bands:
            inside |= band_mask(missing.shape, band)
        missing &= inside
    ys, xs = np.nonzero(missing)
    return list(zip(xs.tolist(), ys.tolist()))


def self_test():
    dark = np.full((20, 20), 30.0)
    stock = dark.copy()
    ours = dark.copy()
    ours[10, 10] = 120.0
    assert extra_specks(ours, stock) == [(10, 10)]
    stock[11, 11] = 120.0                      # the stock has a speck right beside it: not ours to answer for
    assert extra_specks(ours, stock) == []
    bright = np.full((20, 20), 200.0)
    bright_ours = bright.copy()
    bright_ours[5, 5] = 255.0                  # not on dark ground
    assert extra_specks(bright_ours, bright) == []
    assert extra_specks(ours, np.full((20, 20), 30.0), [(0, 10, 19, 10, 2)]) == [(10, 10)]
    assert extra_specks(ours, np.full((20, 20), 30.0), [(0, 3, 19, 3, 2)]) == []
    print("specks self-test ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        sys.exit(0)
    band = [tuple(int(v) for v in sys.argv[3].split(","))] if len(sys.argv) > 3 else None
    found = extra_specks(seams.luma_of(sys.argv[1]), seams.luma_of(sys.argv[2]), band)
    print(f"{len(found)} extra specks", found[:50])
