#!/usr/bin/env python3
"""Headlight beam of a vehicle (spec/render/lighting.md Li25): the squares the headlights light (head state against the lights-off state of the same run), in the vehicle's frame.

    python3 tests/oracle/render/vehicle_fit.py RUN_DIR TAG [--map] [--model]

Squares that the lights-off state already lights (street lamps) are left out; the rest read the beam alone (the ground is black).  `--map` prints the red byte on a grid
(rows: squares ahead, columns: to the right), `--model` fits the cone-light law of model_light.held_light_strength on the beam's apex position.
"""
import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import vehicle_lightmap as V  # noqa: E402


def parse(d):
    out = {}
    for item in filter(None, d["squares"].split(";")):
        x, y, r, g, b = (int(v) for v in item.split(","))
        out[(x, y)] = (r, g, b)
    return out


def beam(rows, head_tag, off_tag):
    h, o = rows[head_tag], rows[off_tag]
    off = parse(o)
    fx, fy = h["fx"], h["fy"]
    n = math.hypot(fx, fy)
    fx, fy = fx / n, fy / n
    cells = {}
    for (x, y), v in parse(h).items():
        if v[0] > off.get((x, y), (0, 0, 0))[0]:      # brighter than the lights-off state: the beam is the larger of the two
            dx, dy = x + 0.5 - h["vx"], y + 0.5 - h["vy"]
            cells[(dx * fx + dy * fy, dx * -fy + dy * fx)] = v          # (ahead, right) in squares from the vehicle's position
    return cells


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_dir")
    ap.add_argument("tag")
    ap.add_argument("--map", action="store_true")
    args = ap.parse_args()
    rows = {d["tag"]: d for d in V.rows(args.run_dir)}
    cells = beam(rows, "head_" + args.tag, "off_" + args.tag)
    print(len(cells), "squares lit by the headlights only")
    if args.map:
        grid = {(round(a), round(s)): v[0] for (a, s), v in cells.items()}
        lo, hi = min(k[1] for k in grid), max(k[1] for k in grid)
        for a in range(max(k[0] for k in grid), min(k[0] for k in grid) - 1, -1):
            print(f"{a:4d} " + "".join(f"{grid.get((a, s), 0):4d}" for s in range(lo, hi + 1)))
        print("     " + "".join(f"{s:4d}" for s in range(lo, hi + 1)))


if __name__ == "__main__":
    main()
