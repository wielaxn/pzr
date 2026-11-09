#!/usr/bin/env python3
"""Extract every game packet of chosen (direction, type) pairs from the recorded captures, as hex bodies (spec writer research).

    python3 tools/oracle/mp_cap_samples.py OUT.jsonl TYPE[,TYPE...]  [--dir s2c|c2s] [--captures GLOB]

One JSON line per packet: capture name, direction, type id, time since the capture start, reliability, channel, body hex. Used by the vehicle and
animal checkers (tests/oracle/multiplayer/vehicles, animals) to decode and re-encode genuine packets of the stock server. Read only; never touches
the captures. Python 3.11+, standard library only.
"""
import argparse, glob, json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import session as S  # noqa: E402
import wire as W  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("types")
    ap.add_argument("--dir", default=None)
    ap.add_argument("--captures", default=str(ROOT / ".local" / "captures" / "*"))
    a = ap.parse_args()
    want = {int(x) for x in a.types.split(",")}
    n = 0
    with open(a.out, "w") as f:
        for cap in sorted(glob.glob(a.captures)):
            try:
                rows = W.load_capture(cap)
            except Exception:  # noqa: BLE001
                continue
            _, evs = S.decode_capture(rows)
            for ev in evs:
                if ev.kind == S.KIND_GAME and ev.type_id in want and (a.dir is None or ev.dir == a.dir):
                    f.write(json.dumps({"cap": Path(cap).name, "dir": ev.dir, "type": ev.type_id, "t": ev.t, "rel": ev.reliability,
                                        "chan": ev.channel, "hex": ev.body.hex()}) + "\n")
                    n += 1
    print(n, "packets ->", a.out)


if __name__ == "__main__":
    main()
