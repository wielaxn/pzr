#!/usr/bin/env python3
"""Recompute every sprite of spec/data/tile-definitions.md from the install's tile definition files and entity
scripts, and compare it with a golden tiles_dump run. Evidence tool for the spec writer; written from the spec's
rules. Python 3.11+, standard library only.

    python3 tests/oracle/tiles/check_rules.py [--golden RUN_DIR] [--media DIR] [--show N]

Prints the number of sprites whose name table entry, id, type, properties, flags, grid or derived getters differ
from the golden, by field, and the first differences.
"""
import argparse
import collections
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzscript  # noqa: E402
import pztiles  # noqa: E402

# Spec F3: stock files in load order with their file numbers.
STOCK_FILES = [("newtiledefinitions.tiles", 1), ("tiledefinitions_erosion.tiles", 2),
               ("tiledefinitions_overlays.tiles", 4), ("tiledefinitions_b42chunkcaching.tiles", 5),
               ("tiledefinitions_noiseworks.patch.tiles", -1), ("jumbo_trees_big.tiles", 6),
               ("jumbo_trees.tiles", 8)]
FACES = ("N", "E", "S", "W")
OFFSET_KEYS = ("Noffset", "Soffset", "Woffset", "Eoffset")
LIGHT_KEYS = ("lightR", "lightG", "lightB")
SERVER_TEXTURE_VALUES = {"hasNoTextures": "b:true", "getFrameCount": "n:1", "hasAnimation": "b:false"}
FASCIA_EDGES = ("West", "North", "East", "South", "NorthWestCorner", "NorthEastCorner", "SouthEastCorner",
                "SouthWestCorner", "NorthAndWest", "NorthAndEast", "SouthAndEast", "SouthAndWest")


def sprite_id(file_number, tileset_number, index):
    """Spec F5."""
    if file_number == 1:
        return (tileset_number - 1) * 1024 + index
    return 1048576 + (file_number - 2) * 262144 + (tileset_number - 1) * 512 + index


class Sprite:
    def __init__(self, name, sid, tileset, index):
        self.name, self.id, self.tileset, self.index = name, sid, tileset, index
        self.type = "MAX"
        self.props = {}          # key -> stored value text
        self.flags = set()
        self.parent = None
        self.grid = None


class World:
    def __init__(self, flag_names, object_types):
        self.flag_names = flag_names            # index order
        self.flag_set = set(flag_names)
        self.object_types = set(object_types) - {"MAX"}
        self.values = {}                        # key -> registered values (first seen order)
        self.sprites = {}

    # Spec V1 to V4: the value registry.
    def register(self, key, value):
        lst = self.values.setdefault(key, [])
        if value not in lst:
            lst.append(value)

    def stored(self, key, value):
        """What a property set to value reads back as (V5)."""
        lst = self.values[key]
        if not lst:
            return ""
        return value if value in lst else lst[0]

    def set_prop(self, spr, key, value, flag_check=True):
        """Spec P1: a key that names a flag sets the flag; otherwise a registered key stores the value."""
        if flag_check and key in self.flag_set:
            spr.flags.add(key)
            return
        if key in self.values:
            spr.props[key] = self.stored(key, value)

    def unset_prop(self, spr, key):
        spr.props.pop(key, None)


def load_registry(world, files, entity_names):
    for path, _ in files:
        _, sets = pztiles.read_binary(path)
        for ts in sets:
            for tile in ts["tiles"]:
                for k, v in tile:
                    world.register(k.strip(), v.strip())
    # Spec V3: values the game adds after reading the files.
    for k, v in (("WindowN", "WindowN"), ("WindowW", "WindowW"), ("DoorWallN", "DoorWallN"),
                 ("DoorWallW", "DoorWallW"), ("WallSE", "WallSE")):
        world.values[k].append(v)
    for k in OFFSET_KEYS:
        world.values[k] = [str(i) for i in range(-96, 97)]
    for v in ("5", "6", "7", "8"):
        world.values["tree"].append(v)
    for k in LIGHT_KEYS:
        world.values[k].append("0")
    for i in range(97):
        for k in ("ItemHeight", "Surface"):
            if str(i) not in world.values[k]:
                world.values[k].append(str(i))
    world.values["EntityScriptName"] = list(entity_names)


WALL_RULES = {  # Spec P5: key -> (flags, becomes a wall, stored as property "")
    "WallN": (("collideN", "cutN"), True, True),
    "WallNTrans": (("collideN", "cutN", "transparentN"), True, True),
    "WallW": (("collideW", "cutW"), True, True),
    "WallWTrans": (("collideW", "transparentW", "cutW"), True, True),
    "DoorWallN": (("cutN",), False, True),
    "DoorWallNTrans": (("cutN", "transparentN"), False, True),
    "DoorWallW": (("cutW",), False, True),
    "DoorWallWTrans": (("cutW", "transparentW"), False, True),
    "WallNW": (("collideN", "cutN", "collideW", "cutW"), True, True),
    "WallNWTrans": (("collideN", "cutN", "collideW", "transparentN", "transparentW", "cutW"), True, True),
    "UnbreakableWindowW": (("canPathW", "collideW", "cutW", "transparentW"), True, False),
    "UnbreakableWindowN": (("canPathN", "collideN", "cutN", "transparentN"), True, False),
    "UnbreakableWindowNW": (("cutN", "transparentN", "collideN", "collideW", "cutW"), True, False),
    "cutW": (("cutW",), False, False),
    "cutN": (("cutN",), False, False),
    "CantClimb": (("CantClimb",), False, False),
    "NoWallLighting": (("NoWallLighting",), False, False),
}
# Keys whose value the sprite keeps in its own fields only (P3): not stored as properties.
FIELD_ONLY = {"firerequirement", "fireRequirement", "BurntTile", "FloorHeight"}


def apply_pair(world, spr, tileset_name, key, value):
    """Spec P1 to P8 for one key and value."""
    if key in world.object_types:                                           # P2
        if not (spr.type in ("doorW", "doorN") and key == "wall"):
            spr.type = key
        if key in ("doorW", "doorN"):
            spr.flags.add(key)
    elif key in FIELD_ONLY:                                                 # P3
        if key == "FloorHeight":
            if value == "OneThird":
                spr.flags.add("FloorHeightOneThird")
            elif value == "TwoThirds":
                spr.flags.add("FloorHeightTwoThirds")
    else:
        world.set_prop(spr, key, value)                                     # P1
        if key in ("WindowN", "WindowW"):
            world.set_prop(spr, key, value, flag_check=False)               # P4
    if key == "tree":                                                       # P6
        tree_value = "1" if spr.name == "e_riverbirch_1_1" else value
        world.set_prop(spr, "tree", tree_value)
        spr.flags.add("blocksight")
        size = 4 if tileset_name.startswith("vegetation_trees") else int(tree_value)
        size = max(1, min(4, size))
        if size in (1, 2):
            spr.flags.discard("blocksight")
        world.set_prop(spr, "MaterialType", "Wood_Solid")
    if key == "interior" and value == "false":                              # P7
        spr.flags.add("exterior")
    if key == "HoppableN":
        spr.flags.update(("collideN", "canPathN", "transparentN"))
    if key == "HoppableW":
        spr.flags.update(("collideW", "canPathW", "transparentW"))
    if key == "WallN":
        apply_wall(world, spr, key)
    if key == "CantClimb":
        spr.flags.add("CantClimb")
    elif key.lower() == "container":                                        # P8
        world.set_prop(spr, key, value, flag_check=False)
    elif key in WALL_RULES and key != "WallN":
        apply_wall(world, spr, key)
    elif key in ("windowN", "windowW"):
        side = key[-1]
        world.set_prop(spr, "Window" + side, "Window" + side)
        spr.flags.add("transparent" + side)
        world.set_prop(spr, "Window" + side, "Window" + side, flag_check=False)
    elif key == "WallSE":
        spr.flags.update(("cutW", "WallSE"))
        world.set_prop(spr, "WallSE", "WallSE")
    elif key in ("WindowW", "WindowN"):
        side = key[-1]
        spr.flags.update(("canPath" + side, "collide" + side, "cut" + side, "transparent" + side))
        spr.type = "windowF" + side
        spr.flags.discard("Hoppable" + side)
    elif key == "ForceAmbient":
        spr.flags.add("ForceAmbient")
    if key == "name":
        spr.parent = value


def apply_wall(world, spr, key):
    flags, wall, prop = WALL_RULES[key]
    spr.flags.update(flags)
    if wall:
        spr.type = "wall"
    if prop:
        world.set_prop(spr, key, "", flag_check=False)


def load_file(world, path, file_number):
    """Spec F4 to F8, P1 to P9, D1 (open doors), M1 to M9 (movable groups) for one file."""
    patch = path.name.endswith(".patch.tiles")
    _, sets = pztiles.read_binary(path)
    for ts in sets:
        name = ts["name"].strip()
        buffer = []
        for m, tile in enumerate(ts["tiles"]):
            tile_name = f"{name}_{m}"
            if patch:
                spr = world.sprites.get(tile_name)
                if spr is None:
                    continue
            else:
                sid = sprite_id(file_number, ts["number"], m)
                old = world.sprites.get(tile_name)
                if old is not None:
                    sid = old.id                                            # F6
                spr = Sprite(tile_name, sid, name, m)
                world.sprites[tile_name] = spr
            buffer.append(spr)
            if "damaged" in spr.name or "trash_" in spr.name:               # P9
                world.set_prop(spr, "attachedFloor", "true")
            for k, v in tile:
                apply_pair(world, spr, name, k.strip(), v.strip())
            if any(k in spr.props for k in LIGHT_KEYS):                     # P10
                for k in LIGHT_KEYS:
                    if k not in spr.props:
                        world.set_prop(spr, k, "0")
        open_doors(world, name, buffer)
        movable_groups(world, buffer)


def int_or(text, default):
    try:
        return int(text)
    except (TypeError, ValueError):
        return default


def open_doors(world, tileset_name, buffer):
    """Spec D1 to D3."""
    for spr in buffer:
        if spr.type not in ("doorN", "doorW") or "open" in spr.flags:
            continue
        if "DoubleDoor" in spr.props:
            if int_or(spr.props["DoubleDoor"], -1) >= 5:
                spr.flags.add("open")
        elif "GarageDoor" in spr.props:
            if int_or(spr.props["GarageDoor"], -1) >= 4:
                spr.flags.add("open")
        else:
            other = world.sprites.get(f"{tileset_name}_{spr.index + 2}")
            if other is not None:
                other.type = spr.type
                other.flags.add(spr.type)
                other.flags.add("open")


def movable_groups(world, buffer):
    """Spec M1 to M9."""
    groups = collections.OrderedDict()
    for spr in buffer:
        if "StopCar" in spr.props and spr.type != "tree":                  # M1
            spr.type = "isMoveAbleObject"
        custom = spr.props.get("CustomName")
        if "IsMoveAble" in spr.props:
            if custom and "GroupName" in spr.props:
                groups.setdefault(spr.props["GroupName"] + " " + custom, []).append(spr)
        elif "SpriteGridPos" in spr.props:
            if custom is not None and custom.strip() and "GroupName" in spr.props:
                groups.setdefault(spr.props["GroupName"] + " " + custom, []).append(spr)
    for members in groups.values():
        faces = {f: [] for f in FACES}
        is_grid = members[0].props.get("SpriteGridPos", "None") != "None"
        valid = True
        for spr in members:
            if (spr.props.get("SpriteGridPos", "None") != "None") != is_grid:
                valid = False
                break
            facing = spr.props.get("Facing")
            if facing not in FACES:
                valid = False
                break
            faces[facing].append(spr)
        if not valid:
            continue
        if is_grid:
            make_grids(world, faces, buffer)
        elif len(members) <= 4 and all(len(v) <= 1 for v in faces.values()):
            for spr in members:
                for f in FACES:
                    if faces[f] and faces[f][0] is not spr:
                        world.set_prop(spr, f + "offset", str(buffer.index(faces[f][0]) - buffer.index(spr)))


def make_grids(world, faces, buffer):
    count, grids = 0, {}
    for f in FACES:
        members = faces[f]
        if not members:
            continue
        if count == 0:
            count = len(members)
        if count != len(members):
            return
        levels = []                    # per level: dict pos -> sprite, width, height
        width = height = 0
        for spr in members:
            pos = spr.props["SpriteGridPos"]
            parts = pos.split(",")
            if not 2 <= len(parts) <= 3:
                return
            x, y = int(parts[0]), int(parts[1])
            z = int(parts[2]) if len(parts) == 3 else 0
            if "SpriteGridLevel" in spr.props:
                z = int(spr.props["SpriteGridLevel"])
                if z < 0:
                    return
            while len(levels) <= z:
                levels.append({"cells": {}, "w": 0, "h": 0})
            level = levels[z]
            if pos in level["cells"]:
                return
            level["cells"][pos] = (x, y, spr)
            level["w"], level["h"] = max(level["w"], x + 1), max(level["h"], y + 1)
            width, height = max(width, level["w"]), max(height, level["h"])
        if width <= 0 or height <= 0 or not levels or any(l["w"] <= 0 or l["h"] <= 0 or not l["cells"] for l in levels):
            return
        cells = [None] * (width * height * len(levels))
        for z, level in enumerate(levels):
            for x, y, spr in level["cells"].values():
                if 0 <= x < width and 0 <= y < height:
                    cells[x + y * width + z * width * height] = spr
        for z in range(len(levels)):
            if not any(cells[z * width * height:(z + 1) * width * height]):
                return
        grids[f] = {"w": width, "h": height, "levels": len(levels), "cells": cells}
    if count == 0:
        return
    for f, grid in grids.items():
        anchor = next((s for s in grid["cells"][:grid["w"] * grid["h"]] if s is not None), None)
        grid["anchor"] = anchor
    for f, grid in grids.items():
        for spr in grid["cells"]:
            if spr is None:
                continue
            spr.grid = grid
            for g, other in grids.items():
                if g != f:
                    world.set_prop(spr, g + "offset", str(other["anchor"].index - spr.index))


def entity_sprites(scripts):
    """(entity names in load order, {sprite name: entity name}) from SpriteConfig components (spec E1)."""
    names, owner = [], {}
    for _, path in pzscript.script_files(scripts):
        for module in pzscript.parse_file(open(path, encoding="latin-1").read()):
            for block in module.children:
                if block.kind != "entity":
                    continue
                names.append(block.name)
                for comp in block.children:
                    if comp.kind == "component" and comp.name == "SpriteConfig":
                        for row in walk_rows(comp):
                            for word in row.split():
                                if word.lower() not in ("true", "false"):
                                    owner[word] = block.name
    return names, owner


def walk_rows(block):
    for k, v in block.entries:
        if k.lower() == "row" and v:
            yield v
    for child in block.children:
        yield from walk_rows(child)


def mod_tile_files(mods_dir, mods):
    """Spec F10, F11: tiledef lines of each mod in load order; a file number used before is skipped; a line with a
    number outside 100..8189 or without two words makes the whole mod unavailable."""
    files, used = [], set()
    for mod in mods:
        root = mods_dir / mod / "42"
        lines = [l for l in (root / "mod.info").read_text().splitlines() if "tiledef=" in l]
        entries = []
        for line in lines:
            words = line.replace("tiledef=", "").split()
            if len(words) != 2 or not words[1].lstrip("-").isdigit() or not 100 <= int(words[1]) <= 8189:
                entries = None
                break
            entries.append((words[0], int(words[1])))
        for name, number in entries or []:
            if number in used:
                continue
            files.append((root / "media" / f"{name}.tiles", number))
            used.add(number)
    return files


def build(media, flag_names, object_types, mod_files=()):
    world = World(flag_names, object_types)
    files = [(media / "tile_definitions" / f, n) for f, n in STOCK_FILES] + list(mod_files)
    entity_names, owner = entity_sprites(media / "scripts")
    load_registry(world, files, entity_names)
    for path, n in files[:len(STOCK_FILES)]:
        load_file(world, path, n)
    jumbo = Sprite("jumbo_tree_01_0", 7 * 512 * 512 + 6144, None, 0)     # F9
    jumbo.type = "tree"
    world.set_prop(jumbo, "tree", "4")
    jumbo.flags.add("blocksight")
    world.sprites[jumbo.name] = jumbo
    for path, n in mod_files:                                               # F10 (after the stand-in tree)
        load_file(world, path, n)
    for sprite_name, entity in owner.items():                               # E1
        spr = world.sprites.get(sprite_name)
        if spr is not None:
            world.set_prop(spr, "EntityScriptName", entity)
            spr.flags.add("EntityScript")
    for spr in world.sprites.values():
        if spr.name.startswith("fixtures_railings_01"):                     # L1
            spr.flags.add("NeverCutaway")
        spr.flags.discard("HasLightOnSprite")                               # L2 (server: no textures)
    apply_custom_tile_props(world, media / "lua" / "shared" / "Util" / "CustomTileProps.lua")
    return world


def custom_tile_props(path):
    """The three tables of the shipped start-up file (read as data): set pairs, removed keys, set flags."""
    text = path.read_text(encoding="latin-1")
    text = re.sub(r"--\[\[.*?\]\]", "", text, flags=re.S)      # block comments
    text = re.sub(r"--[^\n]*", "", text)                        # line comments
    pattern = re.compile(r'CustomTileProps_(SetPair|RemovePair|SetFlag)\["([^"]+)"\]\s*=\s*\{(.*?)\}', re.S)
    tables = {"SetPair": {}, "RemovePair": {}, "SetFlag": {}}
    for kind, name, body in pattern.findall(text):
        if kind == "SetPair":
            tables[kind][name] = re.findall(r'(\w+)\s*=\s*"([^"]*)"', body)
        elif kind == "RemovePair":
            tables[kind][name] = re.findall(r'"([^"]*)"', body)
        else:
            tables[kind][name] = re.findall(r'IsoFlagType\.(\w+)', body)
    return tables


def apply_custom_tile_props(world, path):
    """Spec L3: the shipped Lua's server start handler (pairs with flag check, removals, flags)."""
    tables = custom_tile_props(path)
    for name, pairs in tables["SetPair"].items():
        for k, v in pairs:
            world.set_prop(world.sprites[name], k, v)
    for name, keys in tables["RemovePair"].items():
        for k in keys:
            world.unset_prop(world.sprites[name], k)
    for name, flags in tables["SetFlag"].items():
        world.sprites[name].flags.update(flags)


def surface_values(props):
    """Spec G4."""
    def small(key):
        v = int_or(props.get(key), None)
        return v if v is not None and 0 <= v <= 127 else 0
    def clamp(key):
        return max(0, min(100, int_or(props.get(key), 0)))
    return {"getSurface": small("Surface"), "getItemHeight": small("ItemHeight"),
            "isTable": "IsTable" in props, "isTableTop": "IsTableTop" in props,
            "isSurfaceOffset": "IsSurfaceOffset" in props,
            "getStackReplaceTileOffset": int_or(props.get("StackReplaceTileOffset"), 0),
            "props:getSlopedSurfaceHeightMin": clamp("SlopedSurfaceHeightMin"),
            "props:getSlopedSurfaceHeightMax": clamp("SlopedSurfaceHeightMax")}


def expected_values(spr):
    """Spec G1 to G5 (sprite getters)."""
    out = {"getName": "s:" + spr.name, "getID": f"n:{spr.id}", "getTileType": "o:" + spr.type,
           "getType": "o:" + spr.type,
           "isMoveWithWind": f"b:{str('MoveWithWind' in spr.props).lower()}",
           "isWallSE": f"b:{str('WallSE' in spr.flags).lower()}",
           "shouldHaveCollision": "b:" + str(bool(spr.flags & {"solid", "solidtrans", "WallN", "WallNW", "WallW",
                                                                   "collideN", "collideW"})).lower()}
    if spr.parent is not None:
        out["getParentObjectName"] = "s:" + spr.parent
    if spr.props.get("Facing") in FACES:
        out["getFacing"] = "o:" + spr.props["Facing"]
    if spr.props.get("FasciaEdge") in FASCIA_EDGES:                         # G3
        out["getFasciaEdge"] = "o:" + spr.props["FasciaEdge"]
    tail = spr.name.rsplit("_", 1)
    if len(tail) == 2 and tail[0] and tail[1].isdigit():
        out["getSheetGridIdFromName"] = f"n:{int(tail[1])}"
    direction = spr.props.get("SlopedSurfaceDirection")
    if direction is not None and direction.strip().upper() in ("N", "NW", "W", "SW", "S", "SE", "E", "NE"):
        out["getSlopedSurfaceDirection"] = "o:" + direction.strip().upper()
    for k, v in surface_values(spr.props).items():
        out[k] = f"b:{str(v).lower()}" if isinstance(v, bool) else f"n:{v}"
    return out


def number_equal(a, b):
    if a.startswith("n:") and b.startswith("n:"):
        try:
            return float(a[2:]) == float(b[2:])
        except ValueError:
            return False
    return a == b


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path)
    ap.add_argument("--media", type=Path)
    ap.add_argument("--show", type=int, default=8)
    ap.add_argument("--explore", type=Path, help="explore run whose out lines are sprite lines (experiment E20)")
    ap.add_argument("--mods-dir", type=Path, default=ROOT / ".local" / "scratch" / "tile_mods")
    ap.add_argument("--mods", default="", help="comma-separated mod folder names, in load order")
    args = ap.parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    media = args.media or Path(cfg["install"]["oracle"]) / "media"
    golden = args.golden or sorted(p for p in (Path(cfg["scratch"]["golden"]) / "tiles_dump").glob("2*"))[-1]
    rows = [json.loads(line) for line in open(golden / "snapshots.jsonl")]
    meta = next(r for r in rows if r["kind"] == "meta")
    oracle = {r["name"]: r for r in rows if r["kind"] == "sprite"}
    mod_files = mod_tile_files(args.mods_dir, [m for m in args.mods.split(",") if m])
    if args.explore:
        lines = [json.loads(line) for line in open(args.explore / "snapshots.jsonl")]
        oracle = {}
        for x in lines:
            if x.get("kind") == "out" and x["text"].startswith("{"):
                y = json.loads(x["text"])
                oracle[y["name"]] = y
        golden = args.explore
    world = build(media, meta["flag_types"][:-1] if meta["flag_types"][-1] == "MAX" else meta["flag_types"],
                  meta["object_types"], mod_files)
    if args.explore:
        world.sprites = {k: v for k, v in world.sprites.items() if k in oracle}
    flag_index = {n: i for i, n in enumerate(meta["flag_types"])}
    diffs = collections.Counter()
    shown = collections.defaultdict(list)

    def differ(field, name, want, got):
        diffs[field] += 1
        if len(shown[field]) < args.show:
            shown[field].append(f"{name}: engine-rule {want!r} oracle {got!r}")

    extra = sorted(set(oracle) - set(world.sprites))
    missing = sorted(set(world.sprites) - set(oracle))
    for name in sorted(set(oracle) & set(world.sprites)):
        spr, got = world.sprites[name], oracle[name]
        if spr.id != got["id"]:
            differ("id", name, spr.id, got["id"])
        want_props = sorted([k, v] for k, v in spr.props.items())
        if want_props != got["props"]:
            differ("props", name, want_props, got["props"])
        want_flags = sorted(spr.flags, key=lambda f: flag_index[f])
        if want_flags != got["flags"]:
            differ("flags", name, want_flags, got["flags"])
        values = got.get("values", {})
        want_values = expected_values(spr)
        want_values.update(SERVER_TEXTURE_VALUES)                           # G6
        for k in sorted(set(want_values) | set(values)):
            if k not in values or k not in want_values or not number_equal(want_values[k], values[k]):
                differ("values:" + k, name, want_values.get(k), values.get(k))
        want_grid = None
        if spr.grid is not None:
            g = spr.grid
            i = g["cells"].index(spr)
            plane = g["w"] * g["h"]
            want_grid = {"w": g["w"], "h": g["h"], "levels": g["levels"], "x": i % plane % g["w"],
                         "y": i % plane // g["w"], "z": i // plane, "index": i, "count": len(g["cells"]),
                         "anchor": g["anchor"].name}
        if want_grid != got.get("grid"):
            differ("grid", name, want_grid, got.get("grid"))
    print(f"golden {golden.name}: oracle sprites {len(oracle)}, rule sprites {len(world.sprites)}, "
          f"only in oracle {len(extra)} {extra[:5]}, only in rules {len(missing)} {missing[:5]}")
    for field, n in sorted(diffs.items()):
        print(f"  {field}: {n} sprites differ")
        for line in shown[field]:
            print("     " + line[:400])
    if not diffs:
        print("  0 differences")
    return 1 if diffs else 0


if __name__ == "__main__":
    sys.exit(main())
