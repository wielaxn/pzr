"""Predict the `map_dump` golden lines from the install's map files and the `tiles_dump` golden, with the rules of
spec/data/map-files.md (combination W1 to W9, sample S1 to S3, object creation O1 to O14). Used by
`tools/oracle/pzmap.py dump`; the output is in the engine format of tools/parity/map_files/README.md, so the
harness compare can check this reference reader exactly like the engine. Python 3.11+, standard library only.
"""
import json
from pathlib import Path

import pzmap

ROOT = Path(__file__).resolve().parents[2]
CELL_SQUARES = pzmap.CELL_SQUARES


# ------------------------------------------------------------------------------------------------- sprite database

class Sprite:
    __slots__ = ("name", "id", "type", "props", "flags", "placement_cut")

    def __init__(self, line):
        self.name = line["name"]
        self.id = line["id"]
        t = line["values"].get("getTileType", "o:MAX")
        self.type = t[2:]
        self.props = dict(line["props"])
        self.flags = set(line["flags"])
        self.placement_cut = "cutW" in self.flags or "cutN" in self.flags   # rule O6: read from the definition, never updated

    @staticmethod
    def missing():
        m = Sprite.__new__(Sprite)
        m.name, m.id, m.type, m.props, m.flags, m.placement_cut = None, -1, "MAX", {}, set(), False
        return m

    def has(self, flag):
        return flag in self.flags

    def prop(self, key):
        return self.props.get(key)


def latest_golden(scenario):
    import tomllib
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    base = Path(cfg["scratch"]["golden"]) / scenario
    for d in sorted((p for p in base.glob("2*")), reverse=True):
        try:
            if json.loads((d / "meta.json").read_text()).get("valid"):
                return d
        except (OSError, ValueError):
            continue
    raise SystemExit(f"no valid {scenario} golden run")


class Sprites:
    def __init__(self, tiles_run):
        self.by_name, self.by_id = {}, {}
        for raw in open(Path(tiles_run) / "snapshots.jsonl"):
            line = json.loads(raw)
            if line.get("kind") != "sprite" or not line["name"]:
                continue
            s = Sprite(line)
            self.by_name[s.name] = s
            self.by_id.setdefault(s.id, s)
        self.window_variant = {}   # variant sprite name -> (intact window sprite, glass removed?)
        for s in self.by_name.values():
            if not (s.has("windowW") or s.has("windowN")):
                continue
            for key, glass in (("SmashedTileOffset", False), ("GlassRemovedOffset", True)):
                offset = int_or_zero(s.prop(key))
                if offset:
                    v = self.offset_sprite(s, offset)
                    if v is not None:
                        if glass or v.name not in self.window_variant or not self.window_variant[v.name][1]:
                            self.window_variant[v.name] = (s, glass)

    def make_window(self, s):
        """Rule O5: making a window object changes the sprite definitions: the window sprite gets the cut and
        window flags of its side, and its open, smashed and glass-removed sprites take all its properties, flags
        and object type."""
        north = s.has("windowN")
        s.flags -= {"cutN", "cutW"}
        s.flags |= {"cutN", "windowN"} if north else {"cutW", "windowW"}
        smashed = self.offset_sprite(s, int_or_zero(s.prop("SmashedTileOffset")))
        opened = self.offset_sprite(s, int_or_zero(s.prop("OpenTileOffset")))
        if "GlassRemovedOffset" in s.props:
            glass = self.offset_sprite(s, int_or_zero(s.prop("GlassRemovedOffset")))
        else:
            glass = smashed
        for other in (smashed, opened, glass):
            if other is not None and other is not s:
                other.props.update(s.props)
                other.flags |= s.flags
                other.type = s.type

    def offset_sprite(self, s, offset):
        """The sprite named like s with its tile index moved by offset (rule O2)."""
        if "_" not in s.name:
            return None
        stem, _, index = s.name.rpartition("_")
        try:
            return self.by_name.get(f"{stem}_{int(index.strip()) + offset}")
        except ValueError:
            return None


def garage_closed(sprite):
    """A garage door part that counts as a wall for overlays: GarageDoor 1 to 6, closed, or open and 4 or more."""
    g = int_or_zero(sprite.prop("GarageDoor"))
    return 1 <= g <= 6 and (not sprite.has("open") or g >= 4)


def curtain_open_sprite(sprites, s, tile):
    """Rule O9: a curtain starts open; a tile whose index modulo 8 is 0 to 3 is a closed curtain, shown by the
    sprite four indices later."""
    index = int_or_zero(tile.rpartition("_")[2])
    if index % 8 <= 3:
        return sprites.offset_sprite(s, 4) or Sprite.missing()
    return None


def int_or_zero(text):
    try:
        return int(str(text).strip())
    except (TypeError, ValueError):
        return 0


# ------------------------------------------------------------------------------------------------- object creation

class Obj:
    def __init__(self, sprite, kind, tile):
        self.sprite, self.kind, self.tile = sprite, kind, tile
        self.attached, self.containers, self.special = [], [], False
        self.shown = None      # rule O2: a window made from a smashed or glass-removed tile shows that tile

    def json(self):
        name = self.shown.name if self.shown else (self.sprite.name if self.sprite else None)
        out = {"s": name, "t": self.kind}
        if self.tile != name:
            out["tile"] = self.tile
        if self.attached:
            out["a"] = [a.name for a in self.attached]
        if self.containers:
            out["c"] = list(self.containers)
        if self.special:
            out["sp"] = True
        return out


NO_CONTAINER_TYPES = {"fruitbusha", "fruitbushb", "fruitbushc", "fruitbushd", "fruitbushe", "corn"}
STOVE_CONTAINERS = {"stove", "toaster", "coffeemaker", "microwave"}
CAMPFIRE_EXCEPTIONS = {"camping_01_04", "camping_01_05", "camping_01_06"}


def object_kind(sprite):
    """Rule O4: the kind of object a sprite makes, or an attach rule ('attach-...')."""
    t = sprite.type
    container = sprite.prop("container") if sprite.has("container") else None
    if t in ("doorW", "doorN"):
        return "Door"
    if t == "lightswitch":
        return "LightSwitch"
    if t in ("curtainN", "curtainS", "curtainE", "curtainW"):
        return "Curtain"
    if sprite.has("windowW") or sprite.has("windowN"):
        return "Window"
    if sprite.has("WindowW") or sprite.has("WindowN"):
        return "attach-windowframe"
    if container in ("barbecue", "barbecuepropane"):
        return "Barbecue"
    if container == "fireplace":
        return "Fireplace"
    if container == "campfire" and sprite.name not in CAMPFIRE_EXCEPTIONS:
        return "Fireplace"
    if sprite.prop("container") == "brazier":
        return "Fireplace"
    if sprite.prop("IsoType") == "IsoCombinationWasherDryer":
        return "CombinationWasherDryer"
    if container == "clothingdryer":
        return "ClothingDryer"
    if container == "clothingwasher":
        return "ClothingWasher"
    if container == "woodstove":
        return "Fireplace"
    if container in STOVE_CONTAINERS:
        return "Stove"
    if t == "jukebox":
        return "Jukebox"
    if t == "radio":
        return "Radio"
    if "signal" in sprite.props:
        return {"radio": "Radio", "tv": "Television"}.get(sprite.prop("signal"), "none")
    if "Countertop" in sprite.props:
        return "attach-countertop"
    if sprite.has("WallOverlay"):
        return "attach-wall"
    if sprite.has("FloorOverlay"):
        return "attach-floor"
    if sprite.prop("CustomName") == "Mannequin":
        return "Mannequin"
    if t == "tree":
        return "Tree"
    return "IsoObject"


SPECIAL_KINDS = {"Door", "Curtain", "Window"}


class Square:
    def __init__(self, sprites):
        self.sprites = sprites
        self.objects = []

    def floor(self):
        for o in self.objects:
            if o.sprite and o.sprite.has("solidfloor"):
                return o
        return None

    def last(self, test):
        for o in reversed(self.objects):
            if o.sprite and test(o):
                return o
        return None

    def add(self, obj):
        """Rule O6: walls, door frames and wall-ordered sprites go before the last door; others at the end."""
        s = obj.sprite
        index = len(self.objects)
        is_door = s.type in ("doorN", "doorW")
        wall_like = (not is_door) and (s.placement_cut or s.type in ("doorFrN", "doorFrW")
                                       or "TreatAsWallOrder" in s.props)
        if wall_like:
            doors = [i for i, o in enumerate(self.objects) if o.sprite and o.sprite.type in ("doorN", "doorW")]
            if doors:
                index = doors[-1]
        if index == len(self.objects):
            self.objects.append(obj)
            if obj.kind in SPECIAL_KINDS:
                obj.special = True
        else:
            self.objects.insert(index, obj)

    def place(self, name):
        """Rules O1 to O13 for one tile name."""
        s = self.sprites.by_name.get(name)
        if s is None:
            return
        tile = name
        placed = s
        variant = self.sprites.window_variant.get(s.name)
        if variant is not None:
            s = variant[0]
        if s.has("solidfloor") and s.has("diamondFloor") and not s.has("transparentFloor"):
            f = self.floor()
            if f is not None and f.sprite.has("diamondFloor"):
                if not f.sprite.has("EntityScript"):
                    f.attached = []
                    f.sprite = s
                    return
                self.objects.remove(f)
        kind = object_kind(s)
        if kind == "attach-windowframe":
            wall = self.last(lambda o: o.sprite.type == "wall" and (
                (o.sprite.has("cutW") and s.has("WindowW")) or (o.sprite.has("cutN") and s.has("WindowN"))))
            if wall is not None:
                wall.attached.append(s)
                return
            kind = "IsoWindowFrame"
        elif kind == "attach-countertop":
            host = self.last(lambda o: "CountertopAttach" in o.sprite.props)
            if host is not None:
                host.attached.append(s)
                return
            kind = "IsoObject"
        elif kind == "attach-wall":
            host = self.wall_host(s)
            if host is not None:
                host.attached.append(s)
                return
            o = Obj(s, "IsoObject", tile)
            self.add(o)
            return
        elif kind == "attach-floor":
            f = self.floor()
            if f is not None:
                f.attached.append(s)
            return
        elif kind == "Tree":
            if s.name.startswith("vegetation_trees"):
                f = self.floor()
                if f is None or not f.sprite.name.startswith("blends_natural"):
                    return
            for i, o in enumerate(self.objects):
                if o.kind == "Tree":
                    del self.objects[i]
                    break
        o = Obj(s, kind, tile)
        if variant is not None and kind == "Window":
            o.shown = placed
        if kind == "Window":
            self.sprites.make_window(s)
        if kind == "Curtain":
            o.shown = curtain_open_sprite(self.sprites, s, tile)
        if s.has("container") and s.prop("container") not in NO_CONTAINER_TYPES:
            o.containers.append(s.prop("container"))
        if "Freezer" in s.props:
            o.containers.append("freezer")
        self.add(o)

    def first(self, test):
        for o in self.objects:
            if o.sprite and test(o):
                return o
        return None

    def wall_host(self, s):
        """Rule O10: the object a wall overlay attaches to."""
        if s.has("attachedSE"):
            return self.first(lambda o: o.sprite.has("WallSE"))
        for side, north in (("attachedW", False), ("attachedN", True)):
            if s.has(side):
                cut, frame, door = ("cutN", "WindowN", "doorN") if north else ("cutW", "WindowW", "doorW")
                return (self.first(lambda o: o.sprite.has(cut) and not o.sprite.has("WallSE"))
                        or self.first(lambda o: o.kind == "Window" and o.special and o.sprite.has(frame)
                                      and o.sprite.has("windowN") == north)
                        or self.first(lambda o: o.kind == "Door" and o.sprite.type == door and garage_closed(o.sprite)))
        return self.last(lambda o: o.sprite.has("cutW") or o.sprite.has("cutN"))

    def fix_stackable(self):
        """Rule O13."""
        for o in self.objects:
            if o.sprite is None:
                continue
            offset = int_or_zero(o.sprite.prop("StackReplaceTileOffset"))
            if offset:
                o.sprite = self.sprites.by_id.get(o.sprite.id + offset)


# ------------------------------------------------------------------------------------------------------- the dump

def sample_chunks(cells, buildings):
    """Rules S1, S2: the sampled chunks, sorted by (wy, wx), with the first reason."""
    want = {}
    for cx, cy in cells:
        if (cx + cy) % 2 == 0:
            key = (cx * 32 + (cx * 7 + cy * 13) % 32, cy * 32 + (cx * 11 + cy * 3) % 32)
            want.setdefault(key, "S1")
    for b in buildings:
        if b["basement"]:
            continue
        lattice = (b["x"] // 8) % 16 == 0 and (b["y"] // 8) % 16 == 0
        tall = b["max_level"] >= 8 or b["min_level"] <= -2
        if lattice or tall:
            for wy in range(b["y"] // 8, (b["y2"] - 1) // 8 + 1):
                for wx in range(b["x"] // 8, (b["x2"] - 1) // 8 + 1):
                    want.setdefault((wx, wy), "S2tall" if tall else "S2")
    return sorted(want.items(), key=lambda kv: (kv[0][1], kv[0][0]))


def chunk_intensity(folders, cx, cy, chx, chy):
    """Rule Z2: the stored zombie intensity of a chunk, from the first folder (top priority first) whose legacy
    300-square cell table holds the chunk's corner square; 0 when none does."""
    x300 = (cx * CELL_SQUARES + chx * 8) // 300
    y300 = (cy * CELL_SQUARES + chy * 8) // 300
    top = next(i for i, f in enumerate(folders) if (cx, cy) in f.cell_set)
    for f in folders[top:]:
        if f.has300(x300, y300) and (cx, cy) in f.cell_set:
            return f.header(cx, cy)["intensity"][(chx, chy)]
    return 0


def building_levels(world, b):
    levels = [world.rooms[r]["level"] for r in b["rooms"]]
    return (min(levels + [100]), max(levels + [-100]))


def building_lines(world, b):
    """The building line of b and the room lines of its rooms and outside areas (rules R1 to R3, H4)."""
    b["min_level"], b["max_level"] = building_levels(world, b)
    b["basement"] = bool(b["rooms"]) and world.rooms[b["rooms"][0]]["level"] < 0
    lines = [{"kind": "building", "id": str(b["id"]), "x": b["x"], "y": b["y"], "x2": b["x2"], "y2": b["y2"],
              "min_level": b["min_level"], "max_level": b["max_level"], "basement": b["basement"],
              "rooms": [str(r) for r in b["rooms"]], "emptyoutside": [str(r) for r in b["emptyoutside"]]}]
    for rid in b["rooms"] + b["emptyoutside"]:
        r = world.rooms[rid]
        lines.append({"kind": "room", "id": str(rid), "name": r["name"], "level": r["level"],
                      "rects": [list(x) for x in r["rects"]], "x": r["x"], "y": r["y"], "x2": r["x2"],
                      "y2": r["y2"], "area": r["area"], "emptyoutside": r["name"].lower() == pzmap.EMPTY_OUTSIDE,
                      "building": str(b["id"]),
                      "objects": [[t, x - r["x"], y - r["y"]] for t, x, y in r["objects"]]})
    return lines


def cell_line(world, cx, cy):
    """Rules R7, Z1, Z2."""
    text = "".join(f"{chunk_intensity(world.folders, cx, cy, i % 32, i // 32):02x}" for i in range(1024))
    return {"kind": "cell", "x": cx, "y": cy, "rooms": world.cell_room_count.get((cx, cy), 0),
            "buildings": len(world.cell_buildings.get((cx, cy), [])), "intensity": text}


def chunk_lines(world, sprites, wx, wy, why):
    """The chunk line and square lines of chunk (wx, wy) (rules W3, O1 to O17, R4)."""
    tiles = world.squares_of_chunk(wx, wy)
    squares, exists = {}, set()
    for (x, y, z) in sorted(tiles, key=lambda k: (k[2], k[0], k[1])):
        sq = Square(sprites)
        for name in tiles[(x, y, z)]:
            sq.place(name)
        sq.fix_stackable()
        squares[(x, y, z)] = sq
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if 0 <= x + dx < 8 and 0 <= y + dy < 8:
                    exists.add((x + dx, y + dy, z))
    zs = [k[2] for k in exists] + [0]
    empty = sum(1 for k in exists if k not in squares or not squares[k].objects)
    lines = [{"kind": "chunk", "wx": wx, "wy": wy, "why": why, "loaded": True, "min_level": min(zs),
              "max_level": max(zs), "empty_squares": empty}]
    for (x, y, z), sq in sorted(squares.items(), key=lambda kv: (kv[0][2], kv[0][1], kv[0][0])):
        if not sq.objects:
            continue
        ax, ay = wx * 8 + x, wy * 8 + y
        room = world.room_at(ax, ay, z)
        lines.append({"kind": "square", "x": ax, "y": ay, "z": z, "room": str(room["id"]) if room else "-1",
                      "objects": [o.json() for o in sq.objects]})
    return lines


def predict(args):
    media = pzmap.install_media()
    folders = [pzmap.MapFolder(media / "maps" / d) for d in pzmap.lot_directories(media / "maps", "Muldraugh, KY")]
    world = pzmap.World(folders)
    sprites = Sprites(latest_golden("tiles_dump"))
    lines = [{"kind": "meta", "lot_directories": [f.name for f in folders], "cell_squares": CELL_SQUARES,
              "chunk_squares": pzmap.CHUNK_SQUARES, "cell_chunks": pzmap.CELL_CHUNKS}]
    for b in world.buildings:
        lines += building_lines(world, b)
    cells = sorted({c for f in folders for c in f.cells}, key=lambda c: (c[1], c[0]))
    for cx, cy in cells:
        lines.append(cell_line(world, cx, cy))
    for (wx, wy), why in sample_chunks(cells, world.buildings):
        lines += chunk_lines(world, sprites, wx, wy, why)
    out = args.out or (ROOT / ".local" / "engine" / "map_dump_reference.jsonl")
    out.parent.mkdir(parents=True, exist_ok=True)
    with open(out, "w") as f:
        for line in lines:
            f.write(json.dumps(line, separators=(",", ":")) + "\n")
    print(f"wrote {len(lines)} lines to {out}")
    return 0
