#!/usr/bin/env python3
"""Summarise the zombie rows of a pzr_motion run: per tag and tracked zombie the state sequence with durations (seconds from the update's own
frame time) and the speed in tiles per second per state. Usage: zombie_report.py OUTFILE [TAG...]"""
import json, math, sys, statistics as st
from collections import OrderedDict, defaultdict

def load(path):
    rows = []
    for line in open(path):
        if '"row"' in line:
            rows.append(json.loads(line))
    return rows

def runs(rs, zid):
    """[(state, anim, seconds, updates, distance covered)] for consecutive updates in one state."""
    out, cur = [], None
    prev = None
    for r in rs:
        z = next((z for z in r["z"] if z["id"] == zid), None)
        if z is None:
            continue
        key = (z["st"], z.get("an"))
        dt = r["tf"] / 30.0
        d = math.hypot(z["x"] - prev["x"], z["y"] - prev["y"]) if prev else 0.0
        if cur is None or cur[0] != key:
            cur = [key, 0.0, 0, 0.0]
            out.append(cur)
        cur[1] += dt
        cur[2] += 1
        cur[3] += d
        prev = z
    return out

def speeds(rs, zid, states):
    v = defaultdict(list)
    prev = None
    for r in rs:
        z = next((z for z in r["z"] if z["id"] == zid), None)
        if z is None:
            continue
        if prev is not None and z["st"] == prev["st"]:
            d = math.hypot(z["x"] - prev["x"], z["y"] - prev["y"])
            v[z["st"]].append(d / (r["tf"] / 30.0))
        prev = z
    return v

if __name__ == "__main__" and "--durations" not in sys.argv:
    by = OrderedDict()
    for r in load(sys.argv[1]):
        by.setdefault(r["tag"], []).append(r)
    for tag, rs in by.items():
        if len(sys.argv) > 2 and tag not in sys.argv[2:]:
            continue
        ids = sorted({z["id"] for r in rs for z in r["z"]})
        for zid in ids:
            seq = runs(rs, zid)
            print(f"{tag} zombie {zid}: " + " > ".join(f"{k[0]}/{k[1]} {t:.2f}s ({n}u, {d:.2f}t)" for k, t, n, d in seq))
            tot = defaultdict(lambda: [0.0, 0.0])
            for k, t, n, d in seq:
                tot[k[0]][0] += t
                tot[k[0]][1] += d
            print("    per state: " + "; ".join(f"{s} {t:.2f}s {d:.2f}t = {d / t if t else 0:.3f} t/s" for s, (t, d) in tot.items()))

def durations(path, prefix):
    """Complete state runs (not the first, not the last of a zombie's trace) by speed kind and state: n, median, min, max seconds."""
    by = defaultdict(list)
    rows = defaultdict(list)
    for r in load(path):
        if r["tag"].startswith(prefix):
            rows[r["tag"]].append(r)
    for tag, rs in rows.items():
        for zid in sorted({z["id"] for r in rs for z in r["z"]}):
            zs = next((z for r in rs for z in r["z"] if z["id"] == zid), None)
            kind = "crawler" if zs.get("crawl") else {1: "sprinter", 2: "fast shambler", 3: "shambler"}.get(zs.get("sp"), "?")
            seq = runs(rs, zid)
            for k, t, n, d in seq[1:-1]:
                if n >= 3:
                    by[(kind, k[0])].append(t)
    for (kind, state), v in sorted(by.items()):
        print(f"{kind:14s} {state:24s} n={len(v):3d} median {st.median(v):.2f} s  min {min(v):.2f}  max {max(v):.2f}")

if len(sys.argv) > 3 and sys.argv[2] == "--durations":
    durations(sys.argv[1], sys.argv[3])
