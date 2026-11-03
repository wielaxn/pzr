#!/usr/bin/env python3
"""Walk the public RakNet connection handshake against the stock server with a hand-written client.

Sends only packets documented publicly (offline request 1 and 2, then the framed CONNECTION_REQUEST and
NEW_INCOMING_CONNECTION) and prints every datagram that comes back with its size and first bytes, so the
transport can be characterised without the game client. It stops after the handshake and a few seconds of
listening; it sends no game packets. Standard library only.

  python3 tools/protocol/handshake.py --port 16261 --out .local/captures/<run-id>/handshake.json
Public layouts: https://minecraft.wiki/w/RakNet , https://wiki.bedrock.dev/servers/raknet ,
https://github.com/MFDGaming/MinecraftRakNetDocumentation (Bedrock dialect; the server here answers protocol 6).
"""
import argparse, json, os, socket, struct, sys, time

MAGIC = bytes.fromhex("00ffff00fefefefefdfdfdfd12345678")


def addr7(ip, port):
    return b"\x04" + bytes((~int(x)) & 0xFF for x in ip.split(".")) + struct.pack(">H", port)


def u24(n):
    return struct.pack("<I", n)[:3]


def frame(payload, reliability=2, rel_index=0, order_index=0, channel=0):
    flags = reliability << 5
    out = bytes([flags]) + struct.pack(">H", len(payload) * 8)
    if reliability in (2, 3, 4, 6, 7):
        out += u24(rel_index)
    if reliability in (1, 4):
        out += u24(order_index)
    if reliability in (1, 3, 4, 7):
        out += u24(order_index) + bytes([channel])
    return out + payload


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=16261)
    ap.add_argument("--mtu", type=int, default=1400)
    ap.add_argument("--listen", type=float, default=4.0)
    ap.add_argument("--out")
    a = ap.parse_args()
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", 0))
    srv = (a.host, a.port)
    guid = struct.unpack(">Q", os.urandom(8))[0]
    log = []
    t0 = time.monotonic()

    def send(label, data):
        s.sendto(data, srv)
        log.append({"t": round(time.monotonic() - t0, 4), "dir": "c2s", "label": label, "len": len(data), "head": data[:24].hex()})
        print(f"c2s {label}: {len(data)}B head={data[:16].hex()}")

    def recv(timeout):
        s.settimeout(timeout)
        try:
            d, _ = s.recvfrom(65535)
        except socket.timeout:
            return None
        log.append({"t": round(time.monotonic() - t0, 4), "dir": "s2c", "len": len(d), "head": d[:40].hex()})
        print(f"s2c {len(d)}B head={d[:24].hex()}")
        return d

    send("open_req_1", b"\x05" + MAGIC + b"\x06" + b"\x00" * (a.mtu - 28 - 18))
    r1 = recv(2)
    send("open_req_2", b"\x07" + MAGIC + addr7(a.host, a.port) + struct.pack(">H", a.mtu) + struct.pack(">Q", guid))
    r2 = recv(2)
    if not r2 or r2[0] != 0x08:
        print("no OPEN_CONNECTION_REPLY_2; stopping")
    else:
        now = int(time.time() * 1000)
        req = b"\x09" + struct.pack(">Q", guid) + struct.pack(">Q", now) + b"\x00"
        send("connection_request", b"\x84" + u24(0) + frame(req, 2, 0))
        deadline = time.monotonic() + a.listen
        seq_out, rel = 1, 1
        got_accept = False
        while time.monotonic() < deadline:
            d = recv(0.5)
            if d is None:
                continue
            if d[0] & 0x80 and not d[0] & 0x60 and len(d) > 7:
                # a frame set: ACK it, then look at the first frame's first payload byte
                send("ack", b"\xc0" + struct.pack(">H", 1) + b"\x01" + d[1:4])
                flags = d[4]
                rt = flags >> 5
                if True:
                    off = 7 + 3 + (3 if rt in (1, 4) else 0) + (4 if rt in (1, 3, 4, 7) else 0) - (3 if rt in (0, 1) else 0)
                    pay = d[off:]
                    if pay[:1] == b"\x10" and not got_accept:
                        got_accept = True
                        # NEW_INCOMING_CONNECTION: server address, ten internal addresses, two times
                        nic = b"\x13" + addr7(a.host, a.port) + addr7("127.0.0.1", 0) * 10 + struct.pack(">QQ", now, now)
                        send("new_incoming_connection", b"\x84" + u24(seq_out) + frame(nic, 2, 1))
                        seq_out += 1
                    elif pay[:1] == b"\x00" and len(pay) >= 9:
                        send("connected_pong", b"\x84" + u24(seq_out) + frame(b"\x03" + pay[1:9] + struct.pack(">Q", int(time.time() * 1000)), 0))
                        seq_out += 1
                    elif pay[:1] not in (b"\x10",):
                        print(f"   unexpected frame payload id 0x{pay[0]:02x} len {len(pay)}")
    if a.out:
        with open(a.out, "w") as f:
            json.dump({"target": f"{a.host}:{a.port}", "guid": guid, "datagrams": log}, f, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
