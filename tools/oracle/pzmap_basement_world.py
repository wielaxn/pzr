#!/usr/bin/env python3
"""Reference for spec/data/map-extras.md rules B7 (building creation from placements, merging of access stamp
buildings into the meta grid, renumbering) and B8 (stamping tiles into a new chunk). Works on the building, room and
cell lines of a basement-free `map_dump` golden and a saved placement file; the prediction is compared with the
lines of a `map_basements` golden by tests/oracle/maps/check_b7.py. Own code, stdlib only.
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap_basements as pb

CELL = 256
UNSET = 10 ** 7


def room_id(cx, cy, index):
    return ((cy << 16 | cx) << 32) | index


def building_id(cx, cy, index):
    return ((cx | cy << 16) << 32) | index


class Room:
    def __init__(self, name, level, rects, rid, objects=()):
        self.name, self.level, self.rects, self.id, self.objects = name, level, [tuple(r) for r in rects], rid, list(objects)
        self.orig_id = rid
        self.building = None
        self.recalc()

    def recalc(self):
        self.x = min([r[0] for r in self.rects] + [UNSET])
        self.y = min([r[1] for r in self.rects] + [UNSET])
        self.x2 = max([r[0] + r[2] for r in self.rects] + [-UNSET])
        self.y2 = max([r[1] + r[3] for r in self.rects] + [-UNSET])
        self.area = sum(r[2] * r[3] for r in self.rects)

    @property
    def empty_outside(self):
        return self.name.lower() == "emptyoutside"

    def intersects(self, x, y, w, h):
        return any(x + w > rx and x < rx + rw and y + h > ry and y < ry + rh for rx, ry, rw, rh in self.rects)

    def adjacent(self, other):
        return any(self.intersects(rx - 1, ry - 1, rw + 2, rh + 2) for rx, ry, rw, rh in other.rects)

    def line(self):
        return {"kind": "room", "id": str(self.id), "name": self.name, "level": self.level,
                "rects": [list(r) for r in self.rects], "x": self.x, "y": self.y, "x2": self.x2, "y2": self.y2,
                "area": self.area, "emptyoutside": self.empty_outside,
                "building": str(self.building.id) if self.building else None,
                "objects": [list(o) for o in self.objects]}


class Building:
    def __init__(self, bid):
        self.id, self.rooms, self.empty = bid, [], []
        self.min_cache = None

    def add_room(self, room):
        room.building = self
        (self.empty if room.empty_outside else self.rooms).append(room)

    def bounds(self):
        rects = [r for room in self.rooms + self.empty for r in room.rects]
        self.x = min(r[0] for r in rects)
        self.y = min(r[1] for r in rects)
        self.x2 = max(r[0] + r[2] for r in rects)
        self.y2 = max(r[1] + r[3] for r in rects)

    @property
    def min_level(self):
        if self.min_cache is None:
            self.min_cache = min([r.level for r in self.rooms] + [100])
        return self.min_cache

    @property
    def max_level(self):
        return max([r.level for r in self.rooms] + [-100])

    def adjacent(self, other):
        return any(a.level == b.level and a.adjacent(b) for a in self.rooms for b in other.rooms)

    def add_rooms_of(self, source):
        for room in source.rooms:
            room.building = self
            self.rooms.append(room)
        for room in source.empty:
            room.building = self
            self.empty.append(room)
        self.min_cache = None
        source.min_cache = None
        self.bounds()

    def line(self, order):
        return {"kind": "building", "id": str(self.id), "order": order, "x": self.x, "y": self.y, "x2": self.x2,
                "y2": self.y2, "min_level": self.min_level, "max_level": self.max_level,
                "basement": bool(self.rooms) and self.rooms[0].level < 0,
                "rooms": [str(r.id) for r in self.rooms], "emptyoutside": [str(r.id) for r in self.empty]}


class MetaGrid:
    """The meta grid after the map files: built from the building, room and cell lines of a basement-free golden."""

    def __init__(self, lines):
        self.cells = {}                 # (cx, cy) -> dict(buildings=[...], rooms=[Room or None])
        self.buildings = []             # the grid's list, in order
        rooms = {}
        for ln in lines:
            if ln["kind"] == "cell":
                self.cells[(ln["x"], ln["y"])] = {"buildings": [], "rooms": [None] * ln["rooms"], "claimed": ln["buildings"]}
            elif ln["kind"] == "room":
                rooms[int(ln["id"])] = Room(ln["name"], ln["level"], ln["rects"], int(ln["id"]), ln["objects"])
        by_id = {}
        for ln in lines:
            if ln["kind"] != "building":
                continue
            b = Building(int(ln["id"]))
            for rid in ln["rooms"] + ln["emptyoutside"]:
                b.add_room(rooms[int(rid)])
            b.bounds()
            self.buildings.append(b)
            by_id.setdefault(b.id, b)
        for rid, room in rooms.items():
            cell = ((rid >> 32) & 0xFFFF, rid >> 48)
            self.cells[cell]["rooms"][rid & 0xFFFFFFFF] = room
        for b in by_id.values():
            self.cells[((b.id >> 32) & 0xFFFF, b.id >> 48)]["buildings"].append(b)
        self.base_buildings = list(self.buildings)

    def cell_of(self, b):
        return (b.x // CELL, b.y // CELL)

    def candidates(self, b):
        """Base buildings with a room (not an outside area) touching the box one square wider than b's."""
        x, y, w, h = b.x - 1, b.y - 1, b.x2 - b.x + 2, b.y2 - b.y + 2
        found = []
        for other in self.base_buildings:
            if other in found:
                continue
            for room in other.rooms:
                if room.intersects(x, y, w, h):
                    found.append(other)
                    break
        return found

    def merge_target(self, b):
        if b.min_level < 0:
            return None
        found = None
        for cand in self.candidates(b):
            if cand.min_level >= 0 and b.adjacent(cand):
                if found is not None:
                    return None
                found = cand
        return found

    def renumber(self, cell):
        data = self.cells[cell]
        for i, room in enumerate([r for r in data["rooms"] if r is not None]):
            pass
        for i, room in enumerate(data["rooms"]):
            if room is not None:
                room.id = room_id(cell[0], cell[1], i)
        for i, b in enumerate(data["buildings"]):
            b.id = building_id(cell[0], cell[1], i)

    def merge(self, b, target):
        c1, c2 = self.cell_of(b), self.cell_of(target)
        cell = (min(c1[0], c2[0]), min(c1[1], c2[1]))
        data = self.cells.get(cell)
        if data is None:
            return
        if cell != c2:
            other = self.cells.get(c2)
            if other is None:
                return
            other["buildings"].remove(target)
            gone = {id(r) for r in target.rooms + target.empty}
            # rooms leave the list: later rooms move up, so the list keeps its order without them
            other["rooms"] = [r for r in other["rooms"] if r is None or id(r) not in gone]
            self.renumber(c2)
            target.id = building_id(cell[0], cell[1], len(data["buildings"]))
            data["buildings"].append(target)
            data["rooms"].extend(target.rooms + target.empty)
            self.renumber(cell)
        for room in b.rooms + b.empty:
            room.id = room_id(cell[0], cell[1], len(data["rooms"]))
            data["rooms"].append(room)
        self.merged.setdefault(id(target), (target, [], []))
        self.merged[id(target)][1].extend(b.rooms)
        self.merged[id(target)][2].extend(b.empty)
        target.add_rooms_of(b)

    def place(self, placements, stamps):
        """Rules B7: create the buildings from the placements, then merge or add them."""
        by_name = {s.name: s for s in stamps}
        defs = []
        self.created = []
        for (x, y, z, w, h, name) in placements:
            stamp = by_name[name]
            if stamp.building_count == 0 or (x // CELL, y // CELL) not in self.cells:
                continue
            bd = Building(len(defs))
            for room in stamp.header["rooms"]:
                r = Room(room["name"], z + room["level"], [(x + q[0], y + q[1], q[2], q[3]) for q in room["rects"]],
                         len(bd.rooms))
                bd.add_room(r)
            bd.bounds()
            defs.append(bd)
            self.created.append([(r.name, r.level, [list(q) for q in r.rects]) for r in bd.rooms])
        self.merged = {}
        i = 0
        while i < len(defs):
            bd = defs[i]
            cell = self.cell_of(bd)
            data = self.cells.get(cell)
            if data is None:
                i += 1
                continue
            target = self.merge_target(bd)
            if target is not None:
                self.merge(bd, target)
                defs.pop(i)
                continue
            bd.id = building_id(cell[0], cell[1], len(data["buildings"]))
            for room in bd.rooms:
                room.id = room_id(cell[0], cell[1], len(data["rooms"]))
                data["rooms"].append(room)
            data["buildings"].append(bd)
            i += 1
        for bd in defs:
            if bd not in self.buildings:
                self.buildings.append(bd)
        return defs

    def lines(self):
        out = []
        for order, b in enumerate(self.buildings):
            out.append(b.line(order))
            for room in b.rooms + b.empty:
                out.append(room.line())
        return out

    def cell_counts(self):
        return {c: (len([r for r in d["rooms"]]), len(d["buildings"])) for c, d in self.cells.items()}


# ------------------------------------------------------------------------------------------ chunk room lists

def chunk_room_lists(grid, world, remaining):
    """The meta grid's per-chunk room lists after the basements: the files' lists, then the new buildings' rooms, then
    the rooms merged into existing buildings (rules B7). Returns room_at(x, y, z)."""
    by_orig = {}
    for b in grid.base_buildings:
        for room in b.rooms + b.empty:
            by_orig[room.orig_id] = room
    lists = {key: [by_orig[r] for r in ids if r in by_orig] for key, ids in world.chunk_rooms.items()}

    def add(room, building):
        c1x, c1y = building.x // CELL, building.y // CELL
        c2x, c2y = (building.x2 - 1) // CELL, (building.y2 - 1) // CELL
        xmax = room.x2 // 8 - (1 if room.x2 % 8 == 0 else 0)
        ymax = room.y2 // 8 - (1 if room.y2 % 8 == 0 else 0)
        for wy in range(room.y // 8, ymax + 1):
            for wx in range(room.x // 8, xmax + 1):
                cell = (wx // 32, wy // 32)
                if cell in grid.cells and c1x <= cell[0] <= c2x and c1y <= cell[1] <= c2y:
                    lists.setdefault((wx, wy), []).append(room)

    for bd in remaining:
        if (bd.x // CELL, bd.y // CELL) in grid.cells:
            for room in bd.rooms + bd.empty:
                add(room, bd)
    for target, rooms, empty in grid.merged.values():
        for room in rooms + empty:
            add(room, target)

    def room_at(x, y, z):
        for room in reversed(lists.get((x // 8, y // 8), [])):
            if not room.empty_outside and room.level == z and any(
                    rx <= x < rx + rw and ry <= y < ry + rh for rx, ry, rw, rh in room.rects):
                return room
        return None
    return room_at
