#!/usr/bin/env python3
"""WITHDRAWN 2026-11-03: tests the first-pass depth rule (the palette INDEX read as d, a character key) of spec/render/draw-order.md; the rule was
corrected (D2, O2: d = grey / 255) and the character key withdrawn (O3). Use check_depth_pairs.py. Kept only to reproduce the old numbers.

Tests the depth rule of spec/render/draw-order.md (rules O2 to O5) against golden frames of a wall piece and a character.

    python3 tests/oracle/render/check_depth.py RUN_ID            # r_order (player) and r_order_zombie in that run

Rule under test. A tile sprite pixel of tile (x, y, z) that has depth value d in its depth map (media/depthmaps, through
tileDepthTextureAssignments.txt: the two wall pieces here use the shared preset maps 4 and 5) is at the depth key
    x + y + 2 z + 4 (1 - d)          (larger key = nearer to the viewer)
and a character pixel standing at (cx, cy, 0) with its screen row u pixels above the feet row is at the key
    cx + cy + 2 u / 192 .
Where both a wall piece and the character cover the same screen pixel, the nearer one is the one shown. For every pixel
in the overlap (character pixels from the frame with the character alone, wall pixels from the frame with the wall alone
at the same camera) the predicted winner is compared with the colour of the frame with both. Prints the agreement per
configuration and place; the reverse reading of d (key = ... + 4 d) is printed beside it as a control.
"""
import sys

import numpy as np
from PIL import Image

from common import Run, changed_mask, ROOT
from check_order import shifted

DEPTHMAP = ROOT / ".local" / "oracle-install" / "media" / "depthmaps" / "DEPTH_preset_depthmaps_01.png"
FEET_PIXEL = (640, 416)       # the player's feet at zoom 1.0 on a 1280 by 720 window (spec/render/projection.md C3)
PLACES = {"A": (.5, .5), "B": (.5, .95), "C": (.95, .5), "D": (.5, .05)}
WALL_PIECES = {   # config: (kind, tile dx, tile dy) relative to the tile the character stands on
    "c1_N_here": ("N", 0, 0), "c2_N_south1": ("N", 0, 1), "c3_W_here": ("W", 0, 0),
    "c4_W_east1": ("W", 1, 0), "c5_N_south2": ("N", 0, 2), "c6_N_north1": ("N", 0, -1)}
PRESET_INDEX = {"N": 5, "W": 4}   # walls_exterior_house_01_1 and _0 use these shared depth maps


def preset_depth(index):
    page = np.asarray(Image.open(DEPTHMAP))
    col, row = index % 8, index // 8
    return page[row * 256:(row + 1) * 256, col * 128:(col + 1) * 128].astype(float) / 255


def agreement(run, pre, name, base_n, char_n, wall_n, cfg, place):
    kind, tx, ty = WALL_PIECES[cfg]
    ox, oy = PLACES[place]
    cam_n, cam_w = run.camera(name), run.camera(wall_n)
    dx, dy = int(cam_w["offX"] - cam_n["offX"]), int(cam_w["offY"] - cam_n["offY"])
    wall = shifted(run.image(wall_n), dx, dy)
    base, char, both = run.image(base_n), run.image(char_n), run.image(name)
    sel = changed_mask(base, char) & changed_mask(base, wall) & (np.abs(char - wall).max(axis=2) > 14)
    ys, xs = np.nonzero(sel)
    corner_x = FEET_PIXEL[0] + 64 * ((tx - ox) - (ty - oy))
    corner_y = FEET_PIXEL[1] + 32 * ((tx - ox) + (ty - oy))
    left, top = corner_x - 64, corner_y - 192
    shows_char = (np.abs(both - char).sum(axis=2) + 8 < np.abs(both - wall).sum(axis=2))[sel]
    shows_wall = (np.abs(both - wall).sum(axis=2) + 8 < np.abs(both - char).sum(axis=2))[sel]
    depth = preset_depth(PRESET_INDEX[kind])
    hits = {"rule": 0, "reverse": 0}
    total = 0
    for x, y, c, w in zip(xs, ys, shows_char, shows_wall):
        fx, fy = int(x - left), int(y - top)
        if not (0 <= fx < 128 and 0 <= fy < 256) or depth[fy, fx] <= 0 or not (c or w):
            continue
        char_key = (ox + oy) + 2 * (FEET_PIXEL[1] - y) / 192
        total += 1
        hits["rule"] += (char_key > (tx + ty) + 4 * (1 - depth[fy, fx])) == bool(c)
        hits["reverse"] += (char_key > (tx + ty) + 4 * depth[fy, fx]) == bool(c)
    return total, hits


def main(argv):
    run = Run(argv[0])
    rows = []
    for scene, char_name in (("r_order", None), ("r_order_zombie", None)):
        for name in sorted(run.names(scene + "__")):
            short = name.split("__", 1)[1]
            if scene == "r_order" and "_c" in short and not short.startswith("wallonly"):
                place, cfg = short.split("_c", 1)[0], "c" + short.split("_c", 1)[1]
                base_n, char_n = f"r_order__{place}_empty_hidden", f"r_order__{place}_empty_visible"
            elif scene == "r_order_zombie" and short.startswith("c"):
                place, cfg = "A", short
                base_n, char_n = "r_order__A_empty_hidden", "r_order_zombie__empty"
            else:
                continue
            wall_n = f"r_order__wallonly_{cfg}"
            if wall_n not in run.sidecars or cfg not in WALL_PIECES:
                continue
            total, hits = agreement(run, scene, name, base_n, char_n, wall_n, cfg, place)
            if total >= 60:
                rows.append((scene, place, cfg, total, hits))
                print(f"{scene:15s} {place} {cfg:12s} {total:5d} px  rule agrees {hits['rule'] / total:6.1%}  "
                      f"reverse {hits['reverse'] / total:6.1%}")
            else:
                print(f"{scene:15s} {place} {cfg:12s} overlap {total} px (too small)")
    tot = sum(r[3] for r in rows)
    print(f"all: {sum(r[4]['rule'] for r in rows)} of {tot} pixels agree with the rule "
          f"({sum(r[4]['rule'] for r in rows) / max(tot, 1):.1%}); control {sum(r[4]['reverse'] for r in rows) / max(tot, 1):.1%}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
