#!/usr/bin/env python3
"""Zombie speed by kind and state (zmove2.lua): windows of one second inside one state run, distance / time, grouped by the zombie's speed type
(1 sprinter, 2 fast shambler, 3 shambler) and crawling flag. Prints n, median, quartiles. Usage: zspeed_report.py OUTFILE [tag-prefix]"""
import json, math, statistics as st, sys
from collections import defaultdict
prefix = sys.argv[2] if len(sys.argv) > 2 else "zk"
rows = defaultdict(list)
for line in open(sys.argv[1]):
    if '"row"' in line:
        r = json.loads(line)
        if r["tag"].startswith(prefix) and r["z"]:
            rows[r["tag"]].append(r)
W = 60
res = defaultdict(list)
for tag, rs in rows.items():
    ids = {z["id"] for r in rs for z in r["z"]}
    for zid in ids:
        seq = []
        for r in rs:
            z = next((q for q in r["z"] if q["id"] == zid), None)
            if z:
                seq.append((r["tf"] / 30.0, z))
        i = 0
        while i + W <= len(seq):
            win = seq[i:i + W]
            states = {z["st"] for _, z in win}
            if len(states) == 1:
                d = math.hypot(win[-1][1]["x"] - win[0][1]["x"], win[-1][1]["y"] - win[0][1]["y"])
                t = sum(dt for dt, _ in win[1:])
                kind = ("crawler" if win[0][1].get("crawl") else {1: "sprinter", 2: "fast shambler", 3: "shambler"}.get(win[0][1].get("sp"), "?"))
                res[(kind, win[0][1]["st"])].append(d / t)
                i += W
            else:
                i += 10
for (kind, state), v in sorted(res.items()):
    if len(v) >= 3:
        q = st.quantiles(v, n=4) if len(v) >= 4 else [min(v), st.median(v), max(v)]
        print(f"{kind:14s} {state:22s} n={len(v):4d} median {st.median(v):.3f} q1 {q[0]:.3f} q3 {q[-1]:.3f} t/s (max {max(v):.3f})")

# stepwise: the zombie's position changes only every few updates; the speed between two changes inside one state
print("-- stepwise (distance between consecutive position changes over the time between them; median, q1, q3, interval in updates)")
step = defaultdict(list)
bywt = defaultdict(list)
gaps = defaultdict(lambda: defaultdict(int))
for tag, rs in rows.items():
    ids = {z["id"] for r in rs for z in r["z"]}
    for zid in ids:
        prev, t_acc, n_acc = None, 0.0, 0
        for r in rs:
            z = next((q for q in r["z"] if q["id"] == zid), None)
            if not z:
                continue
            t_acc += r["tf"] / 30.0
            n_acc += 1
            if prev is not None and (z["x"], z["y"]) != (prev["x"], prev["y"]):
                if z["st"] == prev["st"]:
                    kind = ("crawler" if z.get("crawl") else {1: "sprinter", 2: "fast shambler", 3: "shambler"}.get(z.get("sp"), "?"))
                    d = math.hypot(z["x"] - prev["x"], z["y"] - prev["y"])
                    step[(kind, z["st"])].append(d / t_acc)
                    if z["st"] in ("WalkTowardState", "PathFindState"):
                        bywt[(kind, str(z.get("wt")))].append(d / t_acc)
                    gaps[(kind, z["st"])][n_acc] += 1
                prev, t_acc, n_acc = z, 0.0, 0
            elif prev is None:
                prev, t_acc, n_acc = z, 0.0, 0
for (kind, state), v in sorted(step.items()):
    if len(v) >= 5 and state not in ("ZombieIdleState",):
        q = st.quantiles(v, n=4)
        g = sorted(gaps[(kind, state)].items(), key=lambda kv: -kv[1])[:3]
        print(f"{kind:14s} {state:22s} n={len(v):4d} median {st.median(v):.3f} q1 {q[0]:.3f} q3 {q[-1]:.3f} t/s; commonest interval (updates, count) {g}")

print("-- by walk type (getWalkType value), walking toward / path finding")
for (kind, wt), v in sorted(bywt.items()):
    if len(v) >= 5:
        print(f"{kind:14s} walktype {wt:>4s} n={len(v):4d} median {st.median(v):.3f} min {min(v):.3f} max {max(v):.3f}")
