"""Thin-line score: how many pixels differ from the stock picture in a structure only one or two pixels wide.

RMSE, SSIM and the changed share are blind to a faint one-pixel grid between tiles: it moves them by a hundredth of a
percent. This score looks at the signed luma difference d = ours - stock and keeps only what is thin and what stands on
otherwise agreeing ground:

1. the thin part of the difference is `d` minus its 5 by 5 median, so whatever is broad (a missing plant, another room, a
   lighting gradient, a shifted shadow) is removed and a one or two pixel wide line or speck is left;
2. it counts only where the two pictures agree broadly, that is where the 5 by 5 median of |d| is below `BROAD_TOL`:
   inside a missing plant or a differently dressed patch of grass the difference is everywhere and a thin residual there
   says nothing about tile seams.

A pixel counts when its thin residual is above `SEAM_TOL` levels of 255. The score is the count per 10,000 pixels of the
frame. A frame that agrees with the stock's tiles edge for edge scores near zero; the diagonal grid of stray edge pixels
the roofs of `r_doorway` had scored 47 where the fixed frame scores 36 (the rest is the one pixel offset of window frames
and the table edge, which are not seams).

    python3 tools/parity/render_scene/seams.py OURS.png STOCK.png
"""
import sys

import numpy as np
from PIL import Image

LUMA = (0.299, 0.587, 0.114)
SEAM_TOL = 12.0
BROAD_TOL = 4.0
MEDIAN_RADIUS = 2
PER = 10_000


def luma_of(path):
    rgb = np.asarray(Image.open(path).convert("RGB"), dtype=np.float32)
    return rgb @ np.array(LUMA, dtype=np.float32)


def median_filter(plane, radius):
    """The median of every (2 radius + 1) square neighbourhood, with the picture's edge pixels repeated."""
    padded = np.pad(plane, radius, mode="edge")
    size = 2 * radius + 1
    height, width = plane.shape
    stack = np.empty((size * size, height, width), dtype=np.float32)
    for index in range(size * size):
        row, column = divmod(index, size)
        stack[index] = padded[row:row + height, column:column + width]
    return np.median(stack, axis=0)


def seam_mask(ours, stock, tolerance=SEAM_TOL, broad_tolerance=BROAD_TOL):
    """Pixels whose luma difference is a thin line or speck on ground where the two pictures agree broadly."""
    d = ours - stock
    thin = d - median_filter(d, MEDIAN_RADIUS)
    broad = median_filter(np.abs(d), MEDIAN_RADIUS)
    return (np.abs(thin) > tolerance) & (broad < broad_tolerance)


def seam_score(ours, stock):
    """Thin-line pixels per 10,000 pixels of the frame."""
    return PER * float(np.mean(seam_mask(ours, stock)))


def main(argv):
    print(f"{seam_score(luma_of(argv[1]), luma_of(argv[2])):.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
