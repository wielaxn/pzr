#!/usr/bin/env python3
"""Round-trip checker of the world/player/luachannel packet codecs (tools/protocol/mp_codecs/world.py, player.py, luachannel.py).

Scans every capture in .local/captures (or the ones named on the command line), decodes each game packet of the packet ids this area owns
and re-encodes it; reports per (direction, id): packets seen, decoded fully, decoded with a tail, undecodable, re-encode differences.
Exit status 0 when there are no re-encode differences. Standard library only.

    python3 tests/oracle/multiplayer/world/roundtrip_check.py [capture dir ...] [--json out.json]
"""
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402
import mp_codecs  # noqa: E402,F401
import session as S  # noqa: E402

IDS = {14, 15, 16, 17, 18, 19, 20, 21, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 38, 100, 101, 103, 104, 106, 107, 110, 111, 113, 114, 118, 119,
       144, 145, 146, 147, 148, 150, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 198, 199, 208, 209, 210,
       217, 218, 289, 290, 291, 292, 293, 294, 295, 296, 297, 299}


def main(argv):
    out_json = None
    if "--json" in argv:
        i = argv.index("--json")
        out_json = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    caps = [Path(a) for a in argv] or sorted(p for p in (ROOT / ".local" / "captures").iterdir() if (p / "datagrams.jsonl").exists())
    stats = collections.defaultdict(lambda: collections.Counter())
    bad = []
    for cap in caps:
        rows = S.read_capture(cap)
        res = S.decode_capture(rows)
        events = res[1] if isinstance(res, tuple) else res
        for ev in events:
            if ev.kind != S.KIND_GAME or ev.type_id not in IDS:
                continue
            key = (ev.dir, ev.type_id)
            st = stats[key]
            st["packets"] += 1
            try:
                dec, status = P.decode_body(ev.dir, ev.type_id, ev.body)
            except Exception as e:  # noqa: BLE001
                st["error"] += 1
                if len(bad) < 40:
                    bad.append((cap.name, key, "error " + repr(e)[:100], ev.body[:30].hex()))
                continue
            st[status] += 1
            if status in ("full", "partial"):
                try:
                    back = P.encode_body(ev.dir, ev.type_id, dec)
                except Exception as e:  # noqa: BLE001
                    st["reencode_error"] += 1
                    bad.append((cap.name, key, "encode " + repr(e)[:100], ev.body[:30].hex()))
                    continue
                if back != ev.body:
                    st["reencode_diff"] += 1
                    if len(bad) < 40:
                        bad.append((cap.name, key, "diff", ev.body[:30].hex()))
    print(f"{'dir':4} {'id':>4} {'packets':>8} {'full':>6} {'partial':>8} {'none':>6} {'error':>6} {'diff':>5}")
    total_diff = 0
    for (d, t), st in sorted(stats.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        print(f"{d:4} {t:>4} {st['packets']:>8} {st['full']:>6} {st['partial']:>8} {st['none']:>6} {st['error']:>6} {st['reencode_diff'] + st['reencode_error']:>5}")
        total_diff += st["reencode_diff"] + st["reencode_error"]
    for b in bad:
        print("BAD", *b)
    if out_json:
        Path(out_json).write_text(json.dumps({f"{k[0]}:{k[1]}": dict(v) for k, v in stats.items()}, indent=1))
    return 1 if total_diff else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
