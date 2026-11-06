#!/usr/bin/env python3
"""Endurance trials (endur.lua): per tag the statistic at the start and end, the least-squares slope per second over the whole stretch and over
its first and last ten seconds, and the share of updates in each animation. Usage: endur_report.py OUTFILE"""
import json, sys
from collections import defaultdict, Counter
rows = defaultdict(list)
for line in open(sys.argv[1]):
    if '"row"' in line:
        r = json.loads(line)
        if r["tag"].startswith("end_"):
            rows[r["tag"]].append(r)

def slope(rs):
    t = 0.0
    xs, ys = [], []
    for r in rs:
        t += r["tf"] / 30.0
        xs.append(t)
        ys.append(r["p"]["end_"])
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    return sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / max(sum((x - mx) ** 2 for x in xs), 1e-9)

for tag, rs in rows.items():
    anim = Counter(r["p"]["an"] for r in rs)
    k = 600
    print(f"{tag}: {len(rs)} updates, endurance {rs[2]['p']['end_']:.4f} -> {rs[-1]['p']['end_']:.4f}; slope per s: whole {slope(rs):+.5f}, first 10 s {slope(rs[:k]):+.5f}, last 10 s {slope(rs[-k:]):+.5f}; "
          f"animations {dict(anim.most_common(4))}")
