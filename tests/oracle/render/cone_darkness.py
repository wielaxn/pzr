#!/usr/bin/env python3
"""The cone's darkness term against the climate state, one row per phase of a golden screen run (spec/render/lighting.md Li22, vision.md V16, V27).

    python3 tests/oracle/render/cone_darkness.py RUN [--scene PREFIX] [--csv]

Per phase: the climate numbers the client held (ambient, night strength, daylight strength, global intensity), the exterior colour with its alpha, the ground light of the
player's square (bytes), the cone's half angle read from the can-see flags (tests/oracle/vision/cone_angle.py) and the cone value and darkness term L = (144 - value) / 126
from the law of vision.md V27 (cos half = 1.0688 - value / 180).  `rows(run)` gives the same as dictionaries for other scripts.
"""
import argparse
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "vision"))
import check_vision  # noqa: E402
import cone_angle  # noqa: E402
import model  # noqa: E402
from common import Run  # noqa: E402

COS_OFFSET, COS_SLOPE = 1.0688, 1 / 180
START_VALUE, DARKNESS_SPAN = 144.0, 126.0


def value_from_half(half_degrees):
    return (COS_OFFSET - math.cos(math.radians(half_degrees))) / COS_SLOPE


def rows(run_id, prefix=""):
    run = Run(run_id)
    sprites = model.load_sprites()
    out = []
    for _, name, d, facing, player in check_vision.golden_scenes([run_id], None):
        if not name.startswith(prefix) or name not in run.sidecars:
            continue
        side = run.sidecars[name]
        if not side.get("projection"):          # a phase whose frames were not logged (the runner marks the run invalid)
            continue
        cam = side["projection"]["camera"]
        grid = model.Grid(d, sprites)
        lo, hi, n_seen, n_unseen = cone_angle.bracket(grid, player, facing)
        half = (lo + hi) / 2
        value = value_from_half(half)
        squares = {(s[0], s[1]): s for s in side["visibility"]["squares"] if s[2] == int(player[3])}      # the player's level only (a listing of two levels repeats x, y)
        ground = squares.get((int(player[1]), int(player[2])))
        ext = cam["colours"]["globalColour"]["ext"]
        out.append(dict(name=name, ambient=cam["ambient"], night=cam["night"], daylight=cam["daylight"], glob=cam["globalLight"], colour=ext[:3], alpha=ext[3],
                        ground=[round(c * 255) for c in ground[4:7]] if ground else None, half=half, bracket=(lo, hi), value=value, term=(START_VALUE - value) / DARKNESS_SPAN,
                        seen=n_seen, unseen=n_unseen))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--scene", default="")
    ap.add_argument("--csv", action="store_true")
    args = ap.parse_args()
    for r in rows(args.run, args.scene):
        c = "/".join(f"{v:.2f}" for v in r["colour"])
        g = "/".join(str(v) for v in r["ground"]) if r["ground"] else "-"
        if args.csv:
            print(",".join(str(x) for x in (r["name"], r["ambient"], r["night"], r["daylight"], r["glob"], c, r["alpha"], g, f"{r['half']:.2f}", f"{r['value']:.1f}", f"{r['term']:.3f}")))
        else:
            print(f"{r['name']:<40} a {r['ambient']:.3f} n {r['night']:.2f} d {r['daylight']:.2f} i {r['glob']:.2f} col {c} al {r['alpha']:.2f} ground {g:<11} "
                  f"half {r['half']:6.2f} v {r['value']:6.1f} L {r['term']:.3f}")


if __name__ == "__main__":
    main()
