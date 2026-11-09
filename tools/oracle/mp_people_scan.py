#!/usr/bin/env python3
"""Print decoded examples of given packet type ids from recorded captures (validation of the "people" codecs).
    python3 tools/oracle/mp_people_scan.py CAPTURE_DIR... --types 22,53,25 [--n 3]
Counts every packet of the types, how many decode fully or with a tail, how many re-encode byte for byte, and prints the first n decoded bodies per (direction, type)."""
import argparse
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
import wire as W  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("captures", nargs="+")
    ap.add_argument("--types", required=True)
    ap.add_argument("--n", type=int, default=2)
    a = ap.parse_args()
    want = {int(x) for x in a.types.split(",")}
    stats = collections.defaultdict(lambda: collections.Counter())
    shown = collections.Counter()
    for cap in a.captures:
        reasm = W.Reassembler()
        for line in open(Path(cap) / "datagrams.jsonl"):
            r = json.loads(line)
            x = W.decode_datagram(bytes.fromhex(r["hex"]))
            if not isinstance(x, W.DataDatagram):
                continue
            for f in x.frames:
                whole = reasm.push(r["dir"] + "|" + r.get("client", ""), f)
                if whole is None or whole[0] != W.GAME_PACKET:
                    continue
                t, body = P.split_envelope(whole)
                if t not in want:
                    continue
                key = (r["dir"], t)
                d, st = P.decode_body(r["dir"], t, body)
                stats[key][st] += 1
                if st in ("full", "partial"):
                    stats[key]["roundtrip_ok" if P.encode_body(r["dir"], t, d) == body else "roundtrip_diff"] += 1
                if shown[key] < a.n:
                    shown[key] += 1
                    print(Path(cap).name, key, st, len(body), json.dumps(d)[:300])
    for k, v in sorted(stats.items()):
        print(k, dict(v))


if __name__ == "__main__":
    main()
