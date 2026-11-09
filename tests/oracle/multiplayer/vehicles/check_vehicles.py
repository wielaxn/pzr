#!/usr/bin/env python3
"""Checker for the vehicle codecs (tools/protocol/mp_codecs/vehicles.py): decode and re-encode every packet of the sample files byte for byte.

    python3 tests/oracle/multiplayer/vehicles/check_vehicles.py [SAMPLES.jsonl ...]

Default samples: .local/golden/multiplayer/vehicles/cap_samples.jsonl (made by tools/oracle/mp_cap_samples.py from the recorded captures: genuine
stock-server packets and stock-client requests) and every <run id>.taps.jsonl of the vehicle runs (tools/oracle/mp_vehicles_run.py). The taps hold
only what the stock server sent to the bots; <run id>.sent.jsonl holds what the bots sent (built with the same codecs: accepted-by-the-server evidence only).
Prints, per (direction, type), the packets seen, decoded fully, re-encoded identically, and the first failures. Exit code 1 when a re-encode differs.
With --world DIR (a folder holding WorldDictionaryReadable.lua; a copy is in .local/golden/multiplayer/vehicles/world) it also parses the vehicle record inside every full update (69) with tools/save/vehicle.py and re-encodes it.
"""
import argparse, collections, glob, json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
sys.path.insert(0, str(ROOT / "tools" / "save"))
import packets as P  # noqa: E402

DEFAULT = [str(ROOT / ".local/golden/multiplayer/vehicles/cap_samples.jsonl")] + sorted(glob.glob(str(ROOT / ".local/golden/multiplayer/vehicles/*.taps.jsonl")))


def check_records(files, world):
    """Parse the vehicle record of every full update (69) with the vehicles.db reader and re-encode it (spec/save/vehicles-players.md D2)."""
    import worlddir
    import vehicle
    ctx = worlddir.make_ctx(world)
    n = ok = 0
    for fn in files:
        for line in open(fn):
            r = json.loads(line)
            if r["type"] != 69 or r.get("dir", "s2c") != "s2c":
                continue
            d, st = P.decode_body("s2c", 69, bytes.fromhex(r["hex"]))
            if st == "error":
                continue
            rec = bytes.fromhex(d["record"])
            n += 1
            try:
                ok += vehicle.encode(vehicle.decode(rec, ctx), ctx) == rec
            except Exception as e:  # noqa: BLE001
                print("    record FAIL", repr(e)[:120])
    print(f"vehicle records in full updates: {n}, parsed and re-encoded identically: {ok}")
    return n - ok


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
            if (direction, t) not in P.CODECS or not (68 <= t <= 97 or 160 <= t <= 166):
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
    if a.world:
        worst += check_records(a.files, a.world)
    for k, (n, full, ident) in sorted(stats.items()):
        print(f"{k[0]} {k[1]:>3}: seen {n:6d}  full {full:6d}  identical {ident:6d}")
        worst += n - ident
        for b in bad[k]:
            print("    FAIL", b)
    sys.exit(1 if worst else 0)


if __name__ == "__main__":
    main()
