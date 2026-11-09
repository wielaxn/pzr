#!/usr/bin/env python3
"""Game packet envelope and per-type codecs for the stock 42.22 client/server protocol. Standard library only.

Written from the captures (`.local/captures/cap12`) and the specs in `spec/protocol/`. Every codec decodes the bytes
after the 3-byte envelope (0x86, type id u16 big endian) into a plain dict and encodes the dict back. A codec may leave
a tail of bytes it does not decode yet (`_tail`, hex); the round-trip report counts those bytes as undecoded.

Primitive layout (all multi-byte numbers big endian): u8 i8, u16 i16, i32, i64, f32, f64, bool (one byte, 0 or 1),
string (i16 byte length, then UTF-8 bytes; length 0 is the empty string).
"""
from __future__ import annotations

import struct
from typing import Callable

GAME_PACKET_ID = 0x86
ENVELOPE_BYTES = 3


class Truncated(Exception):
    pass


class Unsupported(Exception):
    """A sub-format value this tool does not decode (the codec then keeps the rest as an undecoded tail)."""


class Reader:
    def __init__(self, data: bytes, pos: int = 0):
        self.data, self.pos = data, pos

    def _take(self, n: int) -> bytes:
        if n < 0 or self.pos + n > len(self.data):
            raise Truncated(f"need {n} bytes at {self.pos} of {len(self.data)}")
        b = self.data[self.pos:self.pos + n]
        self.pos += n
        return b

    def u8(self): return self._take(1)[0]
    def i8(self): return struct.unpack(">b", self._take(1))[0]
    def u16(self): return struct.unpack(">H", self._take(2))[0]
    def i16(self): return struct.unpack(">h", self._take(2))[0]
    def i32(self): return struct.unpack(">i", self._take(4))[0]
    def i64(self): return struct.unpack(">q", self._take(8))[0]
    def f32(self): return struct.unpack(">f", self._take(4))[0]
    def f64(self): return struct.unpack(">d", self._take(8))[0]
    def flag(self): return self._take(1)[0]          # a bool kept as its raw byte for exact re-encoding
    def raw(self, n): return self._take(n).hex()

    def utf(self) -> str:
        n = self.i16()
        if n < 0:
            raise Truncated("negative string length")
        return self._take(n).decode("utf-8", "surrogateescape")

    def rest(self) -> bytes:
        b = self.data[self.pos:]
        self.pos = len(self.data)
        return b

    @property
    def left(self) -> int:
        return len(self.data) - self.pos


class Writer:
    def __init__(self):
        self.b = bytearray()

    def u8(self, v): self.b += struct.pack(">B", v)
    def i8(self, v): self.b += struct.pack(">b", v)
    def u16(self, v): self.b += struct.pack(">H", v)
    def i16(self, v): self.b += struct.pack(">h", v)
    def i32(self, v): self.b += struct.pack(">i", v)
    def i64(self, v): self.b += struct.pack(">q", v)
    def f32(self, v): self.b += struct.pack(">f", v)
    def f64(self, v): self.b += struct.pack(">d", v)
    def flag(self, v): self.b += struct.pack(">B", v)
    def raw(self, h): self.b += bytes.fromhex(h)

    def utf(self, s: str):
        e = s.encode("utf-8", "surrogateescape")
        self.i16(len(e))
        self.b += e

    def bytes(self, b: bytes): self.b += b


# ---------------------------------------------------------------- shared sub-formats

def _read_typed(r: Reader, t: int, kinds: dict, depth: int):
    if depth > 64:
        raise Unsupported("nesting")
    if t not in kinds:
        raise Unsupported(f"value type {t}")
    return kinds[t][0](r, depth)


def _write_typed(w: Writer, t: int, v, kinds: dict):
    kinds[t][1](w, v)


def _table_kinds(read_table, write_table, extra: dict | None = None) -> dict:
    k = {
        0: (lambda r, d: r.utf(), lambda w, v: w.utf(v)),
        1: (lambda r, d: r.f64(), lambda w, v: w.f64(v)),
        2: (lambda r, d: read_table(r, d + 1), lambda w, v: write_table(w, v)),
        3: (lambda r, d: r.flag(), lambda w, v: w.flag(v)),
    }
    k.update(extra or {})
    return k


def _generic_table(kinds_for: Callable[[Callable, Callable], dict]):
    def read_table(r: Reader, depth: int = 0):
        kinds = kinds_for(read_table, write_table)
        n = r.i32()
        out = []
        for _ in range(n):
            kt = r.u8()
            k = _read_typed(r, kt, kinds, depth)
            vt = r.u8()
            v = _read_typed(r, vt, kinds, depth)
            out.append([kt, k, vt, v])
        return out

    def write_table(w: Writer, table):
        kinds = kinds_for(read_table, write_table)
        w.i32(len(table))
        for kt, k, vt, v in table:
            w.u8(kt)
            _write_typed(w, kt, k, kinds)
            w.u8(vt)
            _write_typed(w, vt, v, kinds)
    return read_table, write_table


# Lua table as saved in world and spawn-region data: key/value type 0 string, 1 f64, 2 table, 3 bool.
read_lua_table, write_lua_table = _generic_table(lambda rt, wt: _table_kinds(rt, wt))

# Lua table as sent in global-object and client-command packets: adds 5 = direction (u8). Types 4 (inventory item)
# and 6 (dead body) carry nested save formats and are not decoded.
read_net_table, write_net_table = _generic_table(
    lambda rt, wt: _table_kinds(rt, wt, {5: (lambda r, d: r.u8(), lambda w, v: w.u8(v))}))


def _pz_kinds(rt, wt):
    def pair_read(r, d):
        raise Unsupported("pair")
    k = {
        0: (lambda r, d: r.i32(), lambda w, v: w.i32(v)),
        1: (lambda r, d: r.utf(), lambda w, v: w.utf(v)),
        2: (lambda r, d: r.f64(), lambda w, v: w.f64(v)),
        3: (lambda r, d: read_lua_table(r, d + 1), lambda w, v: write_lua_table(w, v)),
        4: (lambda r, d: rt(r, d + 1), lambda w, v: wt(w, v)),
        5: (lambda r, d: r.flag(), lambda w, v: w.flag(v)),
        27: (lambda r, d: None, lambda w, v: None),
        28: (lambda r, d: r.f32(), lambda w, v: w.f32(v)),
        29: (lambda r, d: r.i64(), lambda w, v: w.i64(v)),
        30: (lambda r, d: r.i16(), lambda w, v: w.i16(v)),
        31: (lambda r, d: r.u8(), lambda w, v: w.u8(v)),
        32: (lambda r, d: r.i32(), lambda w, v: w.i32(v)),
        33: (lambda r, d: r.utf(), lambda w, v: w.utf(v)),
        37: (lambda r, d: r.i32(), lambda w, v: w.i32(v)),
        38: (lambda r, d: read_string_map(r), lambda w, v: write_string_map(w, v)),
        39: (lambda r, d: r.i32(), lambda w, v: w.i32(v)),
        40: (lambda r, d: [r.i32(), r.i32()], lambda w, v: (w.i32(v[0]), w.i32(v[1]))),
    }
    return k


read_pz_table, write_pz_table = _generic_table(_pz_kinds)


def read_string_map(r: Reader):
    return [[r.utf(), r.utf()] for _ in range(r.i32())]


def write_string_map(w: Writer, m):
    w.i32(len(m))
    for k, v in m:
        w.utf(k)
        w.utf(v)


def read_role(r: Reader) -> dict:
    d = {"name": r.utf(), "description": r.utf(), "color": [r.f32(), r.f32(), r.f32(), r.f32()],
         "position": r.i32()}
    d["capabilities"] = [r.u8() for _ in range(r.u8())]
    d["read_only"] = r.flag()
    return d


def write_role(w: Writer, d: dict):
    w.utf(d["name"]); w.utf(d["description"])
    for c in d["color"]:
        w.f32(c)
    w.i32(d["position"])
    w.u8(len(d["capabilities"]))
    for c in d["capabilities"]:
        w.u8(c)
    w.flag(d["read_only"])


# ---------------------------------------------------------------- registry

CODECS: dict = {}     # (direction, type id) -> (decode(Reader) -> dict, encode(Writer, dict))
EITHER = "both"


def codec(type_id: int, direction: str = EITHER):
    def deco(cls):
        for d in (("c2s", "s2c") if direction == EITHER else (direction,)):
            CODECS[(d, type_id)] = (cls.decode, cls.encode)
        return cls
    return deco


def _tail(r: Reader, d: dict):
    t = r.rest()
    if t:
        d["_tail"] = t.hex()


def _put_tail(w: Writer, d: dict):
    if "_tail" in d:
        w.raw(d["_tail"])


class _Empty:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


for _id in (2, 194, 218, 187, 208, 294):       # c2s requests with no body
    CODECS[("c2s", _id)] = (_Empty.decode, _Empty.encode)


@codec(0, "c2s")
class ChecksumFromClient:
    @staticmethod
    def decode(r):
        d = {"kind": r.u16()}
        k = d["kind"]
        if k == 1:
            d["lua"], d["script"], d["anim"] = r.utf(), r.utf(), r.utf()
        elif k == 2:
            d["first"], d["last"] = r.u16(), r.u16()
            d["groups"] = [r.raw(r.u16()) for _ in range(d["last"] - d["first"] + 1)]
        elif k == 3:
            d["group"] = r.u16()
            d["files"] = [[r.utf(), r.raw(r.u8())] for _ in range(r.u16())]
        elif k == 4:
            d["error"] = r.utf()
        else:
            raise Unsupported(f"checksum kind {k}")
        return d

    @staticmethod
    def encode(w, d):
        k = d["kind"]; w.u16(k)
        if k == 1:
            w.utf(d["lua"]); w.utf(d["script"]); w.utf(d["anim"])
        elif k == 2:
            w.u16(d["first"]); w.u16(d["last"])
            for g in d["groups"]:
                w.u16(len(g) // 2); w.raw(g)
        elif k == 3:
            w.u16(d["group"]); w.u16(len(d["files"]))
            for p, h in d["files"]:
                w.utf(p); w.u8(len(h) // 2); w.raw(h)
        else:
            w.utf(d["error"])


@codec(0, "s2c")
class ChecksumFromServer:
    @staticmethod
    def decode(r):
        d = {"kind": r.u16()}
        k = d["kind"]
        if k == 1:
            d["lua_ok"], d["script_ok"], d["anim_ok"] = r.flag(), r.flag(), r.flag()
        elif k == 2:
            d["group"], d["match"] = r.u16(), r.flag()
        elif k == 3:
            d["group"], d["path"], d["reason"] = r.u16(), r.utf(), r.u8()
        elif k == 4:
            d["error"] = r.utf()
        else:
            raise Unsupported(f"checksum kind {k}")
        return d

    @staticmethod
    def encode(w, d):
        k = d["kind"]; w.u16(k)
        if k == 1:
            w.flag(d["lua_ok"]); w.flag(d["script_ok"]); w.flag(d["anim_ok"])
        elif k == 2:
            w.u16(d["group"]); w.flag(d["match"])
        elif k == 3:
            w.u16(d["group"]); w.utf(d["path"]); w.u8(d["reason"])
        else:
            w.utf(d["error"])


@codec(1, "c2s")
class Login:
    @staticmethod
    def decode(r):
        return {"username": r.utf(), "password_hash": r.utf(), "client_version": r.utf(), "auth_type": r.i32()}

    @staticmethod
    def encode(w, d):
        w.utf(d["username"]); w.utf(d["password_hash"]); w.utf(d["client_version"]); w.i32(d["auth_type"])


@codec(2, "s2c")
class LoginQueueReply:
    FIELDS = [("place", "u8"), ("max_players", "i16"), ("players", "i16"), ("zombies", "i32"),
              ("zombies_killed_by_fire_today", "i32"), ("zombies_killed_today", "i32"),
              ("zombified_players_today", "i32"), ("players_killed_by_fire_today", "i32"),
              ("players_killed_by_zombie_today", "i32"), ("players_killed_by_player_today", "i32"),
              ("burned_corpses_today", "i32"), ("minutes", "u8"), ("hour", "u8"), ("day", "u8"), ("month", "u8"),
              ("year", "i16"), ("temperature", "f32"), ("humidity", "f32"), ("rain", "f32"), ("wind_kph", "f32"),
              ("wind_angle", "f32"), ("fog", "f32"), ("season", "u8"), ("moon", "u8")]

    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        if d["kind"] == 2:
            for name, t in LoginQueueReply.FIELDS:
                d[name] = getattr(r, t)()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"])
        if d["kind"] == 2:
            for name, t in LoginQueueReply.FIELDS:
                getattr(w, t)(d[name])


@codec(3)
class LoginQueueDone:
    @staticmethod
    def decode(r): return {"loading_ms": r.i64()}
    @staticmethod
    def encode(w, d): w.i64(d["loading_ms"])


@codec(4, "c2s")
class LoadProfileRequest:
    @staticmethod
    def decode(r): return {"player_index": r.u8()}
    @staticmethod
    def encode(w, d): w.u8(d["player_index"])


@codec(4, "s2c")
class LoadProfileReply:
    @staticmethod
    def decode(r):
        d = {"exists": r.flag(), "player_index": r.u8()}
        if d["exists"]:
            d.update(x=r.f32(), y=r.f32(), z=r.f32(), world_version=r.i32(), dead=r.flag(), username=r.utf())
            d["character"] = r.raw(r.i32())
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["exists"]); w.u8(d["player_index"])
        if d["exists"]:
            w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i32(d["world_version"]); w.flag(d["dead"])
            w.utf(d["username"]); w.i32(len(d["character"]) // 2); w.raw(d["character"])


@codec(6, "c2s")
class PlayerConnect:
    @staticmethod
    def decode(r): return {"player_index": r.u8(), "view_range": r.u8(), "extra_flags": r.u8()}
    @staticmethod
    def encode(w, d): w.u8(d["player_index"]); w.u8(d["view_range"]); w.u8(d["extra_flags"])


REQUEST_TYPES = {1: "request", 2: "full data", 3: "part data", 4: "part ack"}


@codec(43, "c2s")
class RequestDataFromClient:
    """Request (type 1) carries one more byte, the data set asked for; type 3 and 4 carry none."""
    @staticmethod
    def decode(r):
        d = {"type": r.u8(), "what": r.u8()}
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["type"]); w.u8(d["what"])


@codec(43, "s2c")
class RequestData:
    @staticmethod
    def decode(r):
        d = {"type": r.u8(), "what": r.u8()}
        if d["type"] == 2:
            d["data"] = r.rest().hex()
        elif d["type"] == 3:
            d["total"], d["offset"], n = r.i32(), r.i32(), r.i32()
            d["data"] = r.raw(n)
            d["size"] = n
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["type"]); w.u8(d["what"])
        if d["type"] == 2:
            w.raw(d["data"])
        elif d["type"] == 3:
            w.i32(d["total"]); w.i32(d["offset"]); w.i32(len(d["data"]) // 2); w.raw(d["data"])


@codec(100)
class TimeSync:
    @staticmethod
    def decode(r): return {"client_time": r.i64(), "server_time": r.i64()}
    @staticmethod
    def encode(w, d): w.i64(d["client_time"]); w.i64(d["server_time"])


@codec(106, "s2c")
class SyncClock:
    @staticmethod
    def decode(r): return {"fast_forward": r.flag(), "time_of_day": r.f32(), "nights_survived": r.i32()}
    @staticmethod
    def encode(w, d): w.flag(d["fast_forward"]); w.f32(d["time_of_day"]); w.i32(d["nights_survived"])


@codec(117, "s2c")
class SpawnRegion:
    @staticmethod
    def decode(r): return {"index": r.i32(), "table": read_lua_table(r)}
    @staticmethod
    def encode(w, d): w.i32(d["index"]); write_lua_table(w, d["table"])


@codec(13)
@codec(14)
class PlayerUpdate:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "pred_type": r.u8()}
        d["x"], d["y"], d["z"] = r.f32(), r.f32(), r.f32()
        d["direction"], d["move_direction"], d["speed"] = r.f32(), r.f32(), r.f32()
        d["distance"] = r.u8()
        if d["pred_type"] == 2:
            d["path_x"], d["path_y"] = r.f32(), r.f32()
        d["flags"] = r.u16()
        d["variables"] = [[r.u8(), r.f32()] for _ in range(r.u8())]
        d["disconnected"] = r.flag()
        d["hit_vehicle"] = r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(d["pred_type"])
        for k in ("x", "y", "z", "direction", "move_direction", "speed"):
            w.f32(d[k])
        w.u8(d["distance"])
        if d["pred_type"] == 2:
            w.f32(d["path_x"]); w.f32(d["path_y"])
        w.u16(d["flags"]); w.u8(len(d["variables"]))
        for i, v in d["variables"]:
            w.u8(i); w.f32(v)
        w.flag(d["disconnected"]); w.i16(d["hit_vehicle"])


@codec(87)
class CharacterState:
    @staticmethod
    def decode(r):
        d = {"x": r.f32(), "y": r.f32(), "z": r.f32(), "character": r.i16(), "character_kind": r.u8(),
             "state": r.utf(), "sub_state": r.flag(), "params": read_pz_table(r), "events": read_string_map(r),
             "stage": r.i32()}
        return d

    @staticmethod
    def encode(w, d):
        w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i16(d["character"]); w.u8(d["character_kind"])
        w.utf(d["state"]); w.flag(d["sub_state"]); write_pz_table(w, d["params"])
        write_string_map(w, d["events"]); w.i32(d["stage"])


@codec(61, "c2s")
class AnimalRequest:
    @staticmethod
    def decode(r):
        return {"deleted": [r.i16() for _ in range(r.i32())], "requested": [r.i16() for _ in range(r.i32())]}

    @staticmethod
    def encode(w, d):
        w.i32(len(d["deleted"]))
        for x in d["deleted"]:
            w.i16(x)
        w.i32(len(d["requested"]))
        for x in d["requested"]:
            w.i16(x)


@codec(209, "c2s")
class SyncPerks:
    @staticmethod
    def decode(r): return {"player_index": r.u8(), "sneak": r.i32(), "strength": r.i32(), "fitness": r.i32()}
    @staticmethod
    def encode(w, d): w.u8(d["player_index"]); w.i32(d["sneak"]); w.i32(d["strength"]); w.i32(d["fitness"])


@codec(210, "c2s")
class SyncRadioFrequencies:
    @staticmethod
    def decode(r): return {"player_index": r.u8(), "frequencies": [r.i32() for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.u8(d["player_index"]); w.i32(len(d["frequencies"]))
        for f in d["frequencies"]:
            w.i32(f)


@codec(216, "c2s")
class ChunkObjectStateRequest:
    @staticmethod
    def decode(r):
        n = r.i32()
        return {"count": n, "chunks": [[r.i16(), r.i16()] for _ in range(n // 2)]}

    @staticmethod
    def encode(w, d):
        w.i32(d["count"])
        for x, y in d["chunks"]:
            w.i16(x); w.i16(y)


@codec(41, "c2s")
class ChunkRequestList:
    @staticmethod
    def decode(r):
        return {"requests": [[r.i32(), r.i32(), r.i32(), r.i64()] for _ in range(r.i32())]}

    @staticmethod
    def encode(w, d):
        w.i32(len(d["requests"]))
        for n, x, y, crc in d["requests"]:
            w.i32(n); w.i32(x); w.i32(y); w.i64(crc)


@codec(40, "s2c")
class ChunkData:
    @staticmethod
    def decode(r):
        d = {"request": r.i32(), "pieces": r.i32(), "piece": r.i32(), "total": r.i32(), "offset": r.i32()}
        n = r.i32()
        d["data"] = r.raw(n)
        return d

    @staticmethod
    def encode(w, d):
        for k in ("request", "pieces", "piece", "total", "offset"):
            w.i32(d[k])
        w.i32(len(d["data"]) // 2); w.raw(d["data"])


@codec(144, "s2c")
class GlobalObjectsFromServer:
    @staticmethod
    def decode(r):
        d = {"sub": r.u8()}
        if d["sub"] == 1:
            d["system"], d["command"], d["has_args"] = r.utf(), r.utf(), r.flag()
            if d["has_args"]:
                d["args"] = read_net_table(r)
        elif d["sub"] in (3, 5):
            d["system"], d["x"], d["y"], d["z"] = r.utf(), r.i32(), r.i32(), r.i8()
            d["object"] = read_net_table(r)
        elif d["sub"] == 4:
            d["system"], d["x"], d["y"], d["z"] = r.utf(), r.i32(), r.i32(), r.i8()
        else:
            raise Unsupported(f"global object sub {d['sub']}")
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["sub"])
        w.utf(d["system"])
        if d["sub"] == 1:
            w.utf(d["command"]); w.flag(d["has_args"])
            if d["has_args"]:
                write_net_table(w, d["args"])
        else:
            w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
            if d["sub"] in (3, 5):
                write_net_table(w, d["object"])


@codec(144, "c2s")
class GlobalObjectsFromClient:
    @staticmethod
    def decode(r):
        d = {"player_index": r.i8(), "sub": r.u8()}
        if d["sub"] != 2:
            raise Unsupported("sub")
        d["system"], d["command"], d["has_args"] = r.utf(), r.utf(), r.flag()
        if d["has_args"]:
            d["args"] = read_net_table(r)
        return d

    @staticmethod
    def encode(w, d):
        w.i8(d["player_index"]); w.u8(d["sub"]); w.utf(d["system"]); w.utf(d["command"]); w.flag(d["has_args"])
        if d["has_args"]:
            write_net_table(w, d["args"])


@codec(169, "s2c")
class PlayerHealth:
    @staticmethod
    def decode(r): return {"player": r.i16(), "body_part_health": [r.f32() for _ in range(17)]}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"])
        for v in d["body_part_health"]:
            w.f32(v)


@codec(170, "s2c")
class PlayerInjuries:
    @staticmethod
    def decode(r):
        return {"player": r.i16(), "idle_speed": r.f32(), "strafe_speed": r.f32(), "walk_injury": r.f32(),
                "walk_speed": r.f32(), "run_speed": r.f32()}

    @staticmethod
    def encode(w, d):
        w.i16(d["player"])
        for k in ("idle_speed", "strafe_speed", "walk_injury", "walk_speed", "run_speed"):
            w.f32(d[k])


@codec(171, "s2c")
class PlayerEffects:
    FIELDS = [("sleeping_tablet_effect", "f32"), ("sleeping_tablet_delta", "f32"), ("sleeping_pills_taken", "i32"),
              ("beta_effect", "f32"), ("beta_delta", "f32"), ("depress_effect", "f32"), ("depress_delta", "f32"),
              ("pain_effect", "f32"), ("pain_delta", "f32")]

    @staticmethod
    def decode(r):
        d = {"player": r.i16()}
        for n, t in PlayerEffects.FIELDS:
            d[n] = getattr(r, t)()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"])
        for n, t in PlayerEffects.FIELDS:
            getattr(w, t)(d[n])



def read_object_ref(r: Reader) -> dict:
    """Reference to a world object: type, id, and a tile position for types 1, 6 and 7."""
    d = {"kind": r.u8(), "id": r.i16()}
    if d["kind"] in (1, 6, 7):
        d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
    return d


def write_object_ref(w: Writer, d: dict):
    w.u8(d["kind"]); w.i16(d["id"])
    if d["kind"] in (1, 6, 7):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


@codec(198, "c2s")
class ClientCommand:
    @staticmethod
    def decode(r):
        d = {"player_index": r.i8(), "module": r.utf(), "command": r.utf(), "has_args": r.flag()}
        if d["has_args"]:
            d["args"] = read_net_table(r)
        return d

    @staticmethod
    def encode(w, d):
        w.i8(d["player_index"]); w.utf(d["module"]); w.utf(d["command"]); w.flag(d["has_args"])
        if d["has_args"]:
            write_net_table(w, d["args"])


@codec(198, "s2c")
class ServerCommand:
    @staticmethod
    def decode(r):
        d = {"module": r.utf(), "command": r.utf(), "has_args": r.flag()}
        if d["has_args"]:
            d["args"] = read_net_table(r)
        return d

    @staticmethod
    def encode(w, d):
        w.utf(d["module"]); w.utf(d["command"]); w.flag(d["has_args"])
        if d["has_args"]:
            write_net_table(w, d["args"])


@codec(199, "s2c")
class ObjectModData:
    @staticmethod
    def decode(r):
        d = {"object": read_object_ref(r), "has_data": r.flag()}
        if d["has_data"]:
            d["mod_data"] = read_lua_table(r)
        return d

    @staticmethod
    def encode(w, d):
        write_object_ref(w, d["object"]); w.flag(d["has_data"])
        if d["has_data"]:
            write_lua_table(w, d["mod_data"])


CHANGE_NAME, CHANGE_SPRITE = 5, 9      # the two change kinds seen in the capture


@codec(200, "s2c")
class ObjectChange:
    """Target and change kind; the change payload depends on the kind and is left as the tail."""
    @staticmethod
    def decode(r):
        d = {"target": r.u8()}
        t = d["target"]
        if t == 1:
            d["player"] = r.i16()
        elif t == 2:
            d["vehicle"] = r.i16()
        elif t in (0, 3, 4):
            d["x"], d["y"], d["z"] = r.f32(), r.f32(), r.f32()
            d["index"] = r.i32()
        else:
            raise Unsupported(f"target {t}")
        d["change"] = r.u8()
        if d["change"] == CHANGE_NAME:
            d["name"] = r.utf()
        elif d["change"] == CHANGE_SPRITE:
            d["sprite_id"], d["sprite"] = r.i32(), r.utf()
        return d

    @staticmethod
    def encode(w, d):
        t = d["target"]; w.u8(t)
        if t == 1:
            w.i16(d["player"])
        elif t == 2:
            w.i16(d["vehicle"])
        else:
            w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i32(d["index"])
        w.u8(d["change"])
        if d["change"] == CHANGE_NAME:
            w.utf(d["name"])
        elif d["change"] == CHANGE_SPRITE:
            w.i32(d["sprite_id"]); w.utf(d["sprite"])


@codec(94, "s2c")
class AddBlood:
    @staticmethod
    def decode(r):
        return {"pos": [r.f32(), r.f32(), r.f32()], "type": r.i32(), "square": [r.f32(), r.f32(), r.f32()]}

    @staticmethod
    def encode(w, d):
        for v in d["pos"]:
            w.f32(v)
        w.i32(d["type"])
        for v in d["square"]:
            w.f32(v)


@codec(55, "s2c")
class ZombieControl:
    @staticmethod
    def decode(r): return {"zombie": r.i16(), "player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["zombie"]); w.i16(d["player"])


@codec(75, "s2c")
class VehicleTowingState:
    @staticmethod
    def decode(r): return {"pairs": [[r.i16(), r.i16()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["pairs"]))
        for a, b in d["pairs"]:
            w.i16(a); w.i16(b)


@codec(51, "c2s")
class ZombieRequest:
    @staticmethod
    def decode(r): return {"zombies": [r.i16() for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["zombies"]))
        for z in d["zombies"]:
            w.i16(z)


@codec(301)
class EntityPacket:
    """Game-entity (crafting, fluid, resource) component message: entity id, owner player, component id, then a kind."""
    @staticmethod
    def decode(r): return {"entity": r.i64(), "player": r.i16(), "component": r.i16(), "kind": r.u16()}
    @staticmethod
    def encode(w, d): w.i64(d["entity"]); w.i16(d["player"]); w.i16(d["component"]); w.u16(d["kind"])


@codec(197, "s2c")
class SyncIsoObject:
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.i32(), "index": r.u8(), "exists": r.u8(), "state": r.u8()}
    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.u8(d["index"]); w.u8(d["exists"]); w.u8(d["state"])


@codec(191, "s2c")
class ClimateUpdate:
    @staticmethod
    def decode(r): return {"kind": r.u8()}
    @staticmethod
    def encode(w, d): w.u8(d["kind"])


@codec(5, "c2s")
class CreatePlayerRequest:
    @staticmethod
    def decode(r): return {"player_index": r.u8(), "spawn_region": r.utf()}
    @staticmethod
    def encode(w, d): w.u8(d["player_index"]); w.utf(d["spawn_region"])


@codec(5, "s2c")
class CreatePlayerReply:
    @staticmethod
    def decode(r): return {"player_index": r.u8()}
    @staticmethod
    def encode(w, d): w.u8(d["player_index"])


@codec(7, "s2c")
class PlayerConnected:
    @staticmethod
    def decode(r):
        d = {"id": r.i16()}
        if d["id"] == -1:
            d["player_index"], d["own_id"] = r.u8(), r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["id"])
        if d["id"] == -1:
            w.u8(d["player_index"]); w.i16(d["own_id"])


@codec(167, "s2c")
class PlayerDamage:
    """Owning player, carry-weight limit, corpse-sickness rate; the body-damage save format follows (tail)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "max_weight": r.i32(), "corpse_sickness_rate": r.f32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i32(d["max_weight"]); w.f32(d["corpse_sickness_rate"])


@codec(168, "s2c")
class PlayerSyncHeader:
    """Player damage and player stats: the owning player, then a save-format body not decoded yet."""
    @staticmethod
    def decode(r): return {"player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"])



@codec(39, "s2c")
class ServerMapCells:
    @staticmethod
    def decode(r):
        d = {"player_index": r.u8(), "center_x": r.i32(), "center_y": r.i32(), "grid_width": r.u8()}
        d["loaded"] = [r.flag() for _ in range(r.left)]
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["player_index"]); w.i32(d["center_x"]); w.i32(d["center_y"]); w.u8(d["grid_width"])
        for v in d["loaded"]:
            w.flag(v)


@codec(187, "s2c")
class Scoreboard:
    @staticmethod
    def decode(r): return {"players": [[r.utf(), r.utf(), r.i16()] for _ in range(r.i32())]}
    @staticmethod
    def encode(w, d):
        w.i32(len(d["players"]))
        for u, n, ping in d["players"]:
            w.utf(u); w.utf(n); w.i16(ping)


@codec(192, "s2c")
class PuddleSync:
    @staticmethod
    def decode(r): return {"wet_ground": r.f32(), "puddle_size": r.f32(), "muddy_puddles": r.f32()}
    @staticmethod
    def encode(w, d): w.f32(d["wet_ground"]); w.f32(d["puddle_size"]); w.f32(d["muddy_puddles"])


@codec(132, "s2c")
class RemoveItemFromSquare:
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.i8(), "index": r.i16()}
    @staticmethod
    def encode(w, d): w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"]); w.i16(d["index"])


@codec(211, "s2c")
class OverlaySprite:
    @staticmethod
    def decode(r):
        d = {"object_kind": r.u8()}
        if d["object_kind"] == 1:
            d["id"], d["x"], d["y"], d["z"] = r.i16(), r.i32(), r.i32(), r.i8()
        d["sprite"] = r.utf()
        d["color"] = [r.f32(), r.f32(), r.f32(), r.f32()]
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["object_kind"])
        if d["object_kind"] == 1:
            w.i16(d["id"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
        w.utf(d["sprite"])
        for c in d["color"]:
            w.f32(c)


@codec(222, "s2c")
class ExtraInfo:
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "role": read_role(r)}
        d["flags"] = [r.flag() for _ in range(r.left)]
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); write_role(w, d["role"])
        for f in d["flags"]:
            w.flag(f)



@codec(102, "s2c")
class AccessDenied:
    @staticmethod
    def decode(r): return {"reason": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["reason"])


# ---------------------------------------------------------------- envelope

def split_envelope(payload: bytes):
    """Return (type id, body) of a reassembled game packet, or None when it is not one."""
    if len(payload) < ENVELOPE_BYTES or payload[0] != GAME_PACKET_ID:
        return None
    return int.from_bytes(payload[1:3], "big"), payload[3:]


def decode_body(direction: str, type_id: int, body: bytes):
    """Decode one packet body. Returns (dict or None, status) with status one of:
    'full' (every byte decoded), 'partial' (decoded prefix, undecoded tail), 'none' (no codec for this id),
    'error' (the codec failed: the dict holds the reason)."""
    c = CODECS.get((direction, type_id))
    if c is None:
        return None, "none"
    r = Reader(body)
    try:
        d = c[0](r)
    except Unsupported as e:
        return {"_error": f"unsupported {e}"}, "error"
    except (Truncated, struct.error, ValueError, UnicodeError, KeyError, IndexError) as e:
        return {"_error": f"{type(e).__name__} {e}"}, "error"
    _tail(r, d)
    return d, ("partial" if "_tail" in d else "full")


def encode_body(direction: str, type_id: int, d: dict) -> bytes:
    w = Writer()
    CODECS[(direction, type_id)][1](w, d)
    _put_tail(w, d)
    return bytes(w.b)


# ---------------------------------------------------------------- second set (combat, items, chat, vehicles, ...)
FIRST_SET_CODECS = dict(CODECS)   # the codecs the Rust crate has (parity harness protocol_codec compares against these)
import packets_second  # noqa: E402,F401  (registers its codecs in CODECS)

import mp_codecs  # noqa: E402,F401  (the multiplayer research codecs: tools/protocol/mp_codecs/*.py)
