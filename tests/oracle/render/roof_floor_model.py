#!/usr/bin/env python3
"""Reference model of the roof floors (spec/render/cutaway.md C31): which squares get a floor when a player stands at a roof level above a room, and which
sprite, from the stock map files (tools/oracle/pzmap.py) and the tile definitions of the install (the tiles_dump golden).

    python3 tests/oracle/render/roof_floor_model.py room X Y Z                 the floors for the room that holds the square (X, Y, Z) at level Z
    python3 tests/oracle/render/roof_floor_model.py player X Y Z               what a player standing at (X, Y, Z) triggers (the C31 conditions)
    python3 tests/oracle/render/roof_floor_model.py scan [--groups]            every room of the stock map: how many floors it would get, by sprite

What it does not model: squares that
only exist because the game made them (they are made on the level above a room when absent), trees and erosion objects. The squares of the map files are the
starting state of the stock; the golden listings that check the model are in the spec.
Standard library only.
"""
import argparse
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap  # noqa: E402

SCAN_RANGE = 3
TOP_LEVEL = 7
FLOOR_BY_GROUP = {0: "carpentry_02_57", 1: "roofs_01_22", 2: "roofs_01_54", 3: "roofs_02_22", 4: "invisible_01_0", 5: "roofs_03_22", 6: "roofs_03_54",
                  7: "roofs_04_22", 8: "roofs_04_54", 9: "roofs_05_22", 10: "roofs_05_54"}
ROOF_TYPES = ("WestRoofT", "WestRoofB", "WestRoofM")
STAIR_TYPES = ("stairsTN", "stairsMN", "stairsBN", "stairsTW", "stairsMW", "stairsBW")


class Tiles:
    """Sprite properties from the newest tiles_dump golden that has them: type, solid floor, height flags, roof group."""

    def __init__(self):
        self.info = {}
        runs = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("*/snapshots.jsonl"), key=lambda p: p.stat().st_size)
        for line in open(runs[-1]):
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if d.get("kind") != "sprite":
                continue
            flags = set(d.get("flags", []))
            props = dict((a, b) for a, b in d.get("props", []))
            self.info[d["name"]] = {
                "type": d["values"].get("getType", "o:?")[2:], "solid": "solidfloor" in flags,
                "height": "FloorHeightOneThird" in flags or "FloorHeightTwoThirds" in flags, "group": props.get("RoofGroup"), "flags": flags}

    def get(self, name):
        return self.info.get(name, {"type": "?", "solid": False, "height": False, "group": None, "flags": set()})


class Map:
    def __init__(self):
        media = pzmap.install_media()
        self.world = pzmap.World([pzmap.MapFolder(media / "maps" / d) for d in pzmap.lot_directories(media / "maps", "Muldraugh, KY")])
        self.tiles = Tiles()
        self.chunks = {}
        self.added = {}                                   # (x, y, z) -> floor sprite added by the rule

    def objects(self, x, y, z):
        key = (x // 8, y // 8)
        if key not in self.chunks:
            self.chunks[key] = self.world.squares_of_chunk(*key)
        names = self.chunks[key].get((x % 8, y % 8, z))
        if names is None:
            return None
        extra = self.added.get((x, y, z))
        return names + [extra] if extra else list(names)

    def room(self, x, y, z):
        return self.world.room_at(x, y, z) if self.objects(x, y, z) is not None else None

    def solid(self, x, y, z):
        objs = self.objects(x, y, z)
        return bool(objs) and (any(self.tiles.get(n)["solid"] for n in objs) or self.has_stairs(x, y, z))

    def has_stairs(self, x, y, z):
        return any(self.tiles.get(n)["type"] in STAIR_TYPES for n in (self.objects(x, y, z) or []))

    def stairs_below(self, x, y, z):
        return z > 0 and self.has_stairs(x, y, z - 1)

    def floor_object(self, x, y, z):
        return next((n for n in (self.objects(x, y, z) or []) if self.tiles.get(n)["solid"]), None)

    def is_roof(self, name):
        return self.tiles.get(name)["type"] in ROOF_TYPES

    def roof_non_flat(self, name):
        t = self.tiles.get(name)
        return t["type"] in ROOF_TYPES and (not t["solid"] or t["height"])

    def roof_flat_floor(self, name):
        t = self.tiles.get(name)
        return t["type"] in ROOF_TYPES and t["solid"] and not t["height"]

    def group_of(self, name):
        g = self.tiles.get(name)["group"]
        return int(g) if g is not None and int(g) in FLOOR_BY_GROUP else 0

    def roof_at(self, x, y, z):
        """(found, roof tile name) for the square's own non-flat roof, or a flat roof floor on the square above."""
        for n in self.objects(x, y, z) or []:
            if self.roof_non_flat(n):
                return n
        for n in self.objects(x, y, z + 1) or []:
            if self.roof_flat_floor(n):
                return n
        return None

    def roof_near(self, x, y, z):
        for dx in range(-SCAN_RANGE, SCAN_RANGE + 1):
            for dy in range(-SCAN_RANGE, SCAN_RANGE + 1):
                if dx == 0 and dy == 0:
                    continue
                for n in self.objects(x + dx, y + dy, z) or []:
                    if self.roof_non_flat(n):
                        return n
                for n in self.objects(x + dx, y + dy, z + 1) or []:
                    if self.roof_flat_floor(n):
                        return n
        return None

    def exists(self, x, y, z):
        """A square exists when the map has tiles on it or on a neighbour on the same level (the game makes the empty squares around every square it loads)."""
        return any(self.objects(x + dx, y + dy, z) is not None for dx in (-1, 0, 1) for dy in (-1, 0, 1))

    def edge_hoppable(self, x, y, z, side):
        """True when the edge of square (x, y, z) towards `side` (N, S, W, E) holds a hoppable element: a tile with the flag HoppableN / HoppableW, or a window
        frame or window, on that edge; the neighbouring square must exist. (The north edge of a square belongs to it, its south edge to the square to the south.)"""
        nx, ny = {"N": (x, y - 1), "S": (x, y + 1), "W": (x - 1, y), "E": (x + 1, y)}[side]
        if not self.exists(x, y, z) or not self.exists(nx, ny, z):
            return False
        ex, ey = {"N": (x, y), "S": (x, y + 1), "W": (x, y), "E": (x + 1, y)}[side]
        axis = "N" if side in ("N", "S") else "W"
        wanted = {"Hoppable" + axis, "window" + axis, "Window" + axis}
        return any(self.tiles.get(n)["flags"] & wanted for n in self.objects(ex, ey, z) or [])

    def interior_air(self, room, z):
        """The roof level z of a room is an open air space (no floor is added there) when an edge of one of the room's rectangles, on that level, is hoppable."""
        if z <= room["level"]:
            return False
        for rx, ry, rw, rh in room["rects"]:
            for x in range(rx, rx + rw):
                if self.edge_hoppable(x, ry, z, "N") or self.edge_hoppable(x, ry + rh - 1, z, "S"):
                    return True
            for y in range(ry, ry + rh):
                if self.edge_hoppable(rx, y, z, "W") or self.edge_hoppable(rx + rw - 1, y, z, "E"):
                    return True
        return False

    def column(self, x, y, zr, room=None):
        """The roof-level square above (x, y, zr) that gets a floor and the roof tile that decides its sprite, or None."""
        cache = []
        last_null = False
        z = TOP_LEVEL
        while z >= zr + 1:
            objs = self.objects(x, y, z)
            if objs is None and not self.exists(x, y, z):
                if z == zr + 1 and z > 0 and not self.stairs_below(x, y, z):
                    cache.append((x, y, z))
                last_null = True
                z -= 1
                continue
            if objs is not None and self.solid(x, y, z):
                if self.room(x, y, z) is None:
                    floor = self.floor_object(x, y, z)
                    if floor is None or not self.is_roof(floor) or self.tiles.get(floor)["height"]:
                        break
                    if self.objects(x, y, z - 1) is None or self.room(x, y, z - 1) is not None:
                        break
                    last_null = False
                    z -= 1
                    continue
                if last_null:
                    cache.append((x, y, z + 1))
                break
            if not self.stairs_below(x, y, z):
                last_null = False
                cache.append((x, y, z))
                z -= 1
                continue
            break
        for cx, cy, cz in cache:
            if room is not None and self.room(cx, cy, cz) is None and self.interior_air(room, cz):
                return None
            tile = self.roof_at(cx, cy, cz) or self.roof_near(cx, cy, cz)
            if tile:
                return (cx, cy, cz), tile
        return None

    def triggers(self, x, y, z):
        """The room a player at (x, y, z) fixes, or None: above ground, no solid floor, no room, the first thing below is a room."""
        if z <= 0 or self.solid(x, y, z) or self.room(x, y, z) is not None:
            return None
        for lz in range(z - 1, -1, -1):
            if self.objects(x, y, lz) is None:
                continue
            if self.solid(x, y, lz) and self.room(x, y, lz) is None:
                return None
            room = self.room(x, y, lz)
            if room is not None:
                return room
        return None

    def squares_of(self, room):
        out = []
        for rx, ry, rw, rh in room["rects"]:
            for y in range(ry, ry + rh):
                for x in range(rx, rx + rw):
                    if self.objects(x, y, room["level"]) is not None:
                        out.append((x, y))
        return sorted(set(out))

    def fix(self, room):
        result = {}
        for x, y in self.squares_of(room):
            hit = self.column(x, y, room["level"], room)
            if hit:
                (cx, cy, cz), tile = hit
                result[(cx, cy, cz)] = FLOOR_BY_GROUP[self.group_of(tile)]
        return result


def show(m, room):
    res = m.fix(room)
    print(f"room {room['name']} at ({room['x']}, {room['y']}) level {room['level']}: {len(m.squares_of(room))} squares, floors on {len(res)}")
    for k, v in sorted(res.items()):
        print("  ", k, v)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("cmd", choices=("room", "player", "scan"))
    ap.add_argument("xyz", nargs="*", type=int)
    ap.add_argument("--groups", action="store_true")
    a = ap.parse_args()
    m = Map()
    if a.cmd == "room":
        x, y, z = a.xyz
        room = m.world.room_at(x, y, z)
        show(m, room) if room else print("no room there")
    elif a.cmd == "player":
        x, y, z = a.xyz
        room = m.triggers(x, y, z)
        print("no fix" if room is None else "")
        if room:
            show(m, room)
    else:
        count = collections.Counter()
        examples = {}
        for room in m.world.rooms.values():
            if room["name"].lower() == "emptyoutside":
                continue
            if not (10500 <= room["x"] <= 11000 and 9100 <= room["y"] <= 9800):
                continue
            res = m.fix(room)
            for k, v in res.items():
                count[(room["level"], v)] += 1
                examples.setdefault((room["level"], v), (room["x"], room["y"], k))
        for k, n in sorted(count.items()):
            print(k, n, examples[k])


if __name__ == "__main__":
    sys.exit(main())
