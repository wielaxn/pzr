#!/usr/bin/env python3
"""Reactive bot player for the stock dedicated server (and, later, ours): no game client, standard library only.

A bot is a connection that behaves like a logged-in player. It logs in, takes the saved-character and queue steps,
creates a character (name, profession, traits and look are parameters), reads where the server put it, asks for the
map chunks around itself the way the stock client does (and again when it walks into a new chunk), sends the
periodic player update, answers pings and acknowledges every datagram. The stock server loads chunks and runs the
world only around connected players, so a bot is what makes it simulate.

  python3 tools/protocol/bot.py --port 17261 --user bot1 --duration 60
  python3 tools/protocol/bot.py --port 17261 --user bot1 --script walk.json --status-file status.jsonl
  python3 tools/protocol/bot.py --self-test

From Python (see tools/protocol/BOT.md):

  from bot import Bot
  with Bot("127.0.0.1", 17261, "bot1", forename="Ann", profession="base:unemployed") as bot:
      bot.wait_for_world()
      bot.walk_to(bot.x + 20, bot.y)
      bot.wait_until(lambda: bot.distance_to(bot.x_target, bot.y_target) < 1, timeout=30)
      bot.send_command("MyMod", "ping", {"n": 1})

Packet rules come from spec/protocol/ and the Python codecs (packets.py); the character structures are written by
charcreate.py. Nothing is sent that the stock client would not send, except what a script asks for. It never touches
the real ~/Zomboid. The bot is a script with reactions, not a client: it does not simulate zombies, vehicles, the
inventory or anything the server does not need to keep it connected and loaded (the limits are listed in BOT.md).
"""
from __future__ import annotations

import argparse
import collections
import json
import math
import os
import select
import signal
import socket
import sys
import threading
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import charcreate as CC  # noqa: E402
import login_probe as LP  # noqa: E402
import packets as P  # noqa: E402
import roundtrip as RT  # noqa: E402
import wire as W  # noqa: E402

# ---------------------------------------------------------------- packet types (spec/protocol/packet-ids.tsv)
T_CHECKSUM, T_LOGIN, T_QUEUE, T_QUEUE_DONE, T_PROFILE, T_CREATE, T_CONNECT, T_CONNECTED = 0, 1, 2, 3, 4, 5, 6, 7
T_PLAYER_UPDATE, T_CHUNK_DATA, T_CHUNK_REQUESTS, T_DOWNLOAD, T_CHUNK_NOT_READY = 13, 40, 41, 43, 44
T_NOT_REQUIRED = 42
T_ZOMBIE_LIST = 45
T_STATE, T_TIME_SYNC, T_ACCESS_DENIED, T_CLOCK, T_KICKED, T_PING = 87, 100, 102, 106, 115, 116
T_SCOREBOARD, T_ISO_REGION_REQUEST, T_CLIENT_COMMAND, T_GET_MOD_DATA = 187, 194, 198, 208
T_SYNC_PERKS, T_SYNC_RADIO_FREQ, T_FISHING_DATA, T_CHUNK_STATE_REQUEST = 209, 210, 218, 216
T_RADIO_SERVER_DATA = 294
T_SERVER_MAP_CELLS = 39
T_PLAYER_TIMEOUT, T_SERVER_QUIT = 105, 108

# ---------------------------------------------------------------- numbers (spec/protocol, cap12 observations)
CLIENT_VERSION = LP.CLIENT_VERSION
VIEW_RANGE = 13                      # chunks across of the client's grid (L11); 13 x 13 = 169 chunks
PLAYER_UPDATE_IDLE_S = 0.40          # median gap of player updates in cap12 (min 0.09, max 0.81)
PLAYER_UPDATE_MOVING_S = 0.20
WALK_SPEED = 1.6                     # tiles per second, mean over the walking packets of cap12 (1.5 to 2.0)
MOVE_SPEED_FIELD = 2.181             # the "speed" field of player updates while moving (2.18 in cap12)
STAND_VARIABLES = [[0, 0.01]]        # animation variables: idle speed
WALK_VARIABLES = [[1, 0.0], [2, 0.8]]   # walk injury, walk speed
FLAGS_STANDING, FLAGS_MOVING = 0x4000, 0x4100
STATE_IDLE = "zombie.ai.states.IdleState"
STATE_MOVE = "zombie.ai.states.player.PlayerMovementState"
STAGE_ENTER, STAGE_EXIT = 0, 2
CHUNK_TILES = 8
CHUNKS_PER_LIST = 40                 # largest chunk request list seen
CHUNK_LIST_GAP_S = 0.12              # the stock client sends lists about 0.1 s apart
CHUNK_RETRY_S = 5.0
PART_ACK_EVERY = 204800              # a download set waits for an acknowledgement after this many bytes (L4.3)
DOWNLOAD_SETS = (1, 2, 3, 4, 5)
CHUNK_SERVER_LIMIT = 40000           # safety: never request more chunks than this in one wave
QUEUE_PATIENCE_S = 600.0
DIRECTION_STEP = math.pi / 4         # the facing angle takes the eight compass values (cap12: +-0.785, +-2.356)
KEY_VECTORS = {"w": (-1, -1), "d": (1, -1), "s": (1, 1), "a": (-1, 1),     # the screen directions of the movement keys
               "up": (-1, -1), "right": (1, -1), "down": (1, 1), "left": (-1, 1)}   # observed in cap12 (w, d, s, a)
SCRIPT_FORMAT = "pzr-input/1"
STATUS_FORMAT = "pzr-bot-status/1"


class BotError(Exception):
    """The bot could not do what was asked (refused, kicked, timed out)."""


# ---------------------------------------------------------------- transport

class Link(LP.Client):
    """The reliable layer the stock client has: acknowledgements, resends, split messages, ordered delivery, pings.

    `login_probe.Client` supplies the handshake and the datagram numbering; this adds everything a connection that stays up for
    minutes needs. One thread calls `service()`; any thread may send."""

    RESEND_AFTER_S = 1.0
    MAX_TRIES = 10
    PING_EVERY_S = 5.0
    SPLIT_PIECE_BYTES = 1432           # spec/protocol/raknet-transport.md T8.1
    RECEIVE_BUFFER = 8 << 20
    SEEN_WINDOW = 1 << 20              # reliable indexes remembered for duplicate suppression

    def __init__(self, host, port, log=None):
        super().__init__(host, port, log or (lambda m: None))
        self.s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, self.RECEIVE_BUFFER)
        self.lock = threading.RLock()
        self.on_game = lambda type_id, body: None
        self.on_close = lambda why: None
        self.unacked = {}              # datagram number -> [bytes, last sent, tries]
        self.to_ack = []
        self.seen_reliable = set()
        self.ordered = {}              # channel -> [next index, {index: message}]
        self.split_id = 0
        self.next_ping = 0.0
        self.closed = False
        self.accepted = False
        self.stats = {"datagrams_in": 0, "datagrams_out": 0, "bytes_in": 0, "bytes_out": 0, "resends": 0,
                      "lost": 0, "duplicates": 0, "bad": 0, "pings": 0}
        self.rtt_ms = None

    # ---- sending
    def send_frame(self, payload, reliability, channel=0):
        self.send_message(payload, reliability, channel)

    def send_message(self, payload: bytes, reliability: int, channel: int = 0):
        with self.lock:
            if len(payload) <= self.SPLIT_PIECE_BYTES:
                self._send_frames([self._frame(payload, reliability, channel)])
                return
            if reliability not in W.HAS_RELIABLE_INDEX:
                reliability = W.RELIABLE
            order = self._take_order(reliability, channel)
            pieces = [payload[i:i + self.SPLIT_PIECE_BYTES] for i in range(0, len(payload), self.SPLIT_PIECE_BYTES)]
            split_id, self.split_id = self.split_id, (self.split_id + 1) & 0xFFFF
            for index, piece in enumerate(pieces):
                f = self._frame(piece, reliability, channel, order)
                f.split = (len(pieces), split_id, index)
                self._send_frames([f])

    def _take_order(self, reliability, channel):
        if reliability not in W.HAS_ORDER_INDEX:
            return None
        n = self.ord_no.get(channel, 0)
        self.ord_no[channel] = n + 1
        return n

    def _frame(self, payload, reliability, channel, order=None) -> W.Frame:
        f = W.Frame(reliability, payload)
        if reliability in W.HAS_RELIABLE_INDEX:
            f.reliable_index, self.rel_no = self.rel_no, self.rel_no + 1
        if reliability in W.HAS_ORDER_INDEX:
            f.order_index = order if order is not None else self._take_order(reliability, channel)
            f.order_channel = channel
        return f

    def _send_frames(self, frames):
        number, self.dgram_no = self.dgram_no, (self.dgram_no + 1) & 0xFFFFFF
        data = W.encode_datagram(W.DataDatagram(0x84, number, frames))
        if any(f.reliability in W.HAS_RELIABLE_INDEX for f in frames):
            self.unacked[number] = [data, time.monotonic(), 1]
        self._transmit(data)

    def _transmit(self, data):
        self.stats["datagrams_out"] += 1
        self.stats["bytes_out"] += len(data)
        try:
            self.s.sendto(data, self.srv)
        except OSError:
            pass

    def close(self):
        with self.lock:
            if self.closed:
                return
            try:
                self.send_message(bytes([W.DISCONNECT_NOTIFICATION]), W.RELIABLE_ORDERED, 0)
            except Exception:  # noqa: BLE001
                pass
            self.closed = True

    # ---- receiving
    def pump(self, seconds, until=None):
        """Same contract as `Client.pump`, used by the inherited handshake."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            self.service(0.05)
            if until and until():
                return

    def service(self, timeout: float = 0.02):
        """Receive what is waiting (up to `timeout` for the first datagram), then acknowledge and resend as due."""
        ready, _, _ = select.select([self.s], [], [], timeout)
        if ready:
            for _ in range(4096):
                try:
                    data, _ = self.s.recvfrom(65535)
                except (BlockingIOError, socket.timeout):
                    break
                except OSError:
                    break
                with self.lock:
                    self._on_datagram(data)
                if not select.select([self.s], [], [], 0)[0]:
                    break
        with self.lock:
            self._flush_acks()
            self._housekeeping(time.monotonic())

    def _on_datagram(self, data: bytes):
        self.stats["datagrams_in"] += 1
        self.stats["bytes_in"] += len(data)
        try:
            x = W.decode_datagram(data)
        except Exception:  # noqa: BLE001
            self.stats["bad"] += 1
            return
        if isinstance(x, W.AckDatagram):
            self._on_ack(x)
        elif isinstance(x, W.DataDatagram):
            self.to_ack.append(x.number)
            for f in x.frames:
                self._on_frame(f)

    def _on_ack(self, x):
        numbers = [n for r in x.records for n in range(r.first, r.last + 1)]
        if x.header & W.FLAG_ACK:
            for n in numbers:
                self.unacked.pop(n, None)
        else:
            for n in numbers:
                if n in self.unacked:
                    self._resend(n)

    def _on_frame(self, f: W.Frame):
        if f.reliable_index is not None:
            if f.reliable_index in self.seen_reliable:
                self.stats["duplicates"] += 1
                return
            self.seen_reliable.add(f.reliable_index)
            if len(self.seen_reliable) > self.SEEN_WINDOW:
                floor = f.reliable_index - self.SEEN_WINDOW // 2
                self.seen_reliable = {n for n in self.seen_reliable if n > floor}
        whole = self.reasm.push("s2c", f)
        if whole is None:
            return
        if f.order_index is None:
            self._deliver(whole)
            return
        slot = self.ordered.setdefault(f.order_channel, [0, {}])
        slot[1][f.order_index] = whole
        while slot[0] in slot[1]:
            self._deliver(slot[1].pop(slot[0]))
            slot[0] = (slot[0] + 1) & 0xFFFFFF

    def _deliver(self, whole: bytes):
        first = whole[0]
        if first == W.GAME_PACKET:
            if len(whole) >= 3:
                self.on_game(int.from_bytes(whole[1:3], "big"), whole[3:])
            return
        t = round(time.monotonic() - self.t0, 3)
        self.received.append((t, -first, len(whole), "internal", None))
        del self.received[:-64]
        if first == W.CONNECTION_ACCEPTED:
            self.accepted = True
        elif first == W.CONNECTED_PING:
            m = W.decode_internal(whole)
            self._send_unreliable(W.encode_internal({"id": W.CONNECTED_PONG, "ping_time": m["time"],
                                                     "pong_time": self.now_ms()}))
        elif first == W.CONNECTED_PONG:
            m = W.decode_internal(whole)
            self.rtt_ms = max(self.now_ms() - m["ping_time"], 0)
        elif first in (W.DISCONNECT_NOTIFICATION, W.NO_FREE_CONNECTIONS):
            self.closed = True
            self.on_close("server closed the connection" if first == W.DISCONNECT_NOTIFICATION else "server full")

    def _send_unreliable(self, payload):
        self._send_frames([self._frame(payload, W.UNRELIABLE, 0)])

    def _flush_acks(self):
        if not self.to_ack:
            return
        numbers = sorted(set(self.to_ack))
        self.to_ack = []
        records, first, prev = [], numbers[0], numbers[0]
        for n in numbers[1:]:
            if n != prev + 1:
                records.append(W.AckRecord(first, prev))
                first = n
            prev = n
        records.append(W.AckRecord(first, prev))
        self._transmit(W.encode_datagram(W.AckDatagram(0xC0, records)))

    def _resend(self, number):
        entry = self.unacked.get(number)
        if entry is None:
            return
        if entry[2] >= self.MAX_TRIES:
            del self.unacked[number]
            self.stats["lost"] += 1
            return
        entry[1], entry[2] = time.monotonic(), entry[2] + 1
        self.stats["resends"] += 1
        self._transmit(entry[0])

    def _housekeeping(self, now):
        if self.closed:
            self.unacked.clear()
            return
        for n in [n for n, e in self.unacked.items() if now - e[1] > self.RESEND_AFTER_S]:
            self._resend(n)
        if self.accepted and now >= self.next_ping:
            self._send_unreliable(W.encode_internal({"id": W.CONNECTED_PING, "time": self.now_ms()}))
            self.stats["pings"] += 1
            self.next_ping = now + self.PING_EVERY_S


# ---------------------------------------------------------------- the bot

class Bot:
    """One connected player. Create it, `connect()`, `wait_for_world()`, drive it, `close()`.

    Public state (read it any time; it is updated by the service thread): `phase`, `x`, `y`, `z`, `spawn`, `online_id`,
    `chunks_loaded`, `counts` (packets by type id), `clock_hour`, `denied`, `kicked`, `details`, `regions`."""

    def __init__(self, host, port, user, password="", *, password_hash=None, character=None, view_range=VIEW_RANGE,
                 update_idle_s=PLAYER_UPDATE_IDLE_S, update_moving_s=PLAYER_UPDATE_MOVING_S, walk_speed=WALK_SPEED,
                 checksums=None, request_chunks=True, keep_packets=0, client_version=CLIENT_VERSION, log=None,
                 **character_fields):
        self.host, self.port, self.user, self.password = host, port, user, password
        self.password_hash = password_hash
        self.character = character or CC.CharacterSpec(**character_fields)
        self.view_range, self.client_version = view_range, client_version
        self.update_idle_s, self.update_moving_s, self.walk_speed = update_idle_s, update_moving_s, walk_speed
        self.checksums = checksums            # {"lua","script","anim"} 32-hex digests, or None to send none
        self.request_chunks = request_chunks
        self.keep_packets = keep_packets      # keep the last N decoded server packets in `self.recent`
        self.log = log or (lambda m: None)
        self.link = Link(host, port)
        self.link.on_game, self.link.on_close = self._on_game, self._on_close
        self.cv = threading.Condition()
        self.thread = None
        self.stop_flag = False
        self.t_start = time.monotonic()
        self.recent = []
        # ---- observed state
        self.phase = "new"
        self.denied = self.kicked = None
        self.closed_reason = None
        self.details = None
        self.regions = []
        self.saved_characters = {}
        self.queue_reply = self.checksum_reply = self.create_reply = self.connected_reply = self.profile_reply = None
        self.queue_done_reply = False
        self.downloads = {}                   # data set -> {"total","got","chunks","done","bytes"}
        self.counts = {}
        self.bytes_by_type = {}
        self.x = self.y = self.z = 0.0
        self.spawn = None
        self.online_id = None
        self.clock_hour = None
        self.map_cells = None
        self.server_commands = []             # received (module, command, args) of type 198
        self.world_since = None
        # ---- chunks
        self.next_request = 0
        self.requested = {}                   # request number -> (chunk x, chunk y, time)
        self.pieces = {}                      # request number -> {piece: length}, pieces count
        self.chunks_loaded = set()
        self.chunk_bytes = 0
        self.chunks_not_ready = 0
        self.chunk_retries = 0
        self.chunks_not_required = 0
        self.state_pending = []               # chunks whose object state still has to be asked for
        self.chunk_center = None
        self.last_list_at = 0.0
        self.chunk_outbox = collections.deque()
        # ---- movement
        self.target = None                    # (x, y) or None
        self.keys_down = set()
        self.moving = False
        self.facing = math.pi / 4
        self.move_dir = 0.0
        self.last_update_at = 0.0
        self.last_tick_at = time.monotonic()
        self.stand_after = None

    # ------------------------------------------------------------ lifecycle
    def __enter__(self):
        self.connect()
        return self

    def __exit__(self, *exc):
        self.close()

    def connect(self, timeout=120.0):
        """Transport handshake, login, the queue and download steps, character creation, entry into the world.

        Returns when the server has answered the player-connect request (phase `in_world`). Raises BotError when the
        server refuses, kicks or does not answer within `timeout` seconds."""
        deadline = time.monotonic() + timeout
        self.phase = "connecting"
        try:
            self.link.connect()
        except AssertionError as e:
            raise BotError(f"transport handshake failed: {e}") from e
        self.link.next_ping = time.monotonic() + Link.PING_EVERY_S
        self.thread = threading.Thread(target=self._run, name=f"bot-{self.user}", daemon=True)
        self.thread.start()
        self.phase = "login"
        self._login_steps(deadline)
        return self

    def close(self):
        self.stop_flag = True
        if self.thread and self.thread is not threading.current_thread():
            self.thread.join(5)
        self.link.close()
        self.link.pump(0.1)
        self.link.s.close()
        self.phase = "closed"

    # ------------------------------------------------------------ login sequence (spec: login-handshake L1)
    def _login_steps(self, deadline):
        pw = self.password_hash if self.password_hash is not None else self._hash(self.password)
        self._send(T_LOGIN, {"username": self.user, "password_hash": pw, "client_version": self.client_version,
                             "auth_type": 1}, "c2s")
        self._await(lambda: self.details is not None, deadline, "the connection details")
        self._send_raw(T_DOWNLOAD, bytes([3, 0]))                    # the stock client echoes (3, 0) when set 0 is complete
        self._request_saved_characters(deadline)
        self._send_raw(T_QUEUE, b"")
        self._await(lambda: self.queue_reply is not None and self.queue_reply.get("kind") == 1, deadline,
                    "a place in the login queue", patience=QUEUE_PATIENCE_S)
        self.phase = "queued"
        self._send_checksum(deadline)
        for t in (T_ISO_REGION_REQUEST, T_RADIO_SERVER_DATA, T_FISHING_DATA):
            self._send_raw(t, b"")
        for n in DOWNLOAD_SETS:
            self._send_raw(T_DOWNLOAD, bytes([1, n]))
            self._await(lambda n=n: self.downloads.get(n, {}).get("done"), deadline, f"data set {n}")
        self._create_or_resume(deadline)
        self._send(T_QUEUE_DONE, {"loading_ms": int((time.monotonic() - self.t_start) * 1000)}, "c2s")
        self._enter_world(deadline)

    def _hash(self, plain):
        try:
            return LP.password_hash(plain)
        except Exception:  # noqa: BLE001 - no system bcrypt: an arbitrary 60 character hash is accepted on first login
            return LP.PASSWORD_HASH_SALT_PREFIX + (plain + "x" * 31)[:31]

    def _request_saved_characters(self, deadline):
        """Ask for saved characters slot by slot until the server says there is none (L8)."""
        for slot in range(4):
            self.profile_reply = None
            self._send(T_PROFILE, {"player_index": slot}, "c2s")
            self._await(lambda: self.profile_reply is not None, deadline, "the saved-character answer")
            if not self.profile_reply.get("exists"):
                return
            self.saved_characters[slot] = self.profile_reply

    def _send_checksum(self, deadline):
        if self.checksums is None:
            return
        self._send(T_CHECKSUM, {"kind": 1, "lua": self.checksums["lua"], "script": self.checksums["script"],
                                "anim": self.checksums["anim"]}, "c2s")
        self._await(lambda: self.checksum_reply is not None, deadline, "the checksum verdict")
        if self.checksum_reply.get("kind") == 1 and not all(self.checksum_reply.get(k) for k in ("lua_ok", "script_ok", "anim_ok")):
            raise BotError(f"the server does not accept the checksums: {self.checksum_reply}")

    def _create_or_resume(self, deadline):
        slot = self.character.slot
        if slot in self.saved_characters:
            saved = self.saved_characters[slot]
            self._set_position(saved["x"], saved["y"], saved["z"])
            self.spawn = (self.x, self.y, self.z)
            self.log(f"{self.user}: resuming the saved character at {self.x:.1f},{self.y:.1f}")
            return
        if self.regions and self.character.region not in [r["name"] for r in self.regions]:
            self.log(f"{self.user}: region {self.character.region!r} is not in {[r['name'] for r in self.regions]}")
        self.link.game(T_CREATE, CC.build_request(self.character))
        self._await(lambda: self.create_reply is not None, deadline, "the created player")
        self._set_position(self.create_reply["x"], self.create_reply["y"], self.create_reply["z"])
        self.spawn = (self.x, self.y, self.z)
        self.log(f"{self.user}: server placed the player at {self.x:.1f},{self.y:.1f},{self.z:.0f}")

    def _enter_world(self, deadline):
        self._send(T_CONNECT, {"player_index": self.character.slot, "view_range": self.view_range, "extra_flags": 0}, "c2s")
        self._await(lambda: self.connected_reply is not None, deadline, "the connected-player answer")
        self.phase = "in_world"
        self.world_since = time.monotonic()
        self._send(T_TIME_SYNC, {"client_time": time.monotonic_ns(), "server_time": 0}, "both")
        self._send_raw(T_SCOREBOARD, b"")
        self._send(T_SYNC_PERKS, {"player_index": self.character.slot, "sneak": 0, "strength": 5, "fitness": 5}, "c2s")
        self._send(T_SYNC_RADIO_FREQ, {"player_index": self.character.slot, "frequencies": []}, "c2s")
        self._send_raw(T_GET_MOD_DATA, b"")
        self.send_player_update()
        self._send_state(STATE_IDLE, STAGE_ENTER, [])
        if self.request_chunks:
            self.want_chunks_around(self.x, self.y)

    # ------------------------------------------------------------ sending helpers
    def _send(self, type_id, fields, direction):
        self.link.game(type_id, P.encode_body("c2s", type_id, fields), *self._channel(type_id))

    def _send_raw(self, type_id, body):
        self.link.game(type_id, body, *self._channel(type_id))

    @staticmethod
    def _channel(type_id):
        return TYPE_SENDING.get(type_id, (W.RELIABLE, 0))

    def send_packet(self, type_id: int, body: bytes | dict, reliability=None, channel=None):
        """Send any client packet: `body` is raw bytes or a dict for a type with a client-to-server codec."""
        if isinstance(body, dict):
            body = P.encode_body("c2s", type_id, body)
        rel, chan = self._channel(type_id)
        self.link.game(type_id, body, rel if reliability is None else reliability, chan if channel is None else channel)

    def send_command(self, module: str, command: str, args: dict | None = None):
        """A Lua client command (`sendClientCommand(player, module, command, args)` on the stock client)."""
        table = [[0, k, *_lua_value(v)] for k, v in (args or {}).items()]
        self.send_packet(T_CLIENT_COMMAND, {"player_index": self.character.slot, "module": module, "command": command,
                                            "has_args": 1 if args else 0, **({"args": table} if args else {})})

    def send_player_update(self):
        moving = self.moving
        d = {"player": self.character.slot, "pred_type": 0, "x": self.x, "y": self.y, "z": self.z,
             "direction": self.facing, "move_direction": self.move_dir if moving else 0.0,
             "speed": MOVE_SPEED_FIELD if moving else 0.0, "distance": 0,
             "flags": FLAGS_MOVING if moving else FLAGS_STANDING,
             "variables": WALK_VARIABLES if moving else STAND_VARIABLES, "disconnected": 0, "hit_vehicle": -1}
        self.link.game(T_PLAYER_UPDATE, P.encode_body("c2s", T_PLAYER_UPDATE, d), W.RELIABLE_ORDERED, 5)
        self.last_update_at = time.monotonic()

    def _send_state(self, state, stage, params):
        d = {"x": self.x, "y": self.y, "z": self.z, "character": self.character.slot, "character_kind": 1,
             "state": state, "sub_state": 0, "params": params, "events": [], "stage": stage}
        self._send(T_STATE, d, "c2s")

    # ------------------------------------------------------------ waiting
    def _await(self, predicate, deadline, what, patience=None):
        """Block until `predicate()`; raise BotError on a refusal, a kick, a closed connection or the deadline."""
        limit = deadline if patience is None else max(deadline, time.monotonic() + patience)
        with self.cv:
            while not predicate():
                self._raise_if_ended(what)
                left = limit - time.monotonic()
                if left <= 0:
                    raise BotError(f"timed out waiting for {what} (phase {self.phase}, sent/received "
                                   f"{self.link.stats['datagrams_out']}/{self.link.stats['datagrams_in']} datagrams)")
                self.cv.wait(min(left, 0.25))
        return True

    def _raise_if_ended(self, what):
        if self.denied:
            raise BotError(f"login refused: {self.denied}")
        if self.kicked:
            raise BotError(f"kicked: {self.kicked}")
        if self.closed_reason:
            raise BotError(f"connection closed while waiting for {what}: {self.closed_reason}")

    def wait_until(self, predicate, timeout=60.0, what="the condition") -> bool:
        """Wait for `predicate()` to become true; False on timeout. Raises BotError when the connection ended."""
        end = time.monotonic() + timeout
        with self.cv:
            while not predicate():
                self._raise_if_ended(what)
                left = end - time.monotonic()
                if left <= 0:
                    return False
                self.cv.wait(min(left, 0.2))
        return True

    def wait_for_world(self, timeout=120.0, chunks=None) -> bool:
        """Wait until the chunks asked for around the player have arrived (`chunks`: how many are enough, default all
        requested so far). The server then holds that world loaded for this player. Returns False on timeout."""
        def loaded():
            wanted = chunks if chunks is not None else self.chunks_requested_total()
            return self.phase == "in_world" and wanted > 0 and len(self.chunks_loaded) >= min(wanted, self.chunks_requested_total())
        return self.wait_until(loaded, timeout, "the world around the player")

    def chunks_requested_total(self) -> int:
        return self.next_request

    def sleep(self, seconds: float):
        """Wait while the service thread keeps the connection alive; ends early if the connection ends."""
        self.wait_until(lambda: False, seconds, "sleep")

    # ------------------------------------------------------------ movement API
    def walk_to(self, x: float, y: float):
        """Start walking (in a straight line, at the walking speed) to a tile position; returns at once."""
        with self.cv:
            self.target = (float(x), float(y))

    def walk_to_and_wait(self, x: float, y: float, timeout=None, radius=0.3) -> bool:
        distance = math.hypot(x - self.x, y - self.y)
        self.walk_to(x, y)
        limit = timeout if timeout is not None else distance / self.walk_speed * 1.5 + 5
        return self.wait_until(lambda: self.distance_to(x, y) <= radius, limit, "arrival")

    def stand(self):
        with self.cv:
            self.target = None
            self.keys_down.clear()

    def distance_to(self, x, y) -> float:
        return math.hypot(x - self.x, y - self.y)

    def _set_position(self, x, y, z):
        self.x, self.y, self.z = x, y, z

    def _direction_wanted(self):
        """Unit step (dx, dy) the bot wants to move in right now, or None."""
        if self.keys_down:
            dx = sum(KEY_VECTORS[k][0] for k in self.keys_down)
            dy = sum(KEY_VECTORS[k][1] for k in self.keys_down)
        elif self.target is not None:
            dx, dy = self.target[0] - self.x, self.target[1] - self.y
        else:
            return None
        norm = math.hypot(dx, dy)
        if norm < 1e-9:
            return None
        return dx / norm, dy / norm

    def _advance(self, dt):
        """Move for `dt` seconds toward the wish; update facing and the moving flag; send state changes."""
        step = self._direction_wanted()
        if step is None:
            self._set_moving(False)
            return
        reach = self.walk_speed * dt
        if not self.keys_down and self.target is not None:
            left = math.hypot(self.target[0] - self.x, self.target[1] - self.y)
            if left <= reach:
                self.x, self.y = self.target
                self.target = None
                self._set_moving(False)
                return
        self.move_dir = math.atan2(step[1], step[0])
        self.facing = round(self.move_dir / DIRECTION_STEP) * DIRECTION_STEP
        self.x += step[0] * reach
        self.y += step[1] * reach
        self._set_moving(True)

    def _set_moving(self, moving):
        if moving == self.moving:
            return
        self.moving = moving
        if moving:
            self._send_state(STATE_MOVE, STAGE_ENTER, [[1, "sprint", 5, 0], [1, "run", 5, 0]])
        else:
            self._send_state(STATE_MOVE, STAGE_EXIT, [[1, "sprint", 5, 0], [1, "run", 5, 0]])
            self._send_state(STATE_IDLE, STAGE_ENTER, [])
        self.send_player_update()

    # ------------------------------------------------------------ chunks
    @staticmethod
    def chunk_of(x, y):
        return int(math.floor(x)) // CHUNK_TILES, int(math.floor(y)) // CHUNK_TILES

    def want_chunks_around(self, x, y):
        """Request every chunk of the view grid around a position that is neither loaded nor already requested, nearest
        first. The request lists are queued and go out one per `CHUNK_LIST_GAP_S` from the service thread."""
        cx, cy = self.chunk_of(x, y)
        half = self.view_range // 2
        with self.cv:
            self.chunk_center = (cx, cy)
            pending = {(c[0], c[1]) for c in self.requested.values()} - self.chunks_loaded
            cells = [(cx + dx, cy + dy) for dx in range(-half, half + 1) for dy in range(-half, half + 1)]
            cells = [c for c in cells if c not in self.chunks_loaded and c not in pending]
            cells.sort(key=lambda c: (abs(c[0] - cx) + abs(c[1] - cy), abs(c[0] - cx), abs(c[1] - cy)))
            self._queue_chunk_lists(cells[:CHUNK_SERVER_LIMIT])

    def _queue_chunk_lists(self, cells):
        """Give each chunk a request number and queue the lists (called with the state lock held)."""
        now = time.monotonic()
        for i in range(0, len(cells), CHUNKS_PER_LIST):
            rows = []
            for c in cells[i:i + CHUNKS_PER_LIST]:
                rows.append([self.next_request, c[0], c[1], 0])
                self.requested[self.next_request] = (c[0], c[1], now)
                self.next_request += 1
            self.chunk_outbox.append(rows)

    def _send_next_chunk_list(self, now):
        if not self.chunk_outbox or now - self.last_list_at < CHUNK_LIST_GAP_S:
            return
        with self.cv:
            rows = self.chunk_outbox.popleft()
        self._send(T_CHUNK_REQUESTS, {"requests": rows}, "c2s")
        self.last_list_at = now

    def _on_chunk_piece(self, body):
        request, pieces, piece, total, offset = (int.from_bytes(body[i:i + 4], "big", signed=True) for i in range(0, 20, 4))
        length = int.from_bytes(body[20:24], "big", signed=True)
        self.chunk_bytes += length
        got = self.pieces.setdefault(request, {})
        got[piece] = length
        if len(got) < pieces:
            return
        del self.pieces[request]
        entry = self.requested.pop(request, None)
        if entry is None:
            return
        chunk = (entry[0], entry[1])
        self.chunks_loaded.add(chunk)
        self.state_pending.append(chunk)

    def _on_not_required(self, body):
        """The server says it needs not send these requests again (a repeated request): count them as answered."""
        n = int.from_bytes(body[0:4], "big", signed=True)
        for i in range(n):
            number = int.from_bytes(body[4 + 4 * i:8 + 4 * i], "big", signed=True)
            entry = self.requested.pop(number, None)
            self.chunks_not_required += 1
            if entry is not None:
                self.chunks_loaded.add((entry[0], entry[1]))

    def _flush_chunk_state_requests(self):
        pending, self.state_pending = self.state_pending[:60], self.state_pending[60:]
        if pending:
            d = {"count": 2 * len(pending), "chunks": [[c[0], c[1]] for c in pending]}
            self._send(T_CHUNK_STATE_REQUEST, d, "c2s")

    def _retry_stale_requests(self, now):
        with self.cv:
            if self.chunk_outbox:
                return
            stale = [n for n, (_, _, t) in self.requested.items() if now - t > CHUNK_RETRY_S]
            cells = [(self.requested[n][0], self.requested[n][1]) for n in stale]
            for n in stale:
                self.requested.pop(n)
                self.pieces.pop(n, None)
            if cells:
                self.chunk_retries += len(cells)
                self._queue_chunk_lists(cells)

    # ------------------------------------------------------------ receiving
    def _on_close(self, why):
        with self.cv:
            self.closed_reason = why
            self.cv.notify_all()

    def _on_game(self, type_id, body):
        self.counts[type_id] = self.counts.get(type_id, 0) + 1
        self.bytes_by_type[type_id] = self.bytes_by_type.get(type_id, 0) + len(body)
        with self.cv:
            try:
                self._handle(type_id, body)
            except Exception as e:  # noqa: BLE001 - a packet the bot cannot read must not stop the connection
                self.log(f"{self.user}: packet {type_id} not handled: {type(e).__name__} {e}")
            self.cv.notify_all()

    def _handle(self, t, body):
        if t == T_CHUNK_DATA:
            self._on_chunk_piece(body)
        elif t == T_CHUNK_NOT_READY:
            self.chunks_not_ready += 1
        elif t == T_NOT_REQUIRED:
            self._on_not_required(body)
        elif t == T_DOWNLOAD:
            self._on_download(body)
        elif t == T_ACCESS_DENIED:
            self.denied = P.decode_body("s2c", t, body)[0].get("reason", "?")
            self.phase = "denied"
        elif t == T_KICKED:
            self.kicked = P.Reader(body).utf() if len(body) > 2 else "kicked"
            self.phase = "kicked"
        elif t == 117:
            d = P.decode_body("s2c", t, body)[0] or {}
            self.regions.append({"index": d.get("index"), "name": _table_get(d.get("table"), "name")})
        elif t == T_PROFILE:
            self.profile_reply = P.decode_body("s2c", t, body)[0]
        elif t == T_QUEUE:
            self.queue_reply = P.decode_body("s2c", t, body)[0]
        elif t == T_CHECKSUM:
            self.checksum_reply = P.decode_body("s2c", t, body)[0]
        elif t == T_CREATE:
            self.create_reply = CC.parse_reply(body)
        elif t == T_QUEUE_DONE:
            self.queue_done_reply = True
        elif t == T_CONNECTED:
            d = P.decode_body("s2c", t, body)[0]
            self.connected_reply = d
            self.online_id = d.get("own_id") if d else None
        elif t == T_CLOCK:
            self.clock_hour = P.decode_body("s2c", t, body)[0].get("time_of_day")
        elif t == T_SERVER_MAP_CELLS:
            self.map_cells = P.decode_body("s2c", t, body)[0]
        elif t == T_CLIENT_COMMAND:
            d, _ = P.decode_body("s2c", t, body)
            if d is not None:
                self.server_commands.append((d.get("module"), d.get("command"), d.get("args")))
                del self.server_commands[:-200]
        if self.keep_packets:
            self.recent.append((round(time.monotonic() - self.t_start, 3), t, len(body)))
            del self.recent[:-self.keep_packets]

    def _on_download(self, body):
        kind, what = body[0], body[1]
        entry = self.downloads.setdefault(what, {"total": None, "got": 0, "parts": [], "done": False, "next_ack": PART_ACK_EVERY})
        if kind == 2:
            entry["parts"].append(bytes(body[2:]))
            entry["got"], entry["total"], entry["done"] = len(body) - 2, len(body) - 2, True
        elif kind == 3:
            total, offset, n = (int.from_bytes(body[i:i + 4], "big", signed=True) for i in (2, 6, 10))
            entry["total"] = total
            entry["parts"].append(bytes(body[14:14 + n])) if what == 0 else None
            entry["got"] += n
            if entry["got"] >= entry["next_ack"] and entry["got"] < total:
                entry["next_ack"] += PART_ACK_EVERY
                self.link.game(T_DOWNLOAD, bytes([4, what]), W.RELIABLE, 0)
            entry["done"] = entry["got"] >= total
        if what == 0 and entry["done"] and self.details is None:
            self.details = RT.parse_connection_details(b"".join(entry["parts"]))[0]
            entry["parts"] = []

    # ------------------------------------------------------------ the service thread
    def _run(self):
        while not self.stop_flag and not self.link.closed:
            try:
                self.link.service(0.02)
                self._tick()
            except Exception as e:  # noqa: BLE001
                self.log(f"{self.user}: service error {type(e).__name__} {e}")
                time.sleep(0.1)

    def _tick(self):
        now = time.monotonic()
        dt = min(now - self.last_tick_at, 1.0)
        self.last_tick_at = now
        if self.phase != "in_world":
            return
        with self.cv:
            self._advance(dt)
            interval = self.update_moving_s if self.moving else self.update_idle_s
            if now - self.last_update_at >= interval:
                self.send_player_update()
            self.cv.notify_all()
        self._flush_chunk_state_requests()
        if self.request_chunks:
            self._send_next_chunk_list(now)
            cell = self.chunk_of(self.x, self.y)
            if cell != self.chunk_center:
                self.want_chunks_around(self.x, self.y)
            self._retry_stale_requests(now)

    # ------------------------------------------------------------ observation
    def status(self) -> dict:
        """One status line in the shape of tool-formats section 2.6 plus bot counters."""
        return {"kind": "status", "format": STATUS_FORMAT, "ms": int(time.time() * 1000), "user": self.user,
                "phase": self.phase, "world_loaded": self.phase == "in_world" and len(self.chunks_loaded) > 0,
                "player": [round(self.x, 3), round(self.y, 3), self.z], "hour": self.clock_hour,
                "online_id": self.online_id, "spawn": self.spawn, "moving": self.moving,
                "target": list(self.target) if self.target else None,
                "chunks_loaded": len(self.chunks_loaded), "chunks_requested": self.next_request,
                "chunks_pending": len(self.requested) + sum(len(r) for r in self.chunk_outbox),
                "chunk_bytes": self.chunk_bytes, "packets_in": sum(self.counts.values()),
                "zombie_lists": self.counts.get(T_ZOMBIE_LIST, 0), "link": dict(self.link.stats), "rtt_ms": self.link.rtt_ms,
                "denied": self.denied, "kicked": self.kicked, "closed": self.closed_reason}

    def packet_rates(self, since: dict | None = None, seconds: float | None = None) -> dict:
        """Packets per second by type id since an earlier `dict(bot.counts)` snapshot, over `seconds`."""
        base = since or {}
        span = seconds or max(time.monotonic() - self.t_start, 1e-6)
        return {t: round((n - base.get(t, 0)) / span, 3) for t, n in sorted(self.counts.items()) if n - base.get(t, 0)}

    # ------------------------------------------------------------ script
    def run_script(self, script: dict | str | Path, strict=False, log=None) -> dict:
        """Run a pzr-input/1 script (see BOT.md for the supported ops). Returns {"ok", "steps", "failed_step"}."""
        return ScriptRunner(self, script, strict=strict, log=log or self.log).run()


TYPE_SENDING = {T_PLAYER_UPDATE: (W.RELIABLE_ORDERED, 5), T_STATE: (W.RELIABLE_ORDERED, 0),
                T_CHECKSUM: (W.RELIABLE_ORDERED, 0), T_LOGIN: (W.RELIABLE_ORDERED, 0), T_QUEUE: (W.RELIABLE_ORDERED, 0),
                T_QUEUE_DONE: (W.RELIABLE_ORDERED, 0), T_PROFILE: (W.RELIABLE_ORDERED, 0),
                T_CREATE: (W.RELIABLE_ORDERED, 0), T_CONNECT: (W.RELIABLE_ORDERED, 0),
                T_DOWNLOAD: (W.RELIABLE, 0), T_CHUNK_REQUESTS: (W.RELIABLE, 0), T_CHUNK_STATE_REQUEST: (W.RELIABLE, 0),
                T_CLIENT_COMMAND: (W.RELIABLE, 0), T_TIME_SYNC: (W.RELIABLE, 0), T_SCOREBOARD: (W.RELIABLE, 0),
                T_SYNC_PERKS: (W.RELIABLE, 0), T_SYNC_RADIO_FREQ: (W.RELIABLE, 0), T_GET_MOD_DATA: (W.RELIABLE, 0),
                T_ISO_REGION_REQUEST: (W.RELIABLE, 0), T_RADIO_SERVER_DATA: (W.RELIABLE, 0), T_FISHING_DATA: (W.RELIABLE, 0)}


def _lua_value(v):
    """(value type, value) for a Lua command argument: numbers as f64, bools, strings, nested dicts as tables."""
    if isinstance(v, bool):
        return [3, 1 if v else 0]
    if isinstance(v, (int, float)):
        return [1, float(v)]
    if isinstance(v, dict):
        return [2, [[0, k, *_lua_value(x)] for k, x in v.items()]]
    return [0, str(v)]


def _table_get(table, key):
    for kt, k, vt, v in table or []:
        if k == key:
            return v
    return None


# ---------------------------------------------------------------- scripts (tool-formats section 2, bot subset)

class ScriptRunner:
    """Runs pzr-input/1 steps on a bot. Supported ops: wait, wait_for (world_loaded, player_near, hour_at_least,
    seconds_in_world_at_least), key, key_down, key_up (w a s d and the arrows), log, checkpoint (position as JSON, no
    screenshot), and the bot ops walk_to, stand, client_command, wait_chunks. Mouse, scroll and text steps are
    skipped with a warning (an error with strict=True)."""

    SKIPPED_OPS = {"click", "mouse_move", "mouse_down", "mouse_up", "scroll", "text"}

    def __init__(self, bot: Bot, script, strict=False, log=print):
        if isinstance(script, (str, Path)):
            script = json.loads(Path(script).read_text())
        if script.get("format") != SCRIPT_FORMAT:
            raise BotError(f"script format must be {SCRIPT_FORMAT}, got {script.get('format')!r}")
        self.bot, self.script, self.strict, self.log = bot, script, strict, log
        self.checkpoints = []

    def run(self) -> dict:
        t0 = time.monotonic()
        limit = self.script.get("timeout_s", 3600)
        failed = None
        done = 0
        try:
            for i, step in enumerate(self.script.get("steps", [])):
                if time.monotonic() - t0 > limit:
                    raise BotError("script timeout")
                self._step(i, step)
                done += 1
        except BotError as e:
            failed = (done, str(e))
            self.log(f"script failed at step {done}: {e}")
        finally:
            self.bot.stand()
        return {"format": "pzr-input-result/1", "producer": "bot", "name": self.script.get("name", ""),
                "ok": failed is None, "steps": done, "failed_step": failed, "wall_s": round(time.monotonic() - t0, 2),
                "checkpoints": self.checkpoints}

    def _step(self, i, step):
        op = step["op"]
        handler = getattr(self, "op_" + op, None)
        if handler is None:
            if op in self.SKIPPED_OPS and not self.strict:
                self.log(f"step {i}: {op} needs a screen and is skipped by the bot")
                return
            raise BotError(f"step {i}: op {op!r} is not supported by the bot")
        handler(step)

    def op_wait(self, s):
        self.bot.sleep(float(s["seconds"]))

    def op_log(self, s):
        self.log(s.get("message", ""))

    def op_wait_for(self, s):
        cond = s["cond"]
        (key, value), = cond.items()
        bot = self.bot
        tests = {
            "world_loaded": lambda: bot.phase == "in_world" and bool(bot.chunks_loaded) == bool(value),
            "player_near": lambda: bot.distance_to(value["x"], value["y"]) <= value["radius"] and (bot.z == value.get("z", bot.z)),
            "hour_at_least": lambda: bot.clock_hour is not None and bot.clock_hour >= float(value),
            "seconds_in_world_at_least": lambda: bot.world_since is not None and time.monotonic() - bot.world_since >= float(value),
        }
        if key not in tests:
            raise BotError(f"condition {key!r} is not supported by the bot")
        if not bot.wait_until(tests[key], float(s["timeout_s"]), key):
            raise BotError(f"wait_for {cond} timed out")

    def op_key(self, s):
        key = s["key"]
        if key not in KEY_VECTORS:
            self.log(f"key {key!r} has no meaning for the bot; ignored")
            return
        with self.bot.cv:
            self.bot.keys_down.add(key)
        self.bot.sleep(float(s.get("hold_s", 0.1)))
        with self.bot.cv:
            self.bot.keys_down.discard(key)

    def op_key_down(self, s):
        if s["key"] in KEY_VECTORS:
            with self.bot.cv:
                self.bot.keys_down.add(s["key"])

    def op_key_up(self, s):
        with self.bot.cv:
            self.bot.keys_down.discard(s["key"])

    def op_walk_to(self, s):
        if s.get("wait", True):
            if not self.bot.walk_to_and_wait(s["x"], s["y"], s.get("timeout_s")):
                raise BotError(f"walk_to {s['x']},{s['y']} did not arrive")
        else:
            self.bot.walk_to(s["x"], s["y"])

    def op_stand(self, s):
        self.bot.stand()

    def op_client_command(self, s):
        self.bot.send_command(s["module"], s["command"], s.get("args"))

    def op_wait_chunks(self, s):
        if not self.bot.wait_for_world(float(s.get("timeout_s", 120)), s.get("count")):
            raise BotError("chunks did not arrive")

    def op_checkpoint(self, s):
        st = self.bot.status()
        self.checkpoints.append({"name": s.get("name", ""), "player": st["player"], "chunks_loaded": st["chunks_loaded"],
                                 "t_s": round(time.monotonic() - self.bot.t_start, 2)})
        self.log("checkpoint " + json.dumps(self.checkpoints[-1]))


# ---------------------------------------------------------------- observation helpers for harnesses

class LogTail:
    """Follow a text file another program writes (the server's console log, a Lua-mod output file).

        tail = LogTail(path)             # remembers the end of the file now
        tail.wait_for(r"\\bplayer\\b", timeout=30)   # first new line that matches, or None
        tail.lines()                     # every new line since the last call
        tail.json_lines()                # new lines that parse as JSON objects (oracle-mod output)"""

    def __init__(self, path, from_start=False):
        self.path = Path(path)
        self.pos = 0 if from_start or not self.path.exists() else self.path.stat().st_size
        self.partial = ""

    def lines(self) -> list:
        if not self.path.exists():
            return []
        with open(self.path, "r", errors="replace") as f:
            f.seek(self.pos)
            text = self.partial + f.read()
            self.pos = f.tell()
        *whole, self.partial = text.split("\n")
        return whole

    def json_lines(self) -> list:
        out = []
        for line in self.lines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if isinstance(row, dict):
                out.append(row)
        return out

    def wait_for(self, pattern, timeout=30.0):
        import re
        rx = re.compile(pattern)
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            for line in self.lines():
                if rx.search(line):
                    return line
            time.sleep(0.2)
        return None


# ---------------------------------------------------------------- command line

def parse_checksums(text):
    if not text:
        return None
    if text.endswith(".json") or Path(text).exists():
        return json.loads(Path(text).read_text())
    return dict(item.split("=", 1) for item in text.split(","))


def checksums_from_capture(path):
    """The digests a stock client of the same install sent (kind 1 of packet 0) in a capture directory."""
    import session as S
    dec = S.Decoder()
    for row in S.read_capture(path):
        _, events = dec.feed(row)
        for e in events:
            if e.kind == S.KIND_GAME and e.type_id == T_CHECKSUM and e.dir == "c2s":
                d, _ = P.decode_body("c2s", T_CHECKSUM, e.body)
                if d and d.get("kind") == 1:
                    return {k: d[k] for k in ("lua", "script", "anim")}
    raise BotError(f"no checksum packet in {path}")


def build_parser():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int)
    ap.add_argument("--user", default="pzrbot")
    ap.add_argument("--password", default="pzrbot1")
    ap.add_argument("--forename", default="Bot")
    ap.add_argument("--surname", default="Walker")
    ap.add_argument("--female", action="store_true")
    ap.add_argument("--profession", default=CC.DEFAULT_PROFESSION)
    ap.add_argument("--trait", action="append", default=[], help="trait type name; repeat for several")
    ap.add_argument("--boost", action="append", default=[], help="Perk=level experience boost of the description (repeatable; env PZR_BOT_BOOSTS=\"Perk=level,Perk=level\" does the same)")
    ap.add_argument("--region", default=CC.DEFAULT_REGION)
    ap.add_argument("--hair")
    ap.add_argument("--beard")
    ap.add_argument("--checksums", help="lua=..,script=..,anim=.. or a json file; default none (server option DoLuaChecksum=false)")
    ap.add_argument("--checksums-from", help="a capture directory of a stock client of the same install")
    ap.add_argument("--view-range", type=int, default=VIEW_RANGE)
    ap.add_argument("--no-chunks", action="store_true", help="do not request map chunks")
    ap.add_argument("--script", help="a pzr-input/1 script to run once in the world")
    ap.add_argument("--walk-to", help="x,y to walk to once in the world")
    ap.add_argument("--duration", type=float, default=0, help="stay in the world this many seconds after the script or walk")
    ap.add_argument("--stay", action="store_true", help="after the script or walk, stay connected until killed")
    ap.add_argument("--connect-timeout", type=float, default=120)
    ap.add_argument("--world-timeout", type=float, default=180)
    ap.add_argument("--status-file", help="append a JSON status line here every --status-every seconds")
    ap.add_argument("--status-every", type=float, default=2.0)
    ap.add_argument("--quiet", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    return ap


def main(argv=None):
    a = build_parser().parse_args(argv)
    if a.self_test:
        sys.path.insert(0, str(HERE.parents[1] / "tests"))
        suite = unittest.defaultTestLoader.loadTestsFromName("test_bot")
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    if a.port is None:
        raise SystemExit("--port is required")
    signal.signal(signal.SIGTERM, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    say = (lambda m: None) if a.quiet else (lambda m: print(m, flush=True))
    checks = checksums_from_capture(a.checksums_from) if a.checksums_from else parse_checksums(a.checksums)
    spec = CC.CharacterSpec(forename=a.forename, surname=a.surname, female=a.female, profession=a.profession,
                            traits=a.trait, region=a.region, hair=a.hair or "", beard=a.beard or "",
                            boosts=dict((x.split("=")[0], int(x.split("=")[1])) for x in (a.boost + [b for b in os.environ.get("PZR_BOT_BOOSTS", "").split(",") if b])))
    bot = Bot(a.host, a.port, a.user, a.password, character=spec, view_range=a.view_range, checksums=checks,
              request_chunks=not a.no_chunks, log=say)
    status = open(a.status_file, "a", buffering=1) if a.status_file else None
    stop = threading.Event()

    def report():
        while not stop.wait(a.status_every):
            line = json.dumps(bot.status(), separators=(",", ":"))
            status.write(line + "\n")
    try:
        bot.connect(a.connect_timeout)
        say(f"{a.user}: in the world at {bot.x:.1f},{bot.y:.1f},{bot.z:.0f}")
        if status:
            threading.Thread(target=report, daemon=True).start()
        if not a.no_chunks and not bot.wait_for_world(a.world_timeout):
            say(f"{a.user}: only {len(bot.chunks_loaded)} of {bot.chunks_requested_total()} chunks arrived")
        else:
            say(f"{a.user}: world loaded ({len(bot.chunks_loaded)} chunks, {bot.chunk_bytes // 1024} KB)")
        if status:
            status.write(json.dumps(bot.status(), separators=(",", ":")) + "\n")
        result = None
        if a.walk_to:
            x, y = (float(v) for v in a.walk_to.split(","))
            bot.walk_to_and_wait(x, y)
        if a.script:
            result = bot.run_script(a.script, log=say)
            say(json.dumps(result))
        if a.duration > 0:
            bot.sleep(a.duration)
        if a.stay or not (a.script or a.walk_to or a.duration > 0):
            while not bot.closed_reason and not bot.kicked:
                bot.sleep(1.0)
        return 0 if (result is None or result["ok"]) else 1
    except BotError as e:
        say(f"{a.user}: {e}")
        return 2
    except KeyboardInterrupt:
        return 0
    finally:
        stop.set()
        bot.close()
        if status:
            status.write(json.dumps(bot.status(), separators=(",", ":")) + "\n")
            status.close()


if __name__ == "__main__":
    sys.exit(main())
