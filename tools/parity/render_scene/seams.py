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

Why the thin-line score alone cannot be a limit (2026-11-05, render round 2): it counts only where the pictures already agree,
so every tree, door or roof that starts to agree brings its edges into the count, and the score rises while the picture gets
closer. 124 new thin-line pixels in `r_doorway` after the doors agreed were all edges the stock has too, one pixel off (sub-pixel
sampling), only 10 of them inside the door. The stray-line score below is the guard that does not grow with agreement.

Stray-line score (`stray_score`): the thin-line pixels that the stock picture does not explain. A one pixel offset of an edge
both pictures draw is a thin-line pixel, but the stock has that edge (or a line) there. A seam is a line or a dot of ours on
ground where the stock has nothing: a pixel counts when it is a thin-line pixel and the stock has no edge (a luma step of
`STOCK_EDGE_TOL` over two pixels) and no thin line of its own within `EXPLAIN_RADIUS` pixels. Counted per million pixels of the
frame. Checked on the renderer of 2026-11-03 with the depth step put back to 63.75 levels (the dotted roof grid): `r_doorway`
4 to 307, `r_house_out` 9 to 94, other scenes within 10; and on lines drawn over a current frame (see `self_test`). The tree and
door round moved the stray score of every scene by at most 2 pixels where the thin-line score moved by up to 3 points.

    python3 tools/parity/render_scene/seams.py OURS.png STOCK.png
    python3 tools/parity/render_scene/seams.py --self-test
"""
import sys

import numpy as np
from PIL import Image

LUMA = (0.299, 0.587, 0.114)
SEAM_TOL = 12.0
BROAD_TOL = 4.0
MEDIAN_RADIUS = 2
PER = 10_000
STOCK_EDGE_TOL = 20.0
EXPLAIN_RADIUS = 1
PER_MILLION = 1_000_000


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


def grow(mask, radius):
    """The mask with every set pixel widened by `radius` pixels in each direction."""
    padded = np.pad(mask, radius)
    height, width = mask.shape
    grown = np.zeros_like(mask)
    for row in range(2 * radius + 1):
        for column in range(2 * radius + 1):
            grown |= padded[row:row + height, column:column + width]
    return grown


def luma_step(plane):
    """The larger of the horizontal and vertical luma step across each pixel (its two neighbours), edge pixels repeated."""
    padded = np.pad(plane, 1, mode="edge")
    across = np.abs(padded[1:-1, 2:] - padded[1:-1, :-2])
    down = np.abs(padded[2:, 1:-1] - padded[:-2, 1:-1])
    return np.maximum(across, down)


def stock_structure(stock, tolerance=SEAM_TOL, edge_tolerance=STOCK_EDGE_TOL):
    """Pixels within `EXPLAIN_RADIUS` of an edge or a thin line of the stock picture: places where a one pixel difference is
    explained by the stock's own structure."""
    own_thin_line = np.abs(stock - median_filter(stock, MEDIAN_RADIUS)) > tolerance
    return grow((luma_step(stock) > edge_tolerance) | own_thin_line, EXPLAIN_RADIUS)


def stray_mask(ours, stock):
    """Thin-line pixels on ground where the stock has no edge and no line: a line or dot only our picture has."""
    return seam_mask(ours, stock) & ~stock_structure(stock)


def stray_score(ours, stock):
    """Stray-line pixels per million pixels of the frame."""
    return PER_MILLION * float(np.mean(stray_mask(ours, stock)))


def flat_with_square(shift=0, size=(120, 160)):
    """A test picture pair part: flat grey with a darker square whose left edge sits `shift` pixels to the right."""
    plane = np.full(size, 120.0, dtype=np.float32)
    plane[30:90, 40 + shift:100] = 60.0
    return plane


def self_test():
    """Checks the metrics on drawn pictures: edges shifted by a pixel are thin-line pixels but not stray; dots and lines on
    flat ground are both; more agreeing area with the same edge offsets leaves the stray score unchanged."""
    stock = flat_with_square()
    assert seam_score(stock, stock) == 0 and stray_score(stock, stock) == 0, "identical pictures"
    shifted = flat_with_square(shift=1)
    assert seam_score(shifted, stock) > 0, "a one pixel edge offset is a thin-line pixel"
    assert stray_score(shifted, stock) == 0, "the stock has that edge, so it is not stray"
    dotted = stock.copy()
    dotted[10, 10:150:8] += 40.0
    dotted[100:110:3, 20] -= 40.0
    assert stray_score(dotted, stock) > 0 and stray_mask(dotted, stock).sum() == 18 + 4, "dots on flat ground are stray"
    lined = stock.copy()
    lined[110, :] += 30.0
    assert stray_mask(lined, stock).sum() >= 150, "a one pixel line on flat ground is stray"
    broad = stock.copy()
    broad[:, 120:] += 30.0
    assert stray_score(broad, stock) == 0, "a broad difference is neither a thin line nor stray"
    bigger_stock = np.full((120, 320), 120.0, dtype=np.float32)
    bigger_stock[:, :160] = stock
    bigger_stock[30:90, 200:260] = 60.0
    bigger_ours = bigger_stock.copy()
    bigger_ours[:, :160] = shifted
    bigger_ours[30:90, 201:260] = 60.0
    bigger_ours[30:90, 200] = 120.0
    assert seam_mask(bigger_ours, bigger_stock).sum() > seam_mask(shifted, stock).sum(), "agreement grew: more thin-line pixels"
    assert stray_mask(bigger_ours, bigger_stock).sum() == 0, "and still no stray ones"
    print("seams self-test ok")
    return 0


def main(argv):
    if argv[1:2] == ["--self-test"]:
        return self_test()
    ours, stock = luma_of(argv[1]), luma_of(argv[2])
    print(f"thin-line {seam_score(ours, stock):.2f} per 10,000, stray {stray_score(ours, stock):.2f} per million")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
