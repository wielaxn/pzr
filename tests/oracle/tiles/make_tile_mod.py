#!/usr/bin/env python3
"""Write the scratch mods of experiment E20 (spec/data/tile-definitions.md): invented tile definition files in the
binary layout of the spec (F1, F2), with mod.info tiledef lines. Our own data; nothing is copied from the game.

    python3 tests/oracle/tiles/make_tile_mod.py [OUT_DIR]      (default .local/scratch/tile_mods)

Creates OUT_DIR/T40 (two tiledef files: pzr_e20 number 100, pzr_e20b.patch number 101) and OUT_DIR/T41 (a second
mod naming file number 100 again).
"""
import os
import shutil
import struct
import sys
from pathlib import Path


def tdef_bytes(tilesets):
    """tilesets: list of (name, number, width, height, {index: [(key, value), ...]})."""
    out = bytearray(b"tdef")
    out += struct.pack("<ii", 1, len(tilesets))
    for name, number, width, height, tiles in tilesets:
        out += f"{name}\n{name}.png\n".encode("latin-1")
        out += struct.pack("<iiii", width, height, number, width * height)
        for index in range(width * height):
            props = tiles.get(index, [])
            out += struct.pack("<i", len(props))
            for key, value in props:
                out += f"{key}\n{value}\n".encode("latin-1")
    return bytes(out)


MOVABLE = [("IsMoveAble", ""), ("PickUpWeight", "30")]

E20_MAIN = [
    ("zzpzr_a", 1, 4, 2, {
        0: [("interior", "false"), ("name", "PzrParent"), ("HoppableW", ""), ("WindowW", "")],
        1: [("UnbreakableWindowNW", ""), ("FloorHeight", "OneThird")],
        2: [("UnbreakableWindowW", ""), ("firerequirement", "3"), ("BurntTile", "zzpzr_a_7")],
        3: [("lightR", "50"), ("windowN", "")],
        4: [("UnbreakableWindowN", ""), ("FloorHeight", "TwoThirds"), ("ForceAmbient", "")],
        5: [("doorW", ""), ("wall", "")],
        6: [("wall", ""), ("doorN", "")],
    }),
    ("zzpzr_b", 2, 16, 8, {
        0: [("CustomName", "Far"), ("GroupName", "Pzr"), ("Facing", "N")] + MOVABLE,
        120: [("CustomName", "Far"), ("GroupName", "Pzr"), ("Facing", "S")] + MOVABLE,
        10: [("CustomName", "Stack"), ("GroupName", "Pzr"), ("Facing", "N"), ("SpriteGridPos", "0,0")] + MOVABLE,
        11: [("CustomName", "Stack"), ("GroupName", "Pzr"), ("Facing", "N"), ("SpriteGridPos", "0,0"),
             ("SpriteGridLevel", "1")] + MOVABLE,
        12: [("CustomName", "Stack"), ("GroupName", "Pzr"), ("Facing", "N"), ("SpriteGridPos", "1,0,0")] + MOVABLE,
        14: [("CustomName", "Broken"), ("GroupName", "Pzr")] + MOVABLE,
        15: [("CustomName", "Broken"), ("GroupName", "Pzr"), ("Facing", "E")] + MOVABLE,
        20: [("Container", "crate"), ("PzrNewKey", "v1")],
        21: [("tree", "9")],
        22: [("tree", "0"), ("solid", "")],
        23: [("StopCar", ""), ("tree", "3")],
        24: [("StopCar", "")],
    }),
    ("zzpzr_damaged_c", 3, 1, 1, {}),
    ("vegetation_trees_zzpzr", 4, 1, 1, {0: [("tree", "1")]}),
    ("advertising_01", 5, 2, 1, {0: [("PzrNewKey", "v2")]}),
]

E20_PATCH = [
    ("advertising_01", 1, 4, 1, {2: [("PzrNewKey", "v3")]}),
    ("zzpzr_none", 2, 1, 1, {0: [("PzrNewKey", "v4")]}),
]

E20_SECOND = [("zzpzr_second", 1, 1, 1, {0: [("PzrNewKey", "v5")]})]


def write_mod(root, name, tiledefs):
    d = root / name
    shutil.rmtree(d, ignore_errors=True)
    for sub in ("common/media/AnimSets", "common/media/actiongroups", "42/media/AnimSets", "42/media/actiongroups"):
        os.makedirs(d / sub)
    lines = [f"name={name}", f"id={name}", "description=scratch"]
    for file_name, number, tilesets in tiledefs:
        (d / "42" / "media" / f"{file_name}.tiles").write_bytes(tdef_bytes(tilesets))
        lines.append(f"tiledef={file_name} {number}")
    (d / "42" / "mod.info").write_text("\n".join(lines) + "\n")


def main():
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".local/scratch/tile_mods")
    root.mkdir(parents=True, exist_ok=True)
    write_mod(root, "T40", [("pzr_e20", 100, E20_MAIN), ("pzr_e20b.patch", 101, E20_PATCH)])
    write_mod(root, "T41", [("pzr_e20c", 100, E20_SECOND)])
    print(f"wrote {root}/T40 and {root}/T41")


if __name__ == "__main__":
    main()
