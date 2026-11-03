#!/usr/bin/env python3
"""UDP forwarding proxy that logs every datagram between a client and a server.

The client connects to LISTEN; the proxy keeps one upstream socket per client address (so the server sees
one distinct source port per client) and forwards both ways unchanged. Every datagram becomes one JSON line:
  {"seq":n,"ts":unix_seconds,"mono":seconds_since_start,"dir":"c2s"|"s2c","client":"ip:port","len":n,"hex":"..."}
Output: <out-dir>/datagrams.jsonl, plus <out-dir>/proxy.json (arguments, start and end time, totals).
Standard library only. Usage:
  python3 tools/protocol/proxy.py --listen 17261 --server 127.0.0.1:16261 --out .local/captures/<run-id>
Stops on SIGTERM/SIGINT or after --duration seconds. Idle sessions are dropped after --idle seconds.
"""
import argparse, json, os, select, signal, socket, sys, time

STOP = False


def _stop(*_):
    global STOP
    STOP = True


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--listen", default="17261", help="[host:]port the client connects to (default 17261)")
    ap.add_argument("--server", default="127.0.0.1:16261", help="host:port of the real server")
    ap.add_argument("--out", required=True, help="output directory (created)")
    ap.add_argument("--duration", type=float, default=0, help="stop after this many seconds (0 = until signalled)")
    ap.add_argument("--idle", type=float, default=120, help="drop a client session after this many idle seconds")
    args = ap.parse_args()

    lh, _, lp = args.listen.rpartition(":")
    sh, _, sp = args.server.rpartition(":")
    server = (sh or "127.0.0.1", int(sp))
    os.makedirs(args.out, exist_ok=True)
    signal.signal(signal.SIGTERM, _stop)
    signal.signal(signal.SIGINT, _stop)

    front = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    front.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4 << 20)
    front.bind((lh or "127.0.0.1", int(lp)))
    sessions = {}  # client addr -> [upstream socket, last_activity]
    by_sock = {}   # upstream socket -> client addr
    t0, wall0 = time.monotonic(), time.time()
    seq = 0
    totals = {"c2s": [0, 0], "s2c": [0, 0]}  # datagrams, bytes
    log = open(os.path.join(args.out, "datagrams.jsonl"), "w", buffering=1)

    def record(direction, client, data):
        nonlocal seq
        seq += 1
        totals[direction][0] += 1
        totals[direction][1] += len(data)
        now = time.monotonic()
        log.write(json.dumps({"seq": seq, "ts": round(wall0 + (now - t0), 6), "mono": round(now - t0, 6),
                              "dir": direction, "client": f"{client[0]}:{client[1]}", "len": len(data),
                              "hex": data.hex()}, separators=(",", ":")) + "\n")

    print(f"proxy: listening on {front.getsockname()} -> {server}, out={args.out}", flush=True)
    while not STOP:
        if args.duration and time.monotonic() - t0 > args.duration:
            break
        rl, _, _ = select.select([front] + list(by_sock), [], [], 0.5)
        for s in rl:
            if s is front:
                data, addr = front.recvfrom(65535)
                if addr not in sessions:
                    up = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
                    up.bind(("127.0.0.1", 0))
                    sessions[addr] = [up, time.monotonic()]
                    by_sock[up] = addr
                    print(f"proxy: new client {addr[0]}:{addr[1]} via upstream port {up.getsockname()[1]}", flush=True)
                sessions[addr][1] = time.monotonic()
                record("c2s", addr, data)
                sessions[addr][0].sendto(data, server)
            else:
                data, _src = s.recvfrom(65535)
                addr = by_sock[s]
                sessions[addr][1] = time.monotonic()
                record("s2c", addr, data)
                front.sendto(data, addr)
        now = time.monotonic()
        for addr in [a for a, (_, last) in sessions.items() if now - last > args.idle]:
            up = sessions.pop(addr)[0]
            by_sock.pop(up, None)
            up.close()
            print(f"proxy: dropped idle client {addr[0]}:{addr[1]}", flush=True)
    log.close()
    meta = {"args": vars(args), "server": f"{server[0]}:{server[1]}", "started": wall0, "ended": time.time(),
            "datagrams": seq, "c2s": {"datagrams": totals["c2s"][0], "bytes": totals["c2s"][1]},
            "s2c": {"datagrams": totals["s2c"][0], "bytes": totals["s2c"][1]}}
    with open(os.path.join(args.out, "proxy.json"), "w") as f:
        json.dump(meta, f, indent=2)
        f.write("\n")
    print(f"proxy: stopped, {seq} datagrams", flush=True)


if __name__ == "__main__":
    sys.exit(main())
