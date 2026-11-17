#!/usr/bin/env python3
"""Finds map squares for the window-shutter and porch-post walks (owner report 2026-11-15: "the character walks through whatever part of a window with
shutters", "the posts that hold a porch up can be walked through") and writes the target list the `porch_*` scenarios read
(`.local/object_collision/targets_porch.json`). Nothing here is committed game data: the list is made on the machine from the install's map files and
the `tiles_dump` golden. The target format is that of `find_squares.py`.

    python3 tests/oracle/object_collision/porch_squares.py [--per-kind 3] [--cells 38:45:33:42] [--near 10690,9377]

Kinds (spec/sim/object-collision.md, "Window shutters and porch posts"):
  win_shutter_in / win_shutter_out   a window on the north or west edge of a square whose own square or edge neighbours carry a shutter (the attached
                                     sprites of `fixtures_windows_detailing_01`), walked into from the building's side and from outside
  win_plain_in / win_plain_out       the same with no shutter within one square along the wall (control)
  wall_shutter_in / wall_shutter_out a wall piece with a shutter and no window
  wall_shutter_along                 walking along the wall, from the square beside a shuttered wall piece into the square in front of it (control: free)
  post_*                             porch and railing posts that carry only `BlocksPlacement` and the tall pillar tiles without any property
"""
import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap_dump                              # noqa: E402
import find_squares                            # noqa: E402
from find_squares import (BLOCKING_FLAGS, BLOCKING_TYPES, DIRS, LANE, OUT, STANDING_PROPERTIES, Finder, load_squares, pick)   # noqa: E402

SHUTTER_PREFIX = "fixtures_windows_detailing_01_"
SHUTTER_INDICES = range(16, 36)
EDGE_FLAGS = {"N": {"collideN", "cutN", "windowN", "WindowN", "transparentN", "HoppableN"},
              "W": {"collideW", "cutW", "windowW", "WindowW", "transparentW", "HoppableW"}}
EDGE_TYPES = {"wall", "windowFN", "windowFW", "doorFrameN", "doorFrameW"}
CROSSING = {"N": {"N": "out_if_north", "S": "in_if_north"}, "W": {"W": "out_if_west", "E": "in_if_west"}}

POSTS = {
    "post_rail_thick": ("railing post, thick, cream (BlocksPlacement only)", ["fixtures_railings_01_78", "fixtures_railings_01_79"]),
    "post_rail_thin": ("railing post, thin (BlocksPlacement only)", ["fixtures_railings_01_33", "fixtures_railings_01_73"]),
    "post_stairs": ("stair post (BlocksPlacement only)", ["fixtures_stairs_01_14"]),
    "post_column_grey": ("grey column, no property", ["walls_detailing_02_0", "walls_detailing_02_1", "walls_detailing_02_2", "walls_detailing_02_3"]),
    "post_wood_big": ("wood post, BlocksPlacement only", ["carpentry_03_0", "carpentry_03_4", "carpentry_03_8", "carpentry_03_12"]),
    "post_corner_se": ("south-east corner post of a railing or wall", ["fixtures_railings_01_35", "fixtures_railings_01_75", "walls_exterior_house_01_35",
                                                                        "walls_exterior_house_02_35", "walls_exterior_wooden_01_27"]),
}


def has_shutter(squares, cell):
    return any(t.startswith(SHUTTER_PREFIX) and int(t.rsplit("_", 1)[1]) in SHUTTER_INDICES for t in squares.get(cell, ()))


def shutter_near(squares, cell, edge):
    along = (1, 0) if edge == "N" else (0, 1)
    return any(has_shutter(squares, (cell[0] + along[0] * k, cell[1] + along[1] * k)) for k in (-1, 0, 1))


class WindowFinder:
    def __init__(self, finder):
        self.f, self.squares = finder, finder.squares

    def window_edge(self, cell):
        tiles = self.squares[cell]
        for edge, words in (("N", ("windowN", "WindowN")), ("W", ("windowW", "WindowW"))):
            if any(self.f.sprite_has(t, w) for t in tiles for w in words):
                return edge
        return None

    def wall_edge(self, cell):
        tiles = self.squares[cell]
        for edge, word in (("N", "collideN"), ("W", "collideW")):
            if any(self.f.sprite_has(t, word) for t in tiles):
                return edge
        return None

    def along_clean(self, cell, edge, allow=()):
        """A square of an along-the-wall lane: floor, and nothing that blocks except what sits on the wall's own edge line."""
        tiles = self.squares.get(cell)
        if not tiles or not self.f.has_floor(tiles):
            return False
        for t in tiles:
            if t in allow:
                continue
            s = self.f.sprite(t)
            if s is None:
                continue
            flags = s.flags - EDGE_FLAGS[edge]
            if (BLOCKING_FLAGS & flags) or (s.type in BLOCKING_TYPES and s.type not in EDGE_TYPES) or (STANDING_PROPERTIES & set(s.props)):
                return False
        return True

    def enterable(self, cell, allow):
        """The square the walk would enter: a floor and nothing solid (furniture or a wall beyond is allowed: it only stops the walk later)."""
        tiles = self.squares.get(cell)
        if not tiles or not self.f.has_floor(tiles):
            return False
        return not any(("solid" in (s.flags if (s := self.f.sprite(t)) else ()) or "solidtrans" in (s.flags if (s := self.f.sprite(t)) else ())) for t in tiles if t not in allow)

    def crossing(self, kind, cell, edge):
        """The two walks across the edge of `cell`: from its own side toward the edge, and from across the edge toward the square."""
        x, y = cell
        along = (0, -1) if edge == "N" else (-1, 0)
        own_tiles = set(self.squares[cell])
        found = []
        for dname, d in DIRS.items():
            if d[0] * along[0] + d[1] * along[1] == 0:
                continue
            toward = d == along
            final = (x, y) if toward else (x + along[0], y + along[1])
            reach = (final[0] + d[0], final[1] + d[1])
            allow_final = own_tiles if final == cell else ()
            allow_reach = own_tiles if reach == cell else ()
            if not self.enterable(reach, allow_reach) or not self.f.lane_ok(final, d, allow_final):
                continue
            start = (final[0] - d[0] * find_squares.LANE, final[1] - d[1] * find_squares.LANE)
            side = "from_inside_edge_side" if toward else "from_across_edge"
            found.append({"kind": kind + ("_a" if toward else "_b"), "tile": next(t for t in self.squares[cell] if self.f.sprite_has(t, "collide" + edge)
                                                                              or self.f.sprite_has(t, "window" + edge)),
                          "target": [x, y], "dir": dname, "final": list(final), "reach": list(reach), "start": list(start), "edge": edge, "side": side})
        return found

    def along(self, kind, cell, edge):
        """Walk along the wall into the square in front of (or behind) the wall piece of `cell`, from the neighbour square along the wall."""
        x, y = cell
        found = []
        for dname, d in DIRS.items():
            if (d == (0, -1) or d == (0, 1)) != (edge == "W"):
                continue
            final = (x - d[0], y - d[1])
            reach = cell
            lane = [(final[0] - d[0] * k, final[1] - d[1] * k) for k in range(0, find_squares.LANE + 1)]
            if not all(self.along_clean(c, edge) for c in lane) or not self.along_clean(reach, edge, set(self.squares[cell])):
                continue
            start = lane[-1]
            found.append({"kind": kind, "tile": self.squares[cell][-1], "target": [x, y], "dir": dname, "final": list(final), "reach": list(reach),
                          "start": list(start), "edge": None, "side": "along"})
        return found

    def collect(self):
        found = {"win_shutter": [], "win_plain": [], "wall_shutter": [], "wall_shutter_along": []}
        for cell in self.squares:
            if not self.f.has_floor(self.squares[cell]) and not any(self.f.sprite_has(t, "collideN") or self.f.sprite_has(t, "collideW") for t in self.squares[cell]):
                continue
            wedge = self.window_edge(cell)
            if wedge:
                kind = "win_shutter" if shutter_near(self.squares, cell, wedge) else "win_plain"
                found[kind] += self.crossing(kind, cell, wedge)
                continue
            edge = self.wall_edge(cell)
            if edge and has_shutter(self.squares, cell) and not any(self.f.sprite_has(t, "door" + edge) for t in self.squares[cell]):
                found["wall_shutter"] += self.crossing("wall_shutter", cell, edge)
                found["wall_shutter_along"] += self.along("wall_shutter_along", cell, edge)
        return found


def site_targets(squares, x0, x1, y, lane):
    """The row of wall squares `x0..x1` on row `y` whose wall is on the north edge and whose outside is the row's own side (south): one walk north into every
    square's edge (`site_n`), and walks east and west along the row from one square before to each square (`site_e`, `site_w`)."""
    targets = []
    for x in range(x0, x1 + 1):
        tile = next((t for t in reversed(squares[(x, y)]) if not t.startswith(("blends", "overlay", "floors"))), squares[(x, y)][0])
        targets.append({"kind": f"site_n_{x}", "tile": tile, "target": [x, y], "dir": "N", "final": [x, y], "reach": [x, y - 1], "start": [x, y + lane], "edge": "N",
                        "side": "outside"})
        if x - lane >= x0 - 1:
            targets.append({"kind": f"site_e_{x}", "tile": tile, "target": [x, y], "dir": "E", "final": [x - 1, y], "reach": [x, y], "start": [x - 1 - lane, y],
                            "edge": None, "side": "along"})
        if x + lane <= x1 + 1:
            targets.append({"kind": f"site_w_{x}", "tile": tile, "target": [x, y], "dir": "W", "final": [x + 1, y], "reach": [x, y], "start": [x + 1 + lane, y],
                            "edge": None, "side": "along"})
    return targets


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--per-kind", type=int, default=3)
    ap.add_argument("--cells", default="38:45:33:42")
    ap.add_argument("--near", default="10690,9377")
    ap.add_argument("--lane", type=int, default=2, help="squares of clean ground before the target (find_squares uses 3)")
    ap.add_argument("--site", help="X0:X1:Y, a row of wall squares to walk at, one by one (the played house of the owner report)")
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    find_squares.LANE = args.lane
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    squares = load_squares([int(v) for v in args.cells.split(":")])
    finder = Finder(sprites, squares)
    near = tuple(float(v) for v in args.near.split(","))
    targets, report = [], {}
    for kind, found in WindowFinder(finder).collect().items():
        by_name = {}
        for c in found:
            by_name.setdefault(c["kind"], []).append(c)
        for name, items in sorted(by_name.items()):
            chosen = pick(items, args.per_kind, near)
            report[name] = (len(items), len(chosen))
            targets += chosen
    for kind, (what, names) in POSTS.items():
        found = finder.candidates(kind, names, None)
        chosen = pick(found, args.per_kind, near)
        report[kind] = (len(found), len(chosen))
        targets += chosen
    if args.site:
        x0, x1, y = (int(v) for v in args.site.split(":"))
        site = site_targets(squares, x0, x1, y, args.lane)
        report["site"] = (len(site), len(site))
        targets += site
    out = args.out or OUT / "targets_porch.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"lane": args.lane, "targets": targets}, indent=1) + "\n")
    for kind, (candidates, chosen) in sorted(report.items()):
        print(f"{kind:26s} candidates {candidates:5d} chosen {chosen}")
    print(f"{len(targets)} targets -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
