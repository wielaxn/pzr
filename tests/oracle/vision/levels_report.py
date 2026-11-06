#!/usr/bin/env python3
"""Levels (spec/render/vision.md V24): the flags of every level in the listing of the r_vis_levels_* scenes, and how the flags of a level relate to the column below.

    python3 tests/oracle/vision/levels_report.py RUN

Per scene and level: squares that exist, could-see, can-see, seen.  Then for the levels other than the player's: the squares that exist, of which the share that is
could-see when the player's-level square of the same column is could-see, and when it is not (a model "a square above or below is seen when its column is" would be 1.0 and 0.0).
"""
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_vision  # noqa: E402
import model  # noqa: E402


def main():
    run = sys.argv[1]
    sprites = model.load_sprites()
    for r, name, d, facing, player in check_vision.golden_scenes([run], None):
        if not name.startswith("r_vis_levels"):
            continue
        grid = model.Grid(d, sprites)
        pz = int(player[3])
        per = Counter()
        col = Counter()
        for s in grid.sq.values():
            if not s.exists:
                continue
            per[(s.z, "exist")] += 1
            per[(s.z, "could")] += bool(s.flags & 6)
            per[(s.z, "can")] += bool(s.flags & 2)
            per[(s.z, "seen")] += bool(s.flags & 8)
            if s.z != pz:
                base = grid.sq.get((s.x, s.y, pz))
                if base is not None and base.exists:
                    col[(s.z, bool(base.flags & 6), bool(s.flags & 6))] += 1
        print(f"{name}: player level {pz} at {player[1]:.1f},{player[2]:.1f}")
        for z in range(4):
            print(f"  level {z}: exist {per[(z, 'exist')]:4d} could {per[(z, 'could')]:4d} can {per[(z, 'can')]:4d} seen {per[(z, 'seen')]:4d}")
        for z in range(4):
            if z == pz:
                continue
            a, b = col[(z, True, True)], col[(z, True, False)]
            c, e = col[(z, False, True)], col[(z, False, False)]
            if a + b + c + e:
                print(f"  level {z} vs column on level {pz}: column could: {a} of {a + b} could; column not could: {c} of {c + e} could")


if __name__ == "__main__":
    main()
