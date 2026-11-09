#!/usr/bin/env python3
"""Checker for the animal codecs (tools/protocol/mp_codecs/animals.py): decode and re-encode every packet of the sample files byte for byte.

    python3 tests/oracle/multiplayer/animals/check_animals.py [SAMPLES.jsonl ...]

Default samples: .local/golden/multiplayer/animals/cap_samples.jsonl (made by tools/oracle/mp_cap_samples.py from the recorded captures: genuine
stock-server packets and stock-client requests) and every <run id>.taps.jsonl of the vehicle runs (tools/oracle/mp_vehicles_run.py). The taps hold
only what the stock server sent to the bots; <run id>.sent.jsonl holds what the bots sent (built with the same codecs: accepted-by-the-server evidence only).
Prints, per (direction, type), the packets seen, decoded fully, re-encoded identically, and the first failures. Exit code 1 when a re-encode differs.
"""
import argparse, collections, glob, json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tools" / "save"))
import packets as P  # noqa: E402

DEFAULT = [str(ROOT / ".local/golden/multiplayer/animals/cap_samples.jsonl")] + sorted(glob.glob(str(ROOT / ".local/golden/multiplayer/vehicles/*.taps.jsonl")))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="*", default=DEFAULT)
    ap.add_argument("--world", default=None)
    ap.add_argument("--show", type=int, default=3)
    a = ap.parse_args()
    stats = collections.defaultdict(lambda: [0, 0, 0])      # seen, full, identical
    bad = collections.defaultdict(list)
    for fn in a.files:
        for line in open(fn):
            r = json.loads(line)
            direction = r.get("dir") or "s2c"
            if "user" in r and "dir" not in r and fn.endswith("sent.jsonl"):
                direction = "c2s"
            t = r["type"]
            if (direction, t) not in P.CODECS or not (58 <= t <= 67 or 160 <= t <= 162):
                continue
            body = bytes.fromhex(r["hex"])
            k = (direction, t)
            stats[k][0] += 1
            d, st = P.decode_body(direction, t, body)
            if st == "full":
                stats[k][1] += 1
            try:
                ok = st != "error" and P.encode_body(direction, t, d) == body
            except Exception as e:  # noqa: BLE001
                ok = False
                d = {"_error": repr(e)}
            if ok:
                stats[k][2] += 1
            elif len(bad[k]) < a.show:
                bad[k].append((fn.split("/")[-1], body[:48].hex(), st, str(d)[:200]))
    worst = 0
    for k, (n, full, ident) in sorted(stats.items()):
        print(f"{k[0]} {k[1]:>3}: seen {n:6d}  full {full:6d}  identical {ident:6d}")
        worst += n - ident
        for b in bad[k]:
            print("    FAIL", b)
    sys.exit(1 if worst else 0)


if __name__ == "__main__":
    main()
