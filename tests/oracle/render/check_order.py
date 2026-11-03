#!/usr/bin/env python3
"""Draw order of a character against wall pieces, measured on golden frames (spec/render/draw-order.md, rules O1 to O6).

    python3 tests/oracle/render/check_order.py RUN_ID r_order          # the player against wall pieces
    python3 tests/oracle/render/check_order.py RUN_ID r_order_zombie   # a zombie against wall pieces

Scene r_order has, for each place P of the player inside its tile (A centre, B south edge, C east edge, D north edge),
frames  P_empty_hidden (nothing),  P_empty_visible (the player only)  and  P_<config> (player and one wall piece),
and the frames wallonly_<config> (the wall piece only, camera at A). The wall piece's own frame at the camera of P is the
A frame shifted by the camera difference (whole pixels at zoom 1). In the overlap of the player's changed pixels and the
wall piece's changed pixels, each pixel of the combined frame is classified as showing the player or the wall piece by
its colour distance to the two single frames. Prints, per config and place, the overlap and the shares.
"""
import sys

import numpy as np

from common import Run, changed_mask

MIN_OVERLAP = 60
MARGIN = 8


def shifted(img, dx, dy):
    out = np.zeros_like(img)
    h, w = img.shape[:2]
    xs, xd = (slice(0, w - dx), slice(dx, w)) if dx >= 0 else (slice(-dx, w), slice(0, w + dx))
    ys, yd = (slice(0, h - dy), slice(dy, h)) if dy >= 0 else (slice(-dy, h), slice(0, h + dy))
    out[yd, xd] = img[ys, xs]
    return out


def classify(base, player, wall, both):
    """Shares of overlap pixels showing the player, the wall piece, neither."""
    pm = changed_mask(base, player)
    wm = changed_mask(base, wall)
    apart = np.abs(player - wall).max(axis=2) > 14
    sel = pm & wm & apart
    n = int(sel.sum())
    if n < MIN_OVERLAP:
        return n, None
    dp = np.abs(both - player).sum(axis=2)[sel]
    dw = np.abs(both - wall).sum(axis=2)[sel]
    sp = float((dp + MARGIN < dw).mean())
    sw = float((dw + MARGIN < dp).mean())
    return n, (sp, sw, 1 - sp - sw)


def scene_order(run, scene, character_frames):
    pre = scene + "__"
    names = set(run.names(pre))
    cams = {n: run.camera(n) for n in names}
    for n in sorted(names):
        short = n[len(pre):]
        if "_c" not in short or short.startswith("wallonly"):
            continue
        pos, cfg = short.split("_c", 1)[0], "c" + short.split("_c", 1)[1]
        wall_only = pre + "wallonly_" + cfg
        if wall_only not in names:
            continue
        base_n, vis_n = pre + f"{pos}_empty_hidden", pre + f"{pos}_empty_visible"
        if base_n not in names or vis_n not in names:
            continue
        dx = int(cams[wall_only]["offX"] - cams[n]["offX"])
        dy = int(cams[wall_only]["offY"] - cams[n]["offY"])
        wall_here = shifted(run.image(wall_only), dx, dy)
        n_px, shares = classify(run.image(base_n), run.image(vis_n), wall_here, run.image(n))
        what = f"{pos} {cfg}"
        if shares is None:
            print(f"{what}: overlap {n_px} px (too small)")
        else:
            print(f"{what}: overlap {n_px} px  shows player {shares[0]:.2f}  shows wall {shares[1]:.2f}  other {shares[2]:.2f}")


def main(argv):
    run = Run(argv[0])
    scene = argv[1] if len(argv) > 1 else "r_order"
    scene_order(run, scene, None)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
