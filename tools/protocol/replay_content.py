#!/usr/bin/env python3
"""Prepare the REPLAY CONTENT of the stub server (`pz-net`, module `replay_content`) from recorded stock sessions.

The stub server of step 7.2 has no world and no simulation. The large payloads a vanilla client needs (the connection
details download, the spawn region tables, the saved player, the world state sent on entry, the map chunks) are taken
from captures of the stock server (class B data, never committed) and played back byte for byte. This tool reads those
captures and writes one blob plus a manifest that the Rust loader reads:

  python3 tools/protocol/replay_content.py CAPTURE_DIR [CAPTURE_DIR ...] [--out .local/golden/net_replay]

The first capture must be a stock-client session (`cap12`): it supplies every single-instance item. Further captures only
add chunks and chunk object states for coordinates the first one lacks. Output (in --out):

  content.bin     all bodies, back to back
  manifest.tsv    kind TAB a TAB b TAB offset TAB length   (one body per line)

Kinds (a, b): region (index, 0), data_set (set, 0), reply (name, 0), iso_region (sequence, 0), entry (sequence, type id),
periodic (sequence, type id), chunk (x, y), chunk_state (x, y).
Standard library only.
"""
from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import session as S  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OUT = ROOT / ".local" / "golden" / "net_replay"

TYPE_REGION, TYPE_DOWNLOAD, TYPE_PROFILE = 117, 43, 4
TYPE_CHUNK_DATA, TYPE_CHUNK_LIST, TYPE_CHUNK_STATE = 40, 41, 215
TYPE_ISO_REGION = 193
TYPE_RADIO_DATA, TYPE_FISHING_DATA = 294, 218
TYPE_CREATE_PLAYER, TYPE_PLAYER_CONNECTED, TYPE_PLAYER_CONNECT = 5, 7, 6
DOWNLOAD_FULL, DOWNLOAD_PART = 2, 3
# Types sent once at entry (first occurrence), and those that repeat (all occurrences), in the recorded order.
ENTRY_ONCE = (39, 187, 269, 188, 7, 222, 75, 192, 110)
ENTRY_ALL = (270, 275, 277)
ENTRY_WINDOW_S = 0.1
# Types sent over and over by the stock server once the player is in; the first body of each is replayed.
PERIODIC_TYPES = (169, 170, 171, 167, 168, 172, 106, 45, 191)
PERIODIC_AFTER_ENTRY_S = 0.05


def first_client_events(path: Path) -> list:
    _, events = S.decode_capture(S.read_capture(path))
    sessions = S.split_sessions(events)
    return next(iter(sessions.values()))


def game(events, direction, type_id):
    return [e for e in events if e.kind == S.KIND_GAME and e.dir == direction and e.type_id == type_id]


def assemble_data_sets(events) -> dict:
    sets: dict = {}
    for e in game(events, "s2c", TYPE_DOWNLOAD):
        kind, data_set = e.body[0], e.body[1]
        if kind == DOWNLOAD_FULL:
            sets[data_set] = e.body[2:]
        elif kind == DOWNLOAD_PART:
            total, offset, length = struct.unpack(">iii", e.body[2:14])
            buf = sets.setdefault(data_set, bytearray(total))
            buf[offset:offset + length] = e.body[14:14 + length]
    return {k: bytes(v) for k, v in sets.items()}


def chunk_streams(events) -> dict:
    """(x, y) -> compressed chunk stream, joining the pieces of each request."""
    requests: dict = {}
    for e in game(events, "c2s", TYPE_CHUNK_LIST):
        count = struct.unpack(">i", e.body[:4])[0]
        for i in range(count):
            number, x, y, _crc = struct.unpack(">iiiq", e.body[4 + 20 * i:24 + 20 * i])
            requests[number] = (x, y)
    streams: dict = {}
    for e in game(events, "s2c", TYPE_CHUNK_DATA):
        number, _pieces, _index, total, offset, length = struct.unpack(">6i", e.body[:24])
        buf = streams.setdefault(number, bytearray(total))
        buf[offset:offset + length] = e.body[24:24 + length]
    return {requests[n]: bytes(b) for n, b in streams.items() if n in requests}


def chunk_states(events) -> dict:
    states: dict = {}
    for e in game(events, "s2c", TYPE_CHUNK_STATE):
        x, y = struct.unpack(">hh", e.body[:4])
        states.setdefault((x, y), []).append(e.body)
    return states


class Blob:
    def __init__(self):
        self.data = bytearray()
        self.rows: list = []

    def add(self, kind: str, a, b, body: bytes):
        self.rows.append((kind, a, b, len(self.data), len(body)))
        self.data += body


def add_single_instance_items(blob: Blob, events) -> None:
    for e in game(events, "s2c", TYPE_REGION):
        index = struct.unpack(">i", e.body[:4])[0]
        blob.add("region", index, 0, e.body)
    for data_set, data in sorted(assemble_data_sets(events).items()):
        blob.add("data_set", data_set, 0, data)
    for name, type_id in (("radio_data", TYPE_RADIO_DATA), ("fishing_data", TYPE_FISHING_DATA),
                          ("create_player", TYPE_CREATE_PLAYER)):
        blob.add("reply", name, 0, game(events, "s2c", type_id)[0].body)
    for n, e in enumerate(game(events, "s2c", TYPE_ISO_REGION)):
        blob.add("iso_region", n, 0, e.body)


def add_entry_burst(blob: Blob, events) -> None:
    connect_t = game(events, "c2s", TYPE_PLAYER_CONNECT)[0].t
    window = [e for e in events if e.kind == S.KIND_GAME and e.dir == "s2c"
              and connect_t <= e.t <= connect_t + ENTRY_WINDOW_S]
    seen = set()
    sequence = 0
    for e in window:
        once = e.type_id in ENTRY_ONCE and e.type_id not in seen
        if once or e.type_id in ENTRY_ALL:
            seen.add(e.type_id)
            blob.add("entry", sequence, e.type_id, e.body)
            sequence += 1
    entered_t = connect_t + PERIODIC_AFTER_ENTRY_S
    for sequence, type_id in enumerate(PERIODIC_TYPES):
        later = [e for e in game(events, "s2c", type_id) if e.t >= entered_t or type_id == 106]
        if later:
            blob.add("periodic", sequence, type_id, later[0].body)


def prepare(captures: list, out: Path) -> dict:
    blob = Blob()
    first = first_client_events(captures[0])
    add_single_instance_items(blob, first)
    add_entry_burst(blob, first)
    chunks: dict = {}
    states: dict = {}
    for path in captures:
        events = first if path == captures[0] else first_client_events(path)
        for key, stream in chunk_streams(events).items():
            chunks.setdefault(key, stream)
        for key, bodies in chunk_states(events).items():
            states.setdefault(key, bodies)
    for (x, y), stream in sorted(chunks.items()):
        blob.add("chunk", x, y, stream)
    for (x, y), bodies in sorted(states.items()):
        for body in bodies:
            blob.add("chunk_state", x, y, body)
    out.mkdir(parents=True, exist_ok=True)
    (out / "content.bin").write_bytes(bytes(blob.data))
    lines = [f"{kind}\t{a}\t{b}\t{offset}\t{length}" for kind, a, b, offset, length in blob.rows]
    (out / "manifest.tsv").write_text("\n".join(lines) + "\n")
    return {"rows": len(blob.rows), "bytes": len(blob.data), "chunks": len(chunks), "chunk_states": len(states)}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("captures", nargs="+", type=Path)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = parser.parse_args()
    summary = prepare(args.captures, args.out)
    print(f"wrote {args.out}: {summary}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
