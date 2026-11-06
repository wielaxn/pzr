#!/usr/bin/env python3
"""Sight trials with fixed distances (senses2.lua): per condition (tag without the repetition) and starting distance, how many zombies got a target
(or left the idle state for a chase state) within the 15 seconds, and the median time to it. Usage: senses2_report.py OUTFILE"""
import json, math, statistics as st, sys
from collections import defaultdict
ACTIVE = {"WalkTowardState", "PathFindState", "LungeState", "AttackState", "StaggerBackState"}
rows = defaultdict(list)
for line in open(sys.argv[1]):
    if '"row"' in line:
        r = json.loads(line)
        if r["tag"].startswith("sight2_") and r["z"]:
            rows[r["tag"]].append(r)
res = defaultdict(lambda: defaultdict(lambda: [0, 0, 0, []]))      # cond -> distance -> [zombies, with target, chased, times]
for tag, rs in rows.items():
    cond = tag.rsplit("_", 1)[0]
    p0 = rs[0]["p"]
    first = {z["id"]: z for z in rs[0]["z"]}
    t0 = rs[0]["n"]
    got_t, got_a = {}, {}
    for r in rs:
        for z in r["z"]:
            if z["g"] and z["id"] not in got_t:
                got_t[z["id"]] = (r["n"] - t0) / 60.0
            if z["st"] in ACTIVE and z["id"] not in got_a:
                got_a[z["id"]] = (r["n"] - t0) / 60.0
    for zid, z in first.items():
        d = round(math.hypot(z["x"] - p0["x"], z["y"] - p0["y"]))
        e = res[cond][d]
        e[0] += 1
        e[1] += zid in got_t
        e[2] += zid in got_a
        if zid in got_t:
            e[3].append(got_t[zid])
for cond, ds in sorted(res.items()):
    print("==", cond)
    for d, (n, t, a, times) in sorted(ds.items()):
        print(f"   {d:2d} tiles: zombies {n}, with target {t}, chasing {a}" + (f", median time to target {st.median(times):.2f} s" if times else ""))
