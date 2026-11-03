#!/usr/bin/env python3
"""Shared session model for the packet tools: turn captured datagrams into datagram records and packet events.

Used by inspect.py (timeline, summary, live), sessiondiff.py (compare two captures) and replay.py (client side of a
capture). Standard library only; decoding comes from wire.py and packets.py, names from spec/protocol/packet-ids.tsv.

  Decoder.feed(row) -> (DatagramRecord, [PacketEvent])   one capture row in, what it and its reassembled packets mean
  read_capture(path) -> list of rows                       datagrams.jsonl of a capture directory (or the file itself)
  load_labels() -> {type id: label}                        from the packet id table
  split_sessions(events) -> {client: [events]}             one entry per client address, in order of first appearance

A capture row is the proxy's JSON line: {"seq","ts","mono","dir","client","len","hex"}. A "session" is all traffic of
one client address (one connection).
"""
from __future__ import annotations

import json
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Iterable, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packets as P  # noqa: E402
import wire as W  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PACKET_IDS_TSV = ROOT / "spec" / "protocol" / "packet-ids.tsv"

OFFLINE_NAMES = {0x01: "unconnected ping", 0x02: "unconnected ping open", 0x05: "open request 1", 0x06: "open reply 1",
                 0x07: "open request 2", 0x08: "open reply 2", 0x19: "incompatible protocol", 0x1C: "unconnected pong"}
INTERNAL_NAMES = {0x00: "connected ping", 0x03: "connected pong", 0x09: "connection request",
                  0x10: "connection accepted", 0x13: "new incoming connection", 0x14: "no free connections",
                  0x15: "disconnect notification"}
RELIABILITY_NAMES = {0: "unreliable", 1: "unreliable sequenced", 2: "reliable", 3: "reliable ordered",
                     4: "reliable sequenced", 5: "unreliable+receipt", 6: "reliable+receipt",
                     7: "reliable ordered+receipt"}

KIND_OFFLINE, KIND_INTERNAL, KIND_GAME = "offline", "internal", "game"


def load_labels(path: Path = PACKET_IDS_TSV) -> dict:
    """Packet type id -> label from the spec's id table; empty when the table is absent."""
    labels: dict = {}
    try:
        lines = Path(path).read_text().splitlines()
    except OSError:
        return labels
    for line in lines[1:]:
        cols = line.split("\t")
        if len(cols) >= 2 and cols[0].isdigit():
            labels[int(cols[0])] = cols[1]
    return labels


LABELS = load_labels()


def label_of(type_id: int) -> str:
    return LABELS.get(type_id, f"type {type_id}")


def read_capture(path) -> list:
    return W.load_capture(path)


@dataclass
class DatagramRecord:
    """One UDP datagram: what it is, without looking inside the packets it carries."""
    seq: int
    t: float
    dir: str
    client: str
    length: int
    kind: str                  # 'offline', 'ack', 'nak', 'data' or 'bad'
    summary: str               # one line: number and frame list, record ranges, or message name
    number: Optional[int] = None


@dataclass
class PacketEvent:
    """One whole message (a game packet, a connection-level message or an offline message), in capture order."""
    seq: int                   # capture row whose datagram completed the message
    t: float                   # seconds since the capture started
    t_first: float             # time of the first piece (equals t unless the message was split)
    dir: str
    client: str
    kind: str                  # KIND_OFFLINE, KIND_INTERNAL or KIND_GAME
    label: str
    type_id: Optional[int] = None        # game packets only
    internal_id: Optional[int] = None    # offline and connection messages: the first byte
    reliability: Optional[int] = None
    channel: Optional[int] = None
    pieces: int = 1
    body: bytes = b""                    # game packet body (after the 3-byte envelope), or the message bytes
    decoded: Optional[dict] = None
    status: str = "none"                 # full / partial / none / error for game packets
    datagram_seq: int = 0

    @property
    def key(self) -> tuple:
        """What sequence comparison uses: direction plus the type (game id, or the message name)."""
        if self.kind == KIND_GAME:
            return (self.dir, self.type_id)
        return (self.dir, self.label)


@dataclass
class Decoder:
    """Incremental decoder: feed capture rows in order and get events back. Works on live and recorded input."""
    t0: Optional[float] = None
    _reasm: W.Reassembler = field(default_factory=W.Reassembler)
    _first_piece: dict = field(default_factory=dict)

    def feed(self, row: dict) -> tuple:
        if self.t0 is None:
            self.t0 = row["mono"]
        t = round(row["mono"] - self.t0, 6)
        data = bytes.fromhex(row["hex"])
        base = dict(seq=row["seq"], t=t, dir=row["dir"], client=row.get("client", ""))
        try:
            x = W.decode_datagram(data)
        except Exception as e:  # noqa: BLE001
            return DatagramRecord(length=len(data), kind="bad", summary=f"undecodable: {e}", **base), []
        if isinstance(x, W.OfflineMessage):
            name = OFFLINE_NAMES.get(x.id, f"offline {x.id:#04x}")
            ev = PacketEvent(t_first=t, kind=KIND_OFFLINE, label=name, internal_id=x.id, body=x.body,
                             decoded=_offline_fields(x), status="full", datagram_seq=row["seq"], **base)
            return DatagramRecord(length=len(data), kind="offline", summary=name, **base), [ev]
        if isinstance(x, W.AckDatagram):
            kind = "ack" if x.header & W.FLAG_ACK else "nak"
            ranges = ",".join(str(r.first) if r.first == r.last else f"{r.first}-{r.last}" for r in x.records)
            return DatagramRecord(length=len(data), kind=kind, summary=ranges, **base), []
        events, parts = [], []
        for f in x.frames:
            parts.append(_frame_text(f))
            key = row["dir"] + "|" + row.get("client", "")
            if f.split:
                self._first_piece.setdefault((key, f.split[1]), t)
            whole = self._reasm.push(key, f)
            if whole is None:
                continue
            first = self._first_piece.pop((key, f.split[1]), t) if f.split else t
            events.append(self._event(f, whole, first, base, row["seq"]))
        rec = DatagramRecord(length=len(data), kind="data", number=x.number,
                             summary=f"#{x.number} " + " + ".join(parts), **base)
        return rec, events

    def _event(self, f: W.Frame, whole: bytes, first: float, base: dict, dseq: int) -> PacketEvent:
        pieces = f.split[0] if f.split else 1
        common = dict(t_first=first, reliability=f.reliability, channel=f.order_channel, pieces=pieces,
                      datagram_seq=dseq, **base)
        if whole[0] == W.GAME_PACKET and len(whole) >= P.ENVELOPE_BYTES:
            type_id, body = P.split_envelope(whole)
            dec, status = P.decode_body(base["dir"], type_id, body)
            return PacketEvent(kind=KIND_GAME, label=label_of(type_id), type_id=type_id, body=body, decoded=dec,
                               status=status, **common)
        name = INTERNAL_NAMES.get(whole[0], f"message {whole[0]:#04x}")
        try:
            dec = W.decode_internal(whole)
            status = "full"
        except Exception:  # noqa: BLE001
            dec, status = None, "none"
        return PacketEvent(kind=KIND_INTERNAL, label=name, internal_id=whole[0], body=whole, decoded=dec,
                           status=status, **common)


def _frame_text(f: W.Frame) -> str:
    text = f"r{f.reliability}"
    if f.order_channel is not None:
        text += f"/ch{f.order_channel}"
    if f.split:
        text += f" split {f.split[2] + 1}/{f.split[0]}"
    return text + f" {len(f.payload)}B"


def _offline_fields(m: W.OfflineMessage) -> Optional[dict]:
    try:
        return W.offline_fields(m) or None
    except Exception:  # noqa: BLE001
        return None


def decode_capture(rows: Iterable[dict]) -> tuple:
    """Decode a whole capture: (datagram records, packet events), each in capture order."""
    dec, records, events = Decoder(), [], []
    for row in rows:
        rec, evs = dec.feed(row)
        records.append(rec)
        events.extend(evs)
    return records, events


def split_sessions(events: Iterable[PacketEvent]) -> dict:
    """Group events by client address; the dict keeps the order in which the clients first appeared."""
    out: dict = {}
    for ev in events:
        out.setdefault(ev.client, []).append(ev)
    return out


def event_json(ev: PacketEvent) -> dict:
    """A plain-JSON view of an event (used by --json output and by tests)."""
    d = {"seq": ev.seq, "t": ev.t, "dir": ev.dir, "client": ev.client, "kind": ev.kind, "label": ev.label,
         "type": ev.type_id, "reliability": ev.reliability, "channel": ev.channel, "pieces": ev.pieces,
         "bytes": len(ev.body), "status": ev.status, "fields": ev.decoded}
    if ev.decoded is None and ev.body:
        d["hex"] = ev.body[:64].hex()
    return d
