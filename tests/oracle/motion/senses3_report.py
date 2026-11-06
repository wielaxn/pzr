#!/usr/bin/env python3
"""Sight by distance and facing angle (senses3.lua): per condition (sight option, hour, god mode, stance) a table of the share of zombies that got a target
(or a chase state) within the trial, by distance of the zombie and by the angle between its facing and the direction to the player, with the median notice time.
Usage: senses3_report.py OUTFILE [--rows]   (--rows also prints the share by distance alone and by angle alone)"""
import json, statistics as st, sys
from collections import defaultdict

cells = defaultdict(lambda: defaultdict(list))          # condition -> (distance, offset) -> [event]
facing_errors, blocked = [], 0
for line in open(sys.argv[1]):
    if '"sight3"' not in line:
        continue
    e = json.loads(line)
    if e.get("ev") != "sight3":
        continue
    if e.get("blocked"):
        blocked += 1
        continue
    cond = (e["sight"], e["hour"], e["god"], e["stance"], e.get("speed"))
    cells[cond][(e["d"], e["off"])].append(e)
    if e.get("seen_off") is not None:
        facing_errors.append(abs(e["seen_off"] - e["off"]))


def share(events):
    hit = [e for e in events if e.get("how")]
    return len(hit), len(events)


def fmt(events):
    hit, n = share(events)
    return f"{hit:2d}/{n:2d}" if n else "  -  "


for cond, table in sorted(cells.items(), key=lambda kv: str(kv[0])):
    distances = sorted({d for d, _ in table})
    offsets = sorted({o for _, o in table})
    print(f"== sight {cond[0]} hour {cond[1]} god {cond[2]} stance {cond[3]} speed {cond[4]}  (zombies {sum(len(v) for v in table.values())})")
    print("   dist  " + "  ".join(f"{o:>5d}" for o in offsets) + "   | all")
    for d in distances:
        row = [table.get((d, o), []) for o in offsets]
        print(f"   {d:4d}  " + "  ".join(f"{fmt(r):>5s}" for r in row) + f"   | {fmt([e for r in row for e in r])}")
    print("   all   " + "  ".join(f"{fmt([e for d in distances for e in table.get((d, o), [])]):>5s}" for o in offsets))
    times = [e["t"] / 60 for v in table.values() for e in v if e.get("how")]
    if times:
        hows = defaultdict(int)
        for v in table.values():
            for e in v:
                if e.get("how"):
                    hows[(e["how"], bool(e.get("snd")))] += 1
        print(f"   notice time median {st.median(times):.2f} s, max {max(times):.2f} s; how (kind, sound response): {dict(hows)}")
print(f"zombies left out because no bearing had a clear line: {blocked}")
if facing_errors:
    print(f"facing placed vs read at update 2: median error {st.median(facing_errors):.1f} deg, max {max(facing_errors):.1f} (n {len(facing_errors)})")
