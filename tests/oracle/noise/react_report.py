#!/usr/bin/env python3
"""Reaction trials (react.lua): per condition and distance bin, how many zombies left the idle state within 8 s, how many ended closer, the latency.
Usage: react_report.py MOD_OUTPUT.jsonl"""
import collections
import sys
import noise_lib as nl

BINS = [0, 3, 6, 9, 11, 12, 13, 14, 15, 16, 18, 40]
groups = collections.defaultdict(list)
for tag, trial in nl.reaction(sys.argv[1]).items():
    groups[tag.rsplit("_r", 1)[0]] += trial["zombies"]
for cond, zs in sorted(groups.items()):
    print("==", cond, len(zs), "zombies")
    for lo, hi in zip(BINS, BINS[1:]):
        sel = [z for z in zs if lo <= z["d0"] < hi]
        if not sel:
            continue
        reacted = [z for z in sel if z["left"] is not None and z["left"] < 8.0]
        lat = sorted(z["left"] for z in reacted)
        closer = sum(1 for z in reacted if z["d1"] < z["d0"] - 1.0)
        print(f"  {lo:2d}-{hi:2d} tiles: {len(sel):3d} zombies, left idle within 8 s {len(reacted):3d}, ended 1+ tile closer {closer:3d}"
              + (f", latency median {lat[len(lat) // 2]:.2f} s (min {lat[0]:.2f}, max {lat[-1]:.2f})" if lat else ""))

# timeline of the zombies that heard (worth above zero by the floor rule) and left idle within 1.3 s, starting within 12 tiles of the sound
print("== timeline (heard, left idle within 1.3 s, started within 12 tiles)")
import math
by_opt = collections.defaultdict(lambda: collections.defaultdict(list))
arrivals = collections.defaultdict(list)
pathfind = collections.defaultdict(lambda: [0, 0])
for tag, trial in nl.reaction(sys.argv[1]).items():
    ev = trial["event"]
    if not tag.startswith("react"):
        continue
    for z in trial["zombies"]:
        if z["left"] is None or z["left"] >= 1.3 or z["d0"] >= 12:
            continue
        o = by_opt[ev["opt"]]
        o["left"].append(z["left"])
        if z["turn"]:
            o["turn_start"].append(z["turn"][0])
            o["turn_len"].append(z["turn"][1] - z["turn"][0] + 0.05)
        if z["walk"] is not None:
            o["walk"].append(z["walk"])
        pathfind[int(z["d0"] // 3) * 3][0] += z["pathfind"]
        pathfind[int(z["d0"] // 3) * 3][1] += 1
        if z["arrive"]:
            man = abs(z["x0"] - ev["sx"]) + abs(z["y0"] - ev["sy"])
            arrivals[int(man // 4) * 4].append(max(abs(z["arrive"]["x"] - ev["sx"]), abs(z["arrive"]["y"] - ev["sy"])))
for opt, d in sorted(by_opt.items()):
    for key, vals in d.items():
        vals.sort()
        print(f"  option {opt} {key}: n {len(vals)} min {vals[0]:.2f} median {vals[len(vals) // 2]:.2f} max {vals[-1]:.2f}")
allv = collections.defaultdict(list)
for d in by_opt.values():
    for k, v in d.items():
        allv[k] += v
for k, v in allv.items():
    v.sort()
    print(f"  all options {k}: n {len(v)} min {v[0]:.2f} median {v[len(v) // 2]:.2f} max {v[-1]:.2f}")
print("  zombies that went through PathFindState, by starting distance (3-tile bins):", {k: tuple(v) for k, v in sorted(pathfind.items())})
print("  largest offset of the stopping square from the sound, by starting Manhattan distance:",
      {k: (len(v), round(sorted(v)[len(v) // 2], 1), round(max(v), 1)) for k, v in sorted(arrivals.items())})
