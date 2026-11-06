#!/usr/bin/env python3
"""Whole-cell report of the tiled censuses: python3 cellrep.py LABEL JOB [TAGS...]  -> per trial: zombies in the cell (union of the four windows, duplicates by position),
the clusters (single link, 12 tiles) with size and centre."""
import math, sys, an
CELL = (10496, 10752, 9216, 9472)

def union(sets, job, tag, names="CBAD"):
    allz = []
    for n in names:
        s = sets.get(f"{job}.{tag}_{n}")
        if not s: continue
        for z in s["z"]:
            if not any(abs(z["x"] - w["x"]) < 0.2 and abs(z["y"] - w["y"]) < 0.2 and z["out"] == w["out"] for w in allz):
                allz.append(z)
    return allz

def clusters(zs, link=12.0):
    left = list(zs); out = []
    while left:
        grp = [left.pop()]; i = 0
        while i < len(grp):
            near = [z for z in left if math.hypot(z["x"] - grp[i]["x"], z["y"] - grp[i]["y"]) <= link]
            for z in near: left.remove(z); grp.append(z)
            i += 1
        out.append(grp)
    return out

def main():
    label, job = sys.argv[1], sys.argv[2]
    sets, order, ev = an.load(label)
    tags = sys.argv[3:] or [n.split(".")[1][:-2] for n in order if n.startswith(job + ".") and n.endswith("_C")]
    for tag in tags:
        zs = union(sets, job, tag)
        incell = [z for z in zs if CELL[0] <= z["x"] < CELL[1] and CELL[2] <= z["y"] < CELL[3]]
        out = [z for z in incell if not z["room"]]
        cl = sorted((len(g) for g in clusters(out)), reverse=True)
        ages = [sets[f"{job}.{tag}_{n}"].get("age") for n in "CBAD" if f"{job}.{tag}_{n}" in sets]
        print(f"{tag:6s} age {ages[0] and round(ages[0],1)} cell zombies {len(incell)} outdoor {len(out)} room {len(incell)-len(out)} clusters(size) {cl[:12]}")
if __name__ == "__main__":
    main()
