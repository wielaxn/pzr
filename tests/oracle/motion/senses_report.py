#!/usr/bin/env python3
"""Sight notice rates from a pzr_motion run (senses.lua): for each zombie of a trial, its exposure (seconds not yet having a target) and its first
notice, binned by the distance to the player and by the bearing of the player from the zombie's facing (0 = straight ahead, 180 = behind).
Prints per condition (tag without its repetition number): distance bins with zombies exposed, notices, and the notice rate per second.
Usage: senses_report.py OUTFILE [--prefix sight_]"""
import json, math, sys
from collections import defaultdict

DIST_BINS = [0, 2, 4, 6, 8, 10, 12, 15, 18, 22, 26, 30, 40]
ANGLE_BINS = [0, 30, 60, 90, 135, 181]
ACTIVE = {"WalkTowardState", "PathFindState", "LungeState", "AttackState", "StaggerBackState", "ThumpState"}      # a zombie that went after something


def load(path, prefix):
    rows = defaultdict(list)
    for line in open(path):
        if '"row"' in line:
            r = json.loads(line)
            if r["tag"].startswith(prefix) and r["z"]:
                rows[r["tag"]].append(r)
    return rows

def bin_of(v, edges):
    for i in range(len(edges) - 1):
        if edges[i] <= v < edges[i + 1]:
            return i
    return None

def bearing(z, p):
    dx, dy = p["x"] - z["x"], p["y"] - z["y"]
    fx, fy = z.get("fx"), z.get("fy")
    if fx is None or math.hypot(dx, dy) == 0:
        return None
    return abs(math.degrees(math.atan2(fx * dy - fy * dx, fx * dx + fy * dy)))

def analyse(rows):
    cond = defaultdict(lambda: {"exp": defaultdict(float), "ev": defaultdict(int), "zombies": 0, "noticed": 0, "first": []})
    for tag, rs in rows.items():
        name = tag.rsplit("_", 1)[0]
        c = cond[name]
        state = {}
        for a, b in zip(rs, rs[1:]):
            dt = sum(1 for _ in [0]) * (b["tf"] / 30.0) * 6      # one sample every sixth update
            for z in a["z"]:
                s = state.setdefault(z["id"], {"done": False, "t": 0.0})
                if s["done"]:
                    continue
                d = math.hypot(z["x"] - a["p"]["x"], z["y"] - a["p"]["y"])
                ang = bearing(z, a["p"])
                key = (bin_of(d, DIST_BINS), bin_of(ang if ang is not None else 0, ANGLE_BINS))
                bz = next((q for q in b["z"] if q["id"] == z["id"]), None)
                c["exp"][key] += dt
                s["t"] += dt
                if bz is not None and bz["st"] in ACTIVE and z["st"] not in ACTIVE:
                    c["ev"][key] += 1
                    c["first"].append((s["t"], d, ang))
                    s["done"] = True
                elif z["st"] in ACTIVE:
                    s["done"] = True       # started active: not a notice
        c["zombies"] += len(state)
        c["noticed"] += sum(1 for v in state.values() if v["done"])
    return cond

if __name__ == "__main__":
    prefix = sys.argv[sys.argv.index("--prefix") + 1] if "--prefix" in sys.argv else "sight_"
    cond = analyse(load(sys.argv[1], prefix))
    for name, c in cond.items():
        print(f"== {name}: zombies {c['zombies']}, with a first notice {len(c['first'])}")
        for i in range(len(DIST_BINS) - 1):
            e = sum(v for (d, a), v in c["exp"].items() if d == i)
            n = sum(v for (d, a), v in c["ev"].items() if d == i)
            if e > 0:
                print(f"   {DIST_BINS[i]:>2}-{DIST_BINS[i+1]:<2} tiles: exposure {e:7.1f} s, notices {n:3d}, rate {n / e:.3f} /s")
