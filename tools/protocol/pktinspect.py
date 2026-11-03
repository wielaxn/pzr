#!/usr/bin/env python3
"""Packet inspector: read a captured or live session as a timeline of decoded packets. Standard library only.

(The file cannot be called inspect.py: this folder is on sys.path for the other protocol tools, and a module with that
name would shadow the standard library's `inspect`, which `dataclasses` imports.)

Recorded capture (a directory with datagrams.jsonl, as written by proxy.py, capture.py and replay.py):

  python3 tools/protocol/pktinspect.py .local/captures/cap12                       # every packet, in time order
  python3 tools/protocol/pktinspect.py .local/captures/cap12 --type login,43 --dir c2s
  python3 tools/protocol/pktinspect.py .local/captures/probe-login --search probeuser
  python3 tools/protocol/pktinspect.py .local/captures/cap12 --from 20 --to 31 --level both
  python3 tools/protocol/pktinspect.py .local/captures/cap12 --summary             # counts, bytes, phases, traffic

Live (the proxy of proxy.py runs inside; point the client at --listen, packets print as they arrive):

  python3 tools/protocol/pktinspect.py --live --listen 17261 --server 127.0.0.1:16261 --out .local/captures/live1
  python3 tools/protocol/pktinspect.py --follow .local/captures/<run-id>           # tail a capture another tool writes

Each line: time since the first datagram, direction, client number (only when a capture holds several), reliability
and channel, packet type id, label from spec/protocol/packet-ids.tsv, body size, decode status (full: every byte is in a
field; partial: decoded prefix plus a hex tail; none: no codec yet, hex shown; error), then the decoded fields.
Filters: --type (ids and/or label or message-name substrings, comma separated), --dir, --from/--to (seconds), --client,
--search (text inside a decoded string or the raw body), --game-only, --limit. --level picks the view: packets
(default), datagrams (one line per UDP datagram, including ACK/NAK), or both.
"""
from __future__ import annotations

import argparse
import json
import os
import signal
import subprocess
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path
from typing import Callable, Iterator, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))
import session as S  # noqa: E402

DEFAULT_WIDTH = 220
DEFAULT_HEX_BYTES = 24
LONG_HEX_CHARS = 64          # a hex string longer than this is shortened in the display
LIST_PREVIEW_ITEMS = 8
WINDOW_SECONDS = 10
BAR_WIDTH = 40
FOLLOW_POLL_SECONDS = 0.05
FOLLOW_IDLE_DEFAULT = 30.0

PHASES = [   # (label, test on a PacketEvent); the first matching event per client gives the phase time
    ("transport: open request", lambda e: e.kind == S.KIND_OFFLINE and e.label == "open request 1"),
    ("transport: connection accepted", lambda e: e.kind == S.KIND_INTERNAL and e.internal_id == 0x10),
    ("login sent", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 1),
    ("access denied", lambda e: e.kind == S.KIND_GAME and e.dir == "s2c" and e.type_id == 102),
    ("connection details download", lambda e: e.kind == S.KIND_GAME and e.dir == "s2c" and e.type_id == 43),
    ("login queue request", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 2),
    ("checksum", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 0),
    ("map chunk requests", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 41),
    ("map chunk data", lambda e: e.kind == S.KIND_GAME and e.dir == "s2c" and e.type_id == 40),
    ("create player", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 5),
    ("player connect", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id == 6),
    ("first player update", lambda e: e.kind == S.KIND_GAME and e.dir == "c2s" and e.type_id in (13, 14)),
    ("disconnect", lambda e: e.kind == S.KIND_INTERNAL and e.internal_id == 0x15),
]


# ---------------------------------------------------------------- filters

def parse_type_tokens(values: Optional[list]) -> list:
    tokens = []
    for v in values or []:
        tokens += [t.strip().lower() for t in v.split(",") if t.strip()]
    return tokens


def type_matches(ev: S.PacketEvent, tokens: list) -> bool:
    for t in tokens:
        if t.isdigit():
            if ev.kind == S.KIND_GAME and ev.type_id == int(t):
                return True
        elif t in ev.label.lower() or t == ev.kind:
            return True
    return False


def strings_of(value) -> Iterator[str]:
    """Every string key and value inside a decoded packet."""
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for k, v in value.items():
            yield str(k)
            yield from strings_of(v)
    elif isinstance(value, (list, tuple)):
        for v in value:
            yield from strings_of(v)


def text_matches(ev: S.PacketEvent, needle: str) -> bool:
    needle = needle.lower()
    if any(needle in s.lower() for s in strings_of(ev.decoded)):
        return True
    return needle.encode() in ev.body.lower()


def make_filter(args) -> Callable[[S.PacketEvent], bool]:
    tokens = parse_type_tokens(args.type)

    def keep(ev: S.PacketEvent) -> bool:
        if args.dir and ev.dir != args.dir:
            return False
        if args.t_from is not None and ev.t < args.t_from:
            return False
        if args.t_to is not None and ev.t > args.t_to:
            return False
        if args.game_only and ev.kind != S.KIND_GAME:
            return False
        if args.client and args.client not in ev.client:
            return False
        if tokens and not type_matches(ev, tokens):
            return False
        if args.search and not text_matches(ev, args.search):
            return False
        return True
    return keep


def datagram_in_range(rec: S.DatagramRecord, args) -> bool:
    if args.dir and rec.dir != args.dir:
        return False
    if args.t_from is not None and rec.t < args.t_from:
        return False
    if args.t_to is not None and rec.t > args.t_to:
        return False
    return not args.client or args.client in rec.client


# ---------------------------------------------------------------- formatting

def shorten(value, hex_bytes: int = DEFAULT_HEX_BYTES):
    """A display copy of decoded fields: long hex blobs and long lists are cut down, nothing else changes."""
    if isinstance(value, str):
        is_hex = len(value) > LONG_HEX_CHARS and all(c in "0123456789abcdef" for c in value)
        if is_hex:
            return f"<hex {len(value) // 2}B {value[:hex_bytes * 2]}...>"
        return value
    if isinstance(value, dict):
        return {k: shorten(v, hex_bytes) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        items = [shorten(v, hex_bytes) for v in value[:LIST_PREVIEW_ITEMS]]
        if len(value) > LIST_PREVIEW_ITEMS:
            items.append(f"...+{len(value) - LIST_PREVIEW_ITEMS}")
        return items
    return value


def fields_text(ev: S.PacketEvent, hex_bytes: int) -> str:
    if ev.decoded is None:
        if not ev.body:
            return ""
        cut = ev.body[:hex_bytes].hex()
        more = "..." if len(ev.body) > hex_bytes else ""
        return f"hex {cut}{more}"
    return json.dumps(shorten(ev.decoded, hex_bytes), separators=(",", ":"), ensure_ascii=False)


class Formatter:
    def __init__(self, args):
        self.args = args
        self.clients: dict = {}

    def client_no(self, client: str) -> int:
        return self.clients.setdefault(client, len(self.clients) + 1)

    def prefix(self, t: float, direction: str, client: str) -> str:
        who = f" @{self.client_no(client)}" if self.args.show_client else ""
        return f"{t:9.3f} {direction}{who}"

    def event(self, ev: S.PacketEvent) -> str:
        head = self.prefix(ev.t, ev.dir, ev.client)
        if ev.kind == S.KIND_GAME:
            rel = f"r{ev.reliability}" + (f"/{ev.channel}" if ev.channel is not None else "")
            line = f"{head} {rel:<5} [{ev.type_id:3}] {ev.label:<30} {len(ev.body):6}B {ev.status:<7}"
        else:
            line = f"{head} {ev.kind:<9} {ev.label:<36} {len(ev.body):6}B"
        if ev.pieces > 1:
            line += f" (split in {ev.pieces}, first piece at {ev.t_first:.3f})"
        text = fields_text(ev, self.args.hex_bytes)
        if text:
            line += " " + text
        if not self.args.full and len(line) > self.args.width:
            line = line[:self.args.width - 3] + "..."
        return line

    def datagram(self, rec: S.DatagramRecord) -> str:
        head = self.prefix(rec.t, rec.dir, rec.client)
        return f"{head} dgram {rec.kind:<7} {rec.length:5}B  {rec.summary}"


# ---------------------------------------------------------------- recorded captures

def print_timeline(records: list, events: list, args, out=None) -> int:
    out = out or sys.stdout
    keep = make_filter(args)
    fmt = Formatter(args)
    args.show_client = len({e.client for e in events} | {r.client for r in records}) > 1
    shown = 0
    by_dgram: dict = defaultdict(list)
    for ev in events:
        by_dgram[ev.datagram_seq].append(ev)
    if args.level == "datagrams":
        for rec in records:
            if datagram_in_range(rec, args):
                print(fmt.datagram(rec), file=out)
                shown += 1
                if args.limit and shown >= args.limit:
                    break
        return shown
    if args.level == "both":
        for rec in records:
            evs = [e for e in by_dgram.get(rec.seq, []) if keep(e)]
            if datagram_in_range(rec, args) and (evs or not (args.type or args.search)):
                print(fmt.datagram(rec), file=out)
            for ev in evs:
                print("    " + fmt.event(ev), file=out)
                shown += 1
            if args.limit and shown >= args.limit:
                break
        return shown
    for ev in events:
        if keep(ev):
            print(fmt.event(ev), file=out)
            shown += 1
            if args.limit and shown >= args.limit:
                break
    return shown


# ---------------------------------------------------------------- summary

def summarize(records: list, events: list, args, out=None):
    out = out or sys.stdout
    keep = make_filter(args)
    events = [e for e in events if keep(e)]
    records = [r for r in records if datagram_in_range(r, args)]
    p = lambda *a: print(*a, file=out)  # noqa: E731
    span = (records[-1].t - records[0].t) if records else 0.0
    clients = list(S.split_sessions(events))
    p(f"{len(records)} datagrams, {len(events)} messages, {len(clients)} client(s), span {span:.1f} s")
    p()
    p("datagrams by direction and kind (count, bytes)")
    counts: Counter = Counter()
    sizes: Counter = Counter()
    for r in records:
        counts[(r.dir, r.kind)] += 1
        sizes[(r.dir, r.kind)] += r.length
    for (d, k), n in sorted(counts.items()):
        p(f"  {d} {k:<8} {n:6} {sizes[(d, k)]:9} B")
    p()
    summary_types(events, p)
    p()
    summary_phases(events, p)
    p()
    summary_windows(records, p)


def summary_types(events: list, p):
    p("packets by direction and type")
    p(f"  {'dir':3} {'id':>4} {'label':<30} {'count':>6} {'bytes':>9} {'first':>8} {'last':>8}  rel/ch     decode F/P/N/E")
    rows: dict = {}
    for ev in events:
        k = (ev.dir, ev.type_id if ev.kind == S.KIND_GAME else -1, ev.label if ev.kind != S.KIND_GAME else "")
        r = rows.setdefault(k, {"n": 0, "bytes": 0, "first": ev.t, "last": ev.t, "rel": set(), "st": Counter(),
                                "label": ev.label})
        r["n"] += 1
        r["bytes"] += len(ev.body)
        r["last"] = ev.t
        r["rel"].add((ev.reliability, ev.channel))
        r["st"][ev.status] += 1
    for (d, tid, _), r in sorted(rows.items(), key=lambda kv: kv[1]["first"]):
        rel = ",".join(f"r{a}" + (f"/{b}" if b is not None else "") for a, b in sorted(r["rel"], key=str) if a is not None)
        rel = rel or "-"
        st = r["st"]
        decode = f"{st['full']}/{st['partial']}/{st['none']}/{st['error']}"
        ident = f"{tid:4}" if tid >= 0 else "   -"
        p(f"  {d:3} {ident} {r['label']:<30} {r['n']:6} {r['bytes']:9} {r['first']:8.2f} {r['last']:8.2f}  "
          f"{rel:<10} {decode}")


def summary_phases(events: list, p):
    p("timeline of phases (first occurrence per client, seconds since capture start)")
    for client, evs in S.split_sessions(events).items():
        p(f"  client {client}: {len(evs)} messages, {evs[0].t:.2f} s to {evs[-1].t:.2f} s")
        found = []
        for name, test in PHASES:
            hit = next((e for e in evs if test(e)), None)
            if hit is not None:
                found.append((hit.t, name))
        previous = None
        for t, name in sorted(found):
            delta = "" if previous is None else f"(+{t - previous:.2f})"
            p(f"    {t:9.3f} {delta:>10}  {name}")
            previous = t


def summary_windows(records: list, p):
    p(f"traffic per {WINDOW_SECONDS} s window (bytes, c2s then s2c)")
    if not records:
        return
    win: dict = defaultdict(lambda: {"c2s": 0, "s2c": 0})
    for r in records:
        win[int(r.t // WINDOW_SECONDS) * WINDOW_SECONDS][r.dir] += r.length
    peak = max(max(v.values()) for v in win.values()) or 1
    for start in sorted(win):
        v = win[start]
        bar = "#" * max(1, round(BAR_WIDTH * v["s2c"] / peak)) if v["s2c"] else ""
        p(f"  {start:6}-{start + WINDOW_SECONDS:<6} c2s {v['c2s']:9} s2c {v['s2c']:9} {bar}")


# ---------------------------------------------------------------- live and follow

def tail_rows(path: Path, stop: Callable[[], bool], idle: float) -> Iterator[dict]:
    """Yield rows appended to a datagrams.jsonl, until stop() is true and the file is drained, or idle seconds pass."""
    last_data = time.monotonic()
    buf = ""
    handle = None
    while True:
        if handle is None and path.exists():
            handle = path.open("r")
        chunk = handle.read() if handle else ""
        if chunk:
            last_data = time.monotonic()
            buf += chunk
            *lines, buf = buf.split("\n")
            for line in lines:
                if line.strip():
                    yield json.loads(line)
            continue
        if stop() or (idle and time.monotonic() - last_data > idle):
            break
        time.sleep(FOLLOW_POLL_SECONDS)
    if handle:
        handle.close()


def watch(rows: Iterator[dict], args, out=None) -> tuple:
    """Decode rows as they come and print what passes the filters. Returns (records, events) for the end summary."""
    out = out or sys.stdout
    dec, keep, fmt = S.Decoder(), make_filter(args), Formatter(args)
    args.show_client = True
    records, events = [], []
    for row in rows:
        rec, evs = dec.feed(row)
        records.append(rec)
        events.extend(evs)
        if args.level in ("datagrams", "both") and datagram_in_range(rec, args):
            print(fmt.datagram(rec), file=out, flush=True)
        if args.level in ("packets", "both"):
            for ev in evs:
                if keep(ev):
                    print(fmt.event(ev), file=out, flush=True)
    return records, events


def run_live(args) -> int:
    """Start proxy.py as a child process writing a capture, and watch that capture as it grows."""
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    cmd = [sys.executable, str(Path(__file__).with_name("proxy.py")), "--listen", args.listen, "--server", args.server,
           "--out", str(out_dir)]
    if args.duration:
        cmd += ["--duration", str(args.duration)]
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    print(f"live: proxy pid {proc.pid} listening on {args.listen}, forwarding to {args.server}, capture in {out_dir}",
          file=sys.stderr, flush=True)
    interrupted = []
    signal.signal(signal.SIGINT, lambda *_: interrupted.append(1))
    signal.signal(signal.SIGTERM, lambda *_: interrupted.append(1))
    try:
        rows = tail_rows(out_dir / "datagrams.jsonl", lambda: bool(interrupted) or proc.poll() is not None, 0)
        records, events = watch(rows, args)
    finally:
        stop_child(proc)
    if args.summary:
        print(file=sys.stdout)
        summarize(records, events, args)
    return 0


def stop_child(proc: subprocess.Popen, wait: float = 10.0):
    if proc.poll() is None:
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            proc.wait(wait)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait(wait)


def run_follow(args) -> int:
    interrupted = []
    signal.signal(signal.SIGINT, lambda *_: interrupted.append(1))
    rows = tail_rows(Path(args.follow) / "datagrams.jsonl", lambda: bool(interrupted), args.idle)
    records, events = watch(rows, args)
    if args.summary:
        print()
        summarize(records, events, args)
    return 0


# ---------------------------------------------------------------- command line

def build_parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("capture", nargs="?", help="capture directory or datagrams.jsonl")
    mode = ap.add_argument_group("modes")
    mode.add_argument("--summary", action="store_true", help="counts, bytes, per-type table, phases, traffic windows")
    mode.add_argument("--live", action="store_true", help="run the proxy (proxy.py) and print packets as they pass")
    mode.add_argument("--follow", metavar="DIR", help="tail a capture directory another tool is writing")
    live = ap.add_argument_group("live options")
    live.add_argument("--listen", default="17261", help="[host:]port the client connects to (default 17261)")
    live.add_argument("--server", default="127.0.0.1:16261", help="host:port of the real server")
    live.add_argument("--out", default=None, help="capture directory the live proxy writes (default .local/captures/live)")
    live.add_argument("--duration", type=float, default=0, help="stop the live proxy after this many seconds")
    live.add_argument("--idle", type=float, default=FOLLOW_IDLE_DEFAULT,
                      help="--follow: stop after this many seconds without new datagrams (0 = never)")
    flt = ap.add_argument_group("filters")
    flt.add_argument("--type", action="append", help="packet type ids and/or label substrings, comma separated")
    flt.add_argument("--dir", choices=["c2s", "s2c"])
    flt.add_argument("--from", dest="t_from", type=float, help="first second to show")
    flt.add_argument("--to", dest="t_to", type=float, help="last second to show")
    flt.add_argument("--client", help="client address (substring) to show")
    flt.add_argument("--search", help="text inside a decoded string or the raw body (case-insensitive)")
    flt.add_argument("--game-only", action="store_true", help="hide handshake, ping and other connection messages")
    flt.add_argument("--limit", type=int, default=0, help="stop after this many lines")
    view = ap.add_argument_group("view")
    view.add_argument("--level", choices=["packets", "datagrams", "both"], default="packets")
    view.add_argument("--width", type=int, default=DEFAULT_WIDTH, help="cut lines to this many characters")
    view.add_argument("--full", action="store_true", help="do not cut lines")
    view.add_argument("--hex-bytes", type=int, default=DEFAULT_HEX_BYTES, help="raw bytes shown for undecoded bodies")
    view.add_argument("--json", action="store_true", help="print the selected packets as JSON lines")
    return ap


def main(argv=None) -> int:
    ap = build_parser()
    args = ap.parse_args(argv)
    args.show_client = False
    try:
        if args.live:
            args.out = args.out or str(S.ROOT / ".local" / "captures" / "live")
            return run_live(args)
        if args.follow:
            return run_follow(args)
        if not args.capture:
            ap.error("give a capture directory, or --live, or --follow DIR")
        records, events = S.decode_capture(S.read_capture(args.capture))
        if not records:
            print("empty capture", file=sys.stderr)
            return 1
        if args.summary:
            summarize(records, events, args)
        elif args.json:
            keep = make_filter(args)
            for ev in events:
                if keep(ev):
                    print(json.dumps(S.event_json(ev), ensure_ascii=False))
        else:
            shown = print_timeline(records, events, args)
            if not shown:
                print("(nothing matches the filters)", file=sys.stderr)
    except BrokenPipeError:
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
