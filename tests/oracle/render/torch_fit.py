#!/usr/bin/env python3
"""Fits the held-light law of spec/render/lighting.md Li18 to the listings of a run of the `r_lt_tl*` scenes and reports the squares that disagree.

    python3 tests/oracle/render/torch_fit.py RUN [--shot SUBSTRING]

Law under test: for a square at the octagon distance d of Li8 (squares, from the middle of the player's square to the middle of the square) and at angle phi from the item's direction,
value = clamp(K x strength x (cos(phi) - dot) x (1 - (d / range)^2), 0, 1), K = 2.294; for an item that is not a cone the factor (cos(phi) - dot) is replaced by 0.5.
The direction is the player's facing turned by `theta0` (fitted: the facing east is not exactly east).  Bytes are floor(255 x value).
"""
import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import torch_lobe  # noqa: E402

K = 2.294
ITEMS = {"handtorch": (1.8, 15, 0.5, True), "flashlight_anglehead": (1.5, 15, 0.5, True), "penlight": (1.2, 11, 0.75, True), "flashlight_crafted": (1.2, 11, 0.66, True),
         "lighter": (0.8, 5, 0.5, False), "lighterdisposable": (0.6, 5, 0.5, False), "candlelit": (1.2, 5, 0.5, False), "lantern_hurricanelit": (1.5, 15, 0.5, False),
         "lantern_propane": (2.0, 15, 0.5, False), "lantern_craftedelectric": (1.5, 10, 0.5, False), "torch": (2.0, 25, 0.66, True)}


def predict(item, ahead, side, theta0):
    s, rng, dot, cone = ITEMS[item]
    d = max(abs(ahead), abs(side)) + 0.41421357 * min(abs(ahead), abs(side))     # the octagon distance of Li8
    if d >= rng:
        return 0.0
    if cone:
        if d == 0:
            return 0.0
        phi = math.atan2(side, ahead) - math.radians(theta0)
        shape = math.cos(phi) - dot
        if shape <= 0 or (ahead < 0 and False):
            return 0.0
    else:
        shape = 0.5
    return max(0.0, min(1.0, K * s * shape * (1 - (d / rng) ** 2)))


def compare(cells, item, theta0, reach=26):
    bad, n = [], 0
    for ahead in range(-reach, reach + 1):
        for side in range(-reach, reach + 1):
            if (ahead, side) == (0, 0) and ITEMS[item][3]:
                continue
            have = cells.get((ahead, side))
            if have is None:
                continue
            want = math.floor(255 * predict(item, ahead, side, theta0))
            n += 1
            if abs(have[0] - want) > 2:
                bad.append((ahead, side, have[0], want))
    return n, bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--shot", default="")
    args = ap.parse_args()
    run = torch_lobe.L.open_run(args.run)
    for shot in sorted(run.sidecars):
        item = shot.split("__")[-1].split("_c0")[0].split("_c1")[0]
        if args.shot not in shot or item not in ITEMS or "_off" in shot or "_both" in shot or "_second" in shot:
            continue
        cells = torch_lobe.lobe(run, shot)
        if not cells:
            continue
        best = min(((compare(cells, item, th)[1].__len__(), th) for th in [x / 2 for x in range(-30, 31)]))
        n, bad = compare(cells, item, best[1])
        print(f"{shot.split('__')[0][-6:]}__{item:<24} theta0 {best[1]:5.1f}  squares read {n:4d}  off by more than 2: {len(bad):4d}  e.g. {bad[:3]}")


if __name__ == "__main__":
    main()
