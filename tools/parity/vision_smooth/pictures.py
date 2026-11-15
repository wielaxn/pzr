"""Per-square brightness of a picture of the world: what the player's sight and the light make of each ground square, read from a screenshot, so that the stock's
pictures and ours can be put side by side with the same measure.

The ground square (x, y) is drawn as a diamond whose centre is at the screen place
    sx = (x + 0.5 - px) * 64 - (y + 0.5 - py) * 64 ... see `square_pixel`
for a camera that holds the player (px, py) at the window place PLAYER_PIXEL (the stock's and our client's camera follow the player: the feet at 640, 416 in a
1280 by 720 window at zoom 1, measured from the sidecar of the screens oracle). The brightness of a square is the mean of the grey value over a small patch at the
diamond's centre; a square that holds an object, the character or a wall's picture over that patch is not ground there (the field scenarios are open ground). The value
is read as a share of the brightest ordinary ground in the picture (`lit_share`), so that two sides with another daylight scale compare. Python 3.11+, numpy, Pillow."""
import numpy as np
from PIL import Image

TILE_HALF_W, TILE_HALF_H = 64.0, 32.0
PLAYER_PIXEL = (640.0, 416.0)
PATCH_HALF_W, PATCH_HALF_H = 8, 3


def square_pixel(wx, wy, px, py, zoom=1.0, player_pixel=PLAYER_PIXEL, centre=(0.5, 0.5)):
    dx, dy = wx + centre[0] - px, wy + centre[1] - py
    return player_pixel[0] + (dx - dy) * TILE_HALF_W / zoom, player_pixel[1] + (dx + dy) * TILE_HALF_H / zoom


def load_grey(path):
    return np.asarray(Image.open(path).convert("L"), float)


def patch_means(grey, box, px, py, zoom=1.0, player_pixel=PLAYER_PIXEL):
    """Array (rows, columns) of the mean grey over the patch of every square of the box (x0, y0, x1, y1); nan where the patch is outside the picture."""
    x0, y0, x1, y1 = box
    h, w = grey.shape
    out = np.full((y1 - y0 + 1, x1 - x0 + 1), np.nan)
    for yy in range(y0, y1 + 1):
        for xx in range(x0, x1 + 1):
            sx, sy = square_pixel(xx, yy, px, py, zoom, player_pixel)
            ix, iy = int(round(sx)), int(round(sy))
            if ix - PATCH_HALF_W < 0 or iy - PATCH_HALF_H < 0 or ix + PATCH_HALF_W >= w or iy + PATCH_HALF_H >= h:
                continue
            out[yy - y0, xx - x0] = grey[iy - PATCH_HALF_H:iy + PATCH_HALF_H + 1, ix - PATCH_HALF_W:ix + PATCH_HALF_W + 1].mean()
    return out


def lit_share(means, reference=None):
    """The patch values as a share of `reference` (default: the 90th percentile of the picture's patches)."""
    ref = reference if reference is not None else np.nanpercentile(means, 90)
    return means / max(ref, 1.0)
