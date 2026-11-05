#!/usr/bin/env python3
"""Packet loss behaviour of the stock server's transport (spec writer research, written for this project).

    python3 tests/oracle/protocol/loss_run.py silence|deaf|random [--port N]

Starts a scratch stock server (tests/oracle/ownership/own_run.py machinery), puts an in-process UDP proxy between one protocol bot
and the server, and changes what the proxy drops while the bot stands in the world:
  silence  after the bot settled, every client-to-server datagram is dropped (acks included) until the server disconnects it
  deaf     every server-to-client datagram is dropped for a while, then restored (the bot's own resends; the server's reaction)
  random   20 percent of datagrams are dropped in both directions for 60 s
The proxy logs every datagram with its time; the report lists the server's repeated reliable frames (same reliable index) with
the gaps between sends, the NAKs either side sent, and when the server dropped the player. Results in .local/golden/ownership/.
"""
import argparse
import json
import random
import socket
import sys
import threading
import time
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "ownership"))
sys.path.insert(0, str(HERE.parents[2] / "tools" / "protocol"))
import own_run  # noqa: E402
import wire as W  # noqa: E402


class LossyProxy(threading.Thread):
    def __init__(self, listen_port, server_port):
        super().__init__(daemon=True)
        self.front = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.front.bind(("127.0.0.1", listen_port))
        self.front.settimeout(0.2)
        self.up = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.up.bind(("127.0.0.1", 0))
        self.up.settimeout(0.2)
        self.server = ("127.0.0.1", server_port)
        self.client = None
        self.mode = "pass"        # pass, drop_c2s, drop_s2c, random
        self.p = 0.0
        self.log = []             # (t, dir, dropped, bytes)
        self.stop = False
        self.t0 = time.monotonic()
        self.rng = random.Random(7)

    def dropped(self):
        if self.mode == "drop_c2s":
            return lambda d: d == "c2s"
        if self.mode == "drop_s2c":
            return lambda d: d == "s2c"
        if self.mode == "random":
            return lambda d: self.rng.random() < self.p
        return lambda d: False

    def run(self):
        def pump(sock, direction):
            while not self.stop:
                try:
                    data, addr = sock.recvfrom(65535)
                except socket.timeout:
                    continue
                if direction == "c2s":
                    self.client = addr
                drop = self.dropped()(direction)
                self.log.append((round(time.monotonic() - self.t0, 4), direction, drop, data))
                if drop:
                    continue
                if direction == "c2s":
                    self.up.sendto(data, self.server)
                elif self.client:
                    self.front.sendto(data, self.client)
        a = threading.Thread(target=pump, args=(self.front, "c2s"), daemon=True)
        b = threading.Thread(target=pump, args=(self.up, "s2c"), daemon=True)
        a.start(); b.start()
        while not self.stop:
            time.sleep(0.2)


def analyse(log, since, until):
    """Repeated reliable frames of the server (delivered or dropped) in the window, and ack/nak counts."""
    seen = defaultdict(list)
    naks = {"c2s": 0, "s2c": 0}
    acks = {"c2s": 0, "s2c": 0}
    datagrams = {"c2s": 0, "s2c": 0}
    for t, d, dropped, data in log:
        if not since <= t <= until:
            continue
        datagrams[d] += 1
        try:
            x = W.decode_datagram(data)
        except Exception:  # noqa: BLE001
            continue
        if isinstance(x, W.AckDatagram):
            (naks if x.header & 0x20 else acks)[d] += 1
            continue
        if isinstance(x, W.DataDatagram):
            for f in x.frames:
                if f.reliable_index is not None and d == "s2c":
                    seen[f.reliable_index].append(t)
    rep = {k: v for k, v in seen.items() if len(v) > 1}
    gaps = defaultdict(list)
    for k, ts in rep.items():
        for i in range(1, len(ts)):
            gaps[i].append(round(ts[i] - ts[i - 1], 3))
    summary = {str(i): {"n": len(g), "min": min(g), "median": sorted(g)[len(g) // 2], "max": max(g)} for i, g in sorted(gaps.items())}
    return {"datagrams": datagrams, "acks": acks, "naks": naks, "frames_sent_more_than_once": len(rep), "gap_by_resend_number": summary,
            "most_sends": max((len(v) for v in rep.values()), default=1)}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mode", choices=("silence", "deaf", "random"))
    ap.add_argument("--port", type=int, default=17321)
    ap.add_argument("--window", type=float, default=40.0)
    a = ap.parse_args(argv)

    class Args:
        port = a.port
        ini = ["DefaultPort=%d" % a.port]
        debug = False
        keep_scratch = False
    run = own_run.Run(Args)
    proxy = LossyProxy(a.port + 10, a.port)
    try:
        run.start_server()
        proxy.start()
        bot = own_run.Bot("127.0.0.1", a.port + 10, "lossbot", "pwlossbot", forename="Loss", surname="Own", keep_packets=0)
        run.bots.append(bot)
        bot.connect(240)
        bot.wait_for_world(240)
        time.sleep(10)
        t_on = time.monotonic() - proxy.t0
        run.event("loss_start", mode=a.mode, t=round(t_on, 2), bot=(bot.x, bot.y))
        if a.mode == "silence":
            proxy.mode = "drop_c2s"
        elif a.mode == "deaf":
            proxy.mode = "drop_s2c"
        else:
            proxy.mode, proxy.p = "random", 0.2
        t_end_wait = time.time() + (120 if a.mode == "silence" else a.window)
        gone_at = None
        while time.time() < t_end_wait:
            time.sleep(1)
            rows = run.read_out()
            w = [r for r in rows if r.get("kind") == "world"]
            if w and not w[-1]["players"] and gone_at is None:
                gone_at = round(time.monotonic() - proxy.t0, 2)
                if a.mode == "silence":
                    break
        t_off = time.monotonic() - proxy.t0
        proxy.mode = "pass"
        time.sleep(8)
        log_text = (run.cache / "server.log").read_text(errors="replace")
        marks = [ln for ln in log_text.splitlines() if "isconnect" in ln or "imeout" in ln or "ost connection" in ln][-6:]
        run.event("loss_result", mode=a.mode, window=(round(t_on, 2), round(t_off, 2)), player_gone_at=gone_at,
                  server_log=marks, bot_phase=bot.phase, bot_closed=bot.closed_reason, bot_link=dict(bot.link.stats),
                  analysis=analyse(proxy.log, t_on, t_off + 8))
    finally:
        proxy.stop = True
        run.close()


if __name__ == "__main__":
    main(sys.argv[1:])
