#!/usr/bin/env python3
"""Attraction values (attract.lua, attract_rooms.lua): the open-field law against the measurements, and the factor on the squared distance per kind of place.
Usage: attract_report.py MOD_OUTPUT.jsonl"""
import collections
import math
import sys
import noise_lib as nl

rows = nl.attract(sys.argv[1])
print(len(rows), "values")


def value(r, factor=1.0):
    reach = r["R"] * r["mult"]
    return max(0.0, r["V"] * (1 - factor * r["d"] ** 2 / reach ** 2)) if reach else 0.0


worst = max((abs(r["att"] - value(r)) for r in rows if nl.space_class(r) == "both outside"), default=0)
print("open field (both in the open): largest difference to V * (1 - d^2 / (R * multiplier)^2):", round(worst, 5))
by_class = collections.defaultdict(list)
for r in rows:
    reach = r["R"] * r["mult"]
    if 0 < r["att"] < r["V"] and r["d"] > 0.5:
        by_class[nl.space_class(r)].append((1 - r["att"] / r["V"]) * reach ** 2 / r["d"] ** 2)       # factor k with att = V * (1 - k d^2 / reach^2)
for cls, ks in sorted(by_class.items()):
    ks.sort()
    print(f"{cls}: {len(ks)} values, factor on the squared distance min {ks[0]:.4f} median {ks[len(ks) // 2]:.4f} max {ks[-1]:.4f}")
zeros = collections.Counter(nl.space_class(r) for r in rows if r["att"] == 0)
print("zero values by place:", dict(zeros))
