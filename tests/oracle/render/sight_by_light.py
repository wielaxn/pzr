#!/usr/bin/env python3
"""Zombie sight by the light the player stands in (spec/render/lighting.md Li26): share of zombies that got a target (or a chase state) within the trial, per light condition,
by distance and by the angle between the zombie's facing and the player.  Reads the `sight3` rows of a run of senses_light_suite.lua.

    python3 tests/oracle/render/sight_by_light.py RUN_DIR
"""
import collections
import json
import sys
from pathlib import Path

cells = collections.defaultdict(lambda: collections.defaultdict(list))
for line in open(Path(sys.argv[1]) / "mod_output.jsonl"):
    if '"sight3"' not in line:
        continue
    e = json.loads(line)
    if e.get("ev") != "sight3" or e.get("blocked"):
        continue
    cond = (e.get("light") or "natural") + ("+torch" if e.get("torch") else "")
    cells[cond][(e["d"], e["off"])].append(e)
for cond, table in cells.items():
    print(f"== {cond}")
    dists = sorted({k[0] for k in table})
    offs = sorted({k[1] for k in table})
    print("   offset " + "".join(f"{d:>10}" for d in dists))
    for off in offs:
        row = []
        for d in dists:
            ev = table.get((d, off), [])
            hit = [x for x in ev if x.get("how")]
            t = sorted(x["t"] for x in hit)
            row.append(f"{len(hit)}/{len(ev)}" + (f"@{t[len(t) // 2] / 60:.1f}s" if t else ""))
        print(f"   {off:>6} " + "".join(f"{c:>10}" for c in row))
