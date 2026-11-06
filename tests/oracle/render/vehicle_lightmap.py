#!/usr/bin/env python3
"""Vehicle lights (spec/render/lighting.md Li25) from the `lightmap` rows of a run of vehicle_lights.lua.

    python3 tests/oracle/render/vehicle_lightmap.py RUN_DIR [--tag SUBSTRING] [--map TAG]

Per state: the number of squares with light, the unread squares (outside the picture), the brightest square, and the lit squares in the vehicle's frame (`ahead` along its forward
vector, `right` to its right-hand side); `--map TAG` prints the red byte of each lit square in that frame (rows = ahead, nearest the car at the bottom).
"""
import argparse
import json
import math
from pathlib import Path


def rows(run_dir):
    for line in open(Path(run_dir) / "mod_output.jsonl"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("ev") == "lightmap":
            yield d


def cells(d):
    """{(ahead, right): (r, g, b)} for the lit squares, measured from the vehicle's position along its forward vector (map x east, map y south)."""
    fx, fy = d["fx"], d["fy"]
    norm = math.hypot(fx, fy) or 1.0
    fx, fy = fx / norm, fy / norm
    out = {}
    for item in filter(None, d["squares"].split(";")):
        x, y, r, g, b = (int(v) for v in item.split(","))
        dx, dy = x + 0.5 - d["vx"], y + 0.5 - d["vy"]
        out[(round(dx * fx + dy * fy), round(-dx * fy + dy * fx))] = (r, g, b)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_dir")
    ap.add_argument("--tag", default="")
    ap.add_argument("--map")
    args = ap.parse_args()
    for d in rows(args.run_dir):
        if args.tag not in d["tag"]:
            continue
        c = cells(d)
        if args.map and d["tag"] != args.map:
            continue
        ahead = [k[0] for k in c]
        print(f"{d['tag']:<34} head {d['head']!s:<5} speed {d['speed']:5.1f} lit {d['n']:4d} unread {d.get('unread', 0):4d} max {max([v[0] for v in c.values()] + [0]):3d} "
              f"ahead {min(ahead, default=0):3d}..{max(ahead, default=0):3d} heading ({d['fx']:.2f},{d['fy']:.2f})")
        if args.map:
            lo, hi = min(k[1] for k in c), max(k[1] for k in c)
            for a in range(max(ahead), min(ahead) - 1, -1):
                print(f"{a:4d} " + "".join(f"{c.get((a, s), (0,))[0]:4d}" for s in range(lo, hi + 1)))
            print("     " + "".join(f"{s:4d}" for s in range(lo, hi + 1)))


if __name__ == "__main__":
    main()
