#!/usr/bin/env python3
"""Character-creation request (packet 5, client to server) and the server's answer, built from observation. Standard library only.

The body of the create-player request holds structures that `spec/protocol/login-handshake.md` (L10) does not specify
("not specified here"). This module writes them from what three stock-client requests show (captures cap10, cap11,
cap12: a 611, a 712 and a 704 byte body; two women and a man, all unemployed, no traits) and from the stock server's
behaviour when it is sent the result. Every field the captures could not explain keeps a plain placeholder name
(`unknown_*`, "head", "mark") and the value the captures show. Questions for the spec writer are in `spec/QUESTIONS.md`
(entry protocol.login.charcreate.001).

Layout (all numbers big endian, strings i16 length + UTF-8):

  slot u8
  spawn region string                          one of the names in the spawn-region tables (packet 117)
  description:
    unknown_id i32                             1 in all three
    forename, surname, body model strings      model is "Kate" for a woman and "Male" for a man
    female i32                                 1 for Kate, 0 for Male
    profession string                          "base:unemployed"
    8 bytes zero                               unknown
    voice string                               "VoiceFemale" / "VoiceMale"
    4 bytes zero, unknown_count i32            the count is 0, 2 and 3 in the three requests; kept as given
  worn clothing:
    count u16, then per item: location string ("base:belt"), clothing asset string ("Belt2"),
    item type string ("Item_Belt"), tint 4 x f32 (r, g, b, a), base_texture i32, texture_choice i32 (-1 = none),
    tint again 4 x f32 (equal to the first in every item seen)
  visual:
    head 4 bytes                               0x2c 0x95 0x40 0x40 for the two women, 0x3c 0x95 0x40 0x40 for the man
    -1 i32, skin_texture u8, 0xff u8
    style strings                              woman: hair; man: beard then hair (as seen: "Full", "GrungeyBehindEars")
    3 x (0x12, 18 zero bytes)                  three 18-entry byte tables, all zero for a new character
    mark 4 bytes                               0 0 0 6
    hair colour 3 bytes, twice                 0x95 0x40 0x40 in all three requests
  traits:
    count i16, then count strings              none in the three requests; trait names are the game's own trait type
                                               names such as "Brave" (the stock server accepted them; see the README)

`build_request` writes this from a `CharacterSpec`; `parse_request` reads it back (a round trip is tested, and when the
captures exist the three stock requests re-encode byte for byte); `parse_reply` reads the answer (slot and the position
the server chose).
"""
from __future__ import annotations

import struct
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packets as P  # noqa: E402

CREATE_PLAYER = 5
DEFAULT_REGION = "Muldraugh, KY"
DEFAULT_PROFESSION = "base:unemployed"
MODEL_WOMAN, MODEL_MAN = "Kate", "Male"
VOICE_WOMAN, VOICE_MAN = "VoiceFemale", "VoiceMale"
DEFAULT_HAIR_COLOR = (0x95, 0x40, 0x40)
HEAD_WOMAN, HEAD_MAN = bytes([0x2c, 0x95, 0x40, 0x40]), bytes([0x3c, 0x95, 0x40, 0x40])
SKIN_TEXTURE_WOMAN, SKIN_TEXTURE_MAN = 2, 3
HAIR_WOMAN, HAIR_MAN, BEARD_MAN = "PonyTailBraids", "GrungeyBehindEars", "Full"
BYTE_TABLE_ENTRIES = 18
BYTE_TABLE_COUNT = 3
VISUAL_MARK = bytes([0, 0, 0, 6])
NO_VALUE = -1
WHITE = (1.0, 1.0, 1.0, 1.0)
REPLY_POSITION_OFFSET = 11       # the answer: slot u8, 10 bytes, then x, y, z as f32 (10776.5, 9764.5, 0.0 in cap12)
REPLY_MIN_BYTES = REPLY_POSITION_OFFSET + 12


@dataclass
class WornItem:
    location: str
    clothing: str
    item_type: str
    tint: tuple = WHITE
    base_texture: int = NO_VALUE
    texture_choice: int = NO_VALUE


def default_clothes(female: bool) -> list:
    """A plain outfit: belt, shirt, socks, shoes, and trousers or a skirt (the kinds the stock screen starts from)."""
    legs = (WornItem("base:skirt", "Skirt_Knees", "Item_SkirtGeneric", (0.6, 0.33, 0.3, 1.0)) if female
            else WornItem("base:pants", "Shorts_LongDenim", "Item_TrousersDenimBlue"))
    return [WornItem("base:belt", "Belt2", "Item_Belt"),
            WornItem("base:tshirt", "Tshirt_PoloTINT", "Item_TshirtGeneric", (0.7, 0.7, 0.7, 1.0)),
            WornItem("base:socks", "Socks_Long", "Item_SocksWhite", (0.6, 0.6, 0.6, 1.0)),
            WornItem("base:shoes", "Shoes_Random", "Item_Shoes", base_texture=0),
            legs]


@dataclass
class CharacterSpec:
    forename: str = "Bot"
    surname: str = "Walker"
    female: bool = False
    profession: str = DEFAULT_PROFESSION
    traits: list = field(default_factory=list)
    region: str = DEFAULT_REGION
    slot: int = 0
    hair: str = ""                 # "" = the style seen for that sex
    beard: str = ""                # men only; "" = the style seen
    skin_texture: int = -1         # -1 = the value seen for that sex
    hair_color: tuple = DEFAULT_HAIR_COLOR
    voice: str = ""
    clothes: list = None           # None = default_clothes(female)
    unknown_count: int = 0
    boosts: dict = field(default_factory=dict)   # experience boost map of the description, perk id -> level (the profession's boosts); {} as the stock bot sent

    def resolved(self) -> "CharacterSpec":
        s = CharacterSpec(**{k: getattr(self, k) for k in self.__dataclass_fields__})
        s.hair = self.hair or (HAIR_WOMAN if self.female else HAIR_MAN)
        s.beard = self.beard or BEARD_MAN
        s.skin_texture = self.skin_texture if self.skin_texture >= 0 else (
            SKIN_TEXTURE_WOMAN if self.female else SKIN_TEXTURE_MAN)
        s.voice = self.voice or (VOICE_WOMAN if self.female else VOICE_MAN)
        s.clothes = self.clothes if self.clothes is not None else default_clothes(self.female)
        return s


def _write_item(w: P.Writer, it: WornItem):
    w.utf(it.location); w.utf(it.clothing); w.utf(it.item_type)
    for v in it.tint:
        w.f32(v)
    w.i32(it.base_texture); w.i32(it.texture_choice)
    for v in it.tint:
        w.f32(v)


def _read_item(r: P.Reader) -> WornItem:
    it = WornItem(r.utf(), r.utf(), r.utf(), tuple(r.f32() for _ in range(4)))
    it.base_texture, it.texture_choice = r.i32(), r.i32()
    for _ in range(4):
        r.f32()
    return it


def build_request(spec: CharacterSpec) -> bytes:
    """The body of packet 5 (client to server) for a new character."""
    s = spec.resolved()
    w = P.Writer()
    w.u8(s.slot); w.utf(s.region)
    w.i32(1); w.utf(s.forename); w.utf(s.surname); w.utf(MODEL_WOMAN if s.female else MODEL_MAN)
    w.i32(1 if s.female else 0); w.utf(s.profession)
    w.i32(0); w.i32(len(s.boosts))
    for perk, level in s.boosts.items():
        w.utf(perk); w.i32(level)
    w.utf(s.voice); w.bytes(bytes(4)); w.i32(s.unknown_count)
    w.u16(len(s.clothes))
    for it in s.clothes:
        _write_item(w, it)
    w.bytes(HEAD_WOMAN if s.female else HEAD_MAN)
    w.i32(NO_VALUE); w.u8(s.skin_texture); w.u8(0xFF)
    if not s.female:
        w.utf(s.beard)
    w.utf(s.hair)
    for _ in range(BYTE_TABLE_COUNT):
        w.u8(BYTE_TABLE_ENTRIES); w.bytes(bytes(BYTE_TABLE_ENTRIES))
    w.bytes(VISUAL_MARK)
    w.bytes(bytes(s.hair_color)); w.bytes(bytes(s.hair_color))
    w.i16(len(s.traits))
    for t in s.traits:
        w.utf(t)
    return bytes(w.b)


def parse_request(body: bytes) -> CharacterSpec:
    """Read a request written by `build_request` or by the stock client (raises on a layout it does not know)."""
    r = P.Reader(body)
    s = CharacterSpec(slot=r.u8(), region=r.utf())
    r.i32()
    s.forename, s.surname, model = r.utf(), r.utf(), r.utf()
    s.female = bool(r.i32())
    if (model == MODEL_WOMAN) != s.female:
        raise ValueError(f"body model {model!r} does not match the female flag")
    s.profession = r.utf()
    if r.i32():
        raise ValueError("description extras are not supported")
    s.boosts = {}
    for _ in range(r.i32()):
        perk = r.utf()
        s.boosts[perk] = r.i32()
    s.voice = r.utf()
    r.raw(4)
    s.unknown_count = r.i32()
    s.clothes = [_read_item(r) for _ in range(r.u16())]
    head = bytes.fromhex(r.raw(4))
    if head not in (HEAD_WOMAN, HEAD_MAN):
        raise ValueError("unknown visual head " + head.hex())
    r.i32()
    s.skin_texture = r.u8()
    r.u8()
    if not s.female:
        s.beard = r.utf()
    s.hair = r.utf()
    for _ in range(BYTE_TABLE_COUNT):
        if r.u8() != BYTE_TABLE_ENTRIES:
            raise ValueError("unexpected table size")
        r.raw(BYTE_TABLE_ENTRIES)
    r.raw(4)
    s.hair_color = tuple(bytes.fromhex(r.raw(3)))
    r.raw(3)
    s.traits = [r.utf() for _ in range(r.i16())]
    if r.left:
        raise ValueError(f"{r.left} bytes left over")
    return s


def parse_reply(body: bytes) -> dict:
    """Slot and the position the server chose for the new player (a tile centre: x.5, y.5), from the answer body."""
    if len(body) < REPLY_MIN_BYTES:
        raise ValueError(f"create-player answer of {len(body)} bytes is too short")
    x, y, z = struct.unpack_from(">fff", body, REPLY_POSITION_OFFSET)
    return {"slot": body[0], "x": x, "y": y, "z": z, "bytes": len(body)}


if __name__ == "__main__":
    demo = build_request(CharacterSpec(forename="Ada", surname="Test", female=True, traits=["Brave"]))
    print(len(demo), "bytes;", parse_request(demo))
