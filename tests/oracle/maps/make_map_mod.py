#!/usr/bin/env python3
"""Write the scratch mod of experiment E21 (spec/data/map-files.md, rules D1, R1, R4, W1 to W4, Z2, P3, P6): an
invented map folder `PzrTestMap` in the cell file layout of the spec, loaded with `Map=PzrTestMap;Muldraugh, KY`.
Our own data; only sprite names of the stock tile definitions are used. Nothing is copied from the game.

    python3 tests/oracle/maps/make_map_mod.py [OUT_DIR]      (default .local/scratch/map_mods)

Creates OUT_DIR/zzpzrmap (mod id zzpzrmap) with media/maps/PzrTestMap/: map.info and cells 4_28 and 5_29 (together
they make the folder hold legacy cell 4,24, which covers squares 1200..1499 x 7200..7499 of the stock map) and 80_10
(outside the stock map). The layout of every cell is in CELLS below; tests/oracle/maps/check_e21.py reads the same
description.
"""
import shutil
import struct
import sys
from pathlib import Path

FOLDER = "PzrTestMap"
MOD_ID = "zzpzrmap"
FLOOR = "floors_interior_tilesandwood_01_21"      # solidfloor, diamondFloor
GRASS = "blends_natural_01_0"
TABLE = "furniture_storage_01_50"                  # container sidetable
WALL = "walls_exterior_house_01_0"
MISSING = "zzpzr_no_such_tile_0"

# Each cell: levels, rooms (name, level, [rect (cell-relative x, y, w, h)], [meta object (type, x, y)]), buildings
# (room positions), intensity rule, and squares {(chunk lx, ly): {(x, y, z): [tile names]}} (x, y inside the chunk).
CELLS = {
    (4, 28): {
        "levels": (0, 1),
        "rooms": [
            ("kitchen", 0, [(200, 100, 4, 4)], [(3, 201, 101)]),
            ("emptyoutside", 0, [(204, 100, 2, 4)], []),
            ("bedroom", 1, [(200, 100, 4, 4)], []),
            ("bathroom", 0, [(10, 10, 3, 3)], []),
        ],
        "buildings": [[0, 1, 2], [3]],
        "intensity": lambda lx, ly: (3 * lx + ly) % 7 + 1,
        "squares": {
            (25, 12): {**{(x, y, 0): [FLOOR, TABLE] for x in range(4) for y in range(8)},
                       (0, 0, 1): [FLOOR], (1, 1, 1): [MISSING, FLOOR]},
            (1, 1): {(2, 3, 0): [GRASS]},
        },
    },
    (5, 29): {
        "levels": (0, 0),
        "rooms": [],
        "buildings": [],
        "intensity": lambda lx, ly: 9,
        "squares": {},
    },
    (80, 10): {
        "levels": (0, 0),
        "rooms": [("office", 0, [(0, 0, 8, 8)], [])],
        "buildings": [[0]],
        "intensity": lambda lx, ly: 2,
        "squares": {(0, 0): {(x, y, 0): [FLOOR, WALL] if x == 0 else [FLOOR] for x in range(8) for y in range(8)}},
    },
}


def text(s):
    return s.encode("utf-8") + b"\n"


def header_bytes(cell):
    """Cell header, version 1 with magic (spec H1 to H5, Z1)."""
    tiles = sorted({t for chunk in cell["squares"].values() for names in chunk.values() for t in names})
    out = bytearray(b"LOTH") + struct.pack("<ii", 1, len(tiles))
    for t in tiles:
        out += text(t)
    out += struct.pack("<iiii", 8, 8, *cell["levels"])
    out += struct.pack("<i", len(cell["rooms"]))
    for name, level, rects, objects in cell["rooms"]:
        out += text(name) + struct.pack("<ii", level, len(rects))
        for r in rects:
            out += struct.pack("<iiii", *r)
        out += struct.pack("<i", len(objects))
        for o in objects:
            out += struct.pack("<iii", *o)
    out += struct.pack("<i", len(cell["buildings"]))
    for members in cell["buildings"]:
        out += struct.pack("<i", len(members)) + struct.pack(f"<{len(members)}i", *members)
    out += bytes(cell["intensity"](i // 32, i % 32) for i in range(1024))     # chunk-x major (Z1)
    return bytes(out), tiles


def pack_bytes(cell, tiles):
    """Cell squares, version 1 with magic (spec P1 to P3): every chunk listed; empty squares as runs."""
    index = {t: i for i, t in enumerate(tiles)}
    lo, hi = cell["levels"]
    table_at = 12
    body = bytearray()
    offsets = []
    data_start = table_at + 1024 * 8
    for lx in range(32):
        for ly in range(32):
            offsets.append(data_start + len(body))
            squares = cell["squares"].get((lx, ly), {})
            run = 0
            for z in range(lo, hi + 1):
                for x in range(8):
                    for y in range(8):
                        names = squares.get((x, y, z))
                        if not names:
                            run += 1
                            continue
                        if run:
                            body += struct.pack("<ii", -1, run)
                            run = 0
                        body += struct.pack("<ii", len(names) + 1, -1)
                        body += struct.pack(f"<{len(names)}i", *(index[n] for n in names))
            if run:
                body += struct.pack("<ii", -1, run)
    out = bytearray(b"LOTP") + struct.pack("<ii", 1, 1024)
    for off in offsets:                     # entry 32 lx + ly (P2): offset, then 4 zero bytes
        out += struct.pack("<ii", off, 0)
    return bytes(out + body)


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[3] / ".local" / "scratch" / "map_mods"
    mod = out / MOD_ID
    if mod.exists():
        shutil.rmtree(mod)
    maps = mod / "42" / "media" / "maps" / FOLDER
    maps.mkdir(parents=True)
    for sub in ("common/media/AnimSets", "common/media/actiongroups", "42/media/AnimSets", "42/media/actiongroups"):
        (mod / sub).mkdir(parents=True, exist_ok=True)
    (mod / "42" / "mod.info").write_text(f"name=PZR E21 test map\nid={MOD_ID}\ndescription=pzr experiment E21\n")
    (maps / "map.info").write_text(f"title={FOLDER}\nfixed2x=true\n")
    for (cx, cy), cell in CELLS.items():
        header, tiles = header_bytes(cell)
        (maps / f"{cx}_{cy}.lotheader").write_bytes(header)
        (maps / f"world_{cx}_{cy}.lotpack").write_bytes(pack_bytes(cell, tiles))
    print(f"wrote {mod}")


if __name__ == "__main__":
    main()
