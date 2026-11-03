#!/usr/bin/env python3
"""Replay the client side of a capture against a server and record the server's replies as a new capture.

  python3 tools/protocol/replay.py .local/captures/cap12 --target 127.0.0.1:16615 --out .local/captures/replay-cap12
  python3 tools/protocol/replay.py .local/captures/probe-login --target 127.0.0.1:16615 --out .local/captures/replay-probe
  python3 tools/protocol/sessiondiff.py .local/captures/cap12 .local/captures/replay-cap12      # compare the two

What is replayed: for every client address in the capture (one connection each) a fresh connection is made (RakNet open
requests, connection request, new incoming connection, with new GUIDs, ports, datagram numbers and reliable indexes), then
every game packet the client sent is sent again, byte for byte, with the recorded reliability and ordering channel and
the recorded timing (gaps longer than --max-gap are shortened, --speed scales the rest). Connections overlap the way
they did in the capture. The client's connection-level traffic is not copied: pings are answered and sent every five
seconds like a client does, ACKs are generated, a lost datagram is sent again after one second. A recorded disconnect is
replayed; connections still open at the end are closed.

What is recorded: every UDP datagram this tool sends and receives, in the proxy's format (datagrams.jsonl), plus
replay.json (arguments, the mapping from captured to replayed clients, counts). Inspect it with pktinspect.py.

The replay is a script: it does not react to what the server says (the stock client's choices after a download are in the
recorded packets). Against the same server build and a fresh world that reproduces the session; against a different
server, differences show in sessiondiff.py. Standard library only. Never starts a game client.
"""
from __future__ import annotations

import argparse
import json
import os
import select
import socket
import struct
import sys
import time
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from typing import Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packets as P  # noqa: E402
import session as S  # noqa: E402
import wire as W  # noqa: E402

PROTOCOL = 6
MTU = 1492
SPLIT_PIECE_BYTES = 1432          # spec/protocol/raknet-transport.md T8.1
PING_EVERY_S = 5.0
RESEND_AFTER_S = 1.0
MAX_RESENDS = 5
HANDSHAKE_WAIT_S = 3.0
POLL_S = 0.02
DEFAULT_MAX_GAP_S = 5.0
DEFAULT_TAIL_S = 5.0
DEFAULT_TIMEOUT_S = 540.0
DATAGRAM_HEADER = 0x84
NUMBER_MASK = 0xFFFFFF


class Recorder:
    """Writes every datagram in the proxy's format so the result is an ordinary capture."""

    def __init__(self, out_dir: Path):
        out_dir.mkdir(parents=True, exist_ok=True)
        self.t0 = time.monotonic()
        self.wall0 = time.time()
        self.seq = 0
        self.totals = {"c2s": [0, 0], "s2c": [0, 0]}
        self.file = open(out_dir / "datagrams.jsonl", "w", buffering=1)

    def add(self, direction: str, client: str, data: bytes):
        self.seq += 1
        self.totals[direction][0] += 1
        self.totals[direction][1] += len(data)
        now = time.monotonic() - self.t0
        self.file.write(json.dumps({"seq": self.seq, "ts": round(self.wall0 + now, 6), "mono": round(now, 6),
                                    "dir": direction, "client": client, "len": len(data), "hex": data.hex()},
                                   separators=(",", ":")) + "\n")

    def close(self):
        self.file.close()


@dataclass
class Action:
    """One thing a session does at a replay time: open the connection, send a message, or close."""
    at: float
    session: int
    kind: str                          # 'open', 'send' or 'close'
    payload: bytes = b""
    reliability: int = W.RELIABLE_ORDERED
    channel: int = 0
    label: str = ""


@dataclass
class Link:
    """One replayed connection: its socket, transport counters and what has been received."""
    index: int
    captured_client: str
    target: tuple
    recorder: Recorder
    started: float = field(default_factory=time.monotonic)
    sock: Optional[socket.socket] = None
    guid: int = 0
    next_number: int = 0
    next_reliable: int = 0
    next_split_id: int = 0
    order_index: dict = field(default_factory=dict)
    unacked: dict = field(default_factory=dict)      # datagram number -> [bytes, last sent, tries]
    to_ack: list = field(default_factory=list)
    reasm: W.Reassembler = field(default_factory=W.Reassembler)
    accepted: bool = False
    closed: bool = False
    next_ping: float = 0.0
    sent: Counter = field(default_factory=Counter)
    received: Counter = field(default_factory=Counter)
    resends: int = 0
    address: str = ""

    def open_socket(self):
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.bind(("127.0.0.1", 0))
        self.address = "127.0.0.1:%d" % self.sock.getsockname()[1]
        self.guid = struct.unpack(">Q", os.urandom(8))[0] >> 1

    # ---- raw datagrams
    def transmit(self, data: bytes):
        self.sock.sendto(data, self.target)
        self.recorder.add("c2s", self.address, data)

    def receive(self, timeout: float) -> Optional[bytes]:
        ready, _, _ = select.select([self.sock], [], [], timeout)
        if not ready:
            return None
        data, _ = self.sock.recvfrom(65535)
        self.recorder.add("s2c", self.address, data)
        return data

    def clock_ms(self) -> int:
        return int((time.monotonic() - self.started) * 1000)

    # ---- connection set-up
    def handshake(self):
        self.open_socket()
        self.transmit(bytes([W.OPEN_REQUEST_1]) + W.OFFLINE_MAGIC + bytes([PROTOCOL]) + b"\0" * (MTU - 28 - 18))
        self.expect_offline(W.OPEN_REPLY_1)
        self.transmit(bytes([W.OPEN_REQUEST_2]) + W.OFFLINE_MAGIC + W.encode_address(*self.target)
                      + MTU.to_bytes(2, "big") + self.guid.to_bytes(8, "big"))
        self.expect_offline(W.OPEN_REPLY_2)
        request = W.encode_internal({"id": W.CONNECTION_REQUEST, "guid": self.guid, "time": self.clock_ms(),
                                     "security": 0})
        self.send_message(request, W.RELIABLE, None)
        deadline = time.monotonic() + HANDSHAKE_WAIT_S
        while not self.accepted and time.monotonic() < deadline:
            self.pump(0.05)
        if not self.accepted:
            raise RuntimeError(f"session {self.index}: the server did not accept the connection")
        local = [("127.0.0.1", 0)] * W.INTERNAL_ADDRESS_COUNT
        done = W.encode_internal({"id": W.NEW_INCOMING_CONNECTION, "server_address": self.target,
                                  "internal_addresses": local, "time_a": 0, "time_b": self.clock_ms()})
        self.send_message(done, W.RELIABLE_ORDERED, 0)
        self.next_ping = time.monotonic() + PING_EVERY_S

    def expect_offline(self, message_id: int):
        deadline = time.monotonic() + HANDSHAKE_WAIT_S
        while time.monotonic() < deadline:
            data = self.receive(0.1)
            if data and data[0] == message_id:
                return
        raise RuntimeError(f"session {self.index}: no offline message {message_id:#04x} from the server")

    # ---- sending
    def send_message(self, payload: bytes, reliability: int, channel: Optional[int]):
        """Send one message, splitting it into pieces when it does not fit one datagram."""
        if len(payload) <= SPLIT_PIECE_BYTES:
            self.send_frames([self.frame(payload, reliability, channel)])
            return
        if reliability not in W.HAS_RELIABLE_INDEX:
            reliability = W.RELIABLE
        order = self.take_order_index(reliability, channel)
        pieces = [payload[i:i + SPLIT_PIECE_BYTES] for i in range(0, len(payload), SPLIT_PIECE_BYTES)]
        split_id, self.next_split_id = self.next_split_id, (self.next_split_id + 1) & 0xFFFF
        for index, piece in enumerate(pieces):
            f = self.frame(piece, reliability, channel, order)
            f.split = (len(pieces), split_id, index)
            self.send_frames([f])

    def take_order_index(self, reliability: int, channel: Optional[int]) -> Optional[int]:
        if reliability not in W.HAS_ORDER_INDEX:
            return None
        n = self.order_index.get(channel, 0)
        self.order_index[channel] = n + 1
        return n

    def frame(self, payload: bytes, reliability: int, channel: Optional[int], order: Optional[int] = None) -> W.Frame:
        f = W.Frame(reliability, payload)
        if reliability in W.HAS_RELIABLE_INDEX:
            f.reliable_index, self.next_reliable = self.next_reliable, (self.next_reliable + 1) & NUMBER_MASK
        if reliability in W.HAS_ORDER_INDEX:
            f.order_index = order if order is not None else self.take_order_index(reliability, channel)
            f.order_channel = channel or 0
        if reliability in W.HAS_SEQUENCE_INDEX:
            f.sequence_index = 0
        return f

    def send_frames(self, frames: list):
        number, self.next_number = self.next_number, (self.next_number + 1) & NUMBER_MASK
        data = W.encode_datagram(W.DataDatagram(DATAGRAM_HEADER, number, frames))
        if any(f.reliability in W.HAS_RELIABLE_INDEX for f in frames):
            self.unacked[number] = [data, time.monotonic(), 1]
        self.transmit(data)

    def send_game(self, payload: bytes, reliability: int, channel: int, label: str):
        self.send_message(payload, reliability, channel)
        self.sent[label] += 1

    def close(self):
        if self.closed or self.sock is None:
            return
        self.send_message(bytes([W.DISCONNECT_NOTIFICATION]), W.RELIABLE_ORDERED, 0)
        self.closed = True

    # ---- receiving
    def pump(self, timeout: float):
        data = self.receive(timeout)
        while data is not None:
            self.on_datagram(data)
            data = self.receive(0)
        self.flush_acks()

    def on_datagram(self, data: bytes):
        try:
            x = W.decode_datagram(data)
        except Exception:  # noqa: BLE001
            return
        if isinstance(x, W.AckDatagram):
            self.on_ack(x)
        elif isinstance(x, W.DataDatagram):
            self.to_ack.append(x.number)
            for f in x.frames:
                whole = self.reasm.push("s2c", f)
                if whole is not None:
                    self.on_message(whole)

    def on_ack(self, x: W.AckDatagram):
        numbers = [n for r in x.records for n in range(r.first, r.last + 1)]
        if x.header & W.FLAG_ACK:
            for n in numbers:
                self.unacked.pop(n, None)
        else:
            for n in numbers:
                if n in self.unacked:
                    self.resend(n)

    def on_message(self, whole: bytes):
        if whole[0] == W.GAME_PACKET:
            self.received[S.label_of(int.from_bytes(whole[1:3], "big"))] += 1
            return
        self.received[S.INTERNAL_NAMES.get(whole[0], f"message {whole[0]:#04x}")] += 1
        if whole[0] == W.CONNECTION_ACCEPTED:
            self.accepted = True
        elif whole[0] == W.CONNECTED_PING:
            ping = W.decode_internal(whole)
            pong = W.encode_internal({"id": W.CONNECTED_PONG, "ping_time": ping["time"], "pong_time": self.clock_ms()})
            self.send_message(pong, W.UNRELIABLE, None)
        elif whole[0] == W.DISCONNECT_NOTIFICATION:
            self.closed = True

    def flush_acks(self):
        if not self.to_ack:
            return
        numbers = sorted(set(self.to_ack))
        self.to_ack = []
        records, first = [], numbers[0]
        previous = first
        for n in numbers[1:]:
            if n != previous + 1:
                records.append(W.AckRecord(first, previous))
                first = n
            previous = n
        records.append(W.AckRecord(first, previous))
        self.transmit(W.encode_datagram(W.AckDatagram(0xC0, records)))

    def resend(self, number: int):
        entry = self.unacked[number]
        if entry[2] > MAX_RESENDS:
            del self.unacked[number]
            return
        entry[1], entry[2] = time.monotonic(), entry[2] + 1
        self.resends += 1
        self.transmit(entry[0])

    def housekeeping(self, now: float):
        if self.closed:
            self.unacked.clear()
            return
        for n in [n for n, e in self.unacked.items() if now - e[1] > RESEND_AFTER_S]:
            self.resend(n)
        if not self.closed and self.accepted and now >= self.next_ping:
            ping = W.encode_internal({"id": W.CONNECTED_PING, "time": self.clock_ms()})
            self.send_message(ping, W.UNRELIABLE, None)
            self.next_ping = now + PING_EVERY_S


# ---------------------------------------------------------------- planning

def plan_actions(events: list, selected: Optional[set], skip_types: set, speed: float, max_gap: float) -> tuple:
    """Turn the client side of a capture into timed actions. Returns (actions, [captured client per session])."""
    sessions = S.split_sessions(events)
    clients = list(sessions)
    raw = []
    for index, client in enumerate(clients, 1):
        if selected and index not in selected:
            continue
        mine = [e for e in sessions[client] if e.dir == "c2s"]
        opener = next((e for e in mine if e.kind == S.KIND_OFFLINE and e.label == "open request 1"), None)
        if opener is None:
            print(f"replay: session {index} ({client}) has no open request in the capture; skipped", file=sys.stderr)
            continue
        raw.append((opener.t, index, "open", b"", 0, 0, "open"))
        for e in mine:
            if e.kind == S.KIND_GAME and ("c2s", e.type_id) not in skip_types:
                payload = bytes([W.GAME_PACKET]) + e.type_id.to_bytes(2, "big") + e.body
                raw.append((e.t_first, index, "send", payload, e.reliability, e.channel or 0, e.label))
            elif e.kind == S.KIND_INTERNAL and e.internal_id == W.DISCONNECT_NOTIFICATION:
                raw.append((e.t_first, index, "close", b"", 0, 0, "disconnect"))
    raw.sort(key=lambda r: r[0])
    actions, previous_original, replay_time = [], None, 0.0
    for original, index, kind, payload, rel, channel, label in raw:
        if previous_original is not None:
            replay_time += min(original - previous_original, max_gap) / speed
        previous_original = original
        actions.append(Action(replay_time, index, kind, payload, rel, channel, label))
    return actions, clients


# ---------------------------------------------------------------- running

def run_replay(actions: list, clients: list, target: tuple, recorder: Recorder, tail: float, timeout: float,
               log=print, close_at_end: bool = False) -> dict:
    links: dict = {}
    start = time.monotonic()
    queue = list(actions)
    last_at = queue[-1].at if queue else 0.0
    failures = []
    while True:
        now = time.monotonic() - start
        if now > timeout:
            failures.append("overall timeout reached")
            break
        while queue and queue[0].at <= now:
            act = queue.pop(0)
            try:
                run_action(act, links, clients, target, recorder, log)
            except (RuntimeError, OSError) as e:
                failures.append(str(e))
                log(f"replay: {e}")
        if not queue and now > last_at + tail:
            break
        sockets = [l.sock for l in links.values() if l.sock is not None]
        wait = POLL_S if not queue else max(0.0, min(POLL_S, queue[0].at - now))
        if sockets:
            ready, _, _ = select.select(sockets, [], [], wait)
            for l in links.values():
                if l.sock in ready:
                    l.pump(0)
        else:
            time.sleep(wait)
        for l in links.values():
            l.housekeeping(time.monotonic())
    for l in links.values():
        if close_at_end:
            l.close()
        l.pump(0.2)
    summary = summarize_links(links, failures, start)
    for l in links.values():
        if l.sock is not None:
            l.sock.close()
    return summary


def summarize_links(links: dict, failures: list, start: float) -> dict:
    return {"failures": failures, "seconds": round(time.monotonic() - start, 1),
            "links": [{"session": l.index, "captured_client": l.captured_client, "replayed_client": l.address,
                       "sent": dict(l.sent), "received": dict(l.received), "resends": l.resends,
                       "unacked_at_end": len(l.unacked)} for l in links.values()]}


def run_action(act: Action, links: dict, clients: list, target: tuple, recorder: Recorder, log):
    if act.kind == "open":
        link = Link(act.session, clients[act.session - 1], target, recorder)
        links[act.session] = link
        link.handshake()
        log(f"replay: session {act.session} connected from {link.address} at {act.at:.1f} s")
        return
    link = links.get(act.session)
    if link is None or link.sock is None or link.closed:
        return
    if act.kind == "send":
        link.send_game(act.payload, act.reliability, act.channel, act.label)
    elif act.kind == "close":
        link.close()
        log(f"replay: session {act.session} disconnected at {act.at:.1f} s")


def parse_skip(values: list) -> set:
    out = set()
    for v in values or []:
        for token in v.split(","):
            direction, _, type_id = token.strip().partition(":")
            out.add((direction, int(type_id)))
    return out


def parse_target(text: str) -> tuple:
    host, _, port = text.rpartition(":")
    return (host or "127.0.0.1", int(port))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("capture", help="capture directory (or datagrams.jsonl) to take the client side from")
    ap.add_argument("--target", required=True, help="host:port of the server (or of a proxy in front of it)")
    ap.add_argument("--out", required=True, help="directory for the new capture (datagrams.jsonl, replay.json)")
    ap.add_argument("--sessions", help="comma separated 1-based session numbers to replay (default all)")
    ap.add_argument("--speed", type=float, default=1.0, help="time scale: 2 replays twice as fast")
    ap.add_argument("--max-gap", type=float, default=DEFAULT_MAX_GAP_S,
                    help="longest pause kept between two recorded sends, in captured seconds")
    ap.add_argument("--tail", type=float, default=DEFAULT_TAIL_S, help="seconds to keep listening after the last send")
    ap.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT_S, help="hard limit for the whole replay")
    ap.add_argument("--skip-type", action="append", help="direction:type to leave out, e.g. c2s:13 (comma separated)")
    ap.add_argument("--close-at-end", action="store_true",
                    help="send a disconnect for every connection still open when the replay ends")
    ap.add_argument("--dry-run", action="store_true", help="print the plan and send nothing")
    a = ap.parse_args(argv)
    target = parse_target(a.target)
    _, events = S.decode_capture(S.read_capture(a.capture))
    selected = {int(x) for x in a.sessions.split(",")} if a.sessions else None
    actions, clients = plan_actions(events, selected, parse_skip(a.skip_type), a.speed, a.max_gap)
    sends = sum(1 for x in actions if x.kind == "send")
    print(f"replay: {len({x.session for x in actions})} session(s), {sends} game packets to send over "
          f"{actions[-1].at if actions else 0:.1f} s, target {target[0]}:{target[1]}", flush=True)
    if a.dry_run or not actions:
        return 0
    out = Path(a.out)
    recorder = Recorder(out)
    try:
        result = run_replay(actions, clients, target, recorder, a.tail, a.timeout, close_at_end=a.close_at_end)
    finally:
        recorder.close()
    meta = {"args": vars(a), "source": str(a.capture), "target": f"{target[0]}:{target[1]}", "started": recorder.wall0,
            "datagrams": recorder.seq, "c2s": recorder.totals["c2s"], "s2c": recorder.totals["s2c"], **result}
    (out / "replay.json").write_text(json.dumps(meta, indent=2, default=str) + "\n")
    print(f"replay: done in {result['seconds']} s, {recorder.seq} datagrams recorded in {out}", flush=True)
    for link in result["links"]:
        received = sum(link["received"].values())
        print(f"  session {link['session']} ({link['captured_client']} -> {link['replayed_client']}): "
              f"sent {sum(link['sent'].values())} packets, received {received} messages, resends {link['resends']}, "
              f"unacked {link['unacked_at_end']}")
    for f in result["failures"]:
        print(f"replay: FAILURE {f}", file=sys.stderr)
    return 1 if result["failures"] else 0


if __name__ == "__main__":
    sys.exit(main())
