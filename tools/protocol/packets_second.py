#!/usr/bin/env python3
"""Second set of packet codecs: combat reports, item transactions, equipment, chat, vehicles, sync packets.

Imported by packets.py (the registry lives there). Layouts are written from the stock server's own output and
from captures of protocol bots (`tests/oracle/ownership/net_run.py`); a layout that no capture showed is marked in
spec/protocol/packets-second-set.md as source only. Each codec decodes the bytes after the 3-byte envelope into a
plain dict and encodes the dict back to the same bytes (dict keys keep raw flag bytes, so a non-0/1 bool survives).
"""
from __future__ import annotations

import packets as P
from packets import Reader, Writer, Unsupported, codec, read_pz_table, write_pz_table

# ---------------------------------------------------------------- combat sub-structures (spec packets-second-set C1)

CHARACTER_PLAYER, CHARACTER_ZOMBIE, CHARACTER_ANIMAL = 1, 2, 3


def read_character_ref(r: Reader) -> dict:
    """Character reference used by combat packets: online id (i16) and kind (0 unknown, 1 player, 2 zombie, 3 animal)."""
    return {"id": r.i16(), "kind": r.u8()}


def write_character_ref(w: Writer, d: dict):
    w.i16(d["id"]); w.u8(d["kind"])


def read_character_state(r: Reader) -> dict:
    """Common head of every combatant: reference, state flags, and three animation reaction names."""
    d = read_character_ref(r)
    d["flags"] = r.i16()
    d["reaction"], d["player_reaction"], d["zombie_reaction"] = r.utf(), r.utf(), r.utf()
    return d


def write_character_state(w: Writer, d: dict):
    write_character_ref(w, d)
    w.i16(d["flags"])
    w.utf(d["reaction"]); w.utf(d["player_reaction"]); w.utf(d["zombie_reaction"])


def read_moving_ref(r: Reader) -> dict:
    """Reference to a moving or static thing: kind u8 (0 none, 1 object, 2 player, 3 zombie, 4 animal, 5 vehicle,
    6 dead body, 7 moving object), id i16, and a tile (x i32, y i32, z i8) for kinds 1, 6 and 7."""
    d = {"kind": r.u8(), "id": r.i16()}
    if d["kind"] in (1, 6, 7):
        d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
    return d


def write_moving_ref(w: Writer, d: dict):
    w.u8(d["kind"]); w.i16(d["id"])
    if d["kind"] in (1, 6, 7):
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


def read_object_ref_short(r: Reader) -> dict:
    """Reference to a tile object: kind u8 (0 none, 1 object); for 1: index i16 and tile (x i32, y i32, z i8)."""
    d = {"kind": r.u8()}
    if d["kind"] == 1:
        d["index"], d["x"], d["y"], d["z"] = r.i16(), r.i32(), r.i32(), r.i8()
    return d


def write_object_ref_short(w: Writer, d: dict):
    w.u8(d["kind"])
    if d["kind"] == 1:
        w.i16(d["index"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


def read_hit_info(r: Reader) -> dict:
    d = {"object": read_moving_ref(r), "window": read_object_ref_short(r)}
    d["x"], d["y"], d["z"], d["dot"], d["dist_sq"] = r.f32(), r.f32(), r.f32(), r.f32(), r.f32()
    d["chance"] = r.i32()
    return d


def write_hit_info(w: Writer, d: dict):
    write_moving_ref(w, d["object"]); write_object_ref_short(w, d["window"])
    for k in ("x", "y", "z", "dot", "dist_sq"):
        w.f32(d[k])
    w.i32(d["chance"])


def read_attack_vars(r: Reader) -> dict:
    d = {"flags": r.u8(), "target_on_ground": read_moving_ref(r), "charge": r.f32(), "recoil_delay": r.i32()}
    d["standing"] = [read_hit_info(r) for _ in range(r.u8())]
    d["prone"] = [read_hit_info(r) for _ in range(r.u8())]
    return d


def write_attack_vars(w: Writer, d: dict):
    w.u8(d["flags"]); write_moving_ref(w, d["target_on_ground"]); w.f32(d["charge"]); w.i32(d["recoil_delay"])
    w.u8(len(d["standing"]))
    for h in d["standing"]:
        write_hit_info(w, h)
    w.u8(len(d["prone"]))
    for h in d["prone"]:
        write_hit_info(w, h)


def read_attacker(r: Reader) -> dict:
    """A player as the attacker or victim in a hit report: state head, player flags, charge, aiming level,
    combat speed, attack type (u8), attack variables and the list of candidate targets."""
    d = read_character_state(r)
    d["player_flags"] = r.i16()
    d["charge"], d["perk_aiming"], d["combat_speed"] = r.f32(), r.f32(), r.f32()
    d["attack_type"] = r.u8()
    d["attack_vars"] = read_attack_vars(r)
    d["hit_list"] = [read_hit_info(r) for _ in range(r.u8())]
    return d


def write_attacker(w: Writer, d: dict):
    write_character_state(w, d)
    w.i16(d["player_flags"])
    w.f32(d["charge"]); w.f32(d["perk_aiming"]); w.f32(d["combat_speed"])
    w.u8(d["attack_type"])
    write_attack_vars(w, d["attack_vars"])
    w.u8(len(d["hit_list"]))
    for h in d["hit_list"]:
        write_hit_info(w, h)


def read_hit(r: Reader) -> dict:
    return {"force": r.f32(), "dir_x": r.f32(), "dir_y": r.f32(), "hit_head": r.u8(), "hit_legs": r.flag(),
            "ignore_damage": r.flag(), "remove_knife": r.flag(), "damage": r.f32()}


def write_hit(w: Writer, d: dict):
    w.f32(d["force"]); w.f32(d["dir_x"]); w.f32(d["dir_y"]); w.u8(d["hit_head"]); w.flag(d["hit_legs"])
    w.flag(d["ignore_damage"]); w.flag(d["remove_knife"]); w.f32(d["damage"])


def read_tracer(r: Reader) -> dict:
    d = {"has_end": r.flag(), "has_square": r.flag(), "range": r.f32()}
    if d["has_end"]:
        d["end"] = [r.f32(), r.f32(), r.f32()]
    if d["has_square"]:
        d["square"] = [r.i32(), r.i32(), r.i8()]
    return d


def write_tracer(w: Writer, d: dict):
    w.flag(d["has_end"]); w.flag(d["has_square"]); w.f32(d["range"])
    if d["has_end"]:
        for v in d["end"]:
            w.f32(v)
    if d["has_square"]:
        w.i32(d["square"][0]); w.i32(d["square"][1]); w.i8(d["square"][2])


def read_fall(r: Reader) -> dict:
    return {"x": r.f32(), "y": r.f32(), "z": r.i8(), "direction": r.f32()}


def write_fall(w: Writer, d: dict):
    w.f32(d["x"]); w.f32(d["y"]); w.i8(d["z"]); w.f32(d["direction"])


def read_zombie_part(r: Reader) -> dict:
    d = read_character_state(r)
    d["zombie_flags"] = r.i16()
    d["attack_outcome"], d["attack_position"] = r.utf(), r.utf()
    return d


def write_zombie_part(w: Writer, d: dict):
    write_character_state(w, d)
    w.i16(d["zombie_flags"])
    w.utf(d["attack_outcome"]); w.utf(d["attack_position"])


def read_hit_head(r: Reader) -> dict:
    """What every player-hit report carries before its target: the attacker, the weapon item id (i32), the hits
    (u8 count) and the bullet tracers (u8 count)."""
    d = {"attacker": read_attacker(r), "weapon": r.i32()}
    d["hits"] = [read_hit(r) for _ in range(r.u8())]
    d["tracers"] = [read_tracer(r) for _ in range(r.u8())]
    return d


def write_hit_head(w: Writer, d: dict):
    write_attacker(w, d["attacker"]); w.i32(d["weapon"])
    w.u8(len(d["hits"]))
    for h in d["hits"]:
        write_hit(w, h)
    w.u8(len(d["tracers"]))
    for t in d["tracers"]:
        write_tracer(w, t)


# player-hit target kinds, by nested type id
HIT_SQUARE, HIT_OBJECT, HIT_ANIMAL, HIT_PLAYER, HIT_ZOMBIE, HIT_VEHICLE = 153, 154, 158, 157, 156, 155


def read_player_hit_nested(r: Reader, nested: int) -> dict:
    d = read_hit_head(r)
    if nested == HIT_ZOMBIE:
        d["target"], d["fall"] = read_zombie_part(r), read_fall(r)
    elif nested == HIT_PLAYER:
        d["target"], d["fall"] = read_attacker(r), read_fall(r)
    elif nested == HIT_SQUARE:
        d["square"] = [r.f32(), r.f32(), r.f32()]
    elif nested == HIT_OBJECT:
        d["square"] = [r.f32(), r.f32(), r.f32()]
        d["object_index"] = r.i32()
    elif nested == HIT_VEHICLE:
        d["vehicle"] = r.i16()
    else:
        raise Unsupported(f"nested hit type {nested}")
    return d


def write_player_hit_nested(w: Writer, nested: int, d: dict):
    write_hit_head(w, d)
    if nested == HIT_ZOMBIE:
        write_zombie_part(w, d["target"]); write_fall(w, d["fall"])
    elif nested == HIT_PLAYER:
        write_attacker(w, d["target"]); write_fall(w, d["fall"])
    elif nested == HIT_SQUARE:
        for v in d["square"]:
            w.f32(v)
    elif nested == HIT_OBJECT:
        for v in d["square"]:
            w.f32(v)
        w.i32(d["object_index"])
    elif nested == HIT_VEHICLE:
        w.i16(d["vehicle"])


@codec(152)
class PlayerHit:
    """Weapon attack report. Client to server: the player's local index (i16); server to the other clients: the
    player's online id (i16). Then the weapon item id (i32), a count (u8) and, per target, a nested type id (i32,
    153 to 158 as in packet-ids.tsv) and the nested report."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "weapon": r.i32(), "reports": []}
        for _ in range(r.u8()):
            nested = r.i32()
            d["reports"].append({"type": nested, **read_player_hit_nested(r, nested)})
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.i32(d["weapon"]); w.u8(len(d["reports"]))
        for rep in d["reports"]:
            w.i32(rep["type"])
            write_player_hit_nested(w, rep["type"], rep)


@codec(159)
class ZombieHitPlayer:
    """A zombie's bite or scratch report, sent by the client that owns the zombie; the server relays it."""
    @staticmethod
    def decode(r):
        d = {"zombie": read_zombie_part(r), "target": read_attacker(r)}
        d["bite_flags"], d["hit_direction"], d["hit_reaction"], d["body_part"] = r.i16(), r.f32(), r.utf(), r.u8()
        return d

    @staticmethod
    def encode(w, d):
        write_zombie_part(w, d["zombie"]); write_attacker(w, d["target"])
        w.i16(d["bite_flags"]); w.f32(d["hit_direction"]); w.utf(d["hit_reaction"]); w.u8(d["body_part"])


# ---------------------------------------------------------------- zombies (spec packets-second-set Z)

ZOMBIE_UPDATE_STATE, ZOMBIE_UPDATE_TARGET, ZOMBIE_UPDATE_PREDICTION = 1, 2, 4
ZOMBIE_UPDATE_VARIABLES, ZOMBIE_UPDATE_PATH, ZOMBIE_UPDATE_BODY, ZOMBIE_UPDATE_LEVEL, ZOMBIE_UPDATE_GRAPPLE = 8, 16, 32, 64, 128
PATH_GOAL_NONE, PATH_GOAL_CHARACTER, PATH_GOAL_LOCATION, PATH_GOAL_SOUND = 0, 1, 2, 3


def read_zombie_record(r: Reader) -> dict:
    """One zombie in a simulation or synchronisation list. Optional parts follow the bits of `update`."""
    d = {"id": r.i16(), "update": r.u8(), "x": r.f32(), "y": r.f32(), "outfit": r.i32(), "health": r.i16(),
         "walk_type": r.u8()}
    u = d["update"]
    if u & ZOMBIE_UPDATE_VARIABLES:
        d["variables"] = r.i16()
    if u & ZOMBIE_UPDATE_LEVEL:
        d["level"] = r.u8()
    if u & ZOMBIE_UPDATE_TARGET:
        d["target"], d["since_flesh"], d["target_angle"] = r.i16(), r.i16(), r.i16()
    d["direction"] = r.f32()
    if u & ZOMBIE_UPDATE_PREDICTION:
        d["speed_mod"], d["prediction"], d["real_x"], d["real_y"], d["real_z"] = r.i16(), r.u8(), r.f32(), r.f32(), r.u8()
    if u & ZOMBIE_UPDATE_STATE:
        d["state"] = r.u8()
    if u & ZOMBIE_UPDATE_BODY:
        raise Unsupported("reanimated body id")
    if u & ZOMBIE_UPDATE_PATH:
        d["goal"] = r.u8()
        if d["goal"] == PATH_GOAL_CHARACTER:
            d["goal_player"] = r.i16()
        elif d["goal"] in (PATH_GOAL_LOCATION, PATH_GOAL_SOUND):
            d["goal_pos"] = [r.f32(), r.f32(), r.f32()]
    if u & ZOMBIE_UPDATE_GRAPPLE:
        d["grappled_by"], d["grapple_type"] = r.i16(), r.utf()
    d["skin"] = r.i32()
    return d


def write_zombie_record(w: Writer, d: dict):
    u = d["update"]
    w.i16(d["id"]); w.u8(u); w.f32(d["x"]); w.f32(d["y"]); w.i32(d["outfit"]); w.i16(d["health"]); w.u8(d["walk_type"])
    if u & ZOMBIE_UPDATE_VARIABLES:
        w.i16(d["variables"])
    if u & ZOMBIE_UPDATE_LEVEL:
        w.u8(d["level"])
    if u & ZOMBIE_UPDATE_TARGET:
        w.i16(d["target"]); w.i16(d["since_flesh"]); w.i16(d["target_angle"])
    w.f32(d["direction"])
    if u & ZOMBIE_UPDATE_PREDICTION:
        w.i16(d["speed_mod"]); w.u8(d["prediction"]); w.f32(d["real_x"]); w.f32(d["real_y"]); w.u8(d["real_z"])
    if u & ZOMBIE_UPDATE_STATE:
        w.u8(d["state"])
    if u & ZOMBIE_UPDATE_PATH:
        w.u8(d["goal"])
        if d["goal"] == PATH_GOAL_CHARACTER:
            w.i16(d["goal_player"])
        elif d["goal"] in (PATH_GOAL_LOCATION, PATH_GOAL_SOUND):
            for v in d["goal_pos"]:
                w.f32(v)
    if u & ZOMBIE_UPDATE_GRAPPLE:
        w.i16(d["grappled_by"]); w.utf(d["grapple_type"])
    w.i32(d["skin"])


@codec(45, "s2c")
class ZombieList:
    """The ids of the zombies the receiving client simulates (it owns them)."""
    @staticmethod
    def decode(r): return {"owned": [r.i16() for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["owned"]))
        for z in d["owned"]:
            w.i16(z)


@codec(46, "c2s")
@codec(47, "c2s")
class ZombieSimulation:
    """The owner's report of its zombies (46 unreliable, 47 reliable)."""
    @staticmethod
    def decode(r): return {"zombies": [read_zombie_record(r) for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["zombies"]))
        for z in d["zombies"]:
            write_zombie_record(w, z)


@codec(48, "s2c")
@codec(49, "s2c")
class ZombieSynchronization:
    """The server's relay of zombie states to the other clients (48 unreliable, 49 reliable)."""
    @staticmethod
    def decode(r): return {"has_neighbor_player": r.flag(), "zombies": [read_zombie_record(r) for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.flag(d["has_neighbor_player"]); w.i16(len(d["zombies"]))
        for z in d["zombies"]:
            write_zombie_record(w, z)


# ---------------------------------------------------------------- weather, chat

@codec(188, "s2c")
class WeatherState:
    """Dawn and dusk hours, thunder day, moon phase, ambient and view-distance limits, weather name, erosion clock."""
    @staticmethod
    def decode(r):
        d = {"dawn": r.u8(), "dusk": r.u8(), "thunder_day": r.flag(), "moon": r.f32(), "ambient_min": r.f32(),
             "ambient_max": r.f32(), "view_min": r.f32(), "view_max": r.f32(), "weather": r.utf()}
        d["erosion"] = {"epoch_ticks": r.i32(), "ticks": r.i32(), "epoch": r.i32(), "snow": r.u8(),
                        "snow_yesterday": r.u8(), "time_of_day": r.f32()}
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["dawn"]); w.u8(d["dusk"]); w.flag(d["thunder_day"])
        for k in ("moon", "ambient_min", "ambient_max", "view_min", "view_max"):
            w.f32(d[k])
        w.utf(d["weather"])
        e = d["erosion"]
        w.i32(e["epoch_ticks"]); w.i32(e["ticks"]); w.i32(e["epoch"]); w.u8(e["snow"]); w.u8(e["snow_yesterday"])
        w.f32(e["time_of_day"])


@codec(269, "s2c")
class InitPlayerChat:
    @staticmethod
    def decode(r): return {"tabs": [[r.u16(), r.utf()] for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["tabs"]))
        for tab_id, title in d["tabs"]:
            w.u16(tab_id); w.utf(title)


def read_chat_settings(r: Reader) -> dict:
    d = {"unique": r.flag(), "color": [r.f32(), r.f32(), r.f32(), r.f32()], "font": r.utf()}
    for k in ("bold", "images", "chat_icons", "colors", "fonts", "bbcode", "equal_lines", "show_author", "show_timestamp",
              "show_title"):
        d[k] = r.flag()
    d["range"], d["has_zombie_range"] = r.f32(), r.flag()
    if d["has_zombie_range"]:
        d["zombie_range"] = r.f32()
    return d


def write_chat_settings(w: Writer, d: dict):
    w.flag(d["unique"])
    for c in d["color"]:
        w.f32(c)
    w.utf(d["font"])
    for k in ("bold", "images", "chat_icons", "colors", "fonts", "bbcode", "equal_lines", "show_author", "show_timestamp",
              "show_title"):
        w.flag(d[k])
    w.f32(d["range"]); w.flag(d["has_zombie_range"])
    if d["has_zombie_range"]:
        w.f32(d["zombie_range"])


CHAT_GENERAL, CHAT_WHISPER, CHAT_SAY, CHAT_SHOUT, CHAT_FACTION, CHAT_SAFEHOUSE, CHAT_RADIO, CHAT_ADMIN, CHAT_SERVER = range(9)


@codec(270, "s2c")
class PlayerJoinChat:
    @staticmethod
    def decode(r):
        d = {"chat_type": r.i32(), "tab": r.u16(), "chat": r.i32(), "custom_settings": r.flag()}
        if d["custom_settings"]:
            d["settings"] = read_chat_settings(r)
        if d["chat_type"] == CHAT_WHISPER:
            d["members"] = [r.utf(), r.utf()]
        return d

    @staticmethod
    def encode(w, d):
        w.i32(d["chat_type"]); w.u16(d["tab"]); w.i32(d["chat"]); w.flag(d["custom_settings"])
        if d["custom_settings"]:
            write_chat_settings(w, d["settings"])
        if d["chat_type"] == CHAT_WHISPER:
            w.utf(d["members"][0]); w.utf(d["members"][1])


@codec(271, "s2c")
class PlayerLeaveChat:
    @staticmethod
    def decode(r): return {"chat": r.i32(), "chat_type": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["chat"]); w.i32(d["chat_type"])


@codec(275, "s2c")
@codec(276, "s2c")
class ChatTabId:
    """Add (275) or remove (276) a chat tab."""
    @staticmethod
    def decode(r): return {"tab": r.u16()}
    @staticmethod
    def encode(w, d): w.u16(d["tab"])


class _EmptyBody:
    @staticmethod
    def decode(r): return {}
    @staticmethod
    def encode(w, d): pass


for _t in (277,):
    P.CODECS[("s2c", _t)] = (_EmptyBody.decode, _EmptyBody.encode)


@codec(278, "s2c")
class PlayerNotFound:
    @staticmethod
    def decode(r): return {"name": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["name"])


@codec(272, "c2s")
@codec(273, "s2c")
class ChatMessage:
    """A chat line: the chat's id, the author's name and the text. The server forwards it to the other members."""
    @staticmethod
    def decode(r): return {"chat": r.i32(), "author": r.utf(), "text": r.utf()}
    @staticmethod
    def encode(w, d): w.i32(d["chat"]); w.utf(d["author"]); w.utf(d["text"])


# ---------------------------------------------------------------- vehicles, equipment, teleport

@codec(81, "c2s")
@codec(81, "s2c")
class VehicleEnter:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "player": r.i16(), "seat": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["vehicle"]); w.i16(d["player"]); w.i32(d["seat"])


@codec(82, "c2s")
@codec(82, "s2c")
class VehicleExit:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "player": r.i16(), "seat": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["vehicle"]); w.i16(d["player"]); w.i32(d["seat"])


@codec(83, "c2s")
@codec(83, "s2c")
class VehicleSwitchSeat:
    @staticmethod
    def decode(r): return {"vehicle": r.i16(), "player": r.i16(), "seat_from": r.i32(), "seat_to": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["vehicle"]); w.i16(d["player"]); w.i32(d["seat_from"]); w.i32(d["seat_to"])


@codec(223)
class Teleport:
    @staticmethod
    def decode(r): return {"player": r.i16(), "x": r.f32(), "y": r.f32(), "z": r.f32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])


@codec(19, "c2s")
class EquipFromClient:
    """The item ids in the primary and secondary hand (-1 = empty; equal ids = one two-handed item)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "primary": r.i32(), "secondary": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i32(d["primary"]); w.i32(d["secondary"])


@codec(19, "s2c")
class EquipFromServer:
    """The player's id, then for each hand a status (0 empty, 1 item, 2 same item as primary) and, for 1, a saved item
    with its size (not decoded: the rest is kept as the tail)."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16(), "primary_status": r.u8()}
        if d["primary_status"] != 0:
            raise Unsupported("saved item")
        d["secondary_status"] = r.u8()
        if d["secondary_status"] == 1:
            raise Unsupported("saved item")
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.u8(d["primary_status"]); w.u8(d["secondary_status"])


# ---------------------------------------------------------------- containers and item transactions

CONTAINER_UNDEFINED, CONTAINER_DEAD_BODY, CONTAINER_WORLD_OBJECT, CONTAINER_ISO_OBJECT = 0, 1, 2, 3
CONTAINER_OBJECT, CONTAINER_OBJECT_IN_VEHICLE, CONTAINER_VEHICLE, CONTAINER_PLAYER = 4, 5, 6, 7
CONTAINER_INVENTORY_CONTAINER, CONTAINER_FLOOR = 8, 9


def read_container_ref(r: Reader) -> dict:
    d = {"type": r.u8()}
    t = d["type"]
    if t == CONTAINER_UNDEFINED:
        return d
    if t == CONTAINER_PLAYER:
        d["player"] = r.i16()
    elif t == CONTAINER_INVENTORY_CONTAINER:
        d["player"], d["item"] = r.i16(), r.i32()
    else:
        d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i8()
        if t == CONTAINER_FLOOR:
            d["floor"] = [[r.i32(), r.i32()] for _ in range(r.u8())]
        elif t == CONTAINER_DEAD_BODY:
            d["index"] = r.i16()
        elif t == CONTAINER_WORLD_OBJECT:
            d["item"] = r.i32()
        elif t == CONTAINER_VEHICLE:
            d["vehicle"], d["index"] = r.i16(), r.i16()
        elif t == CONTAINER_ISO_OBJECT:
            d["index"] = r.i16()
        elif t == CONTAINER_OBJECT:
            d["index"], d["container"] = r.i16(), r.i16()
        elif t == CONTAINER_OBJECT_IN_VEHICLE:
            d["vehicle"], d["index"], d["item"] = r.i16(), r.i16(), r.i32()
        else:
            raise Unsupported(f"container type {t}")
    return d


def write_container_ref(w: Writer, d: dict):
    t = d["type"]
    w.u8(t)
    if t == CONTAINER_UNDEFINED:
        return
    if t == CONTAINER_PLAYER:
        w.i16(d["player"])
    elif t == CONTAINER_INVENTORY_CONTAINER:
        w.i16(d["player"]); w.i32(d["item"])
    else:
        w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
        if t == CONTAINER_FLOOR:
            w.u8(len(d["floor"]))
            for fx, fy in d["floor"]:
                w.i32(fx); w.i32(fy)
        elif t == CONTAINER_DEAD_BODY:
            w.i16(d["index"])
        elif t == CONTAINER_WORLD_OBJECT:
            w.i32(d["item"])
        elif t == CONTAINER_VEHICLE:
            w.i16(d["vehicle"]); w.i16(d["index"])
        elif t == CONTAINER_ISO_OBJECT:
            w.i16(d["index"])
        elif t == CONTAINER_OBJECT:
            w.i16(d["index"]); w.i16(d["container"])
        elif t == CONTAINER_OBJECT_IN_VEHICLE:
            w.i16(d["vehicle"]); w.i16(d["index"]); w.i32(d["item"])


TRANSACTION_REJECT, TRANSACTION_REQUEST, TRANSACTION_ACCEPT, TRANSACTION_DONE = 0, 1, 2, 3


@codec(120)
class ItemTransaction:
    """Moving items between containers: id, state, then (unless rejected) the player, the entries and optional parts.
    Client to server: state 1 (request) and 0; server to client: 2 (accept), 3 (done) or 0 (reject)."""
    @staticmethod
    def decode(r):
        d = {"id": r.u8(), "state": r.u8()}
        if d["state"] != TRANSACTION_REJECT:
            d["player"] = r.i16()
            d["entries"] = [{"item": r.i32(), "source": read_container_ref(r), "destination": read_container_ref(r)}
                            for _ in range(r.i32())]
            d["flags"] = r.u8()
            f = d["flags"]
            if f & 1:
                d["extra"] = r.utf()
            if f & 2:
                d["direction"] = r.u8()
            if f & 4:
                d["duration_ms"] = r.i64()
            if f & 8:
                d["offset"] = [r.f32(), r.f32(), r.f32()]
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["id"]); w.u8(d["state"])
        if d["state"] != TRANSACTION_REJECT:
            w.i16(d["player"]); w.i32(len(d["entries"]))
            for e in d["entries"]:
                w.i32(e["item"]); write_container_ref(w, e["source"]); write_container_ref(w, e["destination"])
            f = d["flags"]
            w.u8(f)
            if f & 1:
                w.utf(d["extra"])
            if f & 2:
                w.u8(d["direction"])
            if f & 4:
                w.i64(d["duration_ms"])
            if f & 8:
                for v in d["offset"]:
                    w.f32(v)


@codec(125, "s2c")
class AddItemsToContainer:
    """The container named by a reference, then the items it now holds in the item-list save format (not decoded: tail)."""
    @staticmethod
    def decode(r): return {"container": read_container_ref(r)}
    @staticmethod
    def encode(w, d): write_container_ref(w, d["container"])


@codec(134, "c2s")
class RequestItemsForContainer:
    """Ask the server to fill and send a container that nobody opened yet (loot is generated on this request)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "container": read_container_ref(r)}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); write_container_ref(w, d["container"])


@codec(113, "c2s")
class ReceiveCommand:
    """A slash command typed in chat, sent whole including the slash; the answer comes as a server-chat message (273)."""
    @staticmethod
    def decode(r): return {"text": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["text"])


@codec(126)
class RemoveItemsFromContainer:
    """Remove items (by id) from a container: the container reference, a count (i16) and the ids (i32)."""
    @staticmethod
    def decode(r): return {"container": read_container_ref(r), "items": [r.i32() for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        write_container_ref(w, d["container"]); w.i16(len(d["items"]))
        for i in d["items"]:
            w.i32(i)


@codec(115, "s2c")
class Kicked:
    """The server's last message to a client it removes: a description key and a reason key (translation keys)."""
    @staticmethod
    def decode(r): return {"description": r.utf(), "reason": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["description"]); w.utf(d["reason"])


@codec(105, "s2c")
@codec(76, "s2c")
class OnlineIdOnly:
    """Player timeout (105: this player stopped answering) and vehicle removal (76): one id."""
    @staticmethod
    def decode(r): return {"id": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["id"])


@codec(172, "s2c")
class PlayerExperience:
    """The player's id, then the experience save (not decoded: tail)."""
    @staticmethod
    def decode(r): return {"player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"])


@codec(110, "s2c")
class MetaData:
    """Counts of safehouses, non-PvP zones, factions and designation zones, each followed by that many saves (tail)."""
    @staticmethod
    def decode(r): return {"safehouses": r.i32(), "non_pvp_zones": r.i32(), "factions": r.i32(), "designation_zones": r.i32()}
    @staticmethod
    def encode(w, d):
        for k in ("safehouses", "non_pvp_zones", "factions", "designation_zones"):
            w.i32(d[k])


@codec(274, "c2s")
class PlayerStartPrivateChat:
    """Open a whisper chat: the sender's name and the other player's name."""
    @staticmethod
    def decode(r): return {"author": r.utf(), "destination": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["author"]); w.utf(d["destination"])
