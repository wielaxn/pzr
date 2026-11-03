#!/usr/bin/env python3
"""Reference reader for the map cell files of a map folder (`media/maps/<folder>/`): `X_Y.lotheader`,
`world_X_Y.lotpack`, `chunkdata_X_Y.bin` and `map.info`, written from spec/data/map-files.md. It exists so oracle
tools can check the spec against the install and against the `map_dump` golden; it is NOT the engine's reader.
Python 3.11+, standard library only.

    python3 tools/oracle/pzmap.py survey [FOLDER]          counts over every cell of a folder (default: Muldraugh, KY)
    python3 tools/oracle/pzmap.py cell FOLDER X Y          one cell: header summary and chunk table
    python3 tools/oracle/pzmap.py dump [--out FILE]        the map_dump lines this reader predicts (sample rules S1,
                                                         S2 of the spec's Harness section), in the engine format of
                                                         tools/parity/map_files/README.md
"""
import argparse
import json
import re
import struct
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER_MAGIC = b"LOTH"
PACK_MAGIC = b"LOTP"
CHUNK_SQUARES = 8          # squares per chunk side (spec C1)
CELL_CHUNKS = 32           # chunks per cell side (spec C1)
CELL_SQUARES = CHUNK_SQUARES * CELL_CHUNKS
LEVEL_FLOOR, LEVEL_CEILING = -32, 31   # levels a chunk can hold (spec P4)
EMPTY_OUTSIDE = "emptyoutside"


class MapFileError(ValueError):
    pass


class Reader:
    """Little-endian reader over bytes. Texts end at a line feed; a carriage return just before it is dropped."""

    def __init__(self, data, name):
        self.data, self.pos, self.name = data, 0, name

    def int32(self):
        if self.pos + 4 > len(self.data):
            raise MapFileError(f"{self.name}: end of file inside a number at {self.pos}")
        value = struct.unpack_from("<i", self.data, self.pos)[0]
        self.pos += 4
        return value

    def text(self):
        end = self.data.find(b"\n", self.pos)
        if end < 0:
            raise MapFileError(f"{self.name}: end of file inside a text at {self.pos}")
        raw = self.data[self.pos:end]
        self.pos = end + 1
        if raw.endswith(b"\r"):
            raw = raw[:-1]
        return raw.decode("utf-8")

    def remaining(self):
        return len(self.data) - self.pos


def cell_of_name(name, suffix, prefix=""):
    m = re.fullmatch(re.escape(prefix) + r"(-?\d+)_(-?\d+)" + re.escape(suffix), name)
    return (int(m.group(1)), int(m.group(2))) if m else None


def read_header(path, cell_x, cell_y):
    """The cell header (spec H1 to H9). Room and object coordinates are made absolute (world squares)."""
    r = Reader(Path(path).read_bytes(), Path(path).name)
    if r.data[:4] == HEADER_MAGIC:
        r.pos = 4
    version = r.int32()
    if version not in (0, 1):
        raise MapFileError(f"{r.name}: unsupported version {version}")
    tiles = [r.text().strip() for _ in range(r.int32())]
    if version == 0:
        r.pos += 1
    width, height = r.int32(), r.int32()
    if width != CHUNK_SQUARES or height != CHUNK_SQUARES:
        raise MapFileError(f"{r.name}: chunk size {width}x{height}")
    if version == 0:
        min_level, max_level = 0, r.int32() - 1
    else:
        min_level, max_level = r.int32(), r.int32()
    ox, oy = cell_x * CELL_SQUARES, cell_y * CELL_SQUARES
    rooms = []
    for index in range(r.int32()):
        name = r.text()
        level = r.int32()
        rects = [(r.int32() + ox, r.int32() + oy, r.int32(), r.int32()) for _ in range(r.int32())]
        objects = [(r.int32(), r.int32() + ox, r.int32() + oy) for _ in range(r.int32())]
        rooms.append({"index": index, "name": name, "level": level, "rects": rects, "objects": objects})
    buildings = [[r.int32() for _ in range(r.int32())] for _ in range(r.int32())]
    if r.remaining() < CELL_CHUNKS * CELL_CHUNKS:
        raise MapFileError(f"{r.name}: zombie intensity table short")
    raw = r.data[r.pos:r.pos + CELL_CHUNKS * CELL_CHUNKS]
    r.pos += CELL_CHUNKS * CELL_CHUNKS
    # stored chunk-x major; keyed here by (chunk x, chunk y) inside the cell
    intensity = {(i // CELL_CHUNKS, i % CELL_CHUNKS): raw[i] for i in range(len(raw))}
    return {"cell": (cell_x, cell_y), "version": version, "tiles": tiles, "min_level": min_level,
            "max_level": max_level, "rooms": rooms, "buildings": buildings, "intensity": intensity,
            "trailing": r.remaining(), "magic": r.data[:4] == HEADER_MAGIC}


def pack_layout(data, name):
    """(version, data start, chunk table offset count) of a lotpack (spec P1, P2)."""
    if data[:4] == PACK_MAGIC:
        version = struct.unpack_from("<i", data, 4)[0]
        if version < 0 or version > 1:
            raise MapFileError(f"{name}: unsupported version {version}")
        return version, 8
    return 0, 0


def read_chunk(data, header, chunk_x, chunk_y, name="lotpack"):
    """Squares of one chunk (chunk coordinates inside the cell): {(local x, local y, level): [tile names]} for
    every square that holds tiles, plus the room numbers stored per square (spec P3 to P6)."""
    version, base = pack_layout(data, name)
    entry = base + 4 + (chunk_x * CELL_CHUNKS + chunk_y) * 8
    pos = struct.unpack_from("<i", data, entry)[0]
    min_z = max(header["min_level"], LEVEL_FLOOR)
    max_z = min(header["max_level"], LEVEL_CEILING)
    squares, rooms, skip = {}, {}, 0

    def int32():
        nonlocal pos
        if pos + 4 > len(data):
            raise MapFileError(f"{name}: end of file in chunk {chunk_x},{chunk_y}")
        value = struct.unpack_from("<i", data, pos)[0]
        pos += 4
        return value

    for z in range(min_z, max_z + 1):
        for x in range(CHUNK_SQUARES):
            for y in range(CHUNK_SQUARES):
                if skip > 0:
                    skip -= 1
                    continue
                count = int32()
                if count == -1:
                    skip = int32()
                    if skip > 0:
                        skip -= 1
                        continue
                if count > 1:
                    rooms[(x, y, z)] = int32()
                    squares[(x, y, z)] = [header["tiles"][int32()] for _ in range(count - 1)]
    return squares, rooms, pos


class MapFolder:
    """One map folder: its cells (by lotheader file name), lazily read headers and packs."""

    def __init__(self, path):
        self.path = Path(path)
        self.name = self.path.name
        self.cells = sorted(c for c in (cell_of_name(p.name, ".lotheader") for p in self.path.iterdir()) if c)
        self.cell_set = set(self.cells)
        self._headers, self._packs = {}, {}
        self.info = read_map_info(self.path / "map.info")

    def header(self, cx, cy):
        if (cx, cy) not in self._headers:
            self._headers[(cx, cy)] = read_header(self.path / f"{cx}_{cy}.lotheader", cx, cy)
        return self._headers[(cx, cy)]

    def pack(self, cx, cy):
        if (cx, cy) not in self._packs:
            p = self.path / f"world_{cx}_{cy}.lotpack"
            self._packs[(cx, cy)] = p.read_bytes() if p.exists() else None
        return self._packs[(cx, cy)]


def read_map_info(path):
    """map.info keys (spec I1 to I3): title, lots (list), description (joined), fixed2x, zoomX/Y/S, demoVideo,
    only_for_game_mode. Each line trimmed; a key is the text before the first '='."""
    info = {"lots": [], "fixed2x": False}
    if not Path(path).exists():
        return None
    for line in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        for key in ("title", "lots", "description", "fixed2x", "zoomX", "zoomY", "zoomS", "demoVideo",
                    "only_for_game_mode"):
            if line.startswith(key + "="):
                value = line[len(key) + 1:]
                if key == "lots":
                    info["lots"].append(value.strip())
                elif key == "description":
                    info["description"] = info.get("description", "") + value
                elif key == "fixed2x":
                    info["fixed2x"] = value.strip().lower() == "true"
                else:
                    info[key] = value
                break
    return info


def lot_directories(maps_dir, setting):
    """Map folders a Map= setting loads, in priority order (spec D1, D2)."""
    out = []
    if ";" in setting:
        for part in setting.split(";"):
            part = part.strip()
            if part and part not in out:
                out.append(part)
        return out

    def walk(name):
        if name in out:
            return
        info = read_map_info(Path(maps_dir) / name / "map.info")
        if info is None:
            return
        out.append(name)
        for lot in info["lots"]:
            walk(lot)
    walk(setting)
    return out


# ---------------------------------------------------------------------------------------------------- world model

class World:
    """Rooms and buildings of the loaded folders after the combination rules (spec R1 to R7, W1 to W5)."""

    def __init__(self, folders):
        self.folders = folders
        self.rooms = {}            # room id -> room dict (with "building")
        self.buildings = []        # in the order the game lists them
        self.chunk_rooms = {}      # (chunk x, chunk y) -> [room ids] in the order added
        self.cell_room_count = {}
        self.cell_buildings = {}
        self._load()

    def has_cell300(self, priority, cx300, cy300):
        return any(f.has300(cx300, cy300) for f in self.folders[:priority])

    def _load(self):
        """W1, W2, R1, R2 at load; then the building list and chunk room lists (R5, R6)."""
        kept = {}                  # cell -> buildings kept at load, folders in priority order (W2)
        for cell in sorted({c for f in self.folders for c in f.cells}):
            for priority, folder in enumerate(self.folders):
                if cell not in folder.cell_set:
                    continue
                self._load_header(priority, folder, cell, kept)
        self.cell_buildings = kept
        # the list: for each folder in priority order, each of its cells, every building kept in that cell that no
        # folder before this one covers with a legacy cell (a building can be listed more than once, W5)
        for i, folder in enumerate(self.folders):
            for cell in folder.cells:
                for b in kept.get(cell, []):
                    if not self.has_cell300(i, b["x"] // 300, b["y"] // 300):
                        self.buildings.append(b)
                        for rid in b["rooms"] + b["emptyoutside"]:
                            self._add_room_to_cell(rid, cell)
        for b in self.buildings:
            c1 = (b["x"] // CELL_SQUARES, b["y"] // CELL_SQUARES)
            c2 = ((b["x2"] - 1) // CELL_SQUARES, (b["y2"] - 1) // CELL_SQUARES)
            for cy in range(c1[1], c2[1] + 1):
                for cx in range(c1[0], c2[0] + 1):
                    if (cx, cy) != c1 and any(f.has_any(cx, cy) for f in self.folders):
                        for rid in b["rooms"] + b["emptyoutside"]:
                            self._add_room_to_cell(rid, (cx, cy))

    def _load_header(self, priority, folder, cell, kept):
        cx, cy = cell
        h = folder.header(cx, cy)
        base = self.cell_room_count.get(cell, 0)
        ids = []
        for i, room in enumerate(h["rooms"]):
            rid = room_id(cx, cy, base + i)
            xs = [r[0] for r in room["rects"]]
            ys = [r[1] for r in room["rects"]]
            room = dict(room, id=rid, cell=cell,
                        x=min(xs) if xs else 10000000, y=min(ys) if ys else 10000000,
                        x2=max(r[0] + r[2] for r in room["rects"]) if xs else -1000000,
                        y2=max(r[1] + r[3] for r in room["rects"]) if ys else -1000000,
                        area=sum(r[2] * r[3] for r in room["rects"]), building=None)
            self.rooms[rid] = room
            ids.append(rid)
        self.cell_room_count[cell] = base + len(h["rooms"])
        for n, members in enumerate(h["buildings"]):
            b = {"id": building_id(cx, cy, n), "cell": cell, "folder": folder.name, "rooms": [], "emptyoutside": []}
            for index in members:
                room = self.rooms[ids[index]]
                room["building"] = b["id"]
                (b["emptyoutside"] if room["name"].lower() == EMPTY_OUTSIDE else b["rooms"]).append(room["id"])
            rects = [r for rid in b["rooms"] + b["emptyoutside"] for r in self.rooms[rid]["rects"]]
            b["x"] = min(r[0] for r in rects)
            b["y"] = min(r[1] for r in rects)
            b["x2"] = max(r[0] + r[2] for r in rects)
            b["y2"] = max(r[1] + r[3] for r in rects)
            if not self.has_cell300(priority, b["x"] // 300, b["y"] // 300):
                kept.setdefault(cell, []).append(b)

    def _add_room_to_cell(self, rid, cell):
        room = self.rooms[rid]
        x0, y0 = cell[0] * CELL_SQUARES, cell[1] * CELL_SQUARES
        xmax = room["x2"] // 8 - (1 if room["x2"] % 8 == 0 else 0)
        ymax = room["y2"] // 8 - (1 if room["y2"] % 8 == 0 else 0)
        for wy in range(room["y"] // 8, ymax + 1):
            for wx in range(room["x"] // 8, xmax + 1):
                if x0 // 8 <= wx < (x0 + CELL_SQUARES) // 8 and y0 // 8 <= wy < (y0 + CELL_SQUARES) // 8:
                    self.chunk_rooms.setdefault((wx, wy), []).append(rid)

    def room_at(self, x, y, z):
        """The room of a square (spec W6): the last added room of its chunk, not emptyoutside, on level z, with a
        rectangle holding the square."""
        for rid in reversed(self.chunk_rooms.get((x // 8, y // 8), [])):
            room = self.rooms[rid]
            if room["name"].lower() != EMPTY_OUTSIDE and room["level"] == z and contains(room, x, y):
                return room
        return None

    def empty_outside_at(self, x, y, z):
        for rid in self.chunk_rooms.get((x // 8, y // 8), []):
            room = self.rooms[rid]
            if room["name"].lower() == EMPTY_OUTSIDE and room["level"] == z and contains(room, x, y):
                return room
        return None

    def squares_of_chunk(self, wx, wy):
        """Tile names per square of a world chunk after the folder priority rule (spec W8): the highest-priority
        folder that holds the cell gives every square it has tiles for; lower folders fill the others."""
        cx, cy = wx // CELL_CHUNKS, wy // CELL_CHUNKS
        lx, ly = wx - cx * CELL_CHUNKS, wy - cy * CELL_CHUNKS
        done, out = set(), {}
        for folder in self.folders:
            if (cx, cy) not in folder.cell_set or folder.pack(cx, cy) is None:
                continue
            header = folder.header(cx, cy)
            squares, _, _ = read_chunk(folder.pack(cx, cy), header, lx, ly, folder.name)
            used = {}
            for (x, y, z), tiles in squares.items():
                if (x, y) in done:
                    continue
                used[(x, y)] = True
                if not folder.info["fixed2x"]:
                    raise MapFileError("legacy (not fixed2x) map folders are not covered by this reader")
                out[(x, y, z)] = tiles
            done.update(used)
            if len(done) == CHUNK_SQUARES * CHUNK_SQUARES:
                break
        return out


def contains(room, x, y):
    return any(rx <= x < rx + rw and ry <= y < ry + rh for rx, ry, rw, rh in room["rects"])


def room_id(cx, cy, index):
    return ((cy << 16 | cx) << 32) | index


def building_id(cx, cy, index):
    return ((cx | cy << 16) << 32) | index


def _has300(folder):
    """Legacy 300-square cell table of a folder (spec W3)."""
    if not folder.cells:
        min_x = max_x = min_y = max_y = 0
    else:
        min_x, max_x = min(c[0] for c in folder.cells), max(c[0] for c in folder.cells)
        min_y, max_y = min(c[1] for c in folder.cells), max(c[1] for c in folder.cells)
    lo_x, lo_y = (min_x * 256) // 300, (min_y * 256) // 300
    hi_x, hi_y = ((max_x + 1) * 256) // 300, ((max_y + 1) * 256) // 300
    table = set()
    for y in range(lo_y, hi_y + 1):
        for x in range(lo_x, hi_x + 1):
            c = ((x * 300) // 256, (y * 300) // 256)
            if c in folder.cell_set and (c[0] + 1, c[1] + 1) in folder.cell_set:
                table.add((x, y))
    return table


def _folder_has300(self, x, y):
    if "_t300" not in self.__dict__:
        self._t300 = _has300(self)
    return (x, y) in self._t300


MapFolder.has300 = _folder_has300
MapFolder.has_any = lambda self, cx, cy: (cx, cy) in self.cell_set


# ----------------------------------------------------------------------------------------------------- commands

def install_media():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"]) / "media"


def survey(folder_name):
    folder = MapFolder(install_media() / "maps" / folder_name)
    totals = {"cells": len(folder.cells), "versions": {}, "magic": 0, "tiles_used": 0, "rooms": 0, "rects": 0,
              "room_objects": 0, "buildings": 0, "emptyoutside": 0, "trailing_header_bytes": 0,
              "levels": {}, "chunks": 0, "squares": 0, "tile_refs": 0, "pack_room_values": {},
              "pack_end_gap": 0, "pack_versions": {}, "chunk_counts": {}, "max_tiles_on_square": 0,
              "rooms_without_building": 0, "rooms_in_two_buildings": 0, "object_types": {}}
    for cx, cy in folder.cells:
        h = folder.header(cx, cy)
        totals["versions"][h["version"]] = totals["versions"].get(h["version"], 0) + 1
        totals["magic"] += h["magic"]
        totals["tiles_used"] += len(h["tiles"])
        totals["rooms"] += len(h["rooms"])
        totals["rects"] += sum(len(r["rects"]) for r in h["rooms"])
        totals["room_objects"] += sum(len(r["objects"]) for r in h["rooms"])
        for room in h["rooms"]:
            for t, _, _ in room["objects"]:
                totals["object_types"][t] = totals["object_types"].get(t, 0) + 1
        totals["buildings"] += len(h["buildings"])
        totals["emptyoutside"] += sum(r["name"].lower() == EMPTY_OUTSIDE for r in h["rooms"])
        totals["trailing_header_bytes"] += h["trailing"]
        key = f"{h['min_level']}..{h['max_level']}"
        totals["levels"][key] = totals["levels"].get(key, 0) + 1
        member = {}
        for b in h["buildings"]:
            for i in b:
                member[i] = member.get(i, 0) + 1
        totals["rooms_without_building"] += sum(1 for i in range(len(h["rooms"])) if i not in member)
        totals["rooms_in_two_buildings"] += sum(1 for v in member.values() if v > 1)
        data = folder.pack(cx, cy)
        version, base = pack_layout(data, f"{cx}_{cy}")
        totals["pack_versions"][version] = totals["pack_versions"].get(version, 0) + 1
        n_chunks = struct.unpack_from("<i", data, base)[0]
        totals["chunk_counts"][n_chunks] = totals["chunk_counts"].get(n_chunks, 0) + 1
        ends = []
        for chx in range(CELL_CHUNKS):
            for chy in range(CELL_CHUNKS):
                squares, rooms, end = read_chunk(data, h, chx, chy)
                ends.append(end)
                totals["chunks"] += 1
                totals["squares"] += len(squares)
                totals["tile_refs"] += sum(len(t) for t in squares.values())
                totals["max_tiles_on_square"] = max([totals["max_tiles_on_square"]] + [len(t) for t in squares.values()])
                for v in rooms.values():
                    k = "-1" if v == -1 else ("valid" if 0 <= v < len(h["rooms"]) else "other")
                    totals["pack_room_values"][k] = totals["pack_room_values"].get(k, 0) + 1
        totals["pack_end_gap"] += len(data) - max(ends)
    return totals


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("survey")
    s.add_argument("folder", nargs="?", default="Muldraugh, KY")
    c = sub.add_parser("cell")
    c.add_argument("folder")
    c.add_argument("x", type=int)
    c.add_argument("y", type=int)
    d = sub.add_parser("dump")
    d.add_argument("--out", type=Path, default=None)
    args = ap.parse_args()
    if args.cmd == "survey":
        print(json.dumps(survey(args.folder), indent=1, sort_keys=True, default=str))
    elif args.cmd == "cell":
        folder = MapFolder(install_media() / "maps" / args.folder)
        h = folder.header(args.x, args.y)
        print(json.dumps({k: (v if k not in ("intensity",) else sum(v.values())) for k, v in h.items()},
                         default=str)[:4000])
    elif args.cmd == "dump":
        from pzmap_dump import predict  # noqa: E402  (kept next to this file)
        return predict(args)
    return 0


if __name__ == "__main__":
    sys.exit(main())
