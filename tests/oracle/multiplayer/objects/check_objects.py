#!/usr/bin/env python3
"""Checker for the multiplayer "objects" area: decodes every packet stored in the golden runs of tools/oracle/mp_objects_run.py
(.local/golden/multiplayer/objects/*.json, never committed) with the codecs of tools/protocol/mp_codecs/objects.py and checks that
re-encoding gives the same bytes. Prints one line per packet type (count, fully decoded, re-encode differences, tail bytes).
Exit code 1 when a decoded packet does not re-encode byte for byte. Usage: python3 tests/oracle/multiplayer/objects/check_objects.py [file.json ...]
"""
import glob
import json
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import packets as P  # noqa: E402

C2S_STEPS = ("(ann -> server)", "(admin -> server)", "(ann, no capability)", "(ann, ordinary player)", "(admin)", "(ann)")


def direction(label, user, ty):
    """Packets in the taps are always what the bot received (server to client)."""
    return "s2c"


def main(files):
    stats = defaultdict(lambda: [0, 0, 0, 0])
    bad = 0
    for f in files:
        for ev in json.load(open(f)):
            for user, pk in (ev.get("packets") or {}).items():
                for t, ty, h in pk:
                    body = bytes.fromhex(h)
                    try:
                        d, status = P.decode_body("s2c", ty, body)
                    except Exception as e:  # noqa: BLE001
                        status, d = f"error {e}", None
                    s = stats[ty]
                    s[0] += 1
                    if d is None:
                        continue
                    if status == "full":
                        s[1] += 1
                    if "_tail" in d:
                        s[3] += 1
                    try:
                        again = P.encode_body("s2c", ty, d)
                    except Exception as e:  # noqa: BLE001
                        again = None
                    if again != body:
                        s[2] += 1
                        bad += 1
                        print("DIFF", ty, ev["label"], user, h[:80])
    print("type  packets  full  reencode_diffs  with_tail")
    for ty in sorted(stats):
        print(f"{ty:4d}  {stats[ty][0]:7d}  {stats[ty][1]:4d}  {stats[ty][2]:14d}  {stats[ty][3]:9d}")
    return 1 if bad else 0


if __name__ == "__main__":
    files = sys.argv[1:] or sorted(glob.glob(str(ROOT / ".local" / "golden" / "multiplayer" / "objects" / "2*.json")))
    sys.exit(main(files))
