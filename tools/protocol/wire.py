#!/usr/bin/env python3
"""RakNet protocol 6 wire layer: decode and re-encode datagrams of a proxy capture. Standard library only.

Layouts are the public RakNet ones (see spec/protocol/raknet-transport.md for the citations). Everything decoded here
re-encodes to the same bytes; `python3 tools/protocol/roundtrip.py` checks that for a whole capture.

  Datagram      = offline message | ACK | NAK | data datagram
  data datagram = flags byte (0x80 | 0x08 | 0x04 ...), 24-bit little-endian number, frames
  frame         = flags (reliability << 5 | split << 4), bit length (u16 BE), [reliable index u24 LE],
                  [sequence index u24 LE], [ordered index u24 LE, channel u8], [split: count u32 BE, id u16 BE,
                  index u32 BE], payload
"""
from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import Iterator, Optional

OFFLINE_MAGIC = bytes.fromhex("00ffff00fefefefefdfdfdfd12345678")

UNCONNECTED_PING = 0x01
UNCONNECTED_PING_OPEN = 0x02
OPEN_REQUEST_1 = 0x05
OPEN_REPLY_1 = 0x06
OPEN_REQUEST_2 = 0x07
OPEN_REPLY_2 = 0x08
INCOMPATIBLE_PROTOCOL = 0x19
UNCONNECTED_PONG = 0x1C
OFFLINE_IDS = {UNCONNECTED_PING, UNCONNECTED_PING_OPEN, OPEN_REQUEST_1, OPEN_REPLY_1, OPEN_REQUEST_2, OPEN_REPLY_2,
               INCOMPATIBLE_PROTOCOL, UNCONNECTED_PONG}

CONNECTED_PING = 0x00
CONNECTED_PONG = 0x03
CONNECTION_REQUEST = 0x09
CONNECTION_ACCEPTED = 0x10
NEW_INCOMING_CONNECTION = 0x13
NO_FREE_CONNECTIONS = 0x14
DISCONNECT_NOTIFICATION = 0x15
GAME_PACKET = 0x86

UNRELIABLE, UNRELIABLE_SEQUENCED, RELIABLE, RELIABLE_ORDERED, RELIABLE_SEQUENCED = 0, 1, 2, 3, 4
UNRELIABLE_RECEIPT, RELIABLE_RECEIPT, RELIABLE_ORDERED_RECEIPT = 5, 6, 7
HAS_RELIABLE_INDEX = (RELIABLE, RELIABLE_ORDERED, RELIABLE_SEQUENCED, RELIABLE_RECEIPT, RELIABLE_ORDERED_RECEIPT)
HAS_SEQUENCE_INDEX = (UNRELIABLE_SEQUENCED, RELIABLE_SEQUENCED)
HAS_ORDER_INDEX = (UNRELIABLE_SEQUENCED, RELIABLE_ORDERED, RELIABLE_SEQUENCED, RELIABLE_ORDERED_RECEIPT)

FLAG_VALID = 0x80
FLAG_ACK = 0x40
FLAG_NAK = 0x20


@dataclass
class Frame:
    reliability: int
    payload: bytes
    reliable_index: Optional[int] = None
    sequence_index: Optional[int] = None
    order_index: Optional[int] = None
    order_channel: Optional[int] = None
    split: Optional[tuple] = None  # (count, id, index)
    reserved_flag_bits: int = 0    # low four bits of the flags byte, kept for exact re-encoding


@dataclass
class DataDatagram:
    header: int
    number: int
    frames: list = field(default_factory=list)


@dataclass
class AckRecord:
    first: int
    last: int  # equal to first for a single record


@dataclass
class AckDatagram:
    header: int        # 0xC0 for an acknowledgement, 0xA0 for a negative one
    records: list = field(default_factory=list)


@dataclass
class OfflineMessage:
    id: int
    body: bytes        # everything after the id byte, kept raw (offline messages are decoded in `offline_fields`)


def _u24(b, pos):
    return int.from_bytes(b[pos:pos + 3], "little")


def decode_frames(d: bytes, pos: int = 4) -> list:
    frames = []
    while pos < len(d):
        if pos + 3 > len(d):
            raise ValueError("truncated frame header")
        flags = d[pos]
        rel = flags >> 5
        is_split = bool(flags & 0x10)
        bits = int.from_bytes(d[pos + 1:pos + 3], "big")
        nbytes = (bits + 7) // 8
        pos += 3
        f = Frame(rel, b"", reserved_flag_bits=flags & 0x0F)
        if rel in HAS_RELIABLE_INDEX:
            f.reliable_index, pos = _u24(d, pos), pos + 3
        if rel in HAS_SEQUENCE_INDEX:
            f.sequence_index, pos = _u24(d, pos), pos + 3
        if rel in HAS_ORDER_INDEX:
            f.order_index, f.order_channel, pos = _u24(d, pos), d[pos + 3], pos + 4
        if is_split:
            f.split = (int.from_bytes(d[pos:pos + 4], "big"), int.from_bytes(d[pos + 4:pos + 6], "big"),
                       int.from_bytes(d[pos + 6:pos + 10], "big"))
            pos += 10
        f.payload = bytes(d[pos:pos + nbytes])
        if len(f.payload) != nbytes:
            raise ValueError("truncated frame payload")
        pos += nbytes
        frames.append(f)
    return frames


def encode_frame(f: Frame) -> bytes:
    flags = (f.reliability << 5) | (0x10 if f.split else 0) | f.reserved_flag_bits
    out = bytearray([flags]) + (len(f.payload) * 8).to_bytes(2, "big")
    if f.reliability in HAS_RELIABLE_INDEX:
        out += f.reliable_index.to_bytes(3, "little")
    if f.reliability in HAS_SEQUENCE_INDEX:
        out += f.sequence_index.to_bytes(3, "little")
    if f.reliability in HAS_ORDER_INDEX:
        out += f.order_index.to_bytes(3, "little") + bytes([f.order_channel])
    if f.split:
        out += f.split[0].to_bytes(4, "big") + f.split[1].to_bytes(2, "big") + f.split[2].to_bytes(4, "big")
    return bytes(out) + f.payload


def decode_ack(d: bytes) -> AckDatagram:
    count = int.from_bytes(d[1:3], "big")
    pos, records = 3, []
    for _ in range(count):
        single = d[pos]
        pos += 1
        first = _u24(d, pos)
        pos += 3
        if single:
            records.append(AckRecord(first, first))
        else:
            records.append(AckRecord(first, _u24(d, pos)))
            pos += 3
    if pos != len(d):
        raise ValueError("trailing bytes after acknowledgement records")
    return AckDatagram(d[0], records)


def encode_ack(a: AckDatagram) -> bytes:
    out = bytearray([a.header]) + len(a.records).to_bytes(2, "big")
    for r in a.records:
        if r.first == r.last:
            out += b"\x01" + r.first.to_bytes(3, "little")
        else:
            out += b"\x00" + r.first.to_bytes(3, "little") + r.last.to_bytes(3, "little")
    return bytes(out)


def decode_datagram(d: bytes):
    b = d[0]
    if b in OFFLINE_IDS:
        return OfflineMessage(b, bytes(d[1:]))
    if b & FLAG_VALID and b & FLAG_ACK:
        return decode_ack(d)
    if b & FLAG_VALID and b & FLAG_NAK:
        return decode_ack(d)
    if b & FLAG_VALID:
        return DataDatagram(b, _u24(d, 1), decode_frames(d))
    raise ValueError(f"unknown datagram first byte {b:#04x}")


def encode_datagram(x) -> bytes:
    if isinstance(x, OfflineMessage):
        return bytes([x.id]) + x.body
    if isinstance(x, AckDatagram):
        return encode_ack(x)
    return bytes([x.header]) + x.number.to_bytes(3, "little") + b"".join(encode_frame(f) for f in x.frames)


def encode_address(host: str, port: int) -> bytes:
    """Version-4 address as it travels in handshake messages: 0x04, four inverted address bytes, port u16 BE."""
    return b"\x04" + bytes(255 - int(p) for p in host.split(".")) + port.to_bytes(2, "big")


def decode_address(b: bytes, pos: int):
    if b[pos] != 4:
        raise ValueError("only version-4 addresses are used")
    host = ".".join(str(255 - x) for x in b[pos + 1:pos + 5])
    return (host, int.from_bytes(b[pos + 5:pos + 7], "big")), pos + 7


def offline_fields(m: OfflineMessage) -> dict:
    """Named fields of the offline messages seen in a session (open requests and replies)."""
    b, out = m.body, {}
    if m.id in (UNCONNECTED_PING, UNCONNECTED_PING_OPEN):
        out = {"time": int.from_bytes(b[:8], "big"), "guid": int.from_bytes(b[24:32], "big")}
    elif m.id == OPEN_REQUEST_1:
        out = {"protocol": b[16], "mtu_from_length": len(b) + 1 + 28}
    elif m.id == OPEN_REPLY_1:
        out = {"server_guid": int.from_bytes(b[16:24], "big"), "security": b[24], "mtu": int.from_bytes(b[25:27], "big")}
    elif m.id == OPEN_REQUEST_2:
        addr, p = decode_address(b, 16)
        out = {"server_address": addr, "mtu": int.from_bytes(b[p:p + 2], "big"),
               "client_guid": int.from_bytes(b[p + 2:p + 10], "big")}
    elif m.id == OPEN_REPLY_2:
        addr, p = decode_address(b, 24)
        out = {"server_guid": int.from_bytes(b[16:24], "big"), "client_address": addr,
               "mtu": int.from_bytes(b[p:p + 2], "big"), "security": b[p + 2]}
    return out


class Reassembler:
    """Collects the pieces of split packets per direction; a whole packet comes out when the last piece arrives."""

    def __init__(self):
        self.pending = {}

    def push(self, direction: str, f: Frame):
        if not f.split:
            return f.payload
        count, sid, index = f.split
        parts = self.pending.setdefault((direction, sid), {})
        parts[index] = f.payload
        if len(parts) < count:
            return None
        del self.pending[(direction, sid)]
        return b"".join(parts[i] for i in sorted(parts))


def load_capture(path) -> list:
    p = Path(path)
    if p.is_dir():
        p = p / "datagrams.jsonl"
    return [json.loads(line) for line in p.read_text().splitlines() if line.strip()]


def packets(rows) -> Iterator[tuple]:
    """Yield (row, frame, whole payload or None) for every frame of every data datagram, in capture order."""
    re_ = Reassembler()
    for r in rows:
        d = bytes.fromhex(r["hex"])
        x = decode_datagram(d)
        if isinstance(x, DataDatagram):
            for f in x.frames:
                yield r, f, re_.push(r["dir"] + "|" + r.get("client", ""), f)


# ---------------------------------------------------------------- connected-state messages (inside frames)

ADDRESS_BYTES = 7
INTERNAL_ADDRESS_COUNT = 10


def decode_internal(p: bytes) -> dict:
    """Decode a RakNet connection-level message (first byte below 0x86) carried in a frame."""
    i = p[0]
    if i == CONNECTED_PING:
        return {"id": i, "time": int.from_bytes(p[1:9], "big")}
    if i == CONNECTED_PONG:
        return {"id": i, "ping_time": int.from_bytes(p[1:9], "big"), "pong_time": int.from_bytes(p[9:17], "big")}
    if i == CONNECTION_REQUEST:
        return {"id": i, "guid": int.from_bytes(p[1:9], "big"), "time": int.from_bytes(p[9:17], "big"), "security": p[17]}
    if i in (CONNECTION_ACCEPTED, NEW_INCOMING_CONNECTION):
        pos = 1
        server, pos = decode_address(p, pos)
        d = {"id": i, "server_address": server}
        if i == CONNECTION_ACCEPTED:
            d["system_index"] = int.from_bytes(p[pos:pos + 2], "big")
            pos += 2
        d["internal_addresses"] = []
        for _ in range(INTERNAL_ADDRESS_COUNT):
            a, pos = decode_address(p, pos)
            d["internal_addresses"].append(a)
        d["time_a"] = int.from_bytes(p[pos:pos + 8], "big")
        d["time_b"] = int.from_bytes(p[pos + 8:pos + 16], "big")
        return d
    if i in (DISCONNECT_NOTIFICATION, NO_FREE_CONNECTIONS):
        return {"id": i}
    raise ValueError(f"unknown connection message {i:#04x}")


def encode_internal(d: dict) -> bytes:
    i = d["id"]
    if i == CONNECTED_PING:
        return bytes([i]) + d["time"].to_bytes(8, "big")
    if i == CONNECTED_PONG:
        return bytes([i]) + d["ping_time"].to_bytes(8, "big") + d["pong_time"].to_bytes(8, "big")
    if i == CONNECTION_REQUEST:
        return bytes([i]) + d["guid"].to_bytes(8, "big") + d["time"].to_bytes(8, "big") + bytes([d["security"]])
    if i in (CONNECTION_ACCEPTED, NEW_INCOMING_CONNECTION):
        out = bytes([i]) + encode_address(*d["server_address"])
        if i == CONNECTION_ACCEPTED:
            out += d["system_index"].to_bytes(2, "big")
        out += b"".join(encode_address(*a) for a in d["internal_addresses"])
        return out + d["time_a"].to_bytes(8, "big") + d["time_b"].to_bytes(8, "big")
    return bytes([i])
