"""Self-tests for tools/protocol/bot.py and charcreate.py. Standard library only; no game, no real server.

Run: python3 -m unittest tests/test_bot.py     (or: python3 tools/protocol/bot.py --self-test)

The bot talks to a small fake world server on a loopback UDP port that speaks just enough of the login exchange: the
RakNet set-up, connection details, saved characters, the queue, data sets, character creation (it "chooses" a spawn
point), player connect, chunk requests (it answers with chunk pieces) and player updates (it records them).
"""
import json
import socket
import struct
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "protocol"))
sys.path.insert(0, str(REPO / "tools" / "bench"))

import bot as B  # noqa: E402
import botfleet as BF  # noqa: E402
import charcreate as CC  # noqa: E402
import packets as P  # noqa: E402
import roundtrip as RT  # noqa: E402
import wire as W  # noqa: E402

SPAWN = (10640.5, 9400.5, 0.0)
CAPTURES = REPO / ".local" / "captures"


# ---------------------------------------------------------------- the fake server

class FakeWorldServer(threading.Thread):
    """One-client server for the bot tests. Behaviour switches: `deny` (answer a login with access denied),
    `drop_login_ack` (ignore the first login datagram so the bot has to resend it), `kick_after_connect`."""

    def __init__(self, deny=None, drop_first_login=False, kick_after_connect=False):
        super().__init__(daemon=True)
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.settimeout(0.05)
        self.port = self.sock.getsockname()[1]
        self.stop_flag = False
        self.client = None
        self.number = 0
        self.rel = 0
        self.order = {}
        self.reasm = W.Reassembler()
        self.seen = set()
        self.deny, self.drop_first_login, self.kick_after_connect = deny, drop_first_login, kick_after_connect
        self.dropped = 0
        self.received = []          # (type id, body) of every game packet from the client, in arrival order
        self.chunk_requests = []
        self.updates = []
        self.acks = 0

    # ---- wire
    def send(self, payload, reliability=W.RELIABLE_ORDERED, channel=0):
        f = W.Frame(reliability, payload)
        if reliability in W.HAS_RELIABLE_INDEX:
            f.reliable_index, self.rel = self.rel, self.rel + 1
        if reliability in W.HAS_ORDER_INDEX:
            n = self.order.get(channel, 0)
            f.order_index, f.order_channel, self.order[channel] = n, channel, n + 1
        d = W.DataDatagram(0x84, self.number, [f])
        self.number += 1
        self.sock.sendto(W.encode_datagram(d), self.client)

    def game(self, type_id, body, reliability=W.RELIABLE_ORDERED, channel=0):
        self.send(bytes([W.GAME_PACKET]) + type_id.to_bytes(2, "big") + body, reliability, channel)

    def run(self):
        while not self.stop_flag:
            try:
                data, addr = self.sock.recvfrom(65535)
            except socket.timeout:
                continue
            self.client = addr
            if data[0] == W.OPEN_REQUEST_1:
                self.sock.sendto(bytes([W.OPEN_REPLY_1]) + W.OFFLINE_MAGIC + (1).to_bytes(8, "big") + b"\0"
                                 + (1492).to_bytes(2, "big"), addr)
            elif data[0] == W.OPEN_REQUEST_2:
                self.sock.sendto(bytes([W.OPEN_REPLY_2]) + W.OFFLINE_MAGIC + (1).to_bytes(8, "big")
                                 + W.encode_address(*addr) + (1492).to_bytes(2, "big") + b"\0", addr)
            else:
                self.on_datagram(data)

    def on_datagram(self, data):
        x = W.decode_datagram(data)
        if isinstance(x, W.AckDatagram):
            self.acks += 1
            return
        if not isinstance(x, W.DataDatagram):
            return
        first_payload = x.frames[0].payload if x.frames else b""
        if self.drop_first_login and first_payload[:3] == bytes([W.GAME_PACKET, 0, 1]) and not self.dropped:
            self.dropped = 1
            return
        self.sock.sendto(W.encode_datagram(W.AckDatagram(0xC0, [W.AckRecord(x.number, x.number)])), self.client)
        for f in x.frames:
            if f.reliable_index is not None:
                if f.reliable_index in self.seen:
                    continue
                self.seen.add(f.reliable_index)
            whole = self.reasm.push("c2s", f)
            if whole is not None:
                self.on_message(whole)

    # ---- the exchange
    def on_message(self, m):
        if m[0] == W.CONNECTION_REQUEST:
            accepted = {"id": W.CONNECTION_ACCEPTED, "server_address": self.client, "system_index": 0,
                        "internal_addresses": [("127.0.0.1", 0)] * W.INTERNAL_ADDRESS_COUNT, "time_a": 0, "time_b": 0}
            self.send(W.encode_internal(accepted))
        elif m[0] == W.GAME_PACKET:
            tid, body = P.split_envelope(m)
            self.received.append((tid, body))
            self.on_game(tid, body)

    def details(self):
        role = {"name": "user", "description": "", "color": [0.9, 0.9, 0.9, 1.0], "position": 2000, "capabilities": [1],
                "read_only": 1}
        d = {"is_host": 0, "max_players": 8, "steam_relay": 0, "player_slot": 0, "role": role, "map": "Muldraugh, KY",
             "mods": [], "start": [10745, 9412, 0], "options": [["Open", "true"]]}
        return RT.write_connection_details(d) + b"\x00" * 20

    def on_game(self, tid, body):
        if tid == 1:
            if self.deny:
                self.game(102, P.encode_body("s2c", 102, {"reason": self.deny}), W.RELIABLE)
                return
            region = P.encode_body("s2c", 117, {"index": 1, "table": [[0, "name", 0, "Muldraugh, KY"]]})
            self.game(117, region, W.RELIABLE)
            data = self.details()
            self.game(43, bytes([3, 0]) + struct.pack(">iii", len(data), 0, len(data)) + data, W.RELIABLE)
        elif tid == 4:
            self.game(4, bytes([0, body[0]]))
        elif tid == 2:
            self.game(2, bytes([1]))
        elif tid == 43 and body[0] == 1:
            self.game(43, bytes([2, body[1]]) + b"\x00\x00", W.RELIABLE)
        elif tid == 0:
            self.game(0, struct.pack(">H", 1) + b"\x01\x01\x01")
        elif tid == 5:
            self.game(5, bytes([0, 1, 1]) + bytes(8) + struct.pack(">fff", *SPAWN) + bytes(40))
        elif tid == 3:
            self.game(3, body)
        elif tid == 6:
            self.game(7, struct.pack(">hBh", -1, 0, 0) + bytes(20))
            if self.kick_after_connect:
                self.game(115, struct.pack(">H", 4) + b"test", W.RELIABLE)
        elif tid == 41:
            rows = P.decode_body("c2s", 41, body)[0]["requests"]
            self.chunk_requests += rows
            for number, cx, cy, _ in rows:
                blob = bytes(100)
                self.game(40, struct.pack(">iiiiii", number, 1, 0, len(blob), 0, len(blob)) + blob, W.RELIABLE, 4)
        elif tid == 13:
            self.updates.append(P.decode_body("c2s", 13, body)[0])

    def stop(self):
        self.stop_flag = True
        self.join(2)
        self.sock.close()


def run_server(**kw):
    s = FakeWorldServer(**kw)
    s.start()
    return s


# ---------------------------------------------------------------- tests

class CharacterCreationTests(unittest.TestCase):
    def test_request_round_trips_with_every_parameter(self):
        spec = CC.CharacterSpec(forename="Ada", surname="Lovelace", female=True, profession="base:fireofficer",
                                traits=["Brave", "Lucky"], hair="Long", skin_texture=1, hair_color=(1, 2, 3), slot=1)
        back = CC.parse_request(CC.build_request(spec))
        self.assertEqual((back.forename, back.surname, back.female, back.profession, back.traits, back.hair, back.slot),
                         ("Ada", "Lovelace", True, "base:fireofficer", ["Brave", "Lucky"], "Long", 1))
        self.assertEqual((back.skin_texture, back.hair_color), (1, (1, 2, 3)))

    def test_a_man_has_a_beard_field_and_a_woman_has_none(self):
        man = CC.parse_request(CC.build_request(CC.CharacterSpec(female=False, beard="Goatee")))
        woman = CC.parse_request(CC.build_request(CC.CharacterSpec(female=True, beard="ignored")))
        self.assertEqual(man.beard, "Goatee")
        self.assertEqual(woman.beard, "")

    def test_reply_position_is_read(self):
        body = bytes([0, 1, 1]) + bytes(8) + struct.pack(">fff", 10776.5, 9764.5, 0.0) + bytes(100)
        self.assertEqual(CC.parse_reply(body), {"slot": 0, "x": 10776.5, "y": 9764.5, "z": 0.0, "bytes": len(body)})
        with self.assertRaises(ValueError):
            CC.parse_reply(b"\x00\x01")

    @unittest.skipUnless((CAPTURES / "cap12").exists(), "needs the stock capture cap12 (.local)")
    def test_stock_requests_are_reproduced_byte_for_byte(self):
        import session as S
        dec = S.Decoder()
        found = 0
        for cap in ("cap10", "cap11", "cap12"):
            if not (CAPTURES / cap).exists():
                continue
            for row in S.read_capture(CAPTURES / cap):
                _, events = dec.feed(row)
                for e in events:
                    if e.kind == S.KIND_GAME and e.type_id == 5 and e.dir == "c2s":
                        self.assertEqual(CC.build_request(CC.parse_request(e.body)), e.body)
                        found += 1
        self.assertGreaterEqual(found, 1)


class BotAgainstFakeServer(unittest.TestCase):
    def setUp(self):
        self.server = run_server()
        self.bots = []

    def tearDown(self):
        for b in self.bots:
            b.close()
        self.server.stop()

    def bot(self, **kw):
        b = B.Bot("127.0.0.1", self.server.port, kw.pop("user", "tester"), update_idle_s=0.05, update_moving_s=0.05, **kw)
        self.bots.append(b)
        return b

    def test_login_creates_the_character_and_takes_the_server_chosen_position(self):
        b = self.bot(forename="Zed", profession="base:unemployed")
        b.connect(timeout=15)
        self.assertEqual(b.phase, "in_world")
        self.assertEqual((b.x, b.y, b.z), SPAWN)
        self.assertEqual(b.details["map"], "Muldraugh, KY")
        self.assertEqual([r["name"] for r in b.regions], ["Muldraugh, KY"])
        created = [CC.parse_request(body) for tid, body in self.server.received if tid == 5]
        self.assertEqual(created[0].forename, "Zed")
        order = [tid for tid, _ in self.server.received]
        self.assertLess(order.index(1), order.index(2))
        self.assertLess(order.index(2), order.index(5))
        self.assertLess(order.index(5), order.index(6))

    def test_the_world_around_the_spawn_point_is_requested_and_loaded(self):
        b = self.bot()
        b.connect(timeout=15)
        self.assertTrue(b.wait_for_world(timeout=15))
        cx, cy = b.chunk_of(*SPAWN[:2])
        asked = {(x, y) for _, x, y, _ in self.server.chunk_requests}
        self.assertEqual(len(asked), 169)
        self.assertIn((cx, cy), asked)
        self.assertEqual(self.server.chunk_requests[0][1:3], [cx, cy])             # the middle one first
        self.assertEqual([r[0] for r in self.server.chunk_requests], list(range(169)))
        self.assertEqual(len(b.chunks_loaded), 169)

    def test_player_updates_flow_and_walking_changes_the_position(self):
        b = self.bot()
        b.connect(timeout=15)
        time.sleep(0.4)
        still = [u for u in list(self.server.updates) if u["flags"] == B.FLAGS_STANDING]
        self.assertTrue(still)
        self.assertEqual((still[0]["x"], still[0]["y"]), SPAWN[:2])
        self.assertTrue(b.walk_to_and_wait(SPAWN[0] + 3, SPAWN[1], timeout=10))
        moving = [u for u in self.server.updates if u["flags"] == B.FLAGS_MOVING]
        self.assertTrue(moving)
        self.assertAlmostEqual(moving[0]["move_direction"], 0.0, places=2)
        self.assertTrue(b.wait_until(lambda: not b.moving, 5))
        self.assertAlmostEqual(b.x, SPAWN[0] + 3, places=2)
        b.sleep(0.2)
        self.assertEqual(self.server.updates[-1]["flags"], B.FLAGS_STANDING)

    def test_walking_into_a_new_chunk_requests_the_new_chunks(self):
        b = self.bot()
        b.connect(timeout=15)
        self.assertTrue(b.wait_for_world(timeout=15))
        before = len(self.server.chunk_requests)
        self.assertTrue(b.walk_to_and_wait(SPAWN[0] + 12, SPAWN[1], timeout=20))
        self.assertTrue(b.wait_until(lambda: len(self.server.chunk_requests) > before, 5))
        self.assertTrue(b.wait_for_world(timeout=15))

    def test_script_runs_keys_commands_and_checkpoints(self):
        b = self.bot()
        b.connect(timeout=15)
        script = {"format": "pzr-input/1", "name": "t", "steps": [
            {"op": "wait_for", "cond": {"world_loaded": True}, "timeout_s": 10},
            {"op": "key", "key": "s", "hold_s": 0.5},
            {"op": "click", "x": 0.5, "y": 0.5},
            {"op": "checkpoint", "name": "c1"},
            {"op": "client_command", "module": "M", "command": "go", "args": {"n": 2, "ok": True}},
            {"op": "wait", "seconds": 0.2}]}
        self.assertTrue(b.wait_for_world(timeout=15))
        result = b.run_script(script, log=lambda m: None)
        self.assertTrue(result["ok"], result)
        self.assertGreater(result["checkpoints"][0]["player"][0], SPAWN[0] + 0.3)     # key s: +x +y
        self.assertGreater(result["checkpoints"][0]["player"][1], SPAWN[1] + 0.3)
        sent = [P.decode_body("c2s", 198, body)[0] for tid, body in self.server.received if tid == 198]
        self.assertEqual((sent[0]["module"], sent[0]["command"]), ("M", "go"))
        self.assertEqual({row[1]: row[3] for row in sent[0]["args"]}, {"n": 2.0, "ok": 1})

    def test_script_with_an_unsupported_op_fails_in_strict_mode(self):
        b = self.bot()
        b.connect(timeout=15)
        r = b.run_script({"format": "pzr-input/1", "steps": [{"op": "teleport"}]}, log=lambda m: None)
        self.assertFalse(r["ok"])
        with self.assertRaises(B.BotError):
            B.ScriptRunner(b, {"format": "other/1", "steps": []})

    def test_status_line_has_the_pzr_input_shape(self):
        b = self.bot()
        b.connect(timeout=15)
        b.wait_for_world(timeout=15)
        st = b.status()
        self.assertEqual(st["kind"], "status")
        self.assertTrue(st["world_loaded"])
        self.assertEqual(st["player"], [SPAWN[0], SPAWN[1], SPAWN[2]])
        json.dumps(st)


class BotRefusals(unittest.TestCase):
    def test_access_denied_is_reported(self):
        server = run_server(deny="ClientVersionMismatch##1##2")
        bot = B.Bot("127.0.0.1", server.port, "x")
        try:
            with self.assertRaises(B.BotError) as ctx:
                bot.connect(timeout=10)
            self.assertIn("ClientVersionMismatch", str(ctx.exception))
        finally:
            bot.close()
            server.stop()

    def test_a_lost_datagram_is_sent_again_after_a_second(self):
        server = run_server(drop_first_login=True)
        bot = B.Bot("127.0.0.1", server.port, "x")
        try:
            bot.connect(timeout=15)
            self.assertEqual(bot.phase, "in_world")
            self.assertGreaterEqual(bot.link.stats["resends"], 1)
        finally:
            bot.close()
            server.stop()

    def test_a_kick_ends_the_wait(self):
        server = run_server(kick_after_connect=True)
        bot = B.Bot("127.0.0.1", server.port, "x")
        try:
            bot.connect(timeout=10)
            with self.assertRaises(B.BotError):
                bot.wait_until(lambda: False, 5)
            self.assertEqual(bot.kicked, "test")
        finally:
            bot.close()
            server.stop()


class Helpers(unittest.TestCase):
    def test_log_tail_returns_only_new_lines_and_json_rows(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "log.txt"
            path.write_text("old line\n")
            tail = B.LogTail(path)
            self.assertEqual(tail.lines(), [])
            with open(path, "a") as f:
                f.write('{"kind":"census","zombies":3}\nplain\nhalf')
            self.assertEqual(tail.json_lines(), [{"kind": "census", "zombies": 3}])
            with open(path, "a") as f:
                f.write(" line\n")
            self.assertEqual(tail.lines(), ["half line"])
            self.assertIsNone(tail.wait_for("never", timeout=0.3))

    def test_reliable_layer_orders_and_drops_duplicates(self):
        got = []
        link = B.Link("127.0.0.1", 9)
        link.on_game = lambda t, body: got.append((t, body))
        try:
            def frame(order, tid, rel):
                f = W.Frame(W.RELIABLE_ORDERED, bytes([W.GAME_PACKET]) + tid.to_bytes(2, "big") + b"x")
                f.reliable_index, f.order_index, f.order_channel = rel, order, 0
                return f
            link._on_frame(frame(1, 11, 1))          # arrives early: held back
            self.assertEqual(got, [])
            link._on_frame(frame(0, 10, 0))
            self.assertEqual([t for t, _ in got], [10, 11])
            link._on_frame(frame(0, 10, 0))          # a resend of something already seen
            self.assertEqual(len(got), 2)
            self.assertEqual(link.stats["duplicates"], 1)
        finally:
            link.s.close()

    def test_grid_positions_are_spread_and_centred(self):
        places = BF.grid_positions(20, (1000, 2000), 150)
        self.assertEqual(len(set(places)), 20)
        self.assertEqual(sum(p[0] for p in places) / 20, 1000)
        self.assertEqual(BF.grid_positions(1, (5, 6), 150), [(5, 6)])

    def test_move_key_vectors_match_the_observed_screen_directions(self):
        self.assertEqual(B.KEY_VECTORS["w"], (-1, -1))
        self.assertEqual(B.KEY_VECTORS["s"], (1, 1))


if __name__ == "__main__":
    unittest.main()
