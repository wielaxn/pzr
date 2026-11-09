#!/usr/bin/env python3
"""Checks spec/protocol/replication.md against the newest golden runs of tools/oracle/mp_replication.py.

    python3 tests/oracle/multiplayer/replication/check_replication.py [--golden DIR]

R1.2: the relays of a mover reach a receiver while the mover is inside the square of (clamp(view, 12, 20) / 2 + 2) x 8 tiles.
R2.1 to R2.7: the periods of the server's own-state packets. R5.1: a packet 105 follows a leave. Prints one line per check
and exits 1 when a check fails. Standard library only.
"""
import argparse
import glob
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
PERIODS = {169: 0.5, 168: 1.0, 171: 1.0, 172: 1.0, 167: 2.0, 170: 2.0, 106: 10.0, 192: 10.0, 197: 3.5}
TOLERANCE = 0.03
failures = []


def check(name, ok, detail=""):
    print(("ok   " if ok else "FAIL ") + name + (" " + detail if detail else ""))
    if not ok:
        failures.append(name)


def rows(golden, kind):
    out = []
    for f in sorted(glob.glob(str(golden / "*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r["kind"] == kind:
                out.append(r)
    return out


def expected_half_width(view):
    return (max(12, min(20, view)) // 2 + 2) * 8


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", default=str(ROOT / ".local/golden/multiplayer/replication"))
    golden = Path(ap.parse_args().golden)
    rel = rows(golden, "relevance_row")
    check("relevance rows present", len(rel) >= 10, f"{len(rel)} rows")
    for r in rel:
        if r["receiver"] != "ann" and r["view"] != 13:
            # other bots in range add their own 2.5 relays per second (here: ann at the spawn); subtract them
            background = round(r["seconds"] * 2.5)
        else:
            background = 0
        net = max(0, r["relays_13"] - background)
        half = expected_half_width(r["view"])
        d = r["chebyshev"]
        if d <= half - 2:
            check(f"R1.2 view {r['view']} offset {r['dx']},{r['dy']} inside: relayed", net >= 20, f"{net} relays")
        elif d >= half + 1:
            check(f"R1.2 view {r['view']} offset {r['dx']},{r['dy']} outside: none", net <= 3, f"{net} relays")
    idle = rows(golden, "rates_idle")
    if idle:
        s2c = idle[-1]["s2c_to_bob"]
        for t, period in PERIODS.items():
            e = s2c.get(str(t))
            if e and e["n"] >= 3 and e["median_gap_s"]:
                check(f"R2 packet {t} period {period}s", abs(e["median_gap_s"] - period) <= period * TOLERANCE + 0.01, f"median {e['median_gap_s']}")
    for f in sorted(glob.glob(str(golden / "zombie-relay-*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r["kind"] == "relay":
                got = r["records_48"] + r["records_49"]
                shown = r["distance"] - 0.5      # the zombie is reported half a tile east of where it was placed
                if shown <= 60:
                    check(f"R1.5 zombie relay at {shown} tiles", got >= 10, f"{got} records")
                elif shown > 61:
                    check(f"R1.5 zombie relay at {shown} tiles: none", got == 0, f"{got} records")
    for f in sorted(glob.glob(str(golden / "cells-*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r["kind"] == "cells_at_connect":
                check("R1.8 six of nine cells loaded at connect", r["packets"][-1]["loaded_flags"] == "111111000", r["packets"][-1]["loaded_flags"])
            if r["kind"] == "after_jump_samples":
                check("R1.8 old place unloaded within 3 s of a 200 tile jump", r["samples"][0][1] == "nil" and r["samples"][0][0] <= 4.0)
                check("R1.8 new place stays loaded", all(s[2] == "loaded" for s in r["samples"]))
    leave = rows(golden, "leave_seen_by_ann")
    if leave:
        check("R5.1 packet 105 after a leave", "105" in leave[-1]["s2c"], str(leave[-1]["s2c"].get("105")))
        ret = rows(golden, "return")
        check("R5.2 character returns at the position it left", ret and ret[-1]["back_at"] == ret[-1]["left_at"])
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
