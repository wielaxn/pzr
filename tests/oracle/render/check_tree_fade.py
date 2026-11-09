#!/usr/bin/env python3
"""Tree fade (spec edges-and-shadows.md E5, E6; QUESTIONS R-tree): the alpha a stock tree is drawn with, solved per pixel.

The scenes `r_tf_*` (tools/oracle/screen_scenes/make_render_scenes.py) put one real tree object at a place against the hidden
player. The player, and so the camera, never moves, so the frame `bg` (no tree) is the background of every other frame. The
sprite of the tree gives where its pixels are (the frame is centred on the tile with its bottom on the south corner, projection S2)
and what colour they have unfaded: a table from sprite colour to picture colour (the final pass changes every colour the same way) is
read from the opaque pixels of the frames where the tree stands in the north or west, where it is not faded. The alpha of a
sprite pixel is the share of its colour change that the frame shows:  alpha = ((F - B) . (C - B)) / |C - B|^2.

    check_tree_fade.py RUN SCENE            per-phase table: place of the tree, share of its pixels at alpha below 0.5, median alpha
    check_tree_fade.py RUN SCENE --zone     the pooled map of faded (F), whole (W) and mixed (?) by place on the screen, from the player's feet
"""
import argparse
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import Run, Sprites  # noqa: E402

FEET_BELOW_CENTRE = 56      # the player's feet are this many units below the middle of the window (projection C1)
MIN_CONTRAST = 60           # sum over channels of |C - B| for a pixel to count as tree
OPAQUE = 250                # sprite alpha of a pixel that is drawn at full strength
TREE_SPRITES = {"ord": "e_americanholly_1_2", "xxl": "e_redmapleJUMBOXXL_1_0", "xl": "e_redmapleJUMBOXL_1_0", "jumbo": "e_redmapleJUMBO_1_1"}
PHASE = re.compile(r"(?:z(\d+)_)?(ord|xxl|xl|jumbo)_([+-]\d+)_([+-]\d+)(?:_([ab]))?$")
SUFFIX_SHIFT = {"a": 0.9, "b": -0.9}   # phases with the player at (0.05, 0.95) or (0.95, 0.05) of its square: the tree moves 0.9 squares of x - y across the picture


def parse(phase):
    """(kind, dx, dy, zoom) of a phase name, or None."""
    m = PHASE.match(phase)
    if not m:
        return None
    zoom = int(m.group(1)) / 100 if m.group(1) else 1.0
    return m.group(2), int(m.group(3)), int(m.group(4)), zoom


def phase_shift(phase):
    """Squares of x - y the tree is moved across the picture by the player's place in its square (0 unless the phase name ends in _a or _b)."""
    m = PHASE.match(phase)
    return SUFFIX_SHIFT.get(m.group(5), 0.0) if m else 0.0


def sprite_pixels(sprites, name, dx, dy, zoom, window=(1280, 720)):
    """Picture pixels (x, y) of the opaque pixels of the tree sprite on the square (dx, dy) from the player, with the sprite's own (u, v)
    and its rgb, for a player standing on a square's middle and the picture at `zoom` (units per pixel)."""
    img, ox, oy, fw, fh = sprites.get(name)
    feet_x, feet_y = window[0] / 2, window[1] / 2 + FEET_BELOW_CENTRE / zoom
    centre_x = feet_x + (dx - dy) * 64 / zoom
    centre_y = feet_y + (dx + dy) * 32 / zoom
    left = centre_x - fw / 2 / zoom
    top = centre_y + 32 / zoom - fh / zoom
    v, u = np.nonzero(img[:, :, 3] >= OPAQUE)
    x = np.round((u + ox) / zoom + left).astype(int)
    y = np.round((v + oy) / zoom + top).astype(int)
    keep = (x >= 0) & (x < window[0]) & (y >= 0) & (y < window[1])
    return x[keep], y[keep], img[v[keep], u[keep], :3].astype(int)


def phases_of(run, scene):
    """The phase names of the shots of a scene in a run (from the screenshots, so a run still under way can be read)."""
    return sorted(f.stem.split("__", 1)[1] for f in run.dir.glob(f"{scene}__*.png"))


def colour_table(run, scene, kind, bg):
    """Picture colour of each sprite colour value per channel, from the frames where the tree is whole (north or west of the player)."""
    sprites = Sprites()
    table = [dict() for _ in range(3)]
    for phase in phases_of(run, scene):
        info = parse(phase)
        if not info or info[0] != kind or info[3] != 1.0 or not (info[1] <= -2 or info[2] <= -2):
            continue
        x, y, rgb = sprite_pixels(sprites, TREE_SPRITES[kind], info[1], info[2], 1.0)
        frame = run.image(f"{scene}__{phase}")
        shown = frame[y, x]
        solid = np.abs(shown - bg[y, x]).sum(axis=1) >= MIN_CONTRAST
        for c in range(3):
            for value, out in zip(rgb[solid, c], shown[solid, c]):
                table[c].setdefault(int(value), []).append(int(out))
    return [{k: float(np.median(v)) for k, v in t.items() if len(v) >= 3} for t in table]


def solve(run, scene, phase, table, bg, sprites):
    kind, dx, dy, zoom = parse(phase)
    x, y, rgb = sprite_pixels(sprites, TREE_SPRITES[kind], dx, dy, zoom)
    colour = np.stack([[table[c].get(int(v), np.nan) for v in rgb[:, c]] for c in range(3)], axis=1)
    frame = run.image(f"{scene}__{phase}")
    d_tree = colour - bg[y, x]
    d_seen = frame[y, x] - bg[y, x]
    den = (d_tree * d_tree).sum(axis=1)
    good = np.isfinite(den) & (den >= MIN_CONTRAST ** 2 / 3)
    alpha = (d_seen * d_tree).sum(axis=1)[good] / den[good]
    return x[good], y[good], alpha


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("scene")
    ap.add_argument("--zone", action="store_true")
    a = ap.parse_args()
    run = Run(a.run)
    bg = run.image(f"{a.scene}__bg")
    sprites = Sprites()
    phases = phases_of(run, a.scene)
    kinds = {parse(p)[0] for p in phases if parse(p)}
    tables = {k: colour_table(run, a.scene, k, bg) for k in kinds}
    pooled = []
    for phase in sorted(phases):
        info = parse(phase)
        if not info:
            continue
        x, y, alpha = solve(run, a.scene, phase, tables[info[0]], bg, sprites)
        if alpha.size < 200:
            print(f"{phase:20s} too few pixels ({alpha.size})")
            continue
        print(f"{phase:20s} n={alpha.size:6d} median alpha {np.median(alpha):6.3f}  share below 0.5 {np.mean(alpha < 0.5):5.2f}")
        pooled.append((x, y, alpha, info[3]))
    if a.zone:
        zone_map(pooled)


def zone_map(pooled, step=48):
    xs = np.concatenate([(p[0] - 640) * p[3] for p in pooled])
    ys = np.concatenate([(p[1] - (360 + FEET_BELOW_CENTRE / p[3])) * p[3] for p in pooled])
    al = np.concatenate([p[2] for p in pooled])
    for y0 in range(-900, 1000, step):
        row = ""
        for x0 in range(-1400, 1400, step):
            m = (xs >= x0) & (xs < x0 + step) & (ys >= y0) & (ys < y0 + step)
            row += "." if m.sum() < 10 else ("F" if np.median(al[m]) < 0.3 else "W" if np.median(al[m]) > 0.7 else "?")
        print(f"{y0:5d} {row}")


if __name__ == "__main__":
    main()
