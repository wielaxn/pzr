#!/usr/bin/env python3
"""Finds map squares of the start map that hold one object of each kind in `kinds.py`, with a clean walking lane to it, and writes the target list
the object-collision scenarios read (`.local/object_collision/targets.json`). Nothing here is committed game data: the list is made on the machine
from the install's map files and the `tiles_dump` golden.

    python3 tests/oracle/object_collision/find_squares.py [--per-kind 2] [--cells 40:43:35:40] [--near 10690,9377]

A target is a square T, the walking direction d (E, W, S or N), the final square F (the last square the player can stand in when the object stops
it) and the next square R = F + d (the one it would enter if the object let it through). The player starts at the centre of the square F - LANE * d
and walks along d. For a piece that fills its square, R is T. For a fence piece on the north (west) edge of T the edge lies between T and the square
north (west) of T: the walk comes from the south (east) with F = T, or from the north (west) with F = that other square. A lane is clean when each of
its squares exists, has a floor and holds no object that could stop, slow or hop the player (solid, solidtrans, a collide or hop edge, a tree, a door,
a window, a bush). The square T may hold other objects only when none of them blocks, so the verdict is the target object's.
Python 3.11+, standard library only; the map reader is tools/oracle/pzmap.py.
"""
import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap                      # noqa: E402
import pzmap_dump                 # noqa: E402
from kinds import KINDS, KINDS_B   # noqa: E402

LANE = 3
OUT = ROOT / ".local" / "object_collision"
DIRS = {"E": (1, 0), "W": (-1, 0), "S": (0, 1), "N": (0, -1)}
BLOCKING_FLAGS = {"solid", "solidtrans", "collideN", "collideW", "WindowN", "WindowW", "windowN", "windowW", "doorN", "doorW", "water",
                  "climbSheetN", "climbSheetW", "HoppableN", "HoppableW", "TallHoppableN", "TallHoppableW", "cutN", "cutW"}
BLOCKING_TYPES = {"tree", "wall", "doorN", "doorW", "windowN", "windowW", "stairsTW", "stairsTN", "stairsMW", "stairsMN", "stairsBW", "stairsBN"}
STANDING_PROPERTIES = {"BlocksPlacement", "IsMoveAble", "container", "CustomName"}      # a lane object that is a thing of its own, not ground


def load_squares(cells):
    x0, x1, y0, y1 = cells
    folder = pzmap.MapFolder(pzmap.install_media() / "maps" / "Muldraugh, KY")
    squares = {}
    for cx in range(x0, x1 + 1):
        for cy in range(y0, y1 + 1):
            if (cx, cy) not in folder.cell_set:
                continue
            header, data = folder.header(cx, cy), folder.pack(cx, cy)
            for chx in range(pzmap.CELL_CHUNKS):
                for chy in range(pzmap.CELL_CHUNKS):
                    found, _, _ = pzmap.read_chunk(data, header, chx, chy)
                    for (x, y, z), tiles in found.items():
                        if z == 0:
                            squares[(cx * 256 + chx * 8 + x, cy * 256 + chy * 8 + y)] = tiles
    return squares


class Finder:
    def __init__(self, sprites, squares):
        self.sprites, self.squares = sprites, squares

    def sprite(self, name):
        return self.sprites.by_name.get(name) if hasattr(self.sprites, "by_name") else self.sprites.get(name)

    def blocks(self, name):
        s = self.sprite(name)
        if s is None:
            return False
        return bool(BLOCKING_FLAGS & s.flags) or s.type in BLOCKING_TYPES or bool(STANDING_PROPERTIES & set(s.props))

    def has_floor(self, tiles):
        return any((s := self.sprite(t)) is not None and "solidfloor" in s.flags for t in tiles)

    def clean(self, cell, allow=()):
        tiles = self.squares.get(cell)
        if not tiles or not self.has_floor(tiles):
            return False
        return not any(self.blocks(t) for t in tiles if t not in allow)

    def sprite_has(self, name, word):
        s = self.sprite(name)
        return s is not None and any(word.lower() in f.lower() for f in s.flags)

    def lane_ok(self, final, d, allow_final):
        for k in range(0, LANE + 1):
            cell = (final[0] - d[0] * k, final[1] - d[1] * k)
            if not self.clean(cell, allow_final if k == 0 else ()):
                return False
        return True

    def flags_of(self, cell):
        flags = set()
        for t in self.squares.get(cell, ()):
            s = self.sprite(t)
            if s is not None:
                flags |= s.flags
        return flags

    def case_holds(self, case, cell):
        """The neighbour case of the see-through-solid exception (OB2) for the square `cell`: where the hoppable piece or the window is."""
        x, y = cell
        hop, win_n, win_w = {"HoppableN", "HoppableW"}, {"windowN", "WindowN"}, {"windowW", "WindowW"}
        own, south, east = self.flags_of(cell), self.flags_of((x, y + 1)), self.flags_of((x + 1, y))
        own_hop, south_hop, east_hop = bool(hop & own), bool(hop & south), bool(hop & east)
        own_win = bool((win_n | win_w) & own)
        south_win, east_win = bool(win_n & south), bool(win_w & east)
        anything = own_hop or south_hop or east_hop or own_win or south_win or east_win
        return {"plain": not anything,
                "south_hop": south_hop and not (own_hop or east_hop or own_win or south_win or east_win),
                "east_hop": east_hop and not (own_hop or south_hop or own_win or south_win or east_win),
                "own_hop": own_hop and not (south_hop or east_hop or own_win or south_win or east_win),
                "own_window": own_win and not (own_hop or south_hop or east_hop or south_win or east_win),
                "south_window": south_win and not (own_hop or south_hop or east_hop or own_win or east_win),
                "east_window": east_win and not (own_hop or south_hop or east_hop or own_win or south_win)}[case]

    def candidates(self, kind, names, edge, case=None):
        names = set(names)
        found = []
        for (x, y), tiles in self.squares.items():
            held = [t for t in tiles if t in names]
            if len(held) != 1 or not self.has_floor(tiles):
                continue
            if case is None:
                if any(self.blocks(t) for t in tiles if t not in names):
                    continue
            else:
                if not self.case_holds(case, (x, y)):
                    continue
                if any(self.blocks(t) for t in tiles if t not in names and not self.sprite_has(t, "Hoppable") and not self.sprite_has(t, "window")):
                    continue
            for dname, d in DIRS.items():
                if edge in ("N", "W"):
                    along = (0, -1) if edge == "N" else (-1, 0)
                    if d[0] * along[0] + d[1] * along[1] == 0:
                        continue
                    if d == along:                 # walking toward the edge from T's own side: F = T, R = the square across the edge
                        final = (x, y)
                    else:                          # walking toward the edge from across it: F = the square across the edge, R = T
                        final = (x + along[0], y + along[1])
                    allow_final = names if final == (x, y) else ()
                    reach = (final[0] + d[0], final[1] + d[1])
                    if not self.clean(reach, names if reach == (x, y) else ()) or not self.lane_ok(final, d, allow_final):
                        continue
                else:
                    final = (x - d[0], y - d[1])
                    reach = (x, y)
                    if not self.lane_ok(final, d, ()):
                        continue
                start = (final[0] - d[0] * LANE, final[1] - d[1] * LANE)
                found.append({"kind": kind, "tile": held[0], "target": [x, y], "dir": dname, "final": list(final), "reach": list(reach),
                              "start": list(start), "edge": edge})
        return found


def pick(found, per_kind, near):
    """Up to per_kind targets, different tiles first, then different directions, nearest to `near` first."""
    found = sorted(found, key=lambda c: math.dist(c["target"], near))
    chosen, tiles_used, dirs_used = [], set(), set()
    for c in found:
        if len(chosen) >= per_kind:
            break
        if c["tile"] in tiles_used and len(tiles_used) < len({f["tile"] for f in found}):
            continue
        chosen.append(c)
        tiles_used.add(c["tile"])
        dirs_used.add(c["dir"])
    for c in found:
        if len(chosen) >= per_kind:
            break
        if c not in chosen and c["dir"] not in dirs_used:
            chosen.append(c)
            dirs_used.add(c["dir"])
    return chosen


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--per-kind", type=int, default=2)
    ap.add_argument("--cells", default="40:43:35:40")
    ap.add_argument("--near", default="10690,9377")
    ap.add_argument("--batch", default="a", choices=["a", "b"], help="a: the first kinds (kinds.KINDS), b: trees and the see-through exception (kinds.KINDS_B)")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    squares = load_squares([int(v) for v in args.cells.split(":")])
    finder = Finder(sprites, squares)
    near = tuple(float(v) for v in args.near.split(","))
    targets, report = [], {}
    kinds = KINDS if args.batch == "a" else KINDS_B
    out = args.out or OUT / ("targets.json" if args.batch == "a" else "targets_b.json")
    for kind, spec in kinds.items():
        what, names, edge, case = (*spec, None) if len(spec) == 3 else spec
        if names in ("SOLIDTRANS", "SOLID"):
            flag = "solidtrans" if names == "SOLIDTRANS" else "solid"
            used = {t for tiles in squares.values() for t in tiles}
            names = [n for n in used if (sp := finder.sprite(n)) is not None and flag in sp.flags and (flag == "solidtrans" or "solidtrans" not in sp.flags)
                     and sp.type == "MAX" and not ({"windowN", "windowW", "WindowN", "WindowW"} & sp.flags)]
        missing = [n for n in names if finder.sprite(n) is None]
        found = finder.candidates(kind, names, edge, case)
        chosen = pick(found, args.per_kind, near)
        report[kind] = {"candidates": len(found), "chosen": len(chosen), "missing_sprites": missing}
        targets += chosen
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"lane": LANE, "targets": targets}, indent=1) + "\n")
    for kind, row in report.items():
        print(f"{kind:22s} candidates {row['candidates']:5d} chosen {row['chosen']} {('missing ' + ','.join(row['missing_sprites'])) if row['missing_sprites'] else ''}")
    print(f"{len(targets)} targets -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
