#!/usr/bin/env python3
"""The smoothed darkness as a time series (spec/render/vision.md V16c) from the `trace` lines of a run of scene r_lt_cad.

    python3 tests/oracle/render/cone_cadence.py RUN [--scene r_lt_cad]

Each trace line holds the light and flags of the 25 by 25 squares round the player.  From the can-see flags the cone's half angle is bracketed as in cone_angle.py and turned into the
darkness reading (cone_darkness.value_from_half); the ground light of the player's square is printed beside it, with the frame, so the frames between a change of the stored light
and the move of the reading can be counted.
"""
import argparse
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cone_darkness as cd  # noqa: E402

FACING = {"N": (0, -1), "E": (1, 0), "S": (0, 1), "W": (-1, 0)}
FAR = 3.7


def bracket(rows, px, py, facing):
    fx, fy = FACING[facing]
    seen_max, unseen_min = 0.0, 180.0
    for x, y, z, flags, r, g, b in rows:
        if not flags & 6:
            continue
        dx, dy = x + 0.5 - px, y + 0.5 - py
        dist = math.hypot(dx, dy)
        if dist < FAR:
            continue
        angle = math.degrees(math.acos(max(-1.0, min(1.0, (dx * fx + dy * fy) / dist))))
        if flags & 2:
            seen_max = max(seen_max, angle)
        else:
            unseen_min = min(unseen_min, angle)
    return seen_max, unseen_min


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--scene", default="r_lt_cad")
    ap.add_argument("--player", default="10652.5,9311.5")
    ap.add_argument("--facing", default="N")
    args = ap.parse_args()
    px, py = (float(v) for v in args.player.split(","))
    for line in open(cd.model.GOLDEN / args.run / "mod_output.jsonl"):
        if '"kind": "trace"' not in line and '"kind":"trace"' not in line:
            continue
        d = json.loads(line)
        if d.get("scene") != args.scene:
            continue
        rows = [q[:7] for q in d["sq"] if q[3] is not None]
        lo, hi = bracket(rows, px, py, args.facing)
        own = next((q for q in rows if q[0] == int(px) and q[1] == int(py)), None)
        reading = (cd.START_VALUE - cd.value_from_half((lo + hi) / 2)) / cd.DARKNESS_SPAN
        print(f"frame {d['frame']:7d} n {d['n']:5d} ground {own[4] * 255 if own and own[4] >= 0 else -1:6.1f} half {lo:6.2f}..{hi:6.2f} reading {reading:+.3f}")


if __name__ == "__main__":
    main()
