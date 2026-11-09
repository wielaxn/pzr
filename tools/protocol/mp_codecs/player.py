"""Codecs of the "world/player" area of the multiplayer research: player appearance and state sync (spec/protocol/sync-player.md).

Packets: 15 player data request, 16 human visual, 17 sync clothing, 18 sync visuals, 20 add xp multiplier, 21 halo text, 25 attached item,
26 variable sync, 27 sync player stats, 28 sync player fields, 29 to 32 foraging, 33 drop held items, 34 clothing wetness, 38 hidden authors,
209 and 210 as the server relays them. Importing registers the codecs in packets.CODECS (like packets_second.py).
Each codec decodes into a plain dict and encodes the dict back to the same bytes (booleans keep their raw byte). A saved item
(the item save format) is kept as `_tail` hex because it is specified elsewhere (spec/protocol/sync-items.md).
"""
from __future__ import annotations

from packets import Reader, Writer, codec, Unsupported, _tail, _put_tail, read_lua_table, write_lua_table

BODY_PARTS = 18          # blood, dirt and hole arrays have one byte per body part of the blood list (Hand_L ... Back)
STAT_COUNT = 24          # stats in the fixed alphabetical order used by the stat sync bit set


# ------------------------------------------------------------------------------------------------ small ones

@codec(15, "c2s")
class PlayerDataRequest:
    @staticmethod
    def decode(r): return {"player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"])


@codec(20, "s2c")
class AddXpMultiplier:
    @staticmethod
    def decode(r): return {"player": r.i16(), "perk": r.i8(), "multiplier": r.f32(), "min_level": r.i32(), "max_level": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i8(d["perk"]); w.f32(d["multiplier"]); w.i32(d["min_level"]); w.i32(d["max_level"])


@codec(21, "s2c")
class HaloText:
    @staticmethod
    def decode(r): return {"player": r.i16(), "text": r.utf(), "separator": r.utf()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.utf(d["text"]); w.utf(d["separator"])


@codec(26)
class VariableSync:
    """Player, variable name, kind (0 string, 1 boolean, 2 float), value."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "key": r.utf(), "kind": r.u8()}
        if d["kind"] == 0:
            d["value"] = r.utf()
        elif d["kind"] == 1:
            d["value"] = r.flag()
        elif d["kind"] == 2:
            d["value"] = r.f32()
        else:
            raise Unsupported("variable kind")
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.utf(d["key"]); w.u8(d["kind"])
        {0: w.utf, 1: w.flag, 2: w.f32}[d["kind"]](d["value"])


@codec(27)
class SyncPlayerStats:
    """Player, bit set of stats (-1 = the nutrition save follows, kept as tail), then one f32 per set bit in ascending bit order."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "mask": r.i32()}
        if d["mask"] == -1:
            return d
        d["values"] = [r.f32() for i in range(STAT_COUNT) if d["mask"] >> i & 1]
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(d["mask"])
        if d["mask"] == -1:
            return
        for v in d["values"]:
            w.f32(v)


@codec(28, "s2c")
class SyncPlayerFields:
    """Player, bit set (1 recipes, 2 traits, 4 books read, 8 body damage main fields, 16 reading, 32 fitness, 64 craft history). Recipes,
    books and craft history are decoded; traits, body damage and fitness are saves (kept as tail, so a body with them stops at the first)."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "mask": r.u8()}
        if d["mask"] & 1:
            d["recipes"] = [r.utf() for _ in range(r.i32())]
        if d["mask"] & 2:
            return d
        if d["mask"] & 4:
            d["books"] = [r.utf() for _ in range(r.i32())]
        if d["mask"] & 8:
            return d
        if d["mask"] & 16:
            d["reading"] = r.flag()
        if d["mask"] & 32:
            return d
        if d["mask"] & 64:
            d["craft_history"] = [[r.utf(), r.i32(), r.f64()] for _ in range(r.i32())]
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(d["mask"])
        if d["mask"] & 1:
            w.i32(len(d["recipes"]))
            for s in d["recipes"]:
                w.utf(s)
        if d["mask"] & 2:
            return
        if d["mask"] & 4:
            w.i32(len(d["books"]))
            for s in d["books"]:
                w.utf(s)
        if d["mask"] & 8:
            return
        if d["mask"] & 16:
            w.flag(d["reading"])
        if d["mask"] & 32:
            return
        if d["mask"] & 64:
            w.i32(len(d["craft_history"]))
            for name, count, t in d["craft_history"]:
                w.utf(name); w.i32(count); w.f64(t)


# ------------------------------------------------------------------------------------------------ foraging

@codec(29, "c2s")
class ForageItemFound:
    @staticmethod
    def decode(r): return {"player": r.i16(), "item_type": r.utf(), "amount": r.f32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.utf(d["item_type"]); w.f32(d["amount"])


@codec(30, "c2s")
class ForageRequestZone:
    @staticmethod
    def decode(r): return {"player": r.i16(), "focus": r.utf()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.utf(d["focus"])


@codec(31, "s2c")
class ForagePool:
    """Player, zone id, then the icons as a world-save form table (E4.1)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "zone": r.utf(), "icons": read_lua_table(r)}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.utf(d["zone"]); write_lua_table(w, d["icons"])


@codec(32, "c2s")
class ForageSpot:
    @staticmethod
    def decode(r): return {"player": r.i16(), "icon": r.utf()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.utf(d["icon"])


@codec(33, "c2s")
class PlayerDropHeldItems:
    """Player slot, x i32, y i32, z i8, flags u8 (1 drop primary, 2 drop secondary, 4 throw), and for a throw the target x i32, y i32, z i8."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "x": r.i32(), "y": r.i32(), "z": r.i8(), "flags": r.u8()}
        if d["flags"] & 4:
            d["target_x"], d["target_y"], d["target_z"] = r.i32(), r.i32(), r.i8()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.u8(d["flags"])
        if d["flags"] & 4:
            w.i32(d["target_x"]); w.i32(d["target_y"]); w.i8(d["target_z"])


@codec(34, "s2c")
class ClothingWetness:
    @staticmethod
    def decode(r): return {"player": r.i16(), "items": [[r.i32(), r.f32()] for _ in range(r.u8())]}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(len(d["items"]))
        for i, v in d["items"]:
            w.i32(i); w.f32(v)


@codec(38)
class HiddenAuthors:
    @staticmethod
    def decode(r): return {"hidden": r.flag(), "names": [r.utf() for _ in range(r.u8())]}
    @staticmethod
    def encode(w, d):
        w.flag(d["hidden"]); w.u8(len(d["names"]))
        for s in d["names"]:
            w.utf(s)


# ------------------------------------------------------------------------------------------------ visuals

def _color(r): return [r.u8(), r.u8(), r.u8()]
def _put_color(w, c): w.u8(c[0]); w.u8(c[1]); w.u8(c[2])


def read_item_visual(r: Reader) -> dict:
    d = {"flags": r.u8(), "full_type": r.utf(), "alternate_model": r.utf(), "clothing_item": r.utf()}
    f = d["flags"]
    if f & 1: d["tint"] = _color(r)
    if f & 2: d["base_texture"] = r.i8()
    if f & 4: d["texture_choice"] = r.i8()
    if f & 8: d["hue"] = r.f32()
    if f & 16: d["decal"] = r.utf()
    for k in ("blood", "dirt", "holes", "basic_patches", "denim_patches", "leather_patches"):
        d[k] = [r.i8() for _ in range(r.u8())]
    return d


def write_item_visual(w: Writer, d: dict):
    w.u8(d["flags"]); w.utf(d["full_type"]); w.utf(d["alternate_model"]); w.utf(d["clothing_item"])
    f = d["flags"]
    if f & 1: _put_color(w, d["tint"])
    if f & 2: w.i8(d["base_texture"])
    if f & 4: w.i8(d["texture_choice"])
    if f & 8: w.f32(d["hue"])
    if f & 16: w.utf(d["decal"])
    for k in ("blood", "dirt", "holes", "basic_patches", "denim_patches", "leather_patches"):
        w.u8(len(d[k]))
        for v in d[k]:
            w.i8(v)


def read_human_visual(r: Reader) -> dict:
    d = {"flags": r.u8()}
    f = d["flags"]
    if f & 4: d["hair_color"] = _color(r)
    if f & 2: d["beard_color"] = _color(r)
    if f & 8: d["skin_color"] = _color(r)
    d["body_hair"], d["skin_texture"], d["zombie_rot_stage"] = r.i8(), r.i8(), r.i8()
    if f & 64: d["skin_texture_name"] = r.utf()
    if f & 16: d["beard_model"] = r.utf()
    if f & 32: d["hair_model"] = r.utf()
    for k in ("blood", "dirt", "holes"):
        d[k] = [r.i8() for _ in range(r.u8())]
    d["body_visuals"] = [read_item_visual(r) for _ in range(r.u8())]
    d["non_attached_hair"] = r.utf()
    d["flags2"] = r.u8()
    if d["flags2"] & 4: d["natural_hair_color"] = _color(r)
    if d["flags2"] & 2: d["natural_beard_color"] = _color(r)
    return d


def write_human_visual(w: Writer, d: dict):
    w.u8(d["flags"])
    f = d["flags"]
    if f & 4: _put_color(w, d["hair_color"])
    if f & 2: _put_color(w, d["beard_color"])
    if f & 8: _put_color(w, d["skin_color"])
    w.i8(d["body_hair"]); w.i8(d["skin_texture"]); w.i8(d["zombie_rot_stage"])
    if f & 64: w.utf(d["skin_texture_name"])
    if f & 16: w.utf(d["beard_model"])
    if f & 32: w.utf(d["hair_model"])
    for k in ("blood", "dirt", "holes"):
        w.u8(len(d[k]))
        for v in d[k]:
            w.i8(v)
    w.u8(len(d["body_visuals"]))
    for v in d["body_visuals"]:
        write_item_visual(w, v)
    w.utf(d["non_attached_hair"])
    w.u8(d["flags2"])
    if d["flags2"] & 4: _put_color(w, d["natural_hair_color"])
    if d["flags2"] & 2: _put_color(w, d["natural_beard_color"])


@codec(16)
class HumanVisual:
    @staticmethod
    def decode(r): return {"player": r.i16(), "visual": read_human_visual(r)}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); write_human_visual(w, d["visual"])


def _read_patches(r):
    return [[r.u8(), r.u8(), r.u8(), r.flag()] for _ in range(r.u8())]


def _write_patches(w, patches):
    w.u8(len(patches))
    for a, b, c, h in patches:
        w.u8(a); w.u8(b); w.u8(c); w.flag(h)


@codec(17)
class SyncClothing:
    """Player, then the worn items: item id, item type, body location, texture choice, base texture, tint (4 x f32), patches."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "items": []}
        for _ in range(r.u8()):
            it = {"id": r.i32(), "type": r.utf(), "location": r.utf(), "texture_choice": r.i32(), "base_texture": r.i32(),
                  "tint": [r.f32(), r.f32(), r.f32(), r.f32()]}
            it["patches"] = _read_patches(r)
            d["items"].append(it)
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(len(d["items"]))
        for it in d["items"]:
            w.i32(it["id"]); w.utf(it["type"]); w.utf(it["location"]); w.i32(it["texture_choice"]); w.i32(it["base_texture"])
            for c in it["tint"]:
                w.f32(c)
            _write_patches(w, it["patches"])


@codec(18)
class SyncVisuals:
    """Player, then per worn visual: 18 body-part records (basic patch, denim patch, leather patch, hole as bool bytes; dirt f32; blood f32),
    the patch list, a clothing flag with (dirtiness f32, blood level f32, condition i32); then a weapon flag with (item id i32, blood f32)."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "visuals": []}
        for _ in range(r.u8()):
            v = {"parts": [[r.flag(), r.flag(), r.flag(), r.flag(), r.f32(), r.f32()] for _ in range(BODY_PARTS)]}
            v["patches"] = _read_patches(r)
            v["clothing"] = r.flag()
            if v["clothing"]:
                v["dirtiness"], v["blood_level"], v["condition"] = r.f32(), r.f32(), r.i32()
            d["visuals"].append(v)
        d["weapon"] = r.flag()
        if d["weapon"]:
            d["weapon_id"], d["weapon_blood"] = r.i32(), r.f32()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(len(d["visuals"]))
        for v in d["visuals"]:
            for a, b, c, h, dirt, blood in v["parts"]:
                w.flag(a); w.flag(b); w.flag(c); w.flag(h); w.f32(dirt); w.f32(blood)
            _write_patches(w, v["patches"])
            w.flag(v["clothing"])
            if v["clothing"]:
                w.f32(v["dirtiness"]); w.f32(v["blood_level"]); w.i32(v["condition"])
        w.flag(d["weapon"])
        if d["weapon"]:
            w.i32(d["weapon_id"]); w.f32(d["weapon_blood"])


# ------------------------------------------------------------------------------------------------ attached item and relays

@codec(25, "c2s")
class AttachedItemFromClient:
    """Character reference (kind u8, id i16, and for kinds 1, 6, 7 x i32 y i32 z i8), location name, container reference (tail) and item id."""
    @staticmethod
    def decode(r):
        d = {"kind": r.u8(), "id": r.i16()}
        if d["kind"] in (1, 6, 7):
            d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
        d["location"] = r.utf()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"]); w.i16(d["id"])
        if d["kind"] in (1, 6, 7):
            w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
        w.utf(d["location"])


@codec(25, "s2c")
class AttachedItemFromServer:
    """Character reference, location, has-item flag, then the item save with its size (tail)."""
    @staticmethod
    def decode(r):
        d = {"kind": r.u8(), "id": r.i16()}
        if d["kind"] in (1, 6, 7):
            d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
        d["location"] = r.utf()
        d["has_item"] = r.flag()
        if d["has_item"]:
            d["item_size"] = r.i32()
            d["item"] = r.raw(d["item_size"])
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"]); w.i16(d["id"])
        if d["kind"] in (1, 6, 7):
            w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
        w.utf(d["location"]); w.flag(d["has_item"])
        if d["has_item"]:
            w.i32(d["item_size"]); w.raw(d["item"])


@codec(209, "s2c")
class SyncPerksRelay:
    @staticmethod
    def decode(r): return {"player": r.i16(), "sneak": r.i32(), "strength": r.i32(), "fitness": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i32(d["sneak"]); w.i32(d["strength"]); w.i32(d["fitness"])


@codec(210, "s2c")
class SyncRadioFreqRelay:
    @staticmethod
    def decode(r): return {"player": r.i16(), "frequencies": [r.i32() for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(len(d["frequencies"]))
        for f in d["frequencies"]:
            w.i32(f)


def _read_hand(r):
    d = {"status": r.u8()}
    if d["status"] == 1:
        d["item_size"] = r.i32()
        d["item"] = r.raw(d["item_size"])
        d["has_visual"] = r.flag()
        if d["has_visual"]:
            d["visual"] = read_item_visual(r)
    return d


def _put_hand(w, d):
    w.u8(d["status"])
    if d["status"] == 1:
        w.i32(d["item_size"]); w.raw(d["item"]); w.flag(d["has_visual"])
        if d["has_visual"]:
            write_item_visual(w, d["visual"])


@codec(19, "s2c")
class EquipFromServer:
    """Player online id, then for each hand a status (0 empty, 1 item, 2 same item as primary); for 1 the item save with its size
    (i32 length, bytes: spec/save/item-records.md), a visual flag and the item visual save."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "primary": _read_hand(r), "secondary": _read_hand(r)}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); _put_hand(w, d["primary"]); _put_hand(w, d["secondary"])
