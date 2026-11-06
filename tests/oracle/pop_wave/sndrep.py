#!/usr/bin/env python3
"""Arrival report of a sound trial series: python3 sndrep.py LABEL JOB  -> per trial: counts over time, new zombies by side."""
import sys, an
label, job = sys.argv[1], sys.argv[2]
sets, order, ev = an.load(label)
trials = []
for n in order:
    if n.startswith(job + ".") and n.endswith("_pre"):
        trials.append(n[len(job) + 1:-4])
for t in trials:
    pre = sets[f"{job}.{t}_pre"]
    line = f"{t:8s} pre {len(pre['z']):3d} |"
    last = None
    for k in (2, 4, 6, 8, 12, 16, 24, 36, 60):
        s = sets.get(f"{job}.{t}_t{k}")
        if s is None:
            continue
        same, gone, new = an.pair(pre, s)
        line += f" {k}s:+{len(new)}-{len(gone)}"
        last = s
    print(line)
    if last is not None:
        same, gone, new = an.pair(pre, last)
        sides = {}
        for z in new:
            k, d = an.side(last, z)
            key = (k if d < an.BORDER else "in") + ("0" if an.inten(last, z) == 0 else "+")
            sides[key] = sides.get(key, 0) + 1
        print("          new by side:", dict(sorted(sides.items())), " box", an.box(last))
