#!/usr/bin/env python3
"""Per opening kind: how many room squares behind it the game sees and how the reference model agrees (scenes r_vis_doors_near / _far).

    python3 tests/oracle/vision/doors_report.py RUN

For each phase, the squares inside the room (north of the south wall) are given to the opening their line from the player crosses the wall row at
(the scene file `note` lists the kind in each of the five slots).  Prints, per kind: squares attributed, game could-see, model could-see, differences.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_vision  # noqa: E402
import model  # noqa: E402

SCENE_DIR = model.ROOT / "tools" / "oracle" / "screen_scenes"
ROOM_W, ROOM_D, SLOTS = 11, 6, (1, 3, 5, 7, 9)


def main():
    run = sys.argv[1]
    sprites = model.load_sprites()
    stats = defaultdict(lambda: [0, 0, 0, 0, 0])
    for r, name, d, facing, player in check_vision.golden_scenes([run], None):
        base, _, phase = name.partition("__")
        if not base.startswith("r_vis_doors"):
            continue
        scene = json.loads((SCENE_DIR / f"{base}.json").read_text())
        ph = next(p for p in scene["phases"] if p["name"] == phase)
        kinds = ph["note"].split(",")
        distance = 2 if base.endswith("near") else 6
        px, py = int(player[1] // 1), int(player[2] // 1)
        x0, wall_y = px - ROOM_W // 2, py - distance
        grid = model.Grid(d, sprites)
        mine = model.could_see_set(grid, px, py, 0, "corner_low")
        for s in grid.sq.values():
            if not s.exists or s.z != 0 or not (x0 <= s.x < x0 + ROOM_W and wall_y - ROOM_D <= s.y < wall_y):
                continue
            # x where the line from the player's centre to the square's centre crosses the wall row's middle (y = wall_y + 0.5)
            t = (py + 0.5 - (wall_y + 0.5)) / (py + 0.5 - (s.y + 0.5))
            xc = px + 0.5 + t * (s.x + 0.5 - px - 0.5)
            slot = min(range(5), key=lambda i: abs(xc - (x0 + SLOTS[i] + 0.5)))
            if abs(xc - (x0 + SLOTS[slot] + 0.5)) > 1.0:
                continue
            key = (base[-4:], kinds[slot])
            g, m = bool(s.flags & 6), (s.x, s.y, s.z) in mine
            st = stats[key]
            st[0] += 1
            st[1] += g
            st[2] += m
            st[3] += (m and not g)
            st[4] += (g and not m)
    print(f"{'distance':<9}{'opening':<24}{'squares':>8}{'game sees':>10}{'model sees':>11}{'model only':>11}{'game only':>10}")
    for (dist, kind), st in sorted(stats.items()):
        print(f"{dist:<9}{kind:<24}{st[0]:>8}{st[1]:>10}{st[2]:>11}{st[3]:>11}{st[4]:>10}")


if __name__ == "__main__":
    main()
