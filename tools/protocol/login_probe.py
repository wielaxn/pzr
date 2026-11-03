#!/usr/bin/env python3
"""Scripted client for the stock dedicated server: RakNet handshake plus game packets, no game client. Stdlib only.

Used to confirm login rules against the real server without starting the game client:

  python3 tools/protocol/login_probe.py --port 17561 --case version_mismatch
  python3 tools/protocol/login_probe.py --port 17561 --case login_flow --user probe1

Cases:
  version_mismatch  log in with a client version that differs from the server's; expect an access-denied packet
  login_flow        log in with the right version, then ask for the login queue slot, send a wrong lua/script/animation
                    checksum, and ask for player profile 0; prints every game packet received with its decode
  bad_password      log in twice with the same user, second time with another password hash
  duplicate         log in twice with the same user and hash while the first connection is still open
  empty_password    log in with an empty password hash

Point it at the proxy port of `capture.py --serve-only` so the traffic is also written to datagrams.jsonl.
Nothing is sent that a stock client would not send; it never touches the real ~/Zomboid.
"""
from __future__ import annotations

import argparse
import json
import os
import socket
import struct
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packets as P  # noqa: E402
import wire as W  # noqa: E402

CLIENT_VERSION = "42.22.0"
PASSWORD_HASH_SALT_PREFIX = "$2a$12$O/BFHoDFPrfFaNPAACmWpu"   # observed in a stock client's login packet
MTU = 1492
PROTOCOL = 6


def password_hash(plain: str) -> str:
    """What the stock client sends as the password: bcrypt (cost 12, fixed public salt) of the lowercase hex MD5 of the
    plain password; an empty password stays empty. Needs the system libcrypt (glibc/libxcrypt) for bcrypt."""
    import ctypes
    import hashlib
    if not plain:
        return ""
    lib = ctypes.CDLL("libcrypt.so.2")
    lib.crypt.restype, lib.crypt.argtypes = ctypes.c_char_p, [ctypes.c_char_p, ctypes.c_char_p]
    return lib.crypt(hashlib.md5(plain.encode()).hexdigest().encode(), PASSWORD_HASH_SALT_PREFIX.encode()).decode()


class Client:
    def __init__(self, host, port, log):
        self.srv = (host, port)
        self.s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.s.bind(("127.0.0.1", 0))
        self.guid = struct.unpack(">Q", os.urandom(8))[0] >> 1
        self.t0 = time.monotonic()
        self.dgram_no, self.rel_no, self.ord_no = 0, 0, {}
        self.reasm = W.Reassembler()
        self.log = log
        self.received = []

    def now_ms(self):
        return int((time.monotonic() - self.t0) * 1000)

    def tx(self, data):
        self.s.sendto(data, self.srv)

    def rx(self, timeout):
        self.s.settimeout(timeout)
        try:
            d, _ = self.s.recvfrom(65535)
        except socket.timeout:
            return None
        return d

    def offline(self):
        self.tx(bytes([W.OPEN_REQUEST_1]) + W.OFFLINE_MAGIC + bytes([PROTOCOL]) + b"\0" * (MTU - 28 - 18))
        r1 = self.rx(3)
        assert r1 and r1[0] == W.OPEN_REPLY_1, "no open reply 1"
        self.tx(bytes([W.OPEN_REQUEST_2]) + W.OFFLINE_MAGIC + W.encode_address(*self.srv) + MTU.to_bytes(2, "big")
                + self.guid.to_bytes(8, "big"))
        r2 = self.rx(3)
        assert r2 and r2[0] == W.OPEN_REPLY_2, "no open reply 2"

    def send_frame(self, payload, reliability, channel=0):
        f = W.Frame(reliability, payload)
        if reliability in W.HAS_RELIABLE_INDEX:
            f.reliable_index, self.rel_no = self.rel_no, self.rel_no + 1
        if reliability in W.HAS_ORDER_INDEX:
            n = self.ord_no.get(channel, 0)
            f.order_index, f.order_channel, self.ord_no[channel] = n, channel, n + 1
        d = W.DataDatagram(0x84, self.dgram_no, [f])
        self.dgram_no += 1
        self.tx(W.encode_datagram(d))

    def pump(self, seconds, until=None):
        """Receive for a while: acknowledge data, answer pings, reassemble, store game packets."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            d = self.rx(0.25)
            if d is None:
                continue
            x = W.decode_datagram(d)
            if not isinstance(x, W.DataDatagram):
                continue
            self.tx(W.encode_datagram(W.AckDatagram(0xC0, [W.AckRecord(x.number, x.number)])))
            for f in x.frames:
                whole = self.reasm.push("s2c", f)
                if whole is None:
                    continue
                t = round(time.monotonic() - self.t0, 3)
                if whole[0] == W.CONNECTED_PING:
                    m = W.decode_internal(whole)
                    self.send_frame(W.encode_internal({"id": W.CONNECTED_PONG, "ping_time": m["time"],
                                                       "pong_time": self.now_ms()}), W.UNRELIABLE)
                elif whole[0] == W.GAME_PACKET:
                    tid, body = P.split_envelope(whole)
                    dec, st = P.decode_body("s2c", tid, body)
                    self.received.append((t, tid, len(body), st, dec))
                    self.log(f"  s2c {t:7.3f}s id {tid:3} {len(body):5}B {st:7} "
                             f"{json.dumps(dec)[:200] if dec is not None and tid not in (43, 117, 40) else ''}")
                else:
                    self.received.append((t, -whole[0], len(whole), "internal", None))
            if until and until():
                return

    def connect(self):
        self.offline()
        self.send_frame(W.encode_internal({"id": W.CONNECTION_REQUEST, "guid": self.guid, "time": self.now_ms(),
                                           "security": 0}), W.RELIABLE)
        self.pump(3, until=lambda: any(r[1] == -W.CONNECTION_ACCEPTED for r in self.received))
        assert any(r[1] == -W.CONNECTION_ACCEPTED for r in self.received), "connection not accepted"
        local = [("127.0.0.1", 0)] * W.INTERNAL_ADDRESS_COUNT
        self.send_frame(W.encode_internal({"id": W.NEW_INCOMING_CONNECTION, "server_address": self.srv,
                                           "internal_addresses": local, "time_a": 0, "time_b": self.now_ms()}),
                        W.RELIABLE_ORDERED)

    def game(self, direction_id, body, reliability=W.RELIABLE_ORDERED, channel=0):
        self.send_frame(bytes([W.GAME_PACKET]) + direction_id.to_bytes(2, "big") + body, reliability, channel)


def encode(type_id, d):
    return P.encode_body("c2s", type_id, d)


def login(c, user, version, password_hash):
    c.game(1, encode(1, {"username": user, "password_hash": password_hash, "client_version": version, "auth_type": 1}))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--case", choices=["version_mismatch", "login_flow", "bad_password", "duplicate", "empty_password"], required=True)
    ap.add_argument("--user", default="probeuser")
    ap.add_argument("--out", help="write the received packets as JSON")
    a = ap.parse_args()
    lines = []

    def log(m):
        lines.append(m)
        print(m, flush=True)

    c = Client(a.host, a.port, log)
    pw = PASSWORD_HASH_SALT_PREFIX + "x" * 31   # an arbitrary 60-character hash is accepted on first login; see password_hash()
    c.connect()
    log("connected at the transport level")
    if a.case == "version_mismatch":
        login(c, a.user, "41.78.16", pw)
        c.pump(5)
    elif a.case == "bad_password":
        login(c, a.user, CLIENT_VERSION, pw)
        c.pump(8)
        log("second connection, other password hash")
        c2 = Client(a.host, a.port, log)
        c2.connect()
        login(c2, a.user, CLIENT_VERSION, PASSWORD_HASH_SALT_PREFIX + "y" * 31)
        c2.pump(6)
        c.received += c2.received
    elif a.case == "duplicate":
        login(c, a.user, CLIENT_VERSION, pw)
        c.pump(6)
        log("second connection, same user and hash")
        c2 = Client(a.host, a.port, log)
        c2.connect()
        login(c2, a.user, CLIENT_VERSION, pw)
        c2.pump(6)
        c.received += c2.received
    elif a.case == "empty_password":
        login(c, a.user, CLIENT_VERSION, "")
        c.pump(5)
    else:
        login(c, a.user, CLIENT_VERSION, pw)
        c.pump(6)
        log("-> load player profile 0")
        c.game(4, encode(4, {"player_index": 0}))
        c.pump(1)
        log("-> login queue request")
        c.game(2, b"")
        c.pump(1)
        log("-> checksum with wrong values")
        c.game(0, encode(0, {"kind": 1, "lua": "0" * 32, "script": "1" * 32, "anim": "2" * 32}))
        c.pump(2)
        log("-> load player profile 7 (out of range)")
        c.game(4, encode(4, {"player_index": 7}))
        c.pump(2)
    if a.out:
        Path(a.out).write_text(json.dumps([[t, i, n, st, d] for t, i, n, st, d in c.received], indent=1))


if __name__ == "__main__":
    main()
