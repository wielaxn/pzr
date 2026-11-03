#!/usr/bin/env python3
"""Send the public RakNet offline messages to a UDP server and print how it answers.

Only packets documented publicly (unconnected ping, open connection request 1) are sent. Used to
characterise the transport of the stock no-Steam dedicated server without a game client.
Standard library only. Usage: python3 tools/protocol/probe.py [--host 127.0.0.1] [--port 16261]
"""
import argparse, json, os, socket, struct, sys, time

MAGIC = bytes.fromhex("00ffff00fefefefefdfdfdfd12345678")
NAMES = {0x01: "UNCONNECTED_PING", 0x02: "UNCONNECTED_PING_OPEN_CONNECTIONS", 0x05: "OPEN_CONNECTION_REQUEST_1",
         0x06: "OPEN_CONNECTION_REPLY_1", 0x07: "OPEN_CONNECTION_REQUEST_2", 0x08: "OPEN_CONNECTION_REPLY_2",
         0x19: "INCOMPATIBLE_PROTOCOL_VERSION", 0x1C: "UNCONNECTED_PONG"}


def ask(sock, addr, pkt, wait=1.5):
    sock.sendto(pkt, addr)
    t0 = time.monotonic()
    out = []
    sock.settimeout(wait)
    try:
        while True:
            data, _ = sock.recvfrom(65535)
            out.append((round(time.monotonic() - t0, 4), data))
            sock.settimeout(0.3)
    except socket.timeout:
        pass
    return out


def describe(data):
    pid = data[0]
    d = {"id": f"0x{pid:02x}", "name": NAMES.get(pid, "?"), "len": len(data), "magic_present": MAGIC in data}
    if pid == 0x1C and len(data) >= 33:
        d["server_guid"] = struct.unpack(">Q", data[9:17])[0]
        n = struct.unpack(">H", data[33:35])[0] if len(data) >= 35 else 0
        d["pong_text_len"] = n
        d["pong_text_is_ascii"] = data[35:35 + n].isascii()
    if pid == 0x06 and len(data) >= 28:
        d["server_guid"] = struct.unpack(">Q", data[17:25])[0]
        d["security_flag"] = data[25]
        d["mtu"] = struct.unpack(">H", data[26:28])[0]
    if pid == 0x19 and len(data) >= 26:
        d["server_protocol_version"] = data[1]
        d["server_guid"] = struct.unpack(">Q", data[18:26])[0]
    return d


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=16261)
    ap.add_argument("--versions", default="0-12", help="protocol version bytes to try in request 1 (a-b)")
    ap.add_argument("--out", help="write the results as JSON here")
    args = ap.parse_args()
    addr = (args.host, args.port)
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", 0))
    res = {"target": f"{args.host}:{args.port}", "probes": []}

    def probe(label, pkt):
        r = ask(s, addr, pkt)
        entry = {"probe": label, "sent_len": len(pkt), "sent_id": f"0x{pkt[0]:02x}",
                 "replies": [dict(describe(d), after_s=t) for t, d in r]}
        res["probes"].append(entry)
        print(f"{label}: sent {len(pkt)} bytes -> " + ("; ".join(
            f"{x['name']} {x['len']}B" + (f" mtu={x['mtu']}" if "mtu" in x else "") +
            (f" proto={x['server_protocol_version']}" if "server_protocol_version" in x else "") for x in entry["replies"])
            or "no reply"), flush=True)
        return r

    guid = os.urandom(8)
    probe("unconnected_ping", b"\x01" + struct.pack(">Q", 1) + MAGIC + guid)
    probe("unconnected_ping_open", b"\x02" + struct.pack(">Q", 2) + MAGIC + guid)
    lo, hi = (int(x) for x in args.versions.split("-"))
    for ver in range(lo, hi + 1):
        for mtu in (1464,):
            probe(f"open_connection_request_1 proto={ver} mtu_pad={mtu}",
                  b"\x05" + MAGIC + bytes([ver]) + b"\x00" * (mtu - 18 - 28))
    probe("garbage_not_raknet", b"\x00" * 20)
    probe("bad_magic_request_1", b"\x05" + b"\x11" * 16 + b"\x05" + b"\x00" * 1000)
    if args.out:
        with open(args.out, "w") as f:
            json.dump(res, f, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
