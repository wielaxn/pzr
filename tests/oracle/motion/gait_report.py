#!/usr/bin/env python3
"""Summarise the per-update rows of a pzr_motion run: for every recorded tag the steady speed in tiles per second, from the position
change between updates and the update's own frame time (tf / 30 s), after the warm-up. Usage: gait_report.py OUTFILE [TAG...]"""
import json, math, sys, statistics as st

def load(path):
    rows = []
    for line in open(path):
        if '"row"' in line:
            rows.append(json.loads(line))
    return rows

def by_tag(rows):
    out = {}
    for r in rows:
        out.setdefault(r["tag"], []).append(r)
    return out

def moving_span(rs):
    """Updates between the key press and release events are not in the rows; use the moving state of the player instead."""
    return [i for i, r in enumerate(rs) if r["p"]["st"] not in ("IdleState",)]

def report(tag, rs, warm=60):
    idx = moving_span(rs)
    if len(idx) < 10:
        return f"{tag}: not moving ({len(rs)} rows)"
    a, b = idx[0], idx[-1]
    seg = rs[a:b + 1]
    steps = []
    for r0, r1 in zip(seg, seg[1:]):
        d = math.hypot(r1["p"]["x"] - r0["p"]["x"], r1["p"]["y"] - r0["p"]["y"])
        dt = r1["tf"] / 30.0
        steps.append((d, dt, r1["p"]["st"], r1["p"]["an"]))
    steady = steps[warm:-10] if len(steps) > warm + 20 else steps
    spd = [d / dt for d, dt, *_ in steady]
    tot = sum(d for d, *_ in steady) / sum(dt for _, dt, *_ in steady)
    s0, s1 = seg[0]["p"], seg[-1]["p"]
    return (f"{tag}: rows {len(rs)} moving {len(seg)} steady {len(steady)} speed {tot:.4f} t/s (per-update median {st.median(spd):.4f}, "
            f"min {min(spd):.3f} max {max(spd):.3f}); per-update step median {st.median(d for d, *_ in steady):.5f}; states {sorted(set(x[2] for x in steady))} "
            f"anim {sorted(set(x[3] for x in steady))}; vars {seg[len(seg)//2]['p']['vars']}")

if __name__ == "__main__":
    rows = load(sys.argv[1])
    for tag, rs in by_tag(rows).items():
        if len(sys.argv) > 2 and tag not in sys.argv[2:]:
            continue
        print(report(tag, rs))
