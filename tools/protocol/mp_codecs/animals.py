"""Codecs of the animal area of the multiplayer research (spec/protocol/sync-animals.md).

Covers the packet ids 58, 61, 62, 63, 65, 66 and 67 (64 is in vehicles.py with the other death head users; 160-162 are in people.py; 59 and 60 are never sent as packets of their own: 59 has no sender in
the game, 60 is the per-animal record inside 61/62). Layouts come from the source read (class E) and were checked against genuine server
output: 4,322 unreliable animal updates (62), 216 reliable ones (61) and 213 client requests (61) in the recorded captures
(tests/oracle/multiplayer/animals/check_animals.py re-encodes every one byte for byte). The animal save record that follows a full animal
in a 61 is kept as hex (spec/save/animals.md). Item saves are kept as hex.
"""
from __future__ import annotations

from packets import Reader, Writer, codec

# AnimalPacket flag bits (the per-animal record of 61/62)
A_REGULAR, A_IDLE, A_INIT, A_ALERT, A_PREGNANT, A_MILK, A_WOOL, A_ACCEPTANCE = 1, 2, 4, 8, 16, 32, 64, 128
A_NAME, A_MOTHER, A_DEBUG, A_FERTILIZED, A_IMPREGNATE = 256, 512, 1024, 2048, 4096
LOC_WORLD, LOC_HUTCH, LOC_VEHICLE, LOC_CONTAINER, LOC_HOOK = 0, 1, 2, 3, 4


def read_prediction(r: Reader) -> dict:
    d = {"type": r.u8(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "direction": r.f32(), "move_direction": r.f32(), "speed": r.f32(),
         "distance": r.u8()}
    if d["type"] == 2:
        d["path_x"], d["path_y"] = r.f32(), r.f32()
    return d


def write_prediction(w: Writer, d: dict):
    w.u8(d["type"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.f32(d["direction"]); w.f32(d["move_direction"]); w.f32(d["speed"]); w.u8(d["distance"])
    if d["type"] == 2:
        w.f32(d["path_x"]); w.f32(d["path_y"])


def read_animal_record(r: Reader) -> dict:
    """The per-animal record (called the animal packet in the spec): flags i16, variables u8, state u8, location u8, ..."""
    d = {"flags": r.i16(), "variables": r.u8(), "state": r.u8(), "location": r.u8()}
    if d["location"] == LOC_VEHICLE:
        d["vehicle"] = r.i16()
    elif d["location"] == LOC_HUTCH:
        d["nest_box"], d["hutch_position"] = r.i8(), r.i8()
    d["prediction"] = read_prediction(r)
    f = d["flags"]
    if f & A_IDLE:
        d["idle_action"] = r.utf()
    if f & A_INIT:
        d["type"], d["breed"] = r.utf(), r.utf()
    if f & 6:
        d["square"] = [r.i32(), r.i32(), r.i8()]
    if d["location"] != LOC_HOOK:
        if f & A_MILK:
            d["milk"], d["last_milked"] = r.f32(), r.i64()
        if f & A_WOOL:
            d["wool"] = r.f32()
        if f & A_ACCEPTANCE:
            d["acceptance"] = r.i8()
        if f & A_PREGNANT:
            d["pregnant_time"] = r.i32()
        if f & A_NAME:
            d["name"] = r.utf()
        if f & A_MOTHER:
            d["mother"] = r.i16()
        if f & A_DEBUG:
            d["max_milk"] = r.f32()
        if f & A_FERTILIZED:
            d["fertilized_time"] = r.i32()
        if f & A_IMPREGNATE:
            d["last_impregnate"] = r.i8()
        d["age"], d["weight"] = r.i32(), r.f32()
        d["stress"], d["thirst"], d["hunger"], d["health"] = r.i8(), r.i8(), r.i8(), r.i8()
    return d


def write_animal_record(w: Writer, d: dict):
    f = d["flags"]
    w.i16(f); w.u8(d["variables"]); w.u8(d["state"]); w.u8(d["location"])
    if d["location"] == LOC_VEHICLE:
        w.i16(d["vehicle"])
    elif d["location"] == LOC_HUTCH:
        w.i8(d["nest_box"]); w.i8(d["hutch_position"])
    write_prediction(w, d["prediction"])
    if f & A_IDLE:
        w.utf(d["idle_action"])
    if f & A_INIT:
        w.utf(d["type"]); w.utf(d["breed"])
    if f & 6:
        w.i32(d["square"][0]); w.i32(d["square"][1]); w.i8(d["square"][2])
    if d["location"] != LOC_HOOK:
        if f & A_MILK:
            w.f32(d["milk"]); w.i64(d["last_milked"])
        if f & A_WOOL:
            w.f32(d["wool"])
        if f & A_ACCEPTANCE:
            w.i8(d["acceptance"])
        if f & A_PREGNANT:
            w.i32(d["pregnant_time"])
        if f & A_NAME:
            w.utf(d["name"])
        if f & A_MOTHER:
            w.i16(d["mother"])
        if f & A_DEBUG:
            w.f32(d["max_milk"])
        if f & A_FERTILIZED:
            w.i32(d["fertilized_time"])
        if f & A_IMPREGNATE:
            w.i8(d["last_impregnate"])
        w.i32(d["age"]); w.f32(d["weight"])
        w.i8(d["stress"]); w.i8(d["thirst"]); w.i8(d["hunger"]); w.i8(d["health"])


@codec(62, "s2c")
class AnimalUpdateUnreliable:
    """deleted ids (i32 count, i16 each); requested animals (i32 count; per animal: id i16, save length i32, record, save bytes);
    updated animals (i32 count; per animal: id i16, record). Used by 61 (reliable form) in the same way."""
    @staticmethod
    def decode(r):
        d = {"deleted": [r.i16() for _ in range(r.i32())]}
        d["requested"] = []
        for _ in range(r.i32()):
            e = {"id": r.i16()}
            size = r.i32()
            e["record"] = read_animal_record(r)
            e["save"] = r.raw(size)
            d["requested"].append(e)
        d["updated"] = [{"id": r.i16(), "record": read_animal_record(r)} for _ in range(r.i32())]
        return d

    @staticmethod
    def encode(w, d):
        w.i32(len(d["deleted"]))
        for i in d["deleted"]:
            w.i16(i)
        w.i32(len(d["requested"]))
        for e in d["requested"]:
            w.i16(e["id"]); w.i32(len(e["save"]) // 2)
            write_animal_record(w, e["record"])
            w.raw(e["save"])
        w.i32(len(d["updated"]))
        for e in d["updated"]:
            w.i16(e["id"]); write_animal_record(w, e["record"])


class _Update(AnimalUpdateUnreliable):
    pass


@codec(61, "s2c")
class AnimalUpdateReliableFromServer(AnimalUpdateUnreliable):
    pass


@codec(61, "c2s")
class AnimalUpdateReliableFromClient:
    """The client's request: ids it wants removed from the server (only with a role that may delete animals), then ids of animals it needs in full."""
    @staticmethod
    def decode(r):
        return {"deleted": [r.i16() for _ in range(r.i32())], "requested": [r.i16() for _ in range(r.i32())]}

    @staticmethod
    def encode(w, d):
        w.i32(len(d["deleted"]))
        for i in d["deleted"]:
            w.i16(i)
        w.i32(len(d["requested"]))
        for i in d["requested"]:
            w.i16(i)



@codec(63)
class AnimalEvent:
    """event u8 (0 alerted, 1 climb fence, 2 eating), animal i16, alerted player i16 (-1 none), x y z f32, parameter string, alerted bool."""
    @staticmethod
    def decode(r):
        return {"event": r.u8(), "animal": r.i16(), "alerted_player": r.i16(), "x": r.f32(), "y": r.f32(), "z": r.f32(), "param": r.utf(), "alerted": r.flag()}

    @staticmethod
    def encode(w, d):
        w.u8(d["event"]); w.i16(d["animal"]); w.i16(d["alerted_player"]); w.f32(d["x"]); w.f32(d["y"]); w.f32(d["z"]); w.utf(d["param"]); w.flag(d["alerted"])


def read_track(r: Reader) -> dict:
    d = {"animal_type": r.utf(), "track_type": r.utf(), "x": r.i32(), "y": r.i32(), "has_dir": r.flag()}
    if d["has_dir"]:
        d["dir"] = r.i32()
    d["added_time"], d["added_to_world"] = r.i64(), r.flag()
    return d


def write_track(w: Writer, d: dict):
    w.utf(d["animal_type"]); w.utf(d["track_type"]); w.i32(d["x"]); w.i32(d["y"]); w.flag(d["has_dir"])
    if d["has_dir"]:
        w.i32(d["dir"])
    w.i64(d["added_time"]); w.flag(d["added_to_world"])


@codec(65, "c2s")
class AnimalTracksRequest:
    @staticmethod
    def decode(r): return {"player": r.i16()}
    @staticmethod
    def encode(w, d): w.i16(d["player"])


@codec(65, "s2c")
class AnimalTracksFromServer:
    """player i16, the track record; for a track that is an item also the item id i32 (`item`)."""
    @staticmethod
    def decode(r):
        d = {"player": r.i16()}
        if r.left() > 0:
            d["track"] = read_track(r)
            if r.left() >= 4:
                d["item"] = r.i32()
        return d

    @staticmethod
    def encode(w, d):
        w.i16(d["player"])
        if "track" in d:
            write_track(w, d["track"])
            if "item" in d:
                w.i32(d["item"])


@codec(66, "s2c")
class AddTrack:
    @staticmethod
    def decode(r): return {"x": r.i32(), "y": r.i32(), "z": r.u8(), "track": read_track(r)}
    @staticmethod
    def encode(w, d):
        w.i32(d["x"]); w.i32(d["y"]); w.u8(d["z"]); write_track(w, d["track"])


@codec(67, "s2c")
class ManageAnimalTrack:
    @staticmethod
    def decode(r):
        d = {"added": r.flag()}
        if d["added"]:
            d["track"] = read_track(r)
        else:
            d["x"], d["y"] = r.i32(), r.i32()
        return d

    @staticmethod
    def encode(w, d):
        w.flag(d["added"])
        if d["added"]:
            write_track(w, d["track"])
        else:
            w.i32(d["x"]); w.i32(d["y"])


ANIMAL_COMMANDS = ["None", "AddAnimalFromHandsInTrailer", "AddAnimalInTrailer", "RemoveAnimalFromTrailer", "RemoveAndGrabAnimalFromTrailer",
                   "AttachAnimalToPlayer", "AttachAnimalToTree", "PickupAnimal", "ButcherAnimal", "FeedAnimalFromHand", "HutchGrabAnimal",
                   "HutchGrabCorpseAction", "DropAnimal", "HutchRemoveAnimal", "UpdateGenome", "PickupAnimalFromTrap"]


@codec(58)
class AnimalCommand:
    """type u8 (ANIMAL_COMMANDS), flags u8, animal i16; for UpdateGenome (type 14): gene count i32 and the gene saves (hex); for the others: player i16,
    vehicle i16, object (kind u8 [0 none, 1 object: index i16, x i32, y i32, z u8]), dead body id (i16 id + u8 type 4), x y z i32, item id i32 and,
    when the id is not -1, the sized item (hex)."""
    @staticmethod
    def decode(r):
        d = {"type": r.u8(), "flags": r.u8(), "animal": r.i16()}
        if d["type"] == 14:
            d["genes"] = r.i32()
            d["_genes"] = r.rest().hex()
            return d
        d["player"], d["vehicle"] = r.i16(), r.i16()
        d["object_kind"] = r.u8()
        if d["object_kind"] == 1:
            d["object"] = [r.i16(), r.i32(), r.i32(), r.u8()]
        d["body"] = [r.i16(), r.u8()]
        d["x"], d["y"], d["z"] = r.i32(), r.i32(), r.i32()
        d["item_id"] = r.i32()
        return d

    @staticmethod
    def encode(w, d):
        w.u8(d["type"]); w.u8(d["flags"]); w.i16(d["animal"])
        if d["type"] == 14:
            w.i32(d["genes"]); w.raw(d["_genes"])
            return
        w.i16(d["player"]); w.i16(d["vehicle"]); w.u8(d["object_kind"])
        if d["object_kind"] == 1:
            o = d["object"]
            w.i16(o[0]); w.i32(o[1]); w.i32(o[2]); w.u8(o[3])
        w.i16(d["body"][0]); w.u8(d["body"][1])
        w.i32(d["x"]); w.i32(d["y"]); w.i32(d["z"]); w.i32(d["item_id"])

# 160, 161, 162 (animal hits) are decoded by tools/protocol/mp_codecs/people.py (same layouts; see spec/protocol/pvp.md P11 and sync-animals.md AN1.10).
