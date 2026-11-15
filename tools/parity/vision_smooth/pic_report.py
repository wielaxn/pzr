#!/usr/bin/env python3
"""The lit region of a picture series, in the same measure for the stock's and for our pictures: per picture the ground squares between 4.5 and 12 squares from the
player whose patch is lit (a share of the picture's brightest ordinary ground above a threshold), the number of them, and the axis of the 74.4 degree sector that
fits the lit set best (the same fit as the can-see flags of analyse.py), against the player's look.

    python3 tools/parity/vision_smooth/pic_report.py --pictures DIR --scenario turn90_aim_r0 [--stock-rows .local/golden/vision_smooth/<set>/turn90_aim_r0.jsonl]

DIR holds `<scenario>_<update>.png` (ours: tools/parity/vision_smooth/ours.py pictures, with `<scenario>_<update>.log.jsonl` beside each for the player's place) or the
stock's `shots/<scenario>_<update>.png` (the stock rows give the place). The pictures are of a held (settled) world, so they show the state the light and the
polygon reach after the update, not the lag of a running game. Python 3.11+, numpy, Pillow."""
import argparse
import json
import math
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pictures  # noqa: E402

HALF = 74.4
R_MIN, R_MAX = 4.5, 12.0
LIT_SHARE = 0.4
GRID = np.arange(0.0, 360.0, 1.0)


def fit_axis(points, lit):
    """The axis (degrees) of the sector of half angle HALF with the fewest wrong squares; ties: the middle of the run."""
    ang = np.array([math.degrees(math.atan2(dy, dx)) % 360.0 for dx, dy in points])
    best, cand = None, []
    for a in GRID:
        inside = np.abs((ang - a + 180) % 360 - 180) <= HALF
        wrong = int(np.sum(inside != lit))
        if best is None or wrong < best:
            best, cand = wrong, [a]
        elif wrong == best:
            cand.append(a)
    # the middle of the first run of tied candidates (circular)
    return float(np.median(cand)), best


def lit_set(png, px, py, zoom=1.0, player_pixel=pictures.PLAYER_PIXEL):
    grey = pictures.load_grey(png)
    box = (int(px) - 14, int(py) - 14, int(px) + 14, int(py) + 14)
    means = pictures.patch_means(grey, box, px, py, zoom, player_pixel)
    share = pictures.lit_share(means)
    pts, lit = [], []
    for yy in range(box[1], box[3] + 1):
        for xx in range(box[0], box[2] + 1):
            dx, dy = xx + 0.5 - px, yy + 0.5 - py
            d = math.hypot(dx, dy)
            v = share[yy - box[1], xx - box[0]]
            if R_MIN <= d <= R_MAX and not np.isnan(v):
                pts.append((dx, dy))
                lit.append(v >= LIT_SHARE)
    return pts, np.array(lit)


def ratio_axes(frames, player_pixel_of, place_of, threshold=0.965):
    """The polygon's picture: for a series of pictures with a still camera, each square's patch over the brightest value it has in the series (squares dark in all of
    them are left out); the shadow darkens ground to 0.934 (vision-darkening.md VD7), so the squares at or above `threshold` are in the cone and the rest in the shadow.
    Returns {update: (axis degrees, wrong squares, squares in the cone)}. `frames` maps update -> picture path."""
    grey = {u: pictures.load_grey(f) for u, f in frames.items()}
    out = {}
    stacks = {}
    for u in grey:
        px, py = place_of(u)
        box = (int(px) - 14, int(py) - 14, int(px) + 14, int(py) + 14)
        stacks[u] = pictures.patch_means(grey[u], box, px, py, 1.0, player_pixel_of(u))
    best = np.nanmax(np.stack(list(stacks.values())), axis=0)
    for u in grey:
        px, py = place_of(u)
        box = (int(px) - 14, int(py) - 14, int(px) + 14, int(py) + 14)
        pts, cone = [], []
        for yy in range(box[1], box[3] + 1):
            for xx in range(box[0], box[2] + 1):
                dx, dy = xx + 0.5 - px, yy + 0.5 - py
                d = math.hypot(dx, dy)
                b = best[yy - box[1], xx - box[0]]
                v = stacks[u][yy - box[1], xx - box[0]]
                if R_MIN <= d <= R_MAX and not np.isnan(v) and b > 20:
                    pts.append((dx, dy))
                    cone.append(v / b >= threshold)
        axis, wrong = fit_axis(pts, np.array(cone))
        out[u] = (axis, wrong, int(np.sum(cone)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pictures", required=True, type=Path)
    ap.add_argument("--scenario", required=True)
    ap.add_argument("--stock-rows", type=Path, help="the stock's rows of the scenario (the place of the player at each update)")
    ap.add_argument("--player-pixel", default="640,416")
    ap.add_argument("--ratio", action="store_true", help="also the polygon's axis from each picture over the brightest value of its square in the series (a still camera)")
    args = ap.parse_args()
    pp = tuple(float(v) for v in args.player_pixel.split(","))
    places = {}
    if args.stock_rows:
        for t in args.stock_rows.read_text().splitlines():
            r = json.loads(t)
            if r.get("kind") == "vs":
                places[r["su"]] = (r["x"], r["y"], r["ox"], r["oy"], r["zoom"])
    files = sorted(args.pictures.glob(f"{args.scenario}_*.png"), key=lambda p: int(re.search(r"_(\d+)(?:_\w+)?\.png$", p.name).group(1)))
    print("update  lit/total  axis(deg)  wrong")
    for f in files:
        if f.name.endswith("_bg.png"):
            continue
        u = int(re.search(r"_(\d+)\.png$", f.name).group(1))
        if args.stock_rows:
            px, py, ox, oy, zoom = places[u]
            pxl = ((px - py) * 64 - ox) / zoom, ((px + py) * 32 - oy) / zoom
            pts, lit = lit_set(f, px, py, zoom, pxl)
        else:
            log = f.with_name(f.stem + ".log.jsonl")
            last = [json.loads(t) for t in log.read_text().splitlines() if '"update"' in t][-1]
            px, py = last["pos"][0], last["pos"][1]
            pts, lit = lit_set(f, px, py, 1.0, pp)
        axis, wrong = fit_axis(pts, lit)
        print(f"{u:6d}  {int(lit.sum()):3d}/{len(lit):3d}  {axis:7.1f}  {wrong}")
    if args.ratio:
        frames, where = {}, {}
        for f in files:
            if f.name.endswith("_bg.png"):
                continue
            u = int(re.search(r"_(\d+)\.png$", f.name).group(1))
            frames[u] = f
            if args.stock_rows:
                px, py, ox, oy, zoom = places[u]
                where[u] = ((px, py), (((px - py) * 64 - ox) / zoom, ((px + py) * 32 - oy) / zoom))
            else:
                last = [json.loads(t) for t in f.with_name(f.stem + ".log.jsonl").read_text().splitlines() if '"update"' in t][-1]
                where[u] = ((last["pos"][0], last["pos"][1]), pp)
        res = ratio_axes(frames, lambda u: where[u][1], lambda u: where[u][0])
        print("update  polygon axis(deg)  wrong  squares in the cone")
        for u in sorted(res):
            print(f"{u:6d}  {res[u][0]:7.1f}  {res[u][1]:4d}  {res[u][2]:4d}")


if __name__ == "__main__":
    main()
