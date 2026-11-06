"""Self-tests for tools/protocol/{session,pktinspect,sessiondiff,replay}.py. Standard library only.

Run: python3 -m unittest tests/test_protocol_tools.py
No game, no real server and no capture from .local/ is needed: captures are built in a temporary folder with the wire
codecs, and the replay test talks to a small fake server on a loopback UDP port.
"""
import contextlib
import io
import json
import os
import socket
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "protocol"))

import packets as P  # noqa: E402
import pktinspect as I  # noqa: E402
import replay as R  # noqa: E402
import session as S  # noqa: E402
import sessiondiff as D  # noqa: E402
import wire as W  # noqa: E402

CLIENT_A = "127.0.0.1:40001"
CLIENT_B = "127.0.0.1:40002"
LOGIN_TYPE, DENIED_TYPE, CLOCK_TYPE = 1, 102, 106


# ---------------------------------------------------------------- building captures

class CaptureBuilder:
    """Writes a datagrams.jsonl the way proxy.py does, from messages rather than raw bytes."""

    def __init__(self, directory, client=CLIENT_A):
        self.dir = Path(directory)
        self.dir.mkdir(parents=True, exist_ok=True)
        self.rows, self.client, self.seq, self.numbers = [], client, 0, {"c2s": 0, "s2c": 0}

    def datagram(self, t, direction, data, client=None):
        self.seq += 1
        self.rows.append({"seq": self.seq, "ts": 1.0e9 + t, "mono": t, "dir": direction,
                          "client": client or self.client, "len": len(data), "hex": data.hex()})

    def frame(self, t, direction, payload, reliability=W.RELIABLE_ORDERED, channel=0, client=None):
        n = self.numbers[direction]
        self.numbers[direction] += 1
        f = W.Frame(reliability, payload)
        if reliability in W.HAS_RELIABLE_INDEX:
            f.reliable_index = n
        if reliability in W.HAS_ORDER_INDEX:
            f.order_index, f.order_channel = n, channel
        self.datagram(t, direction, W.encode_datagram(W.DataDatagram(0x84, n, [f])), client)

    def game(self, t, direction, type_id, fields=None, raw=None, **kw):
        body = raw if raw is not None else P.encode_body(direction, type_id, fields or {})
        self.frame(t, direction, bytes([W.GAME_PACKET]) + type_id.to_bytes(2, "big") + body, **kw)

    def handshake(self, t, server_guid=111, client_guid=222, port=16261, connected=False):
        self.datagram(t, "c2s", bytes([W.OPEN_REQUEST_1]) + W.OFFLINE_MAGIC + bytes([6]) + b"\0" * (1492 - 28 - 18))
        self.datagram(t + 0.001, "s2c", bytes([W.OPEN_REPLY_1]) + W.OFFLINE_MAGIC + server_guid.to_bytes(8, "big")
                      + b"\0" + (1492).to_bytes(2, "big"))
        self.datagram(t + 0.002, "c2s", bytes([W.OPEN_REQUEST_2]) + W.OFFLINE_MAGIC
                      + W.encode_address("127.0.0.1", port) + (1492).to_bytes(2, "big") + client_guid.to_bytes(8, "big"))
        self.datagram(t + 0.003, "s2c", bytes([W.OPEN_REPLY_2]) + W.OFFLINE_MAGIC + server_guid.to_bytes(8, "big")
                      + W.encode_address("127.0.0.1", 40001) + (1492).to_bytes(2, "big") + b"\0")
        if connected:
            here = [("127.0.0.1", 0)] * W.INTERNAL_ADDRESS_COUNT
            self.frame(t + 0.004, "c2s", W.encode_internal({"id": W.CONNECTION_REQUEST, "guid": client_guid, "time": 1,
                                                            "security": 0}), W.RELIABLE)
            self.frame(t + 0.005, "s2c", W.encode_internal({
                "id": W.CONNECTION_ACCEPTED, "server_address": ("127.0.0.1", 40001), "system_index": 0,
                "internal_addresses": here, "time_a": 1, "time_b": 2}))
            self.frame(t + 0.006, "c2s", W.encode_internal({
                "id": W.NEW_INCOMING_CONNECTION, "server_address": ("127.0.0.1", port), "internal_addresses": here,
                "time_a": 0, "time_b": 3}))

    def login(self, t, user="alice", version="42.22.0"):
        self.game(t, "c2s", LOGIN_TYPE, {"username": user, "password_hash": "h" * 60, "client_version": version,
                                         "auth_type": 1})

    def write(self):
        (self.dir / "datagrams.jsonl").write_text("".join(json.dumps(r, separators=(",", ":")) + "\n" for r in self.rows))
        return self.dir


def simple_session(directory, client=CLIENT_A, clock=9.5, extra_s2c=0, version="42.22.0", port=16261, guid=111,
                   connected=False):
    b = CaptureBuilder(directory, client)
    b.handshake(0.0, server_guid=guid, port=port, connected=connected)
    b.login(0.01, version=version)
    b.game(0.05, "s2c", DENIED_TYPE, {"reason": "ClientVersionMismatch##41.78.16##42.22.0"}, reliability=W.RELIABLE)
    for i in range(extra_s2c):
        b.game(0.06 + i * 0.01, "s2c", 62, raw=b"\x01\x02")
    b.game(5.0, "s2c", CLOCK_TYPE, {"fast_forward": 0, "time_of_day": clock, "nights_survived": 0}, reliability=W.RELIABLE)
    return b.write()


def run_main(module, argv):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = module.main(argv)
    return code, out.getvalue(), err.getvalue()


class TempDirCase(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)


# ---------------------------------------------------------------- session decoding

class DecoderTests(TempDirCase):
    def test_game_packet_is_labelled_and_decoded(self):
        cap = simple_session(self.tmp / "a")
        _, events = S.decode_capture(S.read_capture(cap))
        login = next(e for e in events if e.kind == S.KIND_GAME and e.type_id == LOGIN_TYPE)
        self.assertEqual((login.label, login.dir, login.status), ("login", "c2s", "full"))
        self.assertEqual(login.decoded["username"], "alice")

    def test_offline_messages_are_events_with_fields(self):
        _, events = S.decode_capture(S.read_capture(simple_session(self.tmp / "a")))
        offline = [e for e in events if e.kind == S.KIND_OFFLINE]
        self.assertEqual([e.label for e in offline], ["open request 1", "open reply 1", "open request 2", "open reply 2"])
        self.assertEqual(offline[1].decoded["server_guid"], 111)

    def test_split_message_comes_out_whole_at_the_last_piece(self):
        b = CaptureBuilder(self.tmp / "s")
        payload = bytes([W.GAME_PACKET]) + (125).to_bytes(2, "big") + bytes(range(256)) * 12
        for index, start in enumerate(range(0, len(payload), 1432)):
            f = W.Frame(W.RELIABLE, payload[start:start + 1432], reliable_index=index)
            f.split = (3, 7, index)
            b.datagram(1.0 + index * 0.1, "s2c", W.encode_datagram(W.DataDatagram(0x84, index, [f])))
        _, events = S.decode_capture(S.read_capture(b.write()))
        self.assertEqual(len(events), 1)
        ev = events[0]
        self.assertEqual((ev.type_id, ev.pieces, len(ev.body)), (125, 3, len(payload) - 3))
        self.assertLess(ev.t_first, ev.t)

    def test_ack_and_pieces_make_datagram_records(self):
        b = CaptureBuilder(self.tmp / "k")
        b.datagram(0.0, "s2c", W.encode_datagram(W.AckDatagram(0xC0, [W.AckRecord(3, 5), W.AckRecord(9, 9)])))
        records, events = S.decode_capture(S.read_capture(b.write()))
        self.assertEqual((records[0].kind, records[0].summary, events), ("ack", "3-5,9", []))

    def test_sessions_are_split_by_client_address(self):
        b = CaptureBuilder(self.tmp / "m")
        b.handshake(0.0)
        b.client = CLIENT_B
        b.handshake(2.0)
        _, events = S.decode_capture(S.read_capture(b.write()))
        self.assertEqual(list(S.split_sessions(events)), [CLIENT_A, CLIENT_B])


# ---------------------------------------------------------------- inspector

class InspectorTests(TempDirCase):
    def setUp(self):
        super().setUp()
        self.cap = simple_session(self.tmp / "cap", extra_s2c=2)

    def lines(self, *argv):
        code, out, _ = run_main(I, [str(self.cap), *argv])
        self.assertEqual(code, 0)
        return out.splitlines()

    def test_default_timeline_lists_every_message_in_time_order(self):
        lines = self.lines()
        self.assertTrue(any("[  1] login" in l and "alice" in l for l in lines))
        times = [float(l.split()[0]) for l in lines]
        self.assertEqual(times, sorted(times))

    def test_type_filter_by_id_and_by_label(self):
        self.assertEqual(len(self.lines("--type", "1", "--game-only")), 1)
        self.assertEqual(len(self.lines("--type", "login,access denied")), 2)
        self.assertEqual(len(self.lines("--type", "open request")), 2)

    def test_direction_and_time_filters(self):
        self.assertTrue(all(" s2c " in l for l in self.lines("--dir", "s2c")))
        late = self.lines("--from", "1")
        self.assertEqual(len(late), 1)
        self.assertIn("sync clock", late[0])
        self.assertEqual(len(self.lines("--to", "0.004")), 4)

    def test_search_finds_text_in_decoded_strings_and_raw_bodies(self):
        self.assertEqual(len(self.lines("--search", "ALICE")), 1)
        self.assertEqual(len(self.lines("--search", "versionmismatch")), 1)
        self.assertEqual(self.lines("--search", "no-such-text"), [])

    def test_undecoded_packets_show_hex_and_limit_applies(self):
        undecoded = self.lines("--type", "62")
        self.assertIn("hex 0102", undecoded[0])
        self.assertEqual(len(self.lines("--limit", "3")), 3)

    def test_datagram_level_shows_every_datagram(self):
        self.assertEqual(len(self.lines("--level", "datagrams")), 4 + 1 + 1 + 2 + 1)
        both = self.lines("--level", "both", "--type", "login")
        self.assertTrue(any("dgram data" in l for l in both) and any("[  1] login" in l for l in both))

    def test_summary_has_counts_types_phases_and_windows(self):
        code, out, _ = run_main(I, [str(self.cap), "--summary"])
        self.assertEqual(code, 0)
        for text in ("datagrams,", "packets by direction and type", "login sent", "access denied", "traffic per 10 s"):
            self.assertIn(text, out)

    def test_json_lines_are_parseable(self):
        _, out, _ = run_main(I, [str(self.cap), "--json", "--type", "login"])
        row = json.loads(out.splitlines()[0])
        self.assertEqual((row["type"], row["fields"]["username"]), (LOGIN_TYPE, "alice"))

    def test_tail_rows_follows_a_file_that_grows(self):
        path = self.tmp / "grow" / "datagrams.jsonl"
        path.parent.mkdir()
        rows = [json.dumps({"seq": i}) + "\n" for i in range(1, 4)]
        stop = []

        def writer():
            time.sleep(0.2)
            with open(path, "w", buffering=1) as f:
                for r in rows:
                    f.write(r)
                    time.sleep(0.05)
            time.sleep(0.2)
            stop.append(1)

        t = threading.Thread(target=writer)
        t.start()
        got = list(I.tail_rows(path, lambda: bool(stop), 0))
        t.join()
        self.assertEqual([r["seq"] for r in got], [1, 2, 3])

    def test_live_mode_prints_what_passes_through_the_proxy(self):
        server = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        server.bind(("127.0.0.1", 0))
        server.settimeout(5)
        listen = free_udp_port()
        out_dir = self.tmp / "live"
        buf = io.StringIO()
        old = (I.signal.getsignal(I.signal.SIGINT), I.signal.getsignal(I.signal.SIGTERM))
        # signal handlers can only be set in the main thread: run the live mode here, send from a helper thread
        def send():
            time.sleep(1.2)
            c = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            c.sendto(bytes([W.OPEN_REQUEST_1]) + W.OFFLINE_MAGIC + bytes([6]) + b"\0" * 8, ("127.0.0.1", listen))
            data, addr = server.recvfrom(2048)
            server.sendto(bytes([W.OPEN_REPLY_1]) + W.OFFLINE_MAGIC + (7).to_bytes(8, "big") + b"\0\x05\xd4", addr)

        helper = threading.Thread(target=send)
        helper.start()
        try:
            with contextlib.redirect_stdout(buf):
                code = I.main(["--live", "--listen", str(listen), "--server", f"127.0.0.1:{server.getsockname()[1]}",
                               "--out", str(out_dir), "--duration", "4"])
        finally:
            I.signal.signal(I.signal.SIGINT, old[0])
            I.signal.signal(I.signal.SIGTERM, old[1])
            helper.join()
            server.close()
        self.assertEqual(code, 0)
        self.assertIn("open request 1", buf.getvalue())
        self.assertIn("open reply 1", buf.getvalue())


def free_udp_port():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


# ---------------------------------------------------------------- session diff

class SessionDiffTests(TempDirCase):
    CONFIG = REPO / "tools" / "protocol" / "volatile_fields.toml"

    def diff(self, a, b, *argv):
        return run_main(D, [str(a), str(b), "--config", str(self.CONFIG), *argv])

    def test_a_capture_equals_itself(self):
        a = simple_session(self.tmp / "a")
        code, out, _ = self.diff(a, a)
        self.assertEqual(code, 0)
        self.assertIn("verdict: IDENTICAL", out)

    def test_volatile_fields_are_ignored_and_explained(self):
        a = simple_session(self.tmp / "a", clock=9.5, port=16261, guid=111)
        b = simple_session(self.tmp / "b", clock=9.9, port=16999, guid=222, client=CLIENT_B)
        code, out, _ = self.diff(a, b)
        self.assertEqual(code, 0, out)
        self.assertIn("game clock of the server", out)
        self.assertIn("server GUID is random", out)
        code, out, _ = self.diff(a, b, "--no-volatile")
        self.assertEqual(code, 1)
        self.assertIn("time_of_day", out)

    def test_changed_field_is_reported_with_both_values(self):
        a = simple_session(self.tmp / "a")
        b = simple_session(self.tmp / "b", version="41.78.16")
        code, out, _ = self.diff(a, b)
        self.assertEqual(code, 1)
        self.assertIn("login client_version", out)
        self.assertIn("'42.22.0'", out)
        self.assertIn("'41.78.16'", out)

    def test_missing_and_extra_packets_are_found_with_first_divergence(self):
        a = simple_session(self.tmp / "a", extra_s2c=2)
        b = simple_session(self.tmp / "b", extra_s2c=0)
        code, out, _ = self.diff(a, b)
        self.assertEqual(code, 1)
        self.assertIn("first divergence: missing [62] animal update unreliable", out)
        self.assertIn("missing: 2", out)
        code, out, _ = self.diff(b, a)
        self.assertIn("extra: 2", out)

    def test_exclude_option_removes_a_type_from_the_comparison(self):
        a = simple_session(self.tmp / "a", extra_s2c=2)
        b = simple_session(self.tmp / "b")
        self.assertEqual(self.diff(a, b, "--exclude", "s2c:62")[0], 0)

    def test_by_type_mode_applies_count_tolerance(self):
        a = simple_session(self.tmp / "a", extra_s2c=10)
        b = simple_session(self.tmp / "b", extra_s2c=9)
        self.assertEqual(self.diff(a, b, "--by-type")[0], 1)
        self.assertEqual(self.diff(a, b, "--by-type", "--count-tolerance", "0.2")[0], 0)

    def test_session_count_difference_is_a_divergence(self):
        a = simple_session(self.tmp / "a")
        b = CaptureBuilder(self.tmp / "b")
        for client, t in ((CLIENT_A, 0.0), (CLIENT_B, 1.0)):
            b.client = client
            b.handshake(t)
            b.login(t + 0.01)
        b.write()
        code, out, _ = self.diff(a, self.tmp / "b")
        self.assertEqual(code, 1)
        self.assertIn("session count differs", out)

    def test_unreadable_input_exits_with_2(self):
        code, _, err = self.diff(self.tmp / "none", self.tmp / "none")
        self.assertEqual(code, 2)
        self.assertIn("sessiondiff", err)

    def test_config_entry_without_a_reason_is_refused(self):
        bad = self.tmp / "bad.toml"
        bad.write_text('[[volatile]]\npacket = "s2c:1"\nfields = ["x"]\n')
        with self.assertRaises(ValueError):
            D.load_config(bad)

    def test_periodic_packets_ignore_count_but_compare_values(self):
        cfg = D.load_config(self.CONFIG)
        a = simple_session(self.tmp / "a")
        extra = CaptureBuilder(self.tmp / "b")
        extra.handshake(0.0)
        extra.login(0.01)
        extra.game(0.05, "s2c", DENIED_TYPE, {"reason": "ClientVersionMismatch##41.78.16##42.22.0"}, reliability=W.RELIABLE)
        for i in range(4):
            extra.game(5.0 + i, "s2c", CLOCK_TYPE, {"fast_forward": 1, "time_of_day": 9.5, "nights_survived": 0},
                       reliability=W.RELIABLE)
        extra.write()
        code, out, _ = self.diff(a, extra.dir)
        self.assertEqual(code, 1)
        self.assertIn("periodic, count not compared", out)
        self.assertIn("sync clock fast_forward", out)
        self.assertIsNotNone(cfg.periodic_reason("s2c", "106"))

    def test_byte_regions_handle_replacement_insertion_and_deletion(self):
        base = bytes(range(200))
        replaced = base[:50] + b"XY" + base[52:]
        self.assertEqual([(i, a, b) for i, _, a, b in D.byte_regions(base, replaced)], [(50, base[50:52], b"XY")])
        inserted = base[:80] + b"abc" + base[80:]
        self.assertEqual([(i, j, a, b) for i, j, a, b in D.byte_regions(base, inserted)], [(80, 80, b"", b"abc")])
        self.assertEqual(D.byte_regions(base, base), [])
        self.assertEqual(len(D.byte_regions(base, base[:150])), 1)

    def test_download_streams_compare_by_name_of_the_changed_value(self):
        def capture(name, port):
            b = CaptureBuilder(self.tmp / name)
            blob = b"\x00\x0bDefaultPort\x00\x05" + port + bytes(range(60)) * 3
            for offset in range(0, len(blob), 64):
                chunk = blob[offset:offset + 64]
                b.game(1.0 + offset / 1000, "s2c", 43,
                       {"type": 3, "what": 0, "total": len(blob), "offset": offset, "data": chunk.hex(),
                        "size": len(chunk)}, reliability=W.RELIABLE)
            return b.write()
        a, c = capture("a", b"16261"), capture("c", b"16621")
        code, out, _ = self.diff(a, c)
        self.assertEqual(code, 0, out)
        self.assertIn("download0@DefaultPort", out)
        self.assertEqual(self.diff(a, c, "--no-volatile")[0], 1)


# ---------------------------------------------------------------- replay

class FakeServer(threading.Thread):
    """Answers the RakNet set-up and replies to a login with an access-denied packet; ACKs every data datagram."""

    def __init__(self):
        super().__init__(daemon=True)
        self.sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.sock.bind(("127.0.0.1", 0))
        self.sock.settimeout(0.1)
        self.port = self.sock.getsockname()[1]
        self.stop_flag = False
        self.numbers = {}
        self.received_games = []
        self.guid = 424242

    def send_message(self, addr, payload, reliability=W.RELIABLE_ORDERED):
        n = self.numbers.get(addr, 0)
        self.numbers[addr] = n + 1
        f = W.Frame(reliability, payload, reliable_index=n, order_index=n, order_channel=0)
        self.sock.sendto(W.encode_datagram(W.DataDatagram(0x84, n, [f])), addr)

    def run(self):
        while not self.stop_flag:
            try:
                data, addr = self.sock.recvfrom(65535)
            except socket.timeout:
                continue
            if data[0] == W.OPEN_REQUEST_1:
                self.sock.sendto(bytes([W.OPEN_REPLY_1]) + W.OFFLINE_MAGIC + self.guid.to_bytes(8, "big") + b"\0"
                                 + (1492).to_bytes(2, "big"), addr)
            elif data[0] == W.OPEN_REQUEST_2:
                self.sock.sendto(bytes([W.OPEN_REPLY_2]) + W.OFFLINE_MAGIC + self.guid.to_bytes(8, "big")
                                 + W.encode_address(*addr) + (1492).to_bytes(2, "big") + b"\0", addr)
            else:
                self.on_connected(data, addr)

    def on_connected(self, data, addr):
        x = W.decode_datagram(data)
        if not isinstance(x, W.DataDatagram):
            return
        self.sock.sendto(W.encode_datagram(W.AckDatagram(0xC0, [W.AckRecord(x.number, x.number)])), addr)
        for f in x.frames:
            if f.payload[0] == W.CONNECTION_REQUEST:
                accepted = {"id": W.CONNECTION_ACCEPTED, "server_address": addr, "system_index": 0,
                            "internal_addresses": [("127.0.0.1", 0)] * W.INTERNAL_ADDRESS_COUNT, "time_a": 0, "time_b": 0}
                self.send_message(addr, W.encode_internal(accepted))
            elif f.payload[0] == W.GAME_PACKET:
                self.received_games.append(f.payload)
                reply = bytes([W.GAME_PACKET]) + DENIED_TYPE.to_bytes(2, "big") + P.encode_body(
                    "s2c", DENIED_TYPE, {"reason": "ClientVersionMismatch##41.78.16##42.22.0"})
                self.send_message(addr, reply, W.RELIABLE)


class ReplayTests(TempDirCase):
    def original(self):
        return simple_session(self.tmp / "orig", extra_s2c=0, connected=True)

    def test_plan_keeps_client_game_packets_in_order_with_capped_gaps(self):
        b = CaptureBuilder(self.tmp / "p")
        b.handshake(0.0)
        b.login(0.01)
        b.game(60.0, "c2s", 4, {"player_index": 0})
        b.write()
        _, events = S.decode_capture(S.read_capture(b.dir))
        actions, clients = R.plan_actions(events, None, set(), speed=1.0, max_gap=5.0)
        self.assertEqual([a.kind for a in actions], ["open", "send", "send"])
        self.assertEqual(clients, [CLIENT_A])
        self.assertAlmostEqual(actions[2].at - actions[1].at, 5.0)
        self.assertEqual(actions[1].payload[:3], bytes([W.GAME_PACKET, 0, LOGIN_TYPE]))
        faster, _ = R.plan_actions(events, None, set(), speed=2.0, max_gap=5.0)
        self.assertAlmostEqual(faster[2].at - faster[1].at, 2.5)
        skipped, _ = R.plan_actions(events, None, {("c2s", 4)}, speed=1.0, max_gap=5.0)
        self.assertEqual(len(skipped), 2)

    def test_replay_against_a_fake_server_records_a_comparable_capture(self):
        server = FakeServer()
        server.start()
        self.addCleanup(lambda: (setattr(server, "stop_flag", True), server.join(2), server.sock.close()))
        orig = self.original()
        out = self.tmp / "replayed"
        code = R.main([str(orig), "--target", f"127.0.0.1:{server.port}", "--out", str(out), "--tail", "0.5",
                       "--timeout", "30"])
        self.assertEqual(code, 0)
        self.assertEqual(len(server.received_games), 1)
        self.assertEqual(server.received_games[0][:3], bytes([W.GAME_PACKET, 0, LOGIN_TYPE]))
        meta = json.loads((out / "replay.json").read_text())
        self.assertEqual(meta["links"][0]["sent"], {"login": 1})
        self.assertEqual(meta["links"][0]["unacked_at_end"], 0)
        _, events = S.decode_capture(S.read_capture(out))
        denied = [e for e in events if e.kind == S.KIND_GAME and e.type_id == DENIED_TYPE]
        self.assertEqual(len(denied), 1)
        # the original also has a clock packet at 5 s that this fake server does not send: that is the only difference
        code, text, _ = run_main(D, [str(orig), str(out), "--config", str(D.DEFAULT_CONFIG), "--exclude", "s2c:106"])
        self.assertEqual(code, 0, text)

    def test_large_messages_are_split_and_arrive_whole(self):
        recorder = R.Recorder(self.tmp / "rec")
        self.addCleanup(recorder.close)
        link = R.Link(1, CLIENT_A, ("127.0.0.1", 9), recorder)
        sent = []
        link.transmit = lambda data: sent.append(data)
        link.send_message(bytes([W.GAME_PACKET]) + bytes(3500), W.RELIABLE_ORDERED, 0)
        frames = [f for d in sent for f in W.decode_datagram(d).frames]
        self.assertEqual([f.split[2] for f in frames], [0, 1, 2])
        self.assertEqual({f.split[0] for f in frames}, {3})
        self.assertEqual(len({f.order_index for f in frames}), 1)
        self.assertEqual(len({f.reliable_index for f in frames}), 3)
        re_ = W.Reassembler()
        whole = [w for f in frames if (w := re_.push("c2s", f)) is not None]
        self.assertEqual(len(whole[0]), 3501)

    def test_ack_records_group_consecutive_numbers(self):
        rec = R.Recorder(self.tmp / "rec2")
        self.addCleanup(rec.close)
        link = R.Link(1, CLIENT_A, ("127.0.0.1", 9), rec)
        sent = []
        link.transmit = lambda data: sent.append(data)
        link.to_ack = [5, 3, 4, 9, 10, 4]
        link.flush_acks()
        ack = W.decode_datagram(sent[0])
        self.assertEqual([(r.first, r.last) for r in ack.records], [(3, 5), (9, 10)])


if __name__ == "__main__":
    unittest.main()


class SecondSetCodecTests(unittest.TestCase):
    """Encode, decode and encode again for the combat, zombie, item and chat codecs (no capture needed)."""

    def roundtrip(self, direction, type_id, d):
        sys.path.insert(0, str(REPO / "tools" / "protocol"))
        import packets as P
        body = P.encode_body(direction, type_id, d)
        back, status = P.decode_body(direction, type_id, body)
        self.assertEqual(status, "full", back)
        self.assertEqual(P.encode_body(direction, type_id, back), body)
        return back, body

    def attacker(self, i):
        return {"id": i, "kind": 1, "flags": 0, "reaction": "", "player_reaction": "", "zombie_reaction": "", "player_flags": 4,
                "charge": 0.0, "perk_aiming": 1.0, "combat_speed": 1.0, "attack_type": 6,
                "attack_vars": {"flags": 8, "target_on_ground": {"kind": 1, "id": 2, "x": 5, "y": 6, "z": 0}, "charge": 0.5, "recoil_delay": 3,
                                "standing": [{"object": {"kind": 3, "id": 9}, "window": {"kind": 0}, "x": 1.0, "y": 2.0, "z": 0.0, "dot": 0.5,
                                              "dist_sq": 4.0, "chance": 90}], "prone": []},
                "hit_list": []}

    def test_player_hit_on_zombie_and_player(self):
        hit = {"force": 0.5, "dir_x": 1.0, "dir_y": 0.0, "hit_head": 0, "hit_legs": 0, "ignore_damage": 0, "remove_knife": 0, "damage": 2.5}
        zombie = {"id": 77, "kind": 2, "flags": 0, "reaction": "", "player_reaction": "", "zombie_reaction": "", "zombie_flags": 64,
                  "attack_outcome": "", "attack_position": ""}
        fall = {"x": 1.5, "y": 2.5, "z": 0, "direction": 0.25}
        tracer = {"has_end": 1, "has_square": 1, "range": 9.0, "end": [1.0, 2.0, 0.0], "square": [10, 20, 0]}
        rep_z = {"type": 156, "attacker": self.attacker(0), "weapon": 99, "hits": [hit], "tracers": [tracer], "target": zombie, "fall": fall}
        rep_p = {"type": 157, "attacker": self.attacker(0), "weapon": 99, "hits": [hit, hit], "tracers": [], "target": self.attacker(3), "fall": fall}
        back, _ = self.roundtrip("c2s", 152, {"player": 0, "weapon": 99, "reports": [rep_z, rep_p]})
        self.assertEqual(back["reports"][1]["target"]["id"], 3)
        self.roundtrip("s2c", 152, {"player": 4, "weapon": 99, "reports": []})

    def test_zombie_bite_and_zombie_lists(self):
        zombie = {"id": 5, "kind": 2, "flags": 0, "reaction": "", "player_reaction": "", "zombie_reaction": "", "zombie_flags": 0,
                  "attack_outcome": "", "attack_position": ""}
        self.roundtrip("c2s", 159, {"zombie": zombie, "target": self.attacker(1), "bite_flags": 2, "hit_direction": 0.5, "hit_reaction": "Bite",
                                    "body_part": 3})
        self.roundtrip("s2c", 45, {"owned": [1, 2, 300]})
        rec = {"id": 7, "update": 2 | 4 | 8 | 16 | 1, "x": 1.0, "y": 2.0, "outfit": 5, "health": 700, "walk_type": 2, "variables": 12,
               "target": 3, "since_flesh": 10, "target_angle": 4, "direction": 1.5, "speed_mod": 1000, "prediction": 1, "real_x": 1.0,
               "real_y": 2.0, "real_z": 0, "state": 4, "goal": 2, "goal_pos": [1.0, 2.0, 0.0], "skin": 1}
        self.roundtrip("c2s", 46, {"zombies": [rec]})
        self.roundtrip("s2c", 48, {"has_neighbor_player": 1, "zombies": [rec]})

    def test_item_transaction_and_chat(self):
        entry = {"item": 12, "source": {"type": 7, "player": 0}, "destination": {"type": 9, "x": 1, "y": 2, "z": 0, "floor": [[1, 2]]}}
        self.roundtrip("c2s", 120, {"id": 3, "state": 1, "player": 0, "entries": [entry], "flags": 1 | 4 | 8, "extra": "x", "duration_ms": 300,
                                    "offset": [0.0, 0.5, 0.0]})
        self.roundtrip("s2c", 120, {"id": 3, "state": 0})
        self.roundtrip("c2s", 272, {"chat": 1, "author": "bot", "text": "hi"})
        self.roundtrip("s2c", 270, {"chat_type": 1, "tab": 0, "chat": 6, "custom_settings": 0, "members": ["a", "b"]})
        self.roundtrip("s2c", 188, {"dawn": 12, "dusk": 3, "thunder_day": 0, "moon": 0.5, "ambient_min": 0.1, "ambient_max": 1.0, "view_min": 2.0,
                                    "view_max": 3.0, "weather": "sunny",
                                    "erosion": {"epoch_ticks": 1, "ticks": 2, "epoch": 3, "snow": 0, "snow_yesterday": 0, "time_of_day": 9.0}})
