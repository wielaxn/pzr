#!/usr/bin/env python3
"""Memory (memory2.lua): per option, the time from the player's disappearance to each zombie dropping its target, in seconds (updates / 60 and
as the client's frame-time sum), and whether a zombie ever lost it. Usage: memory2_report.py OUTFILE"""
import json, statistics as st, sys
from collections import defaultdict
away, starts, lost, ends, states = {}, {}, defaultdict(list), defaultdict(list), defaultdict(list)
for line in open(sys.argv[1]):
    if '"mem_' not in line:
        continue
    e = json.loads(line)
    key = (e.get("option"), e.get("rep"))
    if e["ev"] == "mem_start":
        starts[key] = e["zombies"]
        print(f"start option {e['option']} rep {e['rep']}: zombies {e['zombies']}, with target {e['targets']}, sandbox value {e['sandbox_memory']}")
    elif e["ev"] == "mem_away":
        away[key] = e
    elif e["ev"] == "mem_lost":
        if away[key]["targets"] == starts[key]:        # trials in which every zombie had a target when the player went away
            lost[e["option"]].append(e["updates"])
            states[e["option"]].append((e["state"], round(e["dist_player"])))
    elif e["ev"] == "mem_end":
        if away[key]["targets"] == starts[key]:
            ends[e["option"]].append((e["waited"], e["still_targeting"]))
for option in sorted(lost.keys() | ends.keys()):
    ups = sorted(lost[option])
    still = sum(s for _, s in ends[option])
    print(f"option {option}: lost target after (updates) {ups} = {[round(u / 60, 2) for u in ups]} s; never lost {still}")
    if ups:
        print(f"   states and distance to the player when the target went: {states[option]}")
        print(f"   median {st.median(ups) / 60:.2f} s, min {min(ups) / 60:.2f}, max {max(ups) / 60:.2f}")
