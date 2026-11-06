#!/usr/bin/env python3
"""Frame cap trials (caps.lua): speed in tiles per second over the first two seconds of free movement (before the obstacles of the east arm), the
frame multiplier tf and the real update interval, per cap. Usage: caps_report.py OUTFILE"""
import json, math, statistics as st, sys
from collections import defaultdict
rows = defaultdict(list)
for line in open(sys.argv[1]):
    if '"row"' in line:
        r = json.loads(line)
        if r["tag"].startswith("cap"):
            rows[r["tag"]].append(r)
for tag, rs in rows.items():
    mv = [i for i, r in enumerate(rs) if r["p"]["st"] == "PlayerMovementState" or r["p"]["an"] in ("run", "sprint")]
    if len(mv) < 100:
        print(tag, "short"); continue
    a = mv[0] + 20
    seg, t = [], 0.0
    for r in rs[a:]:
        seg.append(r)
        t += r["tf"] / 30.0
        if t > 1.6:
            break
    dist = math.hypot(seg[-1]["p"]["x"] - seg[0]["p"]["x"], seg[-1]["p"]["y"] - seg[0]["p"]["y"])
    sim = sum(r["tf"] / 30.0 for r in seg[1:])
    wall = (seg[-1]["ms"] - seg[0]["ms"]) / 1000
    print(f"{tag}: {dist / sim:.4f} t/s by frame multiplier time ({sim:.3f} s), {dist / wall:.4f} t/s by wall time ({wall:.3f} s); "
          f"tf median {st.median(r['tf'] for r in seg):.4f}; step per update {dist / (len(seg) - 1):.5f}; updates per wall s {(len(seg) - 1) / wall:.1f}")
