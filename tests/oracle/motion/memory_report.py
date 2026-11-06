#!/usr/bin/env python3
"""Memory trials (memory.lua): per tag and zombie, the time from the `away` event (the player put 26 tiles away) until the zombie has no target
and stays without one for one second, and its states on the way. Usage: memory_report.py OUTFILE"""
import json, sys
from collections import defaultdict

rows, away = defaultdict(list), {}
for line in open(sys.argv[1]):
    if '"row"' in line:
        r = json.loads(line)
        if r["tag"].startswith("mem_"):
            rows[r["tag"]].append(r)
    elif '"away"' in line:
        e = json.loads(line)
        away[e["tag"]] = e["n"]
for tag, rs in rows.items():
    n0 = away.get(tag)
    ids = sorted({z["id"] for r in rs for z in r["z"]})
    for zid in ids:
        lost, seq, last_state = None, [], None
        for r in rs:
            if r["n"] < n0:
                continue
            z = next((q for q in r["z"] if q["id"] == zid), None)
            if z is None:
                continue
            has = "tgt" in z
            if z["st"] != last_state:
                seq.append((round((r["n"] - n0) / 60, 2), z["st"], has))
                last_state = z["st"]
            if not has and lost is None:
                lost = r["n"]
            if has:
                lost = None
        print(f"{tag} zombie {zid}: target lost at {None if lost is None else round((lost - n0) / 60, 2)} s after the move; states {seq[:8]}")
