"""Which rows of the body a placed object covers, read from pictures (stock frames and ours alike).

A scene `r_char_ar_<class>` (tools/oracle/screen_scenes/make_char_scenes.py) holds the player still at its square's middle and moves one object over
the squares round it; every place has a frame with the player hidden (`<tag>_hid`) and one with it visible (`<tag>_vis`). The body is the set of pixels
that differ between the two. The body of the frame without an object (`bg_hid`, `bg_vis`) is what could show; a place's profile says how much of each
band of rows of that body the frame of the place still shows.
"""
from pathlib import Path

import numpy as np
from PIL import Image

FEET_ROW = 416            # the row of the feet in the frame: the camera follows the player, so it is the same in every frame of a scene
FEET_COLUMN = 640
HALF_WIDTH = 14           # the torso column: the body's width without the arms, the same window for the stock's clothed body and our bare one
BAND_ROWS = 10            # rows of one band of the profile
BAND_COUNT = 13           # bands from the soles (5 rows below the feet row) to the top of the head
LOWEST_ROW_BELOW_FEET = 5
CHANGED_LEVELS = 16       # a pixel differs when a channel is off by more than this
MIN_BODY_PIXELS = 3       # a band with fewer body pixels at rest has no profile
MIN_REST_PIXELS = 1000    # the torso column of a body at rest holds some 2,000 pixels; fewer means the character is not drawn


def picture(folder, scene, tag, mode):
    path = Path(folder) / f"{scene}__{tag}_{mode}.png"
    if not path.exists():
        return None
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16)


def body_pixels(visible, hidden):
    """The pixels of the torso column where the two frames differ."""
    top = FEET_ROW - BAND_ROWS * (BAND_COUNT - 1) - LOWEST_ROW_BELOW_FEET
    rows = slice(top, FEET_ROW + LOWEST_ROW_BELOW_FEET + 1)
    columns = slice(FEET_COLUMN - HALF_WIDTH, FEET_COLUMN + HALF_WIDTH + 1)
    differ = np.abs(visible[rows, columns] - hidden[rows, columns]).max(axis=2) > CHANGED_LEVELS
    return differ, top


def band_of_row(row_index, top):
    """Band number of a row of the cropped body area: band 0 holds the feet row and the soles, higher bands go up the body."""
    feet = FEET_ROW - top
    return min(BAND_COUNT - 1, max(0, (feet + LOWEST_ROW_BELOW_FEET - row_index) // BAND_ROWS))


def bands(mask, top):
    counts = np.zeros(BAND_COUNT, dtype=int)
    for row_index in range(mask.shape[0]):
        counts[band_of_row(row_index, top)] += int(mask[row_index].sum())
    return counts


def at_rest(folder, scene):
    visible, hidden = picture(folder, scene, "bg", "vis"), picture(folder, scene, "bg", "hid")
    if visible is None or hidden is None:
        return None
    mask, top = body_pixels(visible, hidden)
    return mask, top, bands(mask, top)


def profile(folder, scene, tag, rest):
    """Per band, the share of the body of the frame without an object that the frame of `tag` still shows (None: the band has no body at rest)."""
    visible, hidden = picture(folder, scene, tag, "vis"), picture(folder, scene, tag, "hid")
    if visible is None or hidden is None or rest is None:
        return None
    rest_mask, top, rest_counts = rest
    now, _ = body_pixels(visible, hidden)
    shown = bands(now & rest_mask, top)
    return [None if rest_counts[i] < MIN_BODY_PIXELS else shown[i] / rest_counts[i] for i in range(BAND_COUNT)]


def text(shares):
    """A profile as one digit per band from the soles up: 0 covered to 9 shown whole, `.` no body there."""
    return "".join("." if s is None else str(min(9, int(round(s * 9)))) for s in shares)


AROUND_SPOTS = ((0, 0), (0, -1), (0, -2), (0, 1), (0, 2), (1, 0), (2, 0), (-1, 0), (-2, 0),
                (1, -1), (2, -2), (1, 1), (2, 2), (-1, 1), (-2, 2), (-1, -1), (-2, -2))
REST_SCENE = "r_char_ar_tree_ord"      # the frames without an object of this scene give the body at rest for every scene of a run


def around_tag(dx, dy):
    return f"x{dx:+d}y{dy:+d}".replace("+", "p").replace("-", "m")


def tags_of(folder, scene):
    """The places of a scene as (label, tag): the grid of an `r_char_ar_*` scene, or the tags of the frames a map scene has."""
    if scene.startswith("r_char_ar_"):
        return [(f"({dx:+d},{dy:+d})", around_tag(dx, dy)) for dx, dy in AROUND_SPOTS]
    found = sorted({p.name[len(scene) + 2:-len("_vis.png")] for p in Path(folder).glob(f"{scene}__*_vis.png")})
    return [(tag, tag) for tag in found]


def rest_folder(runs):
    """The first folder of `runs` that holds the frames without an object."""
    return next((run for run in runs if (Path(run) / f"{REST_SCENE}__bg_vis.png").exists()), None)


def compare(stock_dir, ours_dir, scene, stock_rest_dir=None):
    """For every place of the scene the profile of the stock and of ours: [(label, stock, ours)]. The body at rest is read from `stock_rest_dir`
    (default the stock folder) and from ours."""
    rows = []
    stock_rest, ours_rest = at_rest(stock_rest_dir or stock_dir, REST_SCENE), at_rest(ours_dir, REST_SCENE)
    for label, tag in tags_of(stock_dir, scene):
        s, o = profile(stock_dir, scene, tag, stock_rest), profile(ours_dir, scene, tag, ours_rest)
        if s is not None and o is not None:
            rows.append((label, s, o))
    return rows


def disagreeing_bands(stock, ours, tolerance=0.5):
    """How many bands the stock and ours show by more than `tolerance` apart (a band is shown or covered, not half of it)."""
    return sum(1 for s, o in zip(stock, ours) if s is not None and o is not None and abs(s - o) > tolerance)


def mean_difference(rows):
    """The mean share difference over every band that both have, of the rows [(label, stock, ours)]."""
    pairs = [abs(a - b) for _, s, o in rows for a, b in zip(s, o) if a is not None and b is not None]
    return sum(pairs) / len(pairs) if pairs else 0.0
