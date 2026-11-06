#!/usr/bin/env python3
"""The light of a held light item over a black ground (spec/render/lighting.md Li18), read from the per-square listing of a golden screen run.

    python3 tests/oracle/render/torch_lobe.py RUN [--prefix r_lt_tl__] [--axis] [--map SHOT]

Scenes `r_lt_tl*` (tools/oracle/screen_scenes/make_light_scenes.py): the exterior colour is black, so the ground reads 0 and a square's light is the item's alone.  The player stands
at (10652, 9311) facing east; offsets are (ahead, to the right-hand side of the picture = south).  `lobe(run, shot)` returns {(ahead, side): (r, g, b)} in bytes for the squares with light.
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import light_reader as L  # noqa: E402

PLAYER = (10652, 9311)


def lobe(run, shot, player=PLAYER):
    sq = L.squares(run, shot)
    out = {}
    for i in range(len(sq.x)):
        c = sq.rgb[i]
        if c[0] >= 0 and (c > 0).any():
            out[(int(sq.x[i] - player[0]), int(sq.y[i] - player[1]))] = tuple(int(v) for v in (c * 255).round())
    return out


def axis_profile(cells, side=0, limit=30):
    return [cells.get((a, side), (0, 0, 0)) for a in range(0, limit)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--prefix", default="r_lt_tl__")
    ap.add_argument("--axis", action="store_true")
    ap.add_argument("--map")
    args = ap.parse_args()
    run = L.open_run(args.run)
    if args.map:
        cells = lobe(run, args.map)
        reach = max([abs(k[0]) for k in cells] + [abs(k[1]) for k in cells] + [1])
        for side in range(-reach, reach + 1):
            print(f"{side:4d} " + "".join(f"{cells.get((a, side), (0, 0, 0))[0]:4d}" for a in range(-3, reach + 1)))
        return
    for shot in sorted(run.sidecars):
        if not shot.startswith(args.prefix):
            continue
        cells = lobe(run, shot)
        far = max([k[0] for k in cells] + [0])
        print(f"{shot[len(args.prefix):]:<26} squares {len(cells):4d}  farthest ahead {far:3d}  peak {max([c[0] for c in cells.values()] + [0]):3d}", end="")
        if args.axis:
            print("  axis r:", " ".join(str(c[0]) for c in axis_profile(cells)[:28]))
        else:
            print()


if __name__ == "__main__":
    main()
