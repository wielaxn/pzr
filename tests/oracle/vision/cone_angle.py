#!/usr/bin/env python3
"""The cone's half angle of a scene read from the game's flags (spec/render/vision.md V15, V16).

    python3 tests/oracle/vision/cone_angle.py RUN [--scenes NAME ...]

Over the squares that are could-see and farther than 3.7 squares from the player (outside the near circle), the half angle is bracketed by the
largest angle (from the facing, at the square's centre) of a can-see square and the smallest angle of a could-see square that is not can-see.
The cone value is twice (half angle minus 2.7 degrees).  A scene with no could-see square outside the circle prints nothing useful.
"""
import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_vision  # noqa: E402
import model  # noqa: E402

FAR = 3.7


def bracket(grid, player, facing):
    fx, fy = check_vision.FACING[facing]
    seen_max, unseen_min = 0.0, 180.0
    n_seen = n_unseen = 0
    for s in grid.sq.values():
        if not s.exists or s.z != int(player[3]) or not s.flags & 6:
            continue
        dx, dy = s.x + 0.5 - player[1], s.y + 0.5 - player[2]
        dist = math.hypot(dx, dy)
        if dist < FAR:
            continue
        angle = math.degrees(math.acos(max(-1.0, min(1.0, (dx * fx + dy * fy) / dist))))
        if s.flags & 2:
            seen_max, n_seen = max(seen_max, angle), n_seen + 1
        else:
            unseen_min, n_unseen = min(unseen_min, angle), n_unseen + 1
    return seen_max, unseen_min, n_seen, n_unseen


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--scenes", nargs="*")
    args = ap.parse_args()
    sprites = model.load_sprites()
    print(f"{'scene':<28}{'seen max':>9}{'unseen min':>11}{'half':>7}{'value':>8}{'seen':>6}{'unseen':>7}")
    for run, name, d, facing, player in check_vision.golden_scenes([args.run], args.scenes):
        grid = model.Grid(d, sprites)
        lo, hi, ns, nu = bracket(grid, player, facing)
        half = (lo + hi) / 2
        print(f"{name:<28}{lo:>9.2f}{hi:>11.2f}{half:>7.2f}{2 * (half - check_vision.CONE_HALF_ANGLE_OFFSET):>8.1f}{ns:>6}{nu:>7}")


if __name__ == "__main__":
    main()
