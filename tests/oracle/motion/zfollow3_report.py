#!/usr/bin/env python3
"""Report of the zfollow3.lua client run (spec writer, our own code): per trial the state runs of the first zombie, the thump counts of the watch events, and for the lane and corner trials the
walking speed of every zombie (distance over time while it is in the walk or path-find states).
    python3 tests/oracle/motion/zfollow3_report.py MOD_OUTPUT.jsonl [tag-prefix]"""
import json
import math
import statistics as st
import sys
from collections import defaultdict


def load(path):
    rows, events = defaultdict(list), defaultdict(list)
    for line in open(path):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "row" and r.get("z"):
            rows[r["tag"]].append(r)
        elif r.get("kind") == "ev" and r.get("tag"):
            events[r["tag"]].append(r)
    return rows, events


def times(rs):
    t, out = 0.0, []
    for r in rs:
        t += r["tf"] / 30.0
        out.append(t)
    return out


def per_zombie_speed(rs, ts, i, lo=1.0, hi=None):
    """Median over one-second windows of the speed of zombie i, windows between lo and hi seconds."""
    pts = [(t, r["z"][i]["x"], r["z"][i]["y"]) for t, r in zip(ts, rs) if len(r["z"]) > i]
    out, a = [], 0
    while a < len(pts):
        b = a
        while b < len(pts) and pts[b][0] - pts[a][0] < 1.0:
            b += 1
        if b >= len(pts):
            break
        if pts[a][0] >= lo and (hi is None or pts[b][0] <= hi):
            out.append(math.hypot(pts[b][1] - pts[a][1], pts[b][2] - pts[a][2]) / (pts[b][0] - pts[a][0]))
        a = b
    return out


def main():
    path = sys.argv[1]
    prefix = sys.argv[2] if len(sys.argv) > 2 else ""
    rows, events = load(path)
    for tag in sorted(rows):
        if not tag.startswith(prefix):
            continue
        rs = rows[tag]
        ts = times(rs)
        ends = [e for e in events[tag] if e.get("ev") == "trial_end"]
        n = max(len(r["z"]) for r in rs)
        print(f"== {tag}: {len(rs)} updates, {ts[-1]:.1f} s, zombies {n}, end {ends[-1] if ends else None}")
        runs, cur = [], None
        for t, r in zip(ts, rs):
            s = r["z"][0].get("st")
            if cur is None or cur[0] != s:
                cur = [s, t, t]
                runs.append(cur)
            cur[2] = t
        print("   states of zombie 0:", "; ".join(f"{s} {a:.1f}-{b:.1f}" for s, a, b in runs if b - a >= 0.3)[:600])
        if tag.startswith("s1") or tag.startswith("s2"):
            sp = []
            for i in range(n):
                v = per_zombie_speed(rs, ts, i)
                if v:
                    sp.append(st.median(v))
            if sp:
                print(f"   per-zombie median speed (n={len(sp)}): " + " ".join(f"{x:.2f}" for x in sorted(sp)) + f"   min {min(sp):.2f} max {max(sp):.2f} median {st.median(sp):.2f}")
        watch = [e for e in events[tag] if e.get("ev") == "watch"]
        if watch and not tag.startswith("l1"):
            keys = [k for k in watch[0] if k not in ("kind", "ev", "tag", "ms", "n", "k")]
            print(f"   watch ({len(watch)} events): first {[{k: watch[0].get(k) for k in keys}]} last {[{k: watch[-1].get(k) for k in keys}]}")
            if any("thumping" in w for w in watch):
                print("   zombies hitting at each watch:", [w.get("thumping") for w in watch][:20])
        jumps = [e for e in events[tag] if e.get("ev") == "jump"]
        if jumps:
            print("   jump at update", jumps[0].get("k"))


if __name__ == "__main__":
    main()
