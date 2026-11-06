#!/usr/bin/env python3
"""Boundary-rule comparison on the isolated-obstacle scenes (spec/render/vision.md V13, V23): per scene family, how many squares each line variant
of model.py gets wrong against the game's could-see flags, over the squares of the 29 by 29 box.

    python3 tests/oracle/vision/diag_report.py RUN [--prefix r_vis_diag] [--variants a b ...] [--show-phase NAME]
"""
import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_vision  # noqa: E402
import model  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--prefix", default="r_vis_diag")
    ap.add_argument("--variants", nargs="*", default=list(model.VARIANTS))
    ap.add_argument("--show-phase")
    args = ap.parse_args()
    sprites = model.load_sprites()
    fam = {}
    for run, name, d, facing, player in check_vision.golden_scenes([args.run], None):
        if not name.startswith(args.prefix):
            continue
        z = int(player[3])
        grid = model.Grid(d, sprites)
        universe = {(s.x, s.y, s.z) for s in grid.sq.values() if s.exists and s.z == z}
        game = {k for k in universe if grid.sq[k].flags & 6}
        family = name.split("__")[0]
        row = fam.setdefault(family, {"phases": 0, "squares": 0, "game": 0, **{v: [0, 0] for v in args.variants}})
        row["phases"] += 1
        row["squares"] += len(universe)
        row["game"] += len(game)
        for v in args.variants:
            mine = model.could_see_set(grid, int(player[1] // 1), int(player[2] // 1), z, v)
            row[v][0] += len(mine - game)
            row[v][1] += len(game - mine)
            if args.show_phase == name:
                print(v, "ours only", sorted(mine - game), "game only", sorted(game - mine))
    print(f"{'family':<16}{'phases':>7}{'squares':>9}{'could':>8}  " + "  ".join(f"{v:>14}" for v in args.variants))
    for family, row in sorted(fam.items()):
        cells = "  ".join(f"{row[v][0]:>6}+{row[v][1]:<7}" for v in args.variants)
        print(f"{family:<16}{row['phases']:>7}{row['squares']:>9}{row['game']:>8}  {cells}")
    print("(cells: squares only the model has + squares only the game has)")


if __name__ == "__main__":
    main()
