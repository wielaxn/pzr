#!/usr/bin/env python3
"""Measures the black-out of a far collapsed building (vision-darkening.md VD9): for the squares of house_a that the player saw from inside (phase `in`),
the mean luminance of a small patch at each square's floor centre in every later phase of run lg-bo*. Usage: blackout_measure.py RUN [SCENE]"""
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[4]
run = sys.argv[1] if len(sys.argv) > 1 else "lg-bo3"
scene = sys.argv[2] if len(sys.argv) > 2 else "r_lg_bo"
D = ROOT / ".local" / "golden" / "screens" / run
HOUSE = (10692, 10699, 9378, 9391)


def sidecar(phase):
    return json.loads((D / f"{scene}__{phase}.json").read_text())


def seen_squares():
    vis = sidecar("in")["visibility"]["squares"]
    out = []
    for x, y, z, flags, r, g, b, objs in vis:
        if z == 0 and HOUSE[0] <= x <= HOUSE[1] and HOUSE[2] <= y <= HOUSE[3] and flags & 8 and flags & 32 and r > 0.5:
            out.append((x, y))
    return out


def fit(points):
    X = np.array([[1, p[1] - p[2]] for p in points]); bx = np.array([p[8] for p in points])
    Y = np.array([[1, p[1] + p[2]] for p in points]); by = np.array([p[9] for p in points])
    return np.linalg.lstsq(X, bx, rcond=None)[0], np.linalg.lstsq(Y, by, rcond=None)[0]


def main():
    sq = seen_squares()
    print("seen, lit, roomed squares of house_a in phase `in`:", len(sq))
    for p in sorted(f.stem.split("__")[1] for f in D.glob(f"{scene}__*.json")):
        sc = sidecar(p)
        img = np.asarray(Image.open(D / f"{scene}__{p}.png").convert("L")).astype(float)
        zoom = sc["projection"]["camera"]["zoom"]
        cx, cy = fit(sc["projection"]["points"])
        k = 64.0 / zoom
        vals = []
        for x, y in sq:
            px = cx[0] + k * ((x + 0.5) - (y + 0.5)); py = cy[0] + k / 2 * ((x + 0.5) + (y + 0.5))
            ix, iy = int(round(px)), int(round(py))
            if 3 <= ix < img.shape[1] - 3 and 3 <= iy < img.shape[0] - 3:
                vals.append(img[iy - 2:iy + 3, ix - 2:ix + 3].mean())
        pl = sc["projection"]["camera"]
        dx = max(HOUSE[0] - pl["px"], 0, pl["px"] - (HOUSE[1] + 1)); dy = max(HOUSE[2] - pl["py"], 0, pl["py"] - (HOUSE[3] + 1))
        print(f"{p:6s} player ({pl['px']:.1f},{pl['py']:.1f}) distance to the footprint {np.hypot(dx, dy):5.1f}: squares on screen {len(vals):3d} mean luma {np.mean(vals) if vals else float('nan'):6.1f}"
              f" dark share (<12) {np.mean([v < 12 for v in vals]) if vals else float('nan'):.2f}")


main()
