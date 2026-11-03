#!/usr/bin/env python3
"""Summarise a proxy capture (datagrams.jsonl) at the RakNet framing level. Standard library only.

  python3 tools/protocol/analyze.py .local/captures/<run-id> [--json out.json]

Reports: datagram counts and sizes per direction, offline message counts, ACK/NAK counts, frame reliability types,
split (fragmented) packets, first-byte histogram of the packets inside frames (internal RakNet ids below 0x86 and
the game's own user packets above), split packets reassembled, and a count of user packets by their second and third
bytes (observed values only; their meaning is not decoded here), time to the first game packet, traffic per 10 s window, and two checks for
encryption or compression: whether a known plaintext (the login name) appears in client datagrams, and the average
byte entropy of the game payloads. Uses only the public RakNet layout (see docs/plans/spikes/protocol-capture.md).
"""
import argparse, collections, json, math, zlib
from pathlib import Path

OFFLINE_IDS = {0x01: "unconnected ping", 0x02: "unconnected ping open", 0x05: "open request 1", 0x06: "open reply 1",
               0x07: "open request 2", 0x08: "open reply 2", 0x19: "incompatible protocol", 0x1c: "unconnected pong"}
INTERNAL_IDS = {0x00: "connected ping", 0x03: "connected pong", 0x09: "connection request", 0x10: "connection accepted",
                0x13: "new incoming connection", 0x15: "disconnect notification", 0x14: "no free incoming connections"}
RELIABILITY = {0: "unreliable", 1: "unreliable sequenced", 2: "reliable", 3: "reliable ordered", 4: "reliable sequenced",
               5: "unreliable + receipt", 6: "reliable + receipt", 7: "reliable ordered + receipt"}
USER_PACKET_MIN = 0x86
PLAINTEXT_PROBE = b"pzrcapture"


def parse_frames(d):
    """Yield (reliability, split, payload) for each frame of a data datagram (header 3-byte number, then frames).

    `split` is None for a whole packet, else (compound size, split id, index) as in the public layout."""
    pos = 4
    while pos + 3 <= len(d):
        flags = d[pos]
        rel, is_split = flags >> 5, bool(flags & 0x10)
        nbytes = (int.from_bytes(d[pos + 1:pos + 3], "big") + 7) // 8
        pos += 3
        if rel in (2, 3, 4, 6, 7):
            pos += 3
        if rel == 1 or rel == 4:
            pos += 3
        if rel in (1, 3, 4, 7):
            pos += 3 + 1 if rel != 1 else 0
        split = None
        if is_split:
            split = (int.from_bytes(d[pos:pos + 4], "big"), int.from_bytes(d[pos + 4:pos + 6], "big"),
                     int.from_bytes(d[pos + 6:pos + 10], "big"))
            pos += 10
        payload = d[pos:pos + nbytes]
        pos += nbytes
        if len(payload) < nbytes:
            return
        yield rel, split, payload


def reassemble(pending, direction, split, payload):
    """Collect the pieces of a split packet; return the whole payload once the last piece arrives, else None."""
    count, sid, index = split
    parts = pending.setdefault((direction, sid), {})
    parts[index] = payload
    if len(parts) < count:
        return None
    del pending[(direction, sid)]
    return b"".join(parts[i] for i in sorted(parts))


def entropy(b):
    if not b:
        return 0.0
    c = collections.Counter(b)
    return -sum(v / len(b) * math.log2(v / len(b)) for v in c.values())


def analyse(rows):
    out = {"datagrams": {}, "offline": collections.Counter(), "acks": collections.Counter(), "reliability": collections.Counter(),
           "split_frames": 0, "split_packets": 0, "game_type_bytes": collections.Counter(), "game_type_size": collections.Counter(), "internal": collections.Counter(), "user_first_byte": collections.Counter(),
           "user_by_dir": collections.Counter(), "windows": collections.Counter()}
    t0 = rows[0]["mono"]
    sizes = {"c2s": [], "s2c": []}
    user_payloads, first_user, plaintext_hits, zlib_ok, pending = [], None, 0, 0, {}
    for r in rows:
        d = bytes.fromhex(r["hex"])
        sizes[r["dir"]].append(len(d))
        out["windows"][int((r["mono"] - t0) // 10) * 10] += len(d)
        if PLAINTEXT_PROBE in d and r["dir"] == "c2s":
            plaintext_hits += 1
        b = d[0]
        if b in OFFLINE_IDS:
            out["offline"][f"{r['dir']} {OFFLINE_IDS[b]}"] += 1
        elif b & 0x40 and b & 0x80:
            out["acks"][f"{r['dir']} ACK"] += 1
        elif b & 0x20 and b & 0x80:
            out["acks"][f"{r['dir']} NAK"] += 1
        elif b & 0x80:
            for rel, split, p in parse_frames(d):
                out["reliability"][f"{r['dir']} {RELIABILITY[rel]}"] += 1
                if split:
                    out["split_frames"] += 1
                    p = reassemble(pending, r["dir"], split, p)
                    if p is None:
                        continue
                    out["split_packets"] += 1
                if p[0] in INTERNAL_IDS:
                    out["internal"][f"{r['dir']} {INTERNAL_IDS[p[0]]}"] += 1
                elif p[0] >= USER_PACKET_MIN:
                    out["user_by_dir"][r["dir"]] += 1
                    out["user_first_byte"][f"{p[0]:#04x}"] += 1
                    user_payloads.append(p)
                    key = f"{r['dir']} {p[1]:#04x} {p[2]:#04x}" if len(p) > 2 else f"{r['dir']} short"
                    out["game_type_bytes"][key] += 1
                    out["game_type_size"][key] += len(p)
                    if first_user is None:
                        first_user = r["mono"] - t0
                else:
                    out["internal"][f"{r['dir']} other id {p[0]:#04x}"] += 1
    for p in user_payloads:
        try:
            zlib.decompress(p[1:])
            zlib_ok += 1
        except zlib.error:
            pass
    out["datagrams"] = {k: {"count": len(v), "bytes": sum(v), "max": max(v), "mean": round(sum(v) / len(v), 1)}
                        for k, v in sizes.items() if v}
    out["first_user_packet_s"] = None if first_user is None else round(first_user, 2)
    out["span_s"] = round(rows[-1]["mono"] - t0, 1)
    out["plaintext_login_name_in_client_datagrams"] = plaintext_hits
    out["user_payload_mean_entropy_bits_per_byte"] = round(sum(entropy(p) for p in user_payloads) / max(1, len(user_payloads)), 2)
    out["user_payloads_that_inflate_as_zlib"] = zlib_ok
    size_buckets = collections.Counter(("<=100" if n <= 100 else "<=500" if n <= 500 else "<=1000" if n <= 1000 else ">1000")
                                       for v in sizes.values() for n in v)
    out["size_buckets"] = dict(size_buckets)
    out["game_type_bytes"] = {k: {"packets": v, "bytes": out["game_type_size"][k]} for k, v in out["game_type_bytes"].most_common(40)}
    del out["game_type_size"]
    for k in ("offline", "acks", "reliability", "internal", "user_first_byte", "user_by_dir", "windows"):
        out[k] = dict(sorted(out[k].items(), key=lambda kv: (-kv[1] if k != "windows" else kv[0])))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("capture_dir")
    ap.add_argument("--json")
    args = ap.parse_args()
    rows = [json.loads(l) for l in (Path(args.capture_dir) / "datagrams.jsonl").read_text().splitlines() if l.strip()]
    res = analyse(rows)
    print(json.dumps(res, indent=1))
    if args.json:
        Path(args.json).write_text(json.dumps(res, indent=1) + "\n")


if __name__ == "__main__":
    main()
