"""Codecs of the vehicle area of the multiplayer research (spec/protocol/sync-vehicles.md).

Covers the packet ids 68-80, 84-86 (the vehicle sound sync), 88, 92, 97 and 64 (164-166 are in people.py); 76, 81, 82, 83 already have codecs in packets_second.py.
Layouts come from the source read (class E) and were checked against genuine server output: 40,518 vehicle updates (70), 6 full updates (69),
704 towing states (75), 2 towing attaches (73), 13 removals (76), 51 helicopter packets (88) and 522 vehicle requests (68, sent by the stock client)
in the recorded captures (tests/oracle/multiplayer/vehicles/check_vehicles.py re-encodes every one of them byte for byte). A layout that no
capture showed is marked "accepted by the stock server" or "source only" in the spec.

The vehicle update (70) is kept section by section (flags in the order the sender writes them); sections that hold item saves keep the sized
item as hex. The full update (69) holds the vehicle record of spec/save/vehicles-players.md D2 whose length is only known by parsing it: the
codec finds the trailing blocks (authorization, interpolation block, passenger list) from the end and keeps the record as `record` hex; the
checker parses the record with tools/save/vehicle.py.
"""
from __future__ import annotations

import struct

from packets import Reader, Writer, Unsupported, codec

# update flags of packet 70 (and of the request flags in packet 68)
F_FULL, F_POSITION, F_ENGINE, F_LIGHTS, F_PART_MOD_DATA, F_PART_USED_DELTA, F_PART_MODELS, F_PART_ITEM = 1, 2, 4, 8, 16, 32, 64, 128
F_PART_WINDOW, F_PART_DOOR, F_SOUNDS, F_PART_CONDITION, F_PROPERTIES, F_AUTHORIZATION, F_PASSENGERS = 256, 512, 1024, 2048, 4096, 8192, 16384
# the order in which the sections follow each other in the body (not the numeric order of the flags)
SECTION_ORDER = [F_POSITION, F_ENGINE, F_PROPERTIES, F_LIGHTS, F_SOUNDS, F_PART_CONDITION, F_PART_MOD_DATA, F_PART_USED_DELTA,
                 F_PART_ITEM, F_PART_DOOR, F_PART_WINDOW, F_PART_MODELS, F_AUTHORIZATION, F_PASSENGERS]
ENGINE_STATES = ["Idle", "Starting", "RetryingStarting", "StartingSuccess", "StartingFailed", "Running", "Stalling", "ShuttingDown"]
AUTHORIZATIONS = ["Server", "LocalCollide", "RemoteCollide", "Local", "Remote"]


def _sized_item(r: Reader) -> str:
    n = r.i32()
    return r.raw(n)


def _put_sized_item(w: Writer, h: str):
    w.i32(len(h) // 2)
    w.raw(h)


# ---------------------------------------------------------------- shared pieces

def read_vehicle_head(r: Reader) -> dict:
    return {"vehicle": r.i16(), "x": r.f32(), "y": r.f32(), "z": r.f32()}


def write_vehicle_head(w: Writer, d: dict):
    w.i16(d["vehicle"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])


def read_interpolation(r: Reader) -> dict:
    """The position block: size u16, time i64 (ms), x y z, quaternion x y z w, velocity x y z, engine speed, throttle, wheel count i16 and per
    wheel (steering, rotation, skid, suspension length), then the end marker 0xFF (outside the size)."""
    size = r.u16()
    start = r.pos
    d = {"time": r.i64(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "q": [r.f32() for _ in range(4)], "v": [r.f32() for _ in range(3)],
         "engine_speed": r.f32(), "throttle": r.f32()}
    n = r.i16()
    d["wheels"] = [[r.f32() for _ in range(4)] for _ in range(n)]
    if r.pos - start != size:
        raise ValueError(f"interpolation block size {size} but {r.pos - start} bytes read")
    d["end"] = r.u8()
    return d


def write_interpolation(w: Writer, d: dict):
    inner = Writer()
    inner.i64(d["time"]); inner.f32(d["x"]); inner.f32(d["y"]); inner.f32(d["z"])
    for q in d["q"]:
        inner.f32(q)
    for v in d["v"]:
        inner.f32(v)
    inner.f32(d["engine_speed"]); inner.f32(d["throttle"]); inner.i16(len(d["wheels"]))
    for wh in d["wheels"]:
        for x in wh:
            inner.f32(x)
    w.u16(len(inner.b)); w.bytes(bytes(inner.b)); w.u8(d["end"])


def read_authorization(r: Reader) -> dict:
    return {"mode": r.i32(), "player": r.i16()}


def write_authorization(w: Writer, d: dict):
    w.i32(d["mode"]); w.i16(d["player"])


def _read_part_group(r: Reader, item_reader) -> dict:
    """Counted group with a byte length: part count u8, byte length u16, entries, end marker 0xFF (outside the length)."""
    n, size = r.u8(), r.u16()
    start = r.pos
    entries = [item_reader(r) for _ in range(n)]
    if r.pos - start != size:
        raise ValueError(f"part group length {size} but {r.pos - start} bytes read")
    return {"entries": entries, "end": r.u8()}


def _write_part_group(w: Writer, d: dict, item_writer):
    inner = Writer()
    for e in d["entries"]:
        item_writer(inner, e)
    w.u8(len(d["entries"])); w.u16(len(inner.b)); w.bytes(bytes(inner.b)); w.u8(d["end"])


# ---------------------------------------------------------------- sections of packet 70

def _read_engine(r: Reader) -> dict:
    d = {"state": r.u8(), "quality": r.i32(), "loudness": r.i32(), "power": r.i32()}
    if d["state"] in (4, 7):                       # starting failed, shutting down: the reason follows
        d["reason"] = r.u8()
    return d


def _write_engine(w: Writer, d: dict):
    w.u8(d["state"]); w.i32(d["quality"]); w.i32(d["loudness"]); w.i32(d["power"])
    if d["state"] in (4, 7):
        w.u8(d["reason"])


def _read_properties(r: Reader) -> dict:
    d = {"hotwired": r.flag(), "hotwire_broken": r.flag(), "regulator_speed": r.f32(), "previously_entered": r.flag(),
         "key_in_ignition": r.flag(), "keys_container": r.i32(), "key_on_door": r.flag(), "has_key": r.flag()}
    if d["has_key"]:
        d["key"] = _sized_item(r)
    d["rust"] = r.f32()
    d["blood"] = [r.f32() for _ in range(4)]                # front, rear, left, right
    d["hsv"] = [r.f32() for _ in range(3)]
    d["skin"] = r.i32()
    d["alarmed"] = r.flag()
    return d


def _write_properties(w: Writer, d: dict):
    w.flag(d["hotwired"]); w.flag(d["hotwire_broken"]); w.f32(d["regulator_speed"]); w.flag(d["previously_entered"])
    w.flag(d["key_in_ignition"]); w.i32(d["keys_container"]); w.flag(d["key_on_door"]); w.flag(d["has_key"])
    if d["has_key"]:
        _put_sized_item(w, d["key"])
    w.f32(d["rust"])
    for x in d["blood"]:
        w.f32(x)
    for x in d["hsv"]:
        w.f32(x)
    w.i32(d["skin"]); w.flag(d["alarmed"])


def _read_lights(r: Reader) -> dict:
    d = {"headlights": r.flag(), "stoplights": r.flag()}
    n = r.u8()
    d["lights"] = [r.flag() for _ in range(n)]
    return d


def _write_lights(w: Writer, d: dict):
    w.flag(d["headlights"]); w.flag(d["stoplights"]); w.u8(len(d["lights"]))
    for x in d["lights"]:
        w.flag(x)


def _read_sounds(r: Reader) -> dict:
    d = {"flags": r.u8()}
    if d["flags"] & 2:
        d["alarm_start"] = r.f64()
    d["lightbar_lights"] = r.u8()
    d["lightbar_siren"] = r.u8()
    return d


def _write_sounds(w: Writer, d: dict):
    w.u8(d["flags"])
    if d["flags"] & 2:
        w.f64(d["alarm_start"])
    w.u8(d["lightbar_lights"]); w.u8(d["lightbar_siren"])


def _read_condition(r: Reader) -> dict:
    return _read_part_group(r, lambda r: {"part": r.u8(), "condition": r.i32()})


def _write_condition(w: Writer, d: dict):
    _write_part_group(w, d, lambda w, e: (w.u8(e["part"]), w.i32(e["condition"])))


def _read_used_delta(r: Reader) -> dict:
    return _read_part_group(r, lambda r: {"part": r.u8(), "used": r.f32()})


def _write_used_delta(w: Writer, d: dict):
    _write_part_group(w, d, lambda w, e: (w.u8(e["part"]), w.f32(e["used"])))


def _read_blob_group(r: Reader) -> dict:
    """Parts with a length-prefixed blob each (mod data tables, door saves): part u8, length u16, bytes."""
    def one(r):
        p, n = r.u8(), r.u16()
        return {"part": p, "data": r.raw(n)}
    return _read_part_group(r, one)


def _write_blob_group(w: Writer, d: dict):
    def one(w, e):
        w.u8(e["part"]); w.u16(len(e["data"]) // 2); w.raw(e["data"])
    _write_part_group(w, d, one)


def _read_part_items(r: Reader) -> dict:
    out = []
    while True:
        p = r.u8()
        if p == 255:
            return {"entries": out}
        e = {"part": p, "has_item": r.flag()}
        if e["has_item"]:
            e["item"] = _sized_item(r)
        out.append(e)


def _write_part_items(w: Writer, d: dict):
    for e in d["entries"]:
        w.u8(e["part"]); w.flag(e["has_item"])
        if e["has_item"]:
            _put_sized_item(w, e["item"])
    w.u8(255)


def _read_windows(r: Reader) -> dict:
    out = []
    while True:
        p = r.u8()
        if p == 255:
            return {"entries": out}
        out.append({"part": p, "condition": r.i8(), "open": r.flag()})


def _write_windows(w: Writer, d: dict):
    for e in d["entries"]:
        w.u8(e["part"]); w.i8(e["condition"]); w.flag(e["open"])
    w.u8(255)


def _read_models(r: Reader) -> dict:
    n = r.u8()
    return {"models": [[r.u8(), r.u8()] for _ in range(n)]}


def _write_models(w: Writer, d: dict):
    w.u8(len(d["models"]))
    for p, m in d["models"]:
        w.u8(p); w.u8(m)


def _read_passengers(r: Reader, left: int) -> list:
    return [r.i16() for _ in range((left - 1) // 2)]


SECTIONS = {
    F_POSITION: ("position", read_interpolation, write_interpolation),
    F_ENGINE: ("engine", _read_engine, _write_engine),
    F_PROPERTIES: ("properties", _read_properties, _write_properties),
    F_LIGHTS: ("lights", _read_lights, _write_lights),
    F_SOUNDS: ("sounds", _read_sounds, _write_sounds),
    F_PART_CONDITION: ("part_condition", _read_condition, _write_condition),
    F_PART_MOD_DATA: ("part_mod_data", _read_blob_group, _write_blob_group),
    F_PART_USED_DELTA: ("part_used_delta", _read_used_delta, _write_used_delta),
    F_PART_ITEM: ("part_item", _read_part_items, _write_part_items),
    F_PART_DOOR: ("part_door", _read_blob_group, _write_blob_group),
    F_PART_WINDOW: ("part_window", _read_windows, _write_windows),
    F_PART_MODELS: ("part_models", _read_models, _write_models),
    F_AUTHORIZATION: ("authorization", read_authorization, write_authorization),
}


@codec(70, "s2c")
class VehicleUpdate:
    """Head (vehicle i16, x y z f32), flags u16, byte length u16, the sections the flags name, in SECTION_ORDER, then the end marker 0xFF.
    The passenger list (flag 16384) is the last section: one i16 online id per seat (-1 empty); its length is the rest of the body."""
    @staticmethod
    def decode(r):
        d = read_vehicle_head(r)
        d["flags"] = r.u16()
        size = r.u16()
        start = r.pos
        for flag in SECTION_ORDER:
            if not d["flags"] & flag:
                continue
            if flag == F_PASSENGERS:
                d["passengers"] = _read_passengers(r, size - (r.pos - start) + 1)
            else:
                name, rd, _ = SECTIONS[flag]
                d[name] = rd(r)
        if r.pos - start != size:
            raise ValueError(f"vehicle update length {size} but {r.pos - start} bytes read")
        d["end"] = r.u8()
        return d

    @staticmethod
    def encode(w, d):
        write_vehicle_head(w, d)
        w.u16(d["flags"])
        inner = Writer()
        for flag in SECTION_ORDER:
            if not d["flags"] & flag:
                continue
            if flag == F_PASSENGERS:
                for p in d["passengers"]:
                    inner.i16(p)
            else:
                name, _, wr = SECTIONS[flag]
                wr(inner, d[name])
        w.u16(len(inner.b)); w.bytes(bytes(inner.b)); w.u8(d["end"])


@codec(69, "s2c")
class VehicleFullUpdate:
    """Head, the vehicle record (spec/save/vehicles-players.md D2, hex in `record`), authorization (i32 mode, i16 player), position block,
    passenger list. The trailing blocks are found from the end: the position block has a known size field, an end marker and a plausible wheel count."""
    @staticmethod
    def decode(r):
        d = read_vehicle_head(r)
        rest = r.rest()
        for wheels in range(0, 13):
            size = 58 + 16 * wheels
            # search backwards for authorization(6) + size(2) + block + 0xFF + passengers
            for p in range(len(rest) - 6 - 2 - size - 1, 0, -1):
                tail = rest[p:]
                if struct.unpack(">H", tail[6:8])[0] != size or tail[8 + size] != 255:
                    continue
                if struct.unpack(">i", tail[:4])[0] not in range(5):
                    continue
                npass = len(tail) - 6 - 2 - size - 1
                if npass % 2 or npass > 2 * 40:
                    continue
                if struct.unpack(">h", tail[8 + 56:8 + 58])[0] != wheels:
                    continue
                d["record"] = rest[:p].hex()
                rr = Reader(tail)
                d["authorization"] = read_authorization(rr)
                d["position"] = read_interpolation(rr)
                d["passengers"] = [rr.i16() for _ in range(npass // 2)]
                return d
        raise ValueError("no trailing blocks found in the vehicle full update")

    @staticmethod
    def encode(w, d):
        write_vehicle_head(w, d)
        w.raw(d["record"])
        write_authorization(w, d["authorization"])
        write_interpolation(w, d["position"])
        for p in d["passengers"]:
            w.i16(p)


# ---------------------------------------------------------------- requests and small packets

@codec(68, "c2s")
class VehicleRequest:
    """count i16, then per vehicle: vehicle id i16, flags i16 (1 full update, 2 position check, 16384 relevance check)."""
    @staticmethod
    def decode(r):
        return {"requests": [[r.i16(), r.i16()] for _ in range(r.i16())]}

    @staticmethod
    def encode(w, d):
        w.i16(len(d["requests"]))
        for v, f in d["requests"]:
            w.i16(v); w.i16(f)


def _physics_decode(r):
    d = {"vehicle": r.i16(), "time": r.i64(), "force": r.f32(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "q": [r.f32() for _ in range(4)],
         "v": [r.f32() for _ in range(3)], "engine_speed": r.f32(), "throttle": r.f32(), "transmission": r.u8()}
    n = r.i16()
    d["wheels"] = [[r.f32() for _ in range(4)] for _ in range(n)]
    d["speed_kmh"] = r.f32()
    return d


def _physics_encode(w, d):
    w.i16(d["vehicle"]); w.i64(d["time"]); w.f32(d["force"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])
    for q in d["q"]:
        w.f32(q)
    for v in d["v"]:
        w.f32(v)
    w.f32(d["engine_speed"]); w.f32(d["throttle"]); w.u8(d["transmission"]); w.i16(len(d["wheels"]))
    for wh in d["wheels"]:
        for x in wh:
            w.f32(x)
    w.f32(d["speed_kmh"])


class _Physics:
    decode = staticmethod(_physics_decode)
    encode = staticmethod(_physics_encode)


codec(71)(type("VehiclePhysicsReliable", (_Physics,), {}))
codec(72)(type("VehiclePhysicsUnreliable", (_Physics,), {}))


@codec(73, "s2c")
class VehicleTowingAttach:
    @staticmethod
    def decode(r): return {"vehicle_a": r.i16(), "vehicle_b": r.i16(), "attachment_a": r.utf(), "attachment_b": r.utf()}
    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle_a"]); w.i16(d["vehicle_b"]); w.utf(d["attachment_a"]); w.utf(d["attachment_b"])


@codec(74, "s2c")
class VehicleTowingDetach:
    @staticmethod
    def decode(r): return {"vehicle_a": r.i16(), "vehicle_b": r.i16()}
    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle_a"]); w.i16(d["vehicle_b"])


@codec(75, "s2c")
class VehicleTowingState:
    @staticmethod
    def decode(r): return {"pairs": [[r.i16(), r.i16()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["pairs"]))
        for a, b in d["pairs"]:
            w.i16(a); w.i16(b)


@codec(77, "c2s")
class VehicleCollide:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "player": r.i16(), "collide": r.flag()}
    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle"]); w.i16(d["player"]); w.flag(d["collide"])


@codec(78)
class VehiclePassengerPosition:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "seat": r.i32(), "position": r.utf()}
    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle"]); w.i32(d["seat"]); w.utf(d["position"])


@codec(79, "c2s")
class VehiclePassengerRequest:
    @staticmethod
    def decode(r): return {"player_index": r.i32(), "wx": r.i32(), "wy": r.i32(), "loaded": r.i64()}
    @staticmethod
    def encode(w, d):
        w.i32(d["player_index"]); w.i32(d["wx"]); w.i32(d["wy"]); w.i64(d["loaded"])


@codec(80, "s2c")
class VehiclePassengerResponse:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "seat": r.i32(), "wx": r.i32(), "wy": r.i32(), "loaded": r.i64()}
    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle"]); w.i32(d["seat"]); w.i32(d["wx"]); w.i32(d["wy"]); w.i64(d["loaded"])


@codec(88, "s2c")
class Helicopter:
    @staticmethod
    def decode(r): return {"x": r.f32(), "y": r.f32(), "active": r.flag()}
    @staticmethod
    def encode(w, d):
        w.f32(d["x"]); w.f32(d["y"]); w.flag(d["active"])


# ---------------------------------------------------------------- vehicle sound sync (84, 85, 86), server to client

SOUND_FIELDS = [  # change bit, name
    (1, "script"), (2, "position"), (4, "engine_state"), (8, "state_flags"), (16, "engine_speed"), (32, "speed_kmh"), (64, "gear"),
    (128, "engine_condition_quality"), (256, "alarm_sound"), (512, "siren_mode"), (1024, "min_wheel_skid"), (2048, "steering"), (4096, "road_material")]


def _sound_field_read(r: Reader, bit: int, d: dict):
    if bit == 1: d["script"] = r.utf()
    elif bit == 2: d["position"] = [r.f32(), r.f32(), r.f32()]
    elif bit == 4: d["engine_state"] = r.u8()
    elif bit == 8: d["state_flags"] = r.i16()
    elif bit == 16: d["engine_speed"] = r.i16()
    elif bit == 32: d["speed_kmh"] = r.i8()
    elif bit == 64: d["gear"] = r.i8()
    elif bit == 128: d["engine_condition"] = r.i8(); d["engine_quality"] = r.i8()
    elif bit == 256: d["alarm_sound"] = r.utf()
    elif bit == 512: d["siren_mode"] = r.i8()
    elif bit == 1024: d["min_wheel_skid"] = r.i8()
    elif bit == 2048: d["steering"] = r.i8()
    elif bit == 4096: d["road_material"] = r.u8()


def _sound_field_write(w: Writer, bit: int, d: dict):
    if bit == 1: w.utf(d["script"])
    elif bit == 2:
        for x in d["position"]:
            w.f32(x)
    elif bit == 4: w.u8(d["engine_state"])
    elif bit == 8: w.i16(d["state_flags"])
    elif bit == 16: w.i16(d["engine_speed"])
    elif bit == 32: w.i8(d["speed_kmh"])
    elif bit == 64: w.i8(d["gear"])
    elif bit == 128: w.i8(d["engine_condition"]); w.i8(d["engine_quality"])
    elif bit == 256: w.utf(d["alarm_sound"])
    elif bit == 512: w.i8(d["siren_mode"])
    elif bit == 1024: w.i8(d["min_wheel_skid"])
    elif bit == 2048: w.i8(d["steering"])
    elif bit == 4096: w.u8(d["road_material"])


@codec(84, "s2c")
class VehicleSoundAdd:
    """All fields of the vehicle's sound state, in the order of SOUND_FIELDS (the add packet has no change header)."""
    @staticmethod
    def decode(r):
        d = {"vehicle": r.i16()}
        for bit, _ in SOUND_FIELDS:
            _sound_field_read(r, bit, d)
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle"])
        for bit, _ in SOUND_FIELDS:
            _sound_field_write(w, bit, d)


@codec(85, "s2c")
class VehicleSoundRemove:
    @staticmethod
    def decode(r): return {"vehicle": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["vehicle"])


@codec(86, "s2c")
class VehicleSoundUpdate:
    """Vehicle id, change bits u16, then only the fields whose bit is set, in the order of SOUND_FIELDS."""
    @staticmethod
    def decode(r):
        d = {"vehicle": r.i16(), "changes": r.u16()}
        for bit, _ in SOUND_FIELDS:
            if d["changes"] & bit:
                _sound_field_read(r, bit, d)
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["vehicle"]); w.u16(d["changes"])
        for bit, _ in SOUND_FIELDS:
            if d["changes"] & bit:
                _sound_field_write(w, bit, d)


# 164, 165, 166 (vehicle hits on characters) are decoded by tools/protocol/mp_codecs/people.py (same layouts; spec/protocol/pvp.md P11, sync-vehicles.md VE5.1).

# ---------------------------------------------------------------- corpses: burn (92), eat (97), deaths (22, 53, 64 share one head)

@codec(92, "c2s")
class BurnCorpse:
    """player slot i16, dead body id (i16 id + u8 type, 4 for a dead body)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "body": r.i16(), "body_type": r.u8()}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i16(d["body"]); w.u8(d["body_type"])


@codec(97)
class EatBody:
    """zombie i16, target kind u8 (0 stop, 1 dead body, 2 player); for 1 and 2: on-knees bool, eat speed f32, state delay f32, then for 1: body index i32 and square x y z f32; for 2: player i16."""
    @staticmethod
    def decode(r):
        d = {"zombie": r.i16(), "kind": r.u8()}
        if d["kind"] in (1, 2):
            d["on_knees"], d["eat_speed"], d["delay"] = r.flag(), r.f32(), r.f32()
            if d["kind"] == 1:
                d["body_index"], d["x"], d["y"], d["z"] = r.i32(), r.f32(), r.f32(), r.f32()
            else:
                d["player"] = r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["zombie"]); w.u8(d["kind"])
        if d["kind"] in (1, 2):
            w.flag(d["on_knees"]); w.f32(d["eat_speed"]); w.f32(d["delay"])
            if d["kind"] == 1:
                w.i32(d["body_index"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])
            else:
                w.i16(d["player"])


def read_death_head(r: Reader) -> dict:
    return {"x": r.f32(), "y": r.f32(), "z": r.f32(), "body": r.i16(), "body_type": r.u8(), "character": r.i16(), "character_kind": r.u8(),
            "killer": r.i16(), "killer_kind": r.u8(), "angle": r.f32(), "fall_on_front": r.flag(), "reanimate_time": r.f32(), "index": r.i16()}


def write_death_head(w: Writer, d: dict):
    w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i16(d["body"]); w.u8(d["body_type"]); w.i16(d["character"]); w.u8(d["character_kind"])
    w.i16(d["killer"]); w.u8(d["killer_kind"]); w.f32(d["angle"]); w.flag(d["fall_on_front"]); w.f32(d["reanimate_time"]); w.i16(d["index"])


@codec(64, "s2c")
class AnimalDeath:
    """The common death head (position, dead body id, character, killer, angle, fall on front, reanimate time, index on the square); no inventory follows."""
    @staticmethod
    def decode(r): return read_death_head(r)
    @staticmethod
    def encode(w, d): write_death_head(w, d)
