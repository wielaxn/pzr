"""Codecs of the multiplayer research, area "objects" (items and world objects): packets 121 to 124, 127 to 130, 132, 133, 135 to 143,
149 to 151, 193, 197, 203 to 205, 207, 211, 212, 214, 215, 219, 242 to 244, 300, 302. Written from spec/protocol/sync-items.md and
sync-world-objects.md; validated against server output captured by tools/oracle/mp_objects_run.py (tests/oracle/multiplayer/objects/check_objects.py).
A field that depends on game data (item scripts, fluid component saves, object saves) is kept as `_tail`. Registered like packets_second.py.
"""
from packets import Reader, Writer, codec, _tail, _put_tail, CODECS  # noqa: F401
from packets_second import read_container_ref, write_container_ref


def _alias(src: int, dst: int):
    for d in ("c2s", "s2c"):
        if (d, src) in CODECS:
            CODECS[(d, dst)] = CODECS[(d, src)]


# ---- 121 to 124: action head (id, state, player [, duration when accepted]) and the request tail
def _action_head(r):
    d = {"id": r.u8(), "state": r.u8(), "player": r.i16()}
    if d["state"] == 2:
        d["duration_ms"] = r.i64()
    return d


def _put_action_head(w, d):
    w.u8(d["id"]); w.u8(d["state"]); w.i16(d["player"])
    if d["state"] == 2:
        w.i64(d["duration_ms"])


@codec(121)
class GeneralAction:
    @staticmethod
    def decode(r):
        d = _action_head(r)
        return d

    @staticmethod
    def encode(w, d):
        _put_action_head(w, d)


@codec(122)
class NetTimedAction:
    """Head; a request (state 1, client to server) continues with the class name, the action name and the argument table (kept as tail)."""
    @staticmethod
    def decode(r):
        d = _action_head(r)
        if d["state"] == 1 and r.pos < len(r.data):
            d["type"], d["name"] = r.utf(), r.utf()
        return d

    @staticmethod
    def encode(w, d):
        _put_action_head(w, d)
        if "type" in d:
            w.utf(d["type"]); w.utf(d["name"])


@codec(123)
class BuildAction:
    @staticmethod
    def decode(r):
        d = _action_head(r)
        if d["state"] == 1 and r.pos < len(r.data):
            d["x"], d["y"], d["z"], d["north"], d["sprite"] = r.f32(), r.f32(), r.f32(), r.flag(), r.utf()
        return d

    @staticmethod
    def encode(w, d):
        _put_action_head(w, d)
        if "sprite" in d:
            w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.flag(d["north"]); w.utf(d["sprite"])


@codec(124)
class FishingAction:
    @staticmethod
    def decode(r):
        d = _action_head(r)
        if r.pos < len(r.data):
            d["flags"] = r.u8()
            if d["flags"] & 1:
                d["rod"], d["x"], d["y"], d["z"] = r.i32(), r.f32(), r.f32(), r.f32()
        return d

    @staticmethod
    def encode(w, d):
        _put_action_head(w, d)
        if "flags" in d:
            w.u8(d["flags"])
            if d["flags"] & 1:
                w.i32(d["rod"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])


# ---- 127 replace item in a container
@codec(127, "s2c")
class ReplaceItem:
    @staticmethod
    def decode(r):
        d = {"container": read_container_ref(r), "old_item": r.i32(), "present": r.flag()}
        return d

    @staticmethod
    def encode(w, d):
        write_container_ref(w, d["container"]); w.i32(d["old_item"]); w.flag(d["present"])


_alias(126, 128)


# ---- 129 add item to map: a world object record followed by an 18 byte trailer
@codec(129, "s2c")
class AddItemToMap:
    @staticmethod
    def decode(r):
        raw = r.rest()
        if len(raw) < 20:
            raise ValueError("too short")
        body, trailer = raw[:-18], raw[-18:]
        d = {"object": body.hex()}
        tr = Reader(trailer)
        d["x"], d["y"], d["z"], d["index"], d["special"], d["world_item"] = tr.i32(), tr.i32(), tr.i32(), tr.i32(), tr.flag(), tr.flag()
        return d

    @staticmethod
    def encode(w, d):
        w.raw(d["object"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.i32(d["index"]); w.flag(d["special"]); w.flag(d["world_item"])


# ---- 130 add object to map (a square of three floats and a sprite name)
@codec(130)
class AddObjectToMap:
    @staticmethod
    def decode(r):
        return {"x": r.f32(), "y": r.f32(), "z": r.f32(), "sprite": r.utf()}

    @staticmethod
    def encode(w, d):
        w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.utf(d["sprite"])


@codec(132, "c2s")
class RemoveItemFromSquareC2S:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i8(), "index": r.i16()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.i16(d["index"])


@codec(139)
class SledgehammerDestroy:
    decode = staticmethod(RemoveItemFromSquareC2S.decode)
    encode = staticmethod(RemoveItemFromSquareC2S.encode)


@codec(135, "s2c")
class RemoveContested:
    @staticmethod
    def decode(r):
        return {"ids": [r.i32() for _ in range(r.i16())]}

    @staticmethod
    def encode(w, d):
        w.i16(len(d["ids"]))
        for i in d["ids"]:
            w.i32(i)


@codec(137)
class AddBrokenGlass:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i8()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


# ---- 136 item stats
_FOOD_BITS = [  # (bit, name, kind) in bit order; kind: None = no data, 'f' f32, 'i' i32, 'b' u8, '4f' four f32, 'strs' u8 count + strings
    (1, "frozen", None), (2, "tainted", None), (4, "cooked", None), (8, "burnt", None), (16, "cooking_time", "f"), (32, "minutes_to_cook", "f"),
    (64, "minutes_to_burn", "f"), (128, "hunger_change", "f"), (256, "nutrition", "4f"), (512, "thirst_change", "f"), (1024, "flu_reduction", "i"),
    (2048, "pain_reduction", "f"), (4096, "endurance_change", "f"), (8192, "food_sickness_change", "i"), (16384, "stress_change", "f"),
    (32768, "fatigue_change", "f"), (65536, "unhappy_change", "f"), (131072, "boredom_change", "f"), (262144, "poison_power", "b"),
    (524288, "poison_detection", "b"), (1048576, "alcoholic", None), (2097152, "base_hunger", "f"), (4194304, "extra_items", "strs"),
    (8388608, "spices", "strs"), (16777216, "custom_name", None), (33554432, "fertilised_time", "i")]


@codec(136)
class ItemStats:
    @staticmethod
    def decode(r):
        d = {"container": read_container_ref(r), "item": r.i32(), "condition": r.i32(), "uses": r.i32(), "used_delta": r.f32(),
             "fluid": r.flag()}
        if d["fluid"]:
            d["_tail"] = r.rest().hex()       # the fluid component save (not specified)
            return d
        d["heat"], d["food"] = r.f32(), r.flag()
        if d["food"]:
            bits = r.i32()
            d["bits"] = bits
            f = {}
            for bit, name, kind in _FOOD_BITS:
                if not bits & bit:
                    continue
                if kind is None:
                    f[name] = True
                elif kind == "f":
                    f[name] = r.f32()
                elif kind == "i":
                    f[name] = r.i32()
                elif kind == "b":
                    f[name] = r.i8()
                elif kind == "4f":
                    f[name] = [r.f32() for _ in range(4)]
                elif kind == "strs":
                    f[name] = [r.utf() for _ in range(r.u8())]
            d["fields"] = f
            d["name"], d["weight"] = r.utf(), r.f32()
        d["wet"] = r.flag()
        if d["wet"]:
            d["wet_cooldown"] = r.f32()
        return d

    @staticmethod
    def encode(w, d):
        write_container_ref(w, d["container"]); w.i32(d["item"]); w.i32(d["condition"]); w.i32(d["uses"]); w.f32(d["used_delta"]); w.flag(d["fluid"])
        if d["fluid"]:
            return
        w.f32(d["heat"]); w.flag(d["food"])
        if d["food"]:
            w.i32(d["bits"])
            f = d["fields"]
            for bit, name, kind in _FOOD_BITS:
                if not d["bits"] & bit:
                    continue
                if kind is None:
                    continue
                v = f[name]
                if kind == "f":
                    w.f32(v)
                elif kind == "i":
                    w.i32(v)
                elif kind == "b":
                    w.i8(v)
                elif kind == "4f":
                    for x in v:
                        w.f32(x)
                elif kind == "strs":
                    w.u8(len(v))
                    for s in v:
                        w.utf(s)
            w.utf(d["name"]); w.f32(d["weight"])
        w.flag(d["wet"])
        if d["wet"]:
            w.f32(d["wet_cooldown"])


# ---- 140 / 141 alarm clocks
def _alarm_tail(r, d):
    d["stop"] = r.flag()
    if not d["stop"]:
        d["hour"], d["minutes"], d["force_dont_ring"], d["alarm_set"] = r.i32(), r.i32(), r.i32(), r.flag()


def _put_alarm_tail(w, d):
    w.flag(d["stop"])
    if not d["stop"]:
        w.i32(d["hour"]); w.i32(d["minutes"]); w.i32(d["force_dont_ring"]); w.flag(d["alarm_set"])


@codec(140)
class PlayerAlarmClock:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "item": r.i32()}
        _alarm_tail(r, d)
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(d["item"]); _put_alarm_tail(w, d)


@codec(141)
class WorldAlarmClock:
    @staticmethod
    def decode(r):
        d = {"x": r.i32(), "y": r.i32(), "z": r.i8(), "item": r.i32()}
        _alarm_tail(r, d)
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.i32(d["item"]); _put_alarm_tail(w, d)


@codec(142)
class ExtendedPlacement:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i8(), "item": r.i32(), "offset": [r.f32() for _ in range(3)], "rotation": [r.f32() for _ in range(3)]}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.i32(d["item"])
        for v in d["offset"] + d["rotation"]:
            w.f32(v)


@codec(143)
class ItemActivated:
    @staticmethod
    def decode(r):
        return {"player": r.i16(), "item": r.i32(), "activated": r.flag(), "uses": r.i32()}

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(d["item"]); w.flag(d["activated"]); w.i32(d["uses"])


# ---- 149 sync item fields: decoded up to the fluid flag; the rest depends on the item script (sharpness) and is kept as tail
@codec(149)
class SyncItemFields:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "container": read_container_ref(r), "item": r.i32(), "condition": r.i32(), "head_condition": r.i32(),
             "remote_control": r.i32(), "uses": r.i32(), "ammo": r.i32(), "repairs": r.i32(), "tainted_water": r.flag(), "wetness": r.f32(),
             "dirtiness": r.f32(), "blood": r.f32(), "custom_colour": r.flag(), "colour": r.i32(), "hunger_change": r.f32(), "actual_weight": r.f32(),
             "weight": r.f32(), "pages_read": r.i32(), "custom_name": r.flag()}
        if d["custom_name"]:
            d["name"] = r.utf()
        d["custom_pages"] = [r.utf() for _ in range(r.u8())]
        d["slot"], d["slot_type"], d["model"] = r.i32(), r.utf(), r.utf()
        d["fluid"] = r.flag()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); write_container_ref(w, d["container"])
        for k in ("item", "condition", "head_condition", "remote_control", "uses", "ammo", "repairs"):
            w.i32(d[k])
        w.flag(d["tainted_water"])
        for k in ("wetness", "dirtiness", "blood"):
            w.f32(d[k])
        w.flag(d["custom_colour"]); w.i32(d["colour"])
        for k in ("hunger_change", "actual_weight", "weight"):
            w.f32(d[k])
        w.i32(d["pages_read"]); w.flag(d["custom_name"])
        if d["custom_name"]:
            w.utf(d["name"])
        w.u8(len(d["custom_pages"]))
        for s in d["custom_pages"]:
            w.utf(s)
        w.i32(d["slot"]); w.utf(d["slot_type"]); w.utf(d["model"]); w.flag(d["fluid"])


@codec(150, "s2c")
class SyncItemModData:
    @staticmethod
    def decode(r):
        d = {"container": read_container_ref(r), "item": r.i32()}
        return d

    @staticmethod
    def encode(w, d):
        write_container_ref(w, d["container"]); w.i32(d["item"])


@codec(151, "s2c")
class SyncHandWeaponFields:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "container": read_container_ref(r), "item": r.i32(), "ammo": r.i32(), "chambered": r.flag(), "clip": r.flag(),
             "spent": r.i32(), "spent_chambered": r.flag(), "jammed": r.flag(), "max_range": r.f32(), "min_range": r.f32(), "clip_size": r.i32(),
             "reload_time": r.i32(), "recoil_delay": r.i32(), "aiming_time": r.i32(), "hit_chance": r.i32(), "min_angle": r.f32(),
             "min_damage": r.f32(), "max_damage": r.f32(), "attachments": r.u8()}
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); write_container_ref(w, d["container"]); w.i32(d["item"]); w.i32(d["ammo"]); w.flag(d["chambered"]); w.flag(d["clip"])
        w.i32(d["spent"]); w.flag(d["spent_chambered"]); w.flag(d["jammed"]); w.f32(d["max_range"]); w.f32(d["min_range"]); w.i32(d["clip_size"])
        for k in ("reload_time", "recoil_delay", "aiming_time", "hit_chance"):
            w.i32(d[k])
        for k in ("min_angle", "min_damage", "max_damage"):
            w.f32(d[k])
        w.u8(d["attachments"])


# ---- 193 iso region data: server time, then blocks
@codec(193, "s2c")
class IsoRegionData:
    @staticmethod
    def decode(r):
        d = {"server_time": r.i64(), "total_bytes": r.i32(), "chunk_count": r.i32(), "chunks": []}
        for _ in range(d["chunk_count"]):
            start = r.pos
            blen = r.i32()
            c = {"version": r.i32(), "chunk_x": r.i32(), "chunk_y": r.i32(), "data_len": r.i32(), "highest_z": r.i32(), "flag_bytes": r.i32()}
            c["flags"] = r.raw(c["flag_bytes"])
            if r.pos - start != blen:
                raise ValueError("block length mismatch")
            d["chunks"].append(c)
        return d

    @staticmethod
    def encode(w, d):
        w.i64(d["server_time"]); w.i32(d["total_bytes"]); w.i32(d["chunk_count"])
        for c in d["chunks"]:
            w.i32(28 + c["flag_bytes"])
            w.i32(c["version"]); w.i32(c["chunk_x"]); w.i32(c["chunk_y"]); w.i32(c["data_len"]); w.i32(c["highest_z"]); w.i32(c["flag_bytes"])
            w.raw(c["flags"])


# ---- 197 sync iso object: the common head; the body depends on the object kind
@codec(197)
class SyncIsoObject:
    @staticmethod
    def decode(r):
        d = {"x": r.i32(), "y": r.i32(), "z": r.i32(), "index": r.u8(), "exists": r.u8(), "state": r.u8()}
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.u8(d["index"]); w.u8(d["exists"]); w.u8(d["state"])


# ---- 203 start fire, 204 stop fire
@codec(203, "s2c")
class StartFireS2C:
    @staticmethod
    def decode(r):
        return {"x": r.f32(), "y": r.f32(), "z": r.f32(), "energy": r.i32(), "ignite": r.flag(), "life": r.i32(), "smoke": r.flag(),
                "spread_delay": r.i32(), "particles": r.i32()}

    @staticmethod
    def encode(w, d):
        w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i32(d["energy"]); w.flag(d["ignite"]); w.i32(d["life"]); w.flag(d["smoke"])
        w.i32(d["spread_delay"]); w.i32(d["particles"])


@codec(204)
class StopFire:
    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        if d["kind"] == 0:
            d["x"], d["y"], d["z"] = r.f32(), r.f32(), r.f32()
        else:
            d["id"] = r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"])
        if d["kind"] == 0:
            w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])
        else:
            w.i16(d["id"])


# ---- 205 update item sprite (both directions)
@codec(205)
class UpdateItemSprite:
    @staticmethod
    def decode(r):
        d = {"sprite_id": r.i32(), "sprite": r.utf(), "x": r.i32(), "y": r.i32(), "z": r.i32(), "index": r.i32()}
        d["attached"] = [r.i32() for _ in range(r.u8())]
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["sprite_id"]); w.utf(d["sprite"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.i32(d["index"])
        w.u8(len(d["attached"]))
        for i in d["attached"]:
            w.i32(i)


@codec(207)
class SyncCompost:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i32(), "sprite": r.utf(), "compost": r.f32()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.utf(d["sprite"]); w.f32(d["compost"])


@codec(212, "s2c")
class AddAlarm:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"])


@codec(219, "s2c")
class ToxicBuilding:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "toxic": r.flag()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.flag(d["toxic"])


@codec(242, "c2s")
class ConstructedZone:
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "z": r.i32()}

    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"])


@codec(243)
class RegisterZone:
    @staticmethod
    def decode(r):
        return {"name": r.utf(), "type": r.utf(), "x": r.i32(), "y": r.i32(), "z": r.i32(), "w": r.i32(), "h": r.i32(), "last_action": r.i32()}

    @staticmethod
    def encode(w, d):
        w.utf(d["name"]); w.utf(d["type"])
        for k in ("x", "y", "z", "w", "h", "last_action"):
            w.i32(d[k])


@codec(244)
class SyncZone:
    @staticmethod
    def decode(r):
        d = {"designation": r.flag()}
        if d["designation"]:
            d["added"] = r.flag()
            if d["added"]:
                d["zone"] = {"id": r.f64(), "x": r.i32(), "y": r.i32(), "z": r.i32(), "h": r.i32(), "w": r.i32(), "type": r.utf(), "name": r.utf(),
                             "hour_last_seen": r.i32()}
            else:
                d["id"] = r.f64()
        else:
            d["x"], d["y"], d["z"], d["type"], d["last_action"] = r.i32(), r.i32(), r.i32(), r.utf(), r.i32()
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["designation"])
        if d["designation"]:
            w.flag(d["added"])
            if d["added"]:
                z = d["zone"]
                w.f64(z["id"]); w.i32(z["x"]); w.i32(z["y"]); w.i32(z["z"]); w.i32(z["h"]); w.i32(z["w"]); w.utf(z["type"]); w.utf(z["name"])
                w.i32(z["hour_last_seen"])
            else:
                w.f64(d["id"])
        else:
            w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.utf(d["type"]); w.i32(d["last_action"])


@codec(300)
class SendItemListNet:
    @staticmethod
    def decode(r):
        d = {"has_receiver": r.flag()}
        if d["has_receiver"]:
            d["receiver"] = r.i16()
        d["has_sender"] = r.flag()
        if d["has_sender"]:
            d["sender"] = r.i16()
        d["session"] = r.utf()
        d["has_custom"] = r.flag()
        if d["has_custom"]:
            d["custom"] = r.utf()
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["has_receiver"])
        if d["has_receiver"]:
            w.i16(d["receiver"])
        w.flag(d["has_sender"])
        if d["has_sender"]:
            w.i16(d["sender"])
        w.utf(d["session"]); w.flag(d["has_custom"])
        if d["has_custom"]:
            w.utf(d["custom"])


# ---- 215 chunk object state: chunk coordinates, then records until a square code of -1
@codec(215, "s2c")
class ChunkObjectState:
    @staticmethod
    def decode(r):
        d = {"chunk_x": r.i16(), "chunk_y": r.i16(), "records": []}
        while True:
            code = r.i16()
            if code == -1:
                break
            rec = {"square": code, "index": r.i16(), "name_hash": r.i32()}
            rec["data"] = r.raw(r.i16())
            d["records"].append(rec)
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["chunk_x"]); w.i16(d["chunk_y"])
        for rec in d["records"]:
            w.i16(rec["square"]); w.i16(rec["index"]); w.i32(rec["name_hash"])
            w.i16(len(rec["data"]) // 2); w.raw(rec["data"])
        w.i16(-1)


# ---- 211 overlay sprite and 214 custom light settings share the net object reference (kind u8; for kind 1: id i16, x i32, y i32, z i8)
def _net_object(r):
    d = {"kind": r.u8()}
    if d["kind"] == 1:
        d["id"], d["x"], d["y"], d["z"] = r.i16(), r.i32(), r.i32(), r.i8()
    return d


def _put_net_object(w, d):
    w.u8(d["kind"])
    if d["kind"] == 1:
        w.i16(d["id"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


@codec(214)
class SyncCustomLightSettings:
    @staticmethod
    def decode(r):
        d = {"object": _net_object(r), "activated": r.flag(), "can_be_modified": r.flag(), "uses_battery": r.flag(), "has_battery": r.flag(),
             "has_bulb": r.flag()}
        if d["has_bulb"]:
            d["bulb"] = r.utf()
        d["power"], d["delta"], d["red"], d["green"], d["blue"] = r.f32(), r.f32(), r.f32(), r.f32(), r.f32()
        return d

    @staticmethod
    def encode(w, d):
        _put_net_object(w, d["object"])
        for k in ("activated", "can_be_modified", "uses_battery", "has_battery", "has_bulb"):
            w.flag(d[k])
        if d["has_bulb"]:
            w.utf(d["bulb"])
        for k in ("power", "delta", "red", "green", "blue"):
            w.f32(d[k])


@codec(196)
class SyncThumpable:
    @staticmethod
    def decode(r):
        return {"object": _net_object(r), "locked_by_code": r.i32(), "locked_by_padlock": r.flag(), "key_id": r.i32()}

    @staticmethod
    def encode(w, d):
        _put_net_object(w, d["object"]); w.i32(d["locked_by_code"]); w.flag(d["locked_by_padlock"]); w.i32(d["key_id"])


@codec(201, "s2c")
class BloodSplatter:
    @staticmethod
    def decode(r):
        return {"weapon": r.utf(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "dir_x": r.f32(), "dir_y": r.f32(), "close_kill": r.flag(),
                "radial": r.flag(), "splats": r.u8()}

    @staticmethod
    def encode(w, d):
        w.utf(d["weapon"])
        for k in ("x", "y", "z", "dir_x", "dir_y"):
            w.f32(d[k])
        w.flag(d["close_kill"]); w.flag(d["radial"]); w.u8(d["splats"])
