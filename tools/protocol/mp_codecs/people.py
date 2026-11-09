"""Codecs of the "people" area of the multiplayer research: chat extras, factions, safehouses, war, trading, PvP and
the small combat packets (spec/protocol/chat.md, factions-safehouses.md, pvp.md).

Importing registers the codecs in packets.CODECS (like packets_second.py). A body that carries a save format the project
does not specify yet (item saves, the dead body's inventory) is decoded up to that point and the rest is kept as `_tail`.
Every codec decodes into a plain dict and encodes the dict back to the same bytes (booleans keep their raw byte).
"""
from __future__ import annotations

import packets as P
from packets import Reader, Writer, codec, _tail, _put_tail
from packets_second import (read_attacker, write_attacker, read_fall, write_fall, read_hit, write_hit)


def _tailed(cls):
    """Marker: the body has a trailing save format that is kept as `_tail` by the generic decoder (packets.decode_body)."""
    return cls


# ------------------------------------------------------------------------------------------ chat and speech

@codec(213)
class ChangeTextColor:
    """Speech colour. Client to server: the sender's local player index (i16), r g b (f32). Server to the other
    clients: the online id (i16), r g b."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "r": r.f32(), "g": r.f32(), "b": r.f32()}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.f32(d["r"]); w.f32(d["g"]); w.f32(d["b"])


@codec(109, "s2c")
class MessageForAdmin:
    @staticmethod
    def decode(r): return {"message": r.utf(), "x": r.i32(), "y": r.i32(), "z": r.i32()}
    @staticmethod
    def encode(w, d):
        w.utf(d["message"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"])


@codec(112)
class WorldMessage:
    @staticmethod
    def decode(r): return {"username": r.utf(), "message": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["username"]); w.utf(d["message"])


# ------------------------------------------------------------------------------------------ factions

@codec(245)
class FactionInvite:
    """Faction name, the inviting player, the invited player (both directions)."""
    @staticmethod
    def decode(r): return {"faction": r.utf(), "host": r.utf(), "invited": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["faction"]); w.utf(d["host"]); w.utf(d["invited"])


@codec(246)
class FactionAccept:
    @staticmethod
    def decode(r): return {"faction": r.utf(), "host": r.utf(), "invited": r.utf(), "accepted": r.flag()}
    @staticmethod
    def encode(w, d): w.utf(d["faction"]); w.utf(d["host"]); w.utf(d["invited"]); w.flag(d["accepted"])


@codec(247, "c2s")
@codec(248, "c2s")
class FactionPlayerAction:
    """Remove member (247) or change owner (248): faction name, player name."""
    @staticmethod
    def decode(r): return {"faction": r.utf(), "username": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["faction"]); w.utf(d["username"])


def _read_tag(r):
    d = {"has_tag": r.flag()}
    if d["has_tag"]:
        d["tag"], d["color"] = r.utf(), r.i32()
    return d


def _write_tag(w, d):
    w.flag(d["has_tag"])
    if d["has_tag"]:
        w.utf(d["tag"]); w.i32(d["color"])


@codec(249, "c2s")
class FactionChangeTag:
    @staticmethod
    def decode(r): return {"faction": r.utf(), "tag": _read_tag(r)}
    @staticmethod
    def encode(w, d): w.utf(d["faction"]); _write_tag(w, d["tag"])


@codec(250)
class FactionChangeTitle:
    @staticmethod
    def decode(r): return {"faction": r.utf(), "title": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["faction"]); w.utf(d["title"])


@codec(251)
class FactionDisband:
    @staticmethod
    def decode(r): return {"faction": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["faction"])


@codec(252, "c2s")
class FactionCreate:
    @staticmethod
    def decode(r): return {"title": r.utf(), "username": r.utf()}
    @staticmethod
    def encode(w, d): w.utf(d["title"]); w.utf(d["username"])


@codec(253, "s2c")
class FactionSync:
    @staticmethod
    def decode(r):
        d = {"title": r.utf(), "owner": r.utf()}
        d["members"] = [r.utf() for _ in range(r.i16())]
        d["tag"] = _read_tag(r)
        return d

    @staticmethod
    def encode(w, d):
        w.utf(d["title"]); w.utf(d["owner"]); w.i16(len(d["members"]))
        for m in d["members"]:
            w.utf(m)
        _write_tag(w, d["tag"])


@codec(254)
class FactionStats:
    """Show-tag and faction-PvP switches of one player. The player is the local index (i16) from a client and the online
    id from the server."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "show_tag": r.flag(), "faction_pvp": r.flag()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.flag(d["show_tag"]); w.flag(d["faction_pvp"])


# ------------------------------------------------------------------------------------------ trading and medical checks

@codec(261)
@codec(262)
@codec(263)
@codec(35)
@codec(36)
@codec(37)
class PlayerPairRequest:
    """Two players: the sender (local index from a client, online id from the server) and the other player (online id)."""
    @staticmethod
    def decode(r): return {"sender": r.i16(), "other": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["sender"]); w.i16(d["other"])


@codec(264, "c2s")
@codec(265)
class TradingItem:
    """Trade offer item. Client to server (264 and 265): the item id (i32). Server to client: 265 the item id,
    264 a saved item with its size (kept as tail)."""
    @staticmethod
    def decode(r): return {"sender": r.i16(), "other": r.i16(), "item": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["sender"]); w.i16(d["other"]); w.i32(d["item"])


@codec(264, "s2c")
@_tailed
class TradingItemOut:
    @staticmethod
    def decode(r): return {"sender": r.i16(), "other": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["sender"]); w.i16(d["other"])


@codec(266)
class TradingState:
    """State 0 window closed, 1 deal sealed, 2 deal unsealed, 3 deal finalized."""
    @staticmethod
    def decode(r): return {"sender": r.i16(), "other": r.i16(), "state": r.u8()}
    @staticmethod
    def encode(w, d): w.i16(d["sender"]); w.i16(d["other"]); w.u8(d["state"])


# ------------------------------------------------------------------------------------------ war

@codec(267, "c2s")
class WarStateSync:
    """Safehouse online id (i32), attacker name, state (i32: 0 ended, 1 started, 2 blocked, 3 refused, 4 claimed,
    5 accepted, 6 canceled)."""
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "attacker": r.utf(), "state": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["attacker"]); w.i32(d["state"])


@codec(268, "s2c")
class WarSync:
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "attacker": r.utf(), "state": r.i32(), "timestamp": r.i64()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["attacker"]); w.i32(d["state"]); w.i64(d["timestamp"])


# ------------------------------------------------------------------------------------------ safehouses

@codec(279)
class SafehouseInvite:
    """Safehouse online id (i32), the invited player, the inviting owner."""
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "invited": r.utf(), "owner": r.utf()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["invited"]); w.utf(d["owner"])


@codec(280)
class SafehouseAccept:
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "invited": r.utf(), "owner": r.utf(), "accepted": r.flag()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["invited"]); w.utf(d["owner"]); w.flag(d["accepted"])


@codec(281, "c2s")
@codec(282, "c2s")
class SafehousePlayerAction:
    """Remove a member (281) or hand the safehouse to a member (282): safehouse id (i32), player name."""
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "username": r.utf()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["username"])


@codec(283, "c2s")
class SafehouseChangeRespawn:
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "username": r.utf(), "respawn": r.flag()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["username"]); w.flag(d["respawn"])


@codec(284, "c2s")
class SafehouseChangeTitle:
    @staticmethod
    def decode(r): return {"safehouse": r.i32(), "title": r.utf()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"]); w.utf(d["title"])


@codec(285)
class SafehouseRelease:
    @staticmethod
    def decode(r): return {"safehouse": r.i32()}
    @staticmethod
    def encode(w, d): w.i32(d["safehouse"])


@codec(286, "c2s")
class SafehouseClaim:
    """Claiming player (local index, i16), title, a position inside the building (3 x f32)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "title": r.utf(), "x": r.f32(), "y": r.f32(), "z": r.f32()}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.utf(d["title"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"])


@codec(287, "c2s")
class SafezoneClaim:
    """Online id of the owner (i16), title, x y w h (i32)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "title": r.utf(), "x": r.i32(), "y": r.i32(), "w": r.i32(), "h": r.i32()}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.utf(d["title"]); w.i32(d["x"]); w.i32(d["y"]); w.i32(d["w"]); w.i32(d["h"])


@codec(288, "s2c")
class SafehouseSync:
    @staticmethod
    def decode(r):
        d = {"title": r.utf(), "owner": r.utf()}
        d["members"] = [r.utf() for _ in range(r.i16())]
        d["x"], d["y"], d["w"], d["h"], d["hit_points"] = r.i32(), r.i32(), r.i32(), r.i32(), r.i32()
        d["respawn"] = [r.utf() for _ in range(r.i16())]
        return d

    @staticmethod
    def encode(w, d):
        w.utf(d["title"]); w.utf(d["owner"]); w.i16(len(d["members"]))
        for m in d["members"]:
            w.utf(m)
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["w"]); w.i32(d["h"]); w.i32(d["hit_points"])
        w.i16(len(d["respawn"]))
        for m in d["respawn"]:
            w.utf(m)


# ------------------------------------------------------------------------------------------ PvP, health and death

@codec(23)
class ChangeSafety:
    """Safety switch of one player: player (local index from a client, online id from the server), enabled, last,
    cooldown (f32 seconds), toggle (f32 seconds)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "enabled": r.flag(), "last": r.flag(), "cooldown": r.f32(), "toggle": r.f32()}
    @staticmethod
    def encode(w, d):
        w.i16(d["player"]); w.flag(d["enabled"]); w.flag(d["last"]); w.f32(d["cooldown"]); w.f32(d["toggle"])


@codec(24)
@_tailed
class BodyDamageUpdate:
    """Start (0) or stop (1) a body-damage stream, or one update (2); then the viewing player and the viewed player
    (i16 each); the update stream is kept as tail."""
    @staticmethod
    def decode(r): return {"type": r.u8(), "viewer": r.i16(), "viewed": r.i16()}
    @staticmethod
    def encode(w, d): w.u8(d["type"]); w.i16(d["viewer"]); w.i16(d["viewed"])


@codec(298, "s2c")
@_tailed
class BodyPartSync:
    """Player (i16), body part index (u8), field mask (i64, bit i = field i+1); the field values are kept as tail."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "part": r.u8(), "mask": r.i64()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.u8(d["part"]); w.i64(d["mask"])


@codec(22, "s2c")
@codec(53, "s2c")
@_tailed
class DeadCharacter:
    """A death notice (22 player, 53 zombie): position (3 x f32), the dead body's object id (i16 + type u8), the dead
    character (id i16 + kind u8), the killer (id i16 + kind u8), angle (f32), fall on front (bool), reanimate time (f32),
    index on the tile (i16); then the inventory (kept as tail)."""
    @staticmethod
    def decode(r):
        d = {"x": r.f32(), "y": r.f32(), "z": r.f32(), "body_id": r.i16(), "body_type": r.u8()}
        d["character"], d["character_kind"] = r.i16(), r.u8()
        d["killer"], d["killer_kind"] = r.i16(), r.u8()
        d["angle"], d["fall_on_front"], d["reanimate_time"], d["index"] = r.f32(), r.flag(), r.f32(), r.i16()
        return d

    @staticmethod
    def encode(w, d):
        w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i16(d["body_id"]); w.u8(d["body_type"])
        w.i16(d["character"]); w.u8(d["character_kind"]); w.i16(d["killer"]); w.u8(d["killer_kind"])
        w.f32(d["angle"]); w.flag(d["fall_on_front"]); w.f32(d["reanimate_time"]); w.i16(d["index"])


@codec(52)
class ZombieStagger:
    @staticmethod
    def decode(r): return {"id": r.i16(), "kind": r.u8(), "fall": read_fall(r)}
    @staticmethod
    def encode(w, d): w.i16(d["id"]); w.u8(d["kind"]); write_fall(w, d["fall"])


@codec(54, "s2c")
class SlowFactor:
    @staticmethod
    def decode(r): return {"player": r.i16(), "timer": r.f32(), "factor": r.f32()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.f32(d["timer"]); w.f32(d["factor"])


@codec(56)
class Thump:
    """Zombie id (i16), thump type (u8: 0 none, 1 door, 2 door claw, 3 door bang), target (kind u8, [index i16, x i32, y i32,
    z i8 when kind is 1 or 7])."""
    @staticmethod
    def decode(r):
        d = {"zombie": r.i16(), "type": r.u8(), "kind": r.u8()}
        if d["kind"] == 1:
            d["index"], d["x"], d["y"], d["z"] = r.i16(), r.i32(), r.i32(), r.i8()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["zombie"]); w.u8(d["type"]); w.u8(d["kind"])
        if d["kind"] == 1:
            w.i16(d["index"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])


@codec(57)
class ZombieFall:
    @staticmethod
    def decode(r): return {"zombie": r.i16(), "fall_on_front": r.flag()}
    @staticmethod
    def encode(w, d): w.i16(d["zombie"]); w.flag(d["fall_on_front"])


@codec(89)
class SmashWindow:
    """Window object reference (kind u8; for 1: index i16, x i32, y i32, z i8), action (u8: 0 smash, 1 remove broken glass)."""
    @staticmethod
    def decode(r):
        d = {"kind": r.u8()}
        if d["kind"] == 1:
            d["index"], d["x"], d["y"], d["z"] = r.i16(), r.i32(), r.i32(), r.i8()
        d["action"] = r.u8()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["kind"])
        if d["kind"] == 1:
            w.i16(d["index"]); w.i32(d["x"]); w.i32(d["y"]); w.i8(d["z"])
        w.u8(d["action"])


@codec(173, "c2s")
class AttackCollisionCheck:
    """Player (local index), weapon item id, hit count (i32), flags (i16: 1 aim at floor, 2 shove)."""
    @staticmethod
    def decode(r): return {"player": r.i16(), "weapon": r.i32(), "hits": r.i32(), "flags": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"]); w.i32(d["weapon"]); w.i32(d["hits"]); w.i16(d["flags"])


@codec(174)
@codec(175, "c2s")
class PlayerOnly:
    """Empty shot (174) and stepped on glass (175): one player (local index from a client, online id from the server)."""
    @staticmethod
    def decode(r): return {"player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"])


@codec(176, "s2c")
class HitStatistic:
    @staticmethod
    def decode(r): return {"chance_hit": r.f32(), "chance_missed": r.f32(), "damage_ignored": r.f32()}
    @staticmethod
    def encode(w, d): w.f32(d["chance_hit"]); w.f32(d["chance_missed"]); w.f32(d["damage_ignored"])


@codec(195)
class SyncNonPvpZone:
    """Zone: x y x2 y2 size (5 x i32), title, remove (bool)."""
    @staticmethod
    def decode(r):
        return {"x": r.i32(), "y": r.i32(), "x2": r.i32(), "y2": r.i32(), "size": r.i32(), "title": r.utf(), "remove": r.flag()}
    @staticmethod
    def encode(w, d):
        for k in ("x", "y", "x2", "y2", "size"):
            w.i32(d[k])
        w.utf(d["title"]); w.flag(d["remove"])


@codec(229)
class PvpEvents:
    """Client to server: clear flag (the server reads only this byte; a client also writes its own list). Server to client: clear flag,
    count (i32), then per event the timestamp, wielder, target, x y z. `has_list` tells whether the count follows."""
    @staticmethod
    def decode(r):
        d = {"clear": r.flag(), "has_list": 1 if r.left else 0, "events": []}
        if d["has_list"]:
            for _ in range(r.i32()):
                d["events"].append({"timestamp": r.utf(), "wielder": r.utf(), "target": r.utf(), "x": r.f32(), "y": r.f32(), "z": r.f32()})
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["clear"])
        if d["has_list"]:
            w.i32(len(d["events"]))
            for e in d["events"]:
                w.utf(e["timestamp"]); w.utf(e["wielder"]); w.utf(e["target"]); w.f32(e["x"]); w.f32(e["y"]); w.f32(e["z"])


@codec(206, "s2c")
class SendCustomColor:
    """Object custom colour: the square (x i32, y i32, z written as i32), object index (i32), r g b a (f32)."""
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.i32(), "index": r.i32(), "r": r.f32(), "g": r.f32(), "b": r.f32(), "a": r.f32()}
    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.i32(d["index"])
        for k in ("r", "g", "b", "a"):
            w.f32(d[k])


# ------------------------------------------------------------------------------------------ hit packets outside 152

def _read_player_head(r):
    d = read_attacker(r)
    return d


@codec(160, "s2c")
class AnimalHitPlayer:
    """Animal id (i16), the hurt player (full attacker body), ignore (bool), damage (f32)."""
    @staticmethod
    def decode(r):
        return {"animal": r.i16(), "target": read_attacker(r), "ignore": r.flag(), "damage": r.f32()}
    @staticmethod
    def encode(w, d):
        w.i16(d["animal"]); write_attacker(w, d["target"]); w.flag(d["ignore"]); w.f32(d["damage"])


@codec(161, "s2c")
class AnimalHitAnimal:
    @staticmethod
    def decode(r): return {"animal": r.i16(), "target": r.i16(), "ignore": r.flag(), "damage": r.f32()}
    @staticmethod
    def encode(w, d): w.i16(d["animal"]); w.i16(d["target"]); w.flag(d["ignore"]); w.f32(d["damage"])


@codec(162, "s2c")
class AnimalHitThumpable:
    @staticmethod
    def decode(r): return {"animal": r.i16(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "index": r.i32()}
    @staticmethod
    def encode(w, d): w.i16(d["animal"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.i32(d["index"])


@codec(163)
class ZombieHitThumpable:
    """Count (i16), then per hit the zombie id (i16), the square (3 x f32) and the object index (i32)."""
    @staticmethod
    def decode(r):
        return {"hits": [{"zombie": r.i16(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "index": r.i32()} for _ in range(r.i16())]}
    @staticmethod
    def encode(w, d):
        w.i16(len(d["hits"]))
        for h in d["hits"]:
            w.i16(h["zombie"]); w.f32(h["x"]); w.f32(h["y"]); w.f32(h["z"]); w.i32(h["index"])


def _read_vehicle_damage(r):
    d = read_hit(r)
    # the vehicle form of a hit has no knife flag meaning, but the same 20 bytes, then three flags
    d["from_behind"], d["stagger_back"], d["knocked_down"] = r.flag(), r.flag(), r.flag()
    return d


def _write_vehicle_damage(w, d):
    write_hit(w, d)
    w.flag(d["from_behind"]); w.flag(d["stagger_back"]); w.flag(d["knocked_down"])


@codec(164)
@codec(165)
class VehicleHitCharacter:
    """A vehicle hits a zombie (164) or a player (165): the driver as an attacker body, the vehicle id (i16), the target
    (a zombie part for 164, an attacker body for 165), the vehicle damage (a hit and three flags) and the fall."""
    @staticmethod
    def decode(r):
        # the codec table is shared by 164 and 165; the target kind is told by its character reference (kind 2 zombie)
        d = {"driver": read_attacker(r), "vehicle": r.i16()}
        from packets_second import read_zombie_part
        pos = r.pos
        head = r.data[pos + 2] if pos + 2 < len(r.data) else 0
        d["target_is_zombie"] = 1 if head == 2 else 0
        d["target"] = read_zombie_part(r) if d["target_is_zombie"] else read_attacker(r)
        d["damage"] = _read_vehicle_damage(r)
        d["fall"] = read_fall(r)
        return d

    @staticmethod
    def encode(w, d):
        from packets_second import write_zombie_part
        write_attacker(w, d["driver"]); w.i16(d["vehicle"])
        (write_zombie_part if d["target_is_zombie"] else write_attacker)(w, d["target"])
        _write_vehicle_damage(w, d["damage"]); write_fall(w, d["fall"])


@codec(166, "c2s")
class VehicleHitAnimal:
    @staticmethod
    def decode(r):
        return {"driver": read_attacker(r), "vehicle": r.i16(), "animal": r.i16(), "damage": _read_vehicle_damage(r)}
    @staticmethod
    def encode(w, d):
        write_attacker(w, d["driver"]); w.i16(d["vehicle"]); w.i16(d["animal"]); _write_vehicle_damage(w, d["damage"])


@codec(25)
@_tailed
class CharacterAttachedItem:
    """An item attached to a character (holster, belt): the character (moving object reference), the attach location name,
    then client to server: the container reference and item id; server to client: a flag and the saved item (tail).
    Only the head is decoded."""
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
