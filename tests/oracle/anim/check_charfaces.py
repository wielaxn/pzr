#!/usr/bin/env python3
"""Idle silhouettes of the player in eight facing directions (scene family r_char_face_*, spec/render/models-scene.md MS13 and models-assembly).

    python3 tests/oracle/anim/check_charfaces.py RUN_ID

For each direction the body mask (luma change above 60 between the hidden and the visible frame, rows above the feet row minus 4) and the shadow mask (luma change
under -6 at or below that row). Prints bounding boxes relative to the feet pixel, pixel counts and, for the mirror pairs (E/W, NE/NW, SE/SW), the share of body
pixels that coincide after mirroring about the feet column.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "oracle" / "render"))
from common import Run  # noqa: E402

LUMA = np.array([0.299, 0.587, 0.114])
DIRS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]


def masks(run, d):
    hid, vis = run.image(f"r_char_face_{d}__hidden"), run.image(f"r_char_face_{d}__visible")
    h, w = hid.shape[:2]
    diff = vis @ LUMA - hid @ LUMA
    fx, fy = w // 2, h // 2 + 56
    body = np.abs(diff) > 60
    body[fy - 4:] = False
    shadow = diff < -6
    shadow[: fy - 4] = False
    return body, shadow, fx, fy


def box(m, fx, fy):
    ys, xs = np.nonzero(m)
    return f"x {xs.min() - fx:+d}..{xs.max() - fx:+d} y {ys.min() - fy:+d}..{ys.max() - fy:+d} n {len(ys)}" if len(ys) else "empty"


def main(run_id):
    run = Run(run_id)
    got = {}
    for d in DIRS:
        if f"r_char_face_{d}__visible" not in run.sidecars:
            print(d, "missing")
            continue
        body, shadow, fx, fy = masks(run, d)
        got[d] = (body, fx)
        print(f"{d:2s} body {box(body, fx, fy)} | shadow {box(shadow, fx, fy)}")
    for a, b in (("E", "W"), ("NE", "NW"), ("SE", "SW")):
        if a in got and b in got:
            ma, fx = got[a]
            mb = got[b][0][:, ::-1]
            shift = (fx * 2 - (got[a][0].shape[1] - 1))
            both = (ma & np.roll(mb, shift, axis=1)).sum()
            print(f"mirror {a}/{b}: {both / max(1, ma.sum()):.2f} of {a}'s body pixels coincide with {b} mirrored")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
