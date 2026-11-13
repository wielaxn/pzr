#!/usr/bin/env python3
"""Finds map squares of the start map that hold one piece of furniture (a tile with `IsMoveAble`, `container` or a `CustomName`, see
`furniture_families.py`) with a clean walking lane to it, and writes the target list of the `furn_*` scenarios
(`.local/object_collision/targets_furn.json`, the format of `find_squares.py`).

    python3 tests/oracle/object_collision/furniture_squares.py [--per-kind 2] [--cells 40:43:35:40] [--near 10690,9377] [--list]

A furniture kind is a (name, container, collision flags, height class) signature, `kind_name()`. The walk is the one of `find_squares.py`: the player starts at the
middle of the square LANE squares before the last free square F and walks along d into the target T (here the walk always enters T, from any side). A wall piece
or a window frame on T is allowed when it is not on the edge the walk crosses (a fridge against the north wall is entered from the east, west or south).
Python 3.11+, standard library only; the map reader is tools/oracle/pzmap.py.
"""
import argparse
import collections
import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap_dump                              # noqa: E402
import find_squares as fs                       # noqa: E402
from find_squares import STANDING_PROPERTIES   # noqa: E402
import furniture_families as ff                 # noqa: E402

OUT = ROOT / ".local" / "object_collision" / "targets_furn.json"
CROSS_EDGE = {"E": ("collideW", (0, 0)), "S": ("collideN", (0, 0)), "W": ("collideW", (1, 0)), "N": ("collideN", (0, 1))}   # flag and square that hold the crossed edge
OTHER_STOPS = {"solid", "solidtrans", "windowN", "windowW", "WindowN", "WindowW", "doorN", "doorW", "HoppableN", "HoppableW", "TallHoppableN",
               "TallHoppableW", "water", "climbSheetN", "climbSheetW"}


OUTDOOR_KINDS = {"stack", "barbecue", "slide", "playcastle", "trough", "dumpster", "crate", "barrel", "stump", "bench", "burnbarrel", "metaldrum", "house", "composter",
                 "raincollectorb", "swingset", "gravestone", "canopy", "cookingpit", "brazier", "picknictable", "round", "block", "signal", "sign", "lights", "usa", "flag",
                 "cross", "hamsterwheel", "contraption", "handtruck", "propanetank", "recyclebin", "roundbin", "pallet", "generator", "bunting", "walllight", "lamp"}


def slug(text):
    return re.sub(r"[^a-z0-9]+", "", text.lower())[:14]


def kind_name(rec):
    flags = "".join({"solid": "S", "solidtrans": "T", "collideN": "n", "collideW": "w"}[f] for f in rec["flags"]) or "x"
    height = "H" if rec["high"] else "L" if rec["low"] else ""
    return f"{slug(rec['custom'] or rec['container'] or 'piece')}_{slug(rec['container']) or 'nocont'}_{flags}{height}"


class FurnitureFinder(fs.Finder):
    def __init__(self, sprites, squares, pieces):
        super().__init__(sprites, squares)
        self.pieces = pieces

    def own_other_tiles_ok(self, cell, target_tile, d):
        """The other objects of the target square stop nothing and do not collide on the edge the walk crosses."""
        edge_flag, holder = CROSS_EDGE[d]
        for t in self.squares.get(cell, ()):
            if t == target_tile:
                continue
            s = self.sprite(t)
            if s is None:
                continue
            if s.type in ("tree", "stairsTW", "stairsTN", "stairsMW", "stairsMN", "stairsBW", "stairsBN") or s.flags & OTHER_STOPS:
                return False
        return True

    def crossed_edge_free(self, cell, d):
        """The edge the walk crosses to enter `cell` carries no collide flag of any object of the square that holds it."""
        edge_flag, holder = CROSS_EDGE[d]
        square = (cell[0] + holder[0], cell[1] + holder[1])
        return all(edge_flag not in (self.sprite(t).flags if self.sprite(t) else ()) for t in self.squares.get(square, ()))

    def lane_square_ok(self, cell):
        """A square the player stands on or crosses: a floor, and no object that stops, slows or hops (walls on the edges the walk does not cross are fine)."""
        tiles = self.squares.get(cell)
        if not tiles or not self.has_floor(tiles):
            return False
        for t in tiles:
            s = self.sprite(t)
            if s is None or "solidfloor" in s.flags:
                continue
            if s.type in ("tree", "stairsTW", "stairsTN", "stairsMW", "stairsMN", "stairsBW", "stairsBN") or s.flags & OTHER_STOPS:
                return False
            if STANDING_PROPERTIES & set(s.props) and not s.flags & {"WallOverlay", "FloorOverlay", "attachedN", "attachedW"}:
                return False
        return True

    def edge_lane_ok(self, final, dname):
        """Every square from the start to F is clean and no collide flag lies on the edges between them or on the edge from F into the target."""
        d = fs.DIRS[dname]
        for k in range(0, fs.LANE + 1):
            cell = (final[0] - d[0] * k, final[1] - d[1] * k)
            if not self.lane_square_ok(cell) or not self.crossed_edge_free(cell, dname):
                return False
        return True

    def expected_walk(self, cell):
        """What OB1 and OB2 say about walking into `cell`, from the joined flags of its objects: block, free, or pass (a see-through-solid square with the OB2 exception)."""
        flags = self.flags_of(cell)
        if "solid" in flags:
            return "block"
        if "solidtrans" not in flags:
            return "free"
        return "block" if self.case_holds("plain", cell) else "pass"

    def candidates_of(self):
        found = []
        for (x, y), tiles in self.squares.items():
            held = [t for t in tiles if t in self.pieces]
            if len(held) != 1 or not self.has_floor(tiles):
                continue
            rec = self.pieces[held[0]]
            for dname, d in fs.DIRS.items():
                final = (x - d[0], y - d[1])
                if not self.own_other_tiles_ok((x, y), held[0], dname) or not self.crossed_edge_free((x, y), dname) or not self.edge_lane_ok(final, dname):
                    continue
                start = (final[0] - d[0] * fs.LANE, final[1] - d[1] * fs.LANE)
                found.append({"kind": kind_name(rec), "tile": held[0], "target": [x, y], "dir": dname, "final": list(final), "reach": [x, y], "start": list(start),
                              "edge": None, "facing": rec["facing"], "rule": rec["rule"], "expect": self.expected_walk((x, y))})
        return found


# Tiles the owner's report names (the glass-door coolers, wall shelves, shop shelves and racks): measured tile by tile, up to FOCUS_PER_TILE squares each, in different directions.
COOLER_TILES = re.compile(r"^appliances_refrigeration_01_(1[6-9]|2[23])$")
FOCUS_TILES = re.compile(r"^(appliances_refrigeration_01_(1[6-9]|2[0-7]|3[6-9]|4[0-7])|"
                         r"location_shop_generic_01_([89]|1[0-5]|2[89]|3[01]|4[0-7]|6[2-9]|7[0-9]|8[0-9]|9[0-9]|10[0-9]|11[0-9]|12[0-3])|"
                         r"location_shop_zippee_01_(8|9|1[0-5]))$")
DIR_ORDER = "ESWN"
# Perpendicular start offsets (tiles from the middle of the lane) for the sub-square test: does the stop depend on where along the object's side the walk meets it?
OFFSETS = (-0.4, -0.2, 0.2, 0.4)
OFFSET_KINDS = ("fridge_fridge_T", "shelves_shelves_T", "counter_counter_TL", "shelves_fridge_T", "wardrobe_wardrobe_S", "table_nocont_TL")


def tile_kind(tile):
    return "tile_" + re.sub(r"^(appliances_|location_|furniture_)", "", tile).replace("_01_", "_")


def offset_targets(by_kind, near):
    """For each of a few kinds, one target walked at several perpendicular offsets (kind name `off<k>_<kind>`: the offset index k)."""
    out = []
    for kind in OFFSET_KINDS:
        cands = pick(by_kind.get(kind, []), 1, near)
        for c in cands:
            axis = 1 if c["dir"] in ("E", "W") else 0
            for i, off in enumerate(OFFSETS):
                o = [0.0, 0.0]
                o[axis] = off
                out.append(dict(c, kind=f"off{i}_{kind}", offset=o))
    return out


OB2_CASES = ("south_hop", "east_hop", "own_hop", "own_window", "south_window", "east_window")
OB2_PER_CASE = 3


def ob2_targets(finder, found, near):
    """Furniture with a see-through-solid exception (a window or a hoppable piece on it or beside it): the case the furniture rule must keep (kind `ob2_<case>`)."""
    out = []
    for case in OB2_CASES:
        cands = [c for c in found if c["rule"] == "block" and "solidtrans" in finder.pieces[c["tile"]]["flags"] and "solid" not in finder.pieces[c["tile"]]["flags"]
                 and finder.case_holds(case, tuple(c["target"]))]
        out += [dict(c, kind=f"ob2_{case}") for c in pick(cands, OB2_PER_CASE, near)]
    return out


def inconsistent_tiles(items):
    """Tiles of the items whose pieces differ in the rule's verdict, and of the things whose facings differ (furniture_families.item_inconsistencies)."""
    pieces_differ, facings_differ = ff.item_inconsistencies(items)
    tiles = {r["name"] for _, recs in pieces_differ for r in recs}
    for (sheet, group, custom), per in facings_differ:
        for facing in per:
            tiles |= {r["name"] for r in items.get((sheet, group, custom, facing), ())}
    return tiles


def inconsistent_targets(found, items, near):
    """One square per tile of an inconsistent item (kind `inc_<tile>`), the direction turning with the tile so that all four are used."""
    wanted = inconsistent_tiles(items)
    by_tile = collections.defaultdict(list)
    for c in found:
        if c["tile"] in wanted:
            by_tile[c["tile"]].append(dict(c, kind="inc_" + tile_kind(c["tile"])[5:]))
    out = []
    for i, (tile, cands) in enumerate(sorted(by_tile.items())):
        wanted_dir = DIR_ORDER[i % 4]
        out += sorted(cands, key=lambda c: (c["dir"] != wanted_dir, math.dist(c["target"], near)))[:1]
    return out


def region_targets(found, region, per_square):
    """Every furniture square of a map rectangle X0,Y0,X1,Y1 (the shop of the owner's report), `per_square` directions each (kind `rg_<tile>`)."""
    x0, y0, x1, y1 = region
    out = []
    by_square = collections.defaultdict(list)
    for c in found:
        if x0 <= c["target"][0] <= x1 and y0 <= c["target"][1] <= y1 and not c["tile"].startswith("lighting_"):
            by_square[tuple(c["target"])].append(dict(c, kind="rg_" + tile_kind(c["tile"])[5:]))
    for square, cands in sorted(by_square.items()):
        out += sorted(cands, key=lambda c: DIR_ORDER.index(c["dir"]))[:per_square]
    return out


def pick(found, per_kind, near):
    """Per kind up to per_kind targets: different tiles, then different directions, nearest to `near` first."""
    found = sorted(found, key=lambda c: math.dist(c["target"], near))
    chosen, tiles, dirs = [], set(), set()
    for c in found:
        if len(chosen) >= per_kind:
            break
        if c["tile"] in tiles:
            continue
        if c["dir"] in dirs and len({f["dir"] for f in found}) > len(dirs):
            continue
        chosen.append(c)
        tiles.add(c["tile"])
        dirs.add(c["dir"])
    for c in found:
        if len(chosen) >= per_kind:
            break
        if c not in chosen and c["tile"] not in tiles:
            chosen.append(c)
            tiles.add(c["tile"])
    return chosen


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--per-kind", type=int, default=2)
    ap.add_argument("--cells", default="40:43:35:40")
    ap.add_argument("--near", default="10690,9377")
    ap.add_argument("--lane", type=int, default=2, help="free squares in front of the last free square the player starts on")
    ap.add_argument("--inconsistent", action="store_true", help="the tiles of items whose pieces or facings differ in the rule's verdict (file targets_furn2.json)")
    ap.add_argument("--region", help="X0,Y0,X1,Y1: every furniture square of this rectangle, two directions each (file targets_furn3.json)")
    ap.add_argument("--list", action="store_true", help="only list the kinds and their candidate counts")
    ap.add_argument("--out", type=Path, default=OUT)
    args = ap.parse_args()
    fs.LANE = args.lane
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    items = ff.load_items(sprites)
    pieces = {r["name"]: r for recs in items.values() for r in recs}
    squares = fs.load_squares([int(v) for v in args.cells.split(":")])
    finder = FurnitureFinder(sprites, squares, pieces)
    found = finder.candidates_of()
    by_kind = collections.defaultdict(list)
    for c in found:
        by_kind[c["kind"]].append(c)
    near = tuple(float(v) for v in args.near.split(","))
    if args.inconsistent:
        targets = inconsistent_targets(found, items, near)
        out = args.out if args.out != OUT else OUT.with_name("targets_furn2.json")
        out.write_text(json.dumps({"lane": fs.LANE, "targets": targets}, indent=1) + "\n")
        print(f"{len(targets)} targets -> {out}")
        return 0
    if args.region:
        targets = region_targets(found, [int(v) for v in args.region.split(",")], 2)
        out = OUT.with_name("targets_furn3.json")
        out.write_text(json.dumps({"lane": fs.LANE, "targets": targets}, indent=1) + "\n")
        print(f"{len(targets)} targets -> {out}")
        return 0
    targets = []
    by_tile = collections.defaultdict(list)
    for c in found:
        if FOCUS_TILES.match(c["tile"]):
            by_tile[c["tile"]].append(dict(c, kind=tile_kind(c["tile"])))
    for i, (tile, cands) in enumerate(sorted(by_tile.items())):
        if COOLER_TILES.match(tile):
            for dname in DIR_ORDER:
                targets += [c for c in sorted(cands, key=lambda c: math.dist(c["target"], near)) if c["dir"] == dname][:1]
        else:
            wanted = DIR_ORDER[i % 4]
            ordered = sorted(cands, key=lambda c: (c["dir"] != wanted, math.dist(c["target"], near)))
            targets += ordered[:1]
    targets += offset_targets(by_kind, near)
    targets += ob2_targets(finder, found, near)
    for kind, cands in sorted(by_kind.items()):
        if kind.split("_")[0] in OUTDOOR_KINDS:
            continue
        chosen = pick(cands, args.per_kind if cands[0]["rule"] != "free" else 1, near)
        targets += chosen
        if args.list:
            print(f"{kind:34s} candidates {len(cands):5d} tiles {len({c['tile'] for c in cands}):3d} rule {cands[0]['rule']}")
    if not args.list:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps({"lane": fs.LANE, "targets": targets}, indent=1) + "\n")
    print(f"{len(by_kind)} kinds, {len(found)} candidates, {len(targets)} targets" + ("" if args.list else f" -> {args.out}"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
