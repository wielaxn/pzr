#!/usr/bin/env python3
"""Reads the newest .local/golden/ownership/<run>/events.jsonl written by net_chain.py and tests the chain: relayed damage = event damage x delta x (0.3 + 0.1 x weapon level) x 1.5 x F x H,
delta = 2 x distance / reach (1 below 0.3), F = 1.5 when the target does not face the attacker. Prints per batch the mean and spread of relayed / predicted."""
import glob, json, math, statistics, sys

REACH = {"Base.BaseballBat": 1.25, "Base.Axe": 1.2, "Base.Machete": 1.23, "Base.KitchenKnife": 0.9, "Base.Sledgehammer": 1.35, "Base.Crowbar": 1.25}
TWO_HANDED = {"Base.BaseballBat", "Base.Axe", "Base.Sledgehammer", "Base.Crowbar"}
FACING_DOT = 0.3


def parse(x):
    f = x.split("|")
    return dict(id=int(f[0]), d=float(f[1]), zx=float(f[2]), zy=float(f[3]), ax=float(f[4]), ay=float(f[5]), fx=float(f[6]), fy=float(f[7]), health=float(f[8]), part=f[9], w=f[10])


def predict(h, level, reach):
    dx, dy = h["ax"] - h["zx"], h["ay"] - h["zy"]
    dist = math.hypot(dx, dy)
    delta = 2.0 * dist / reach
    if delta < 0.3:
        delta = 1.0
    face = math.degrees(math.atan2(h["fy"], h["fx"]))
    ang = math.degrees(math.atan2(dy, dx))
    q = round(face / 45) * 45
    diff = abs((q - ang + 180) % 360 - 180)
    facing = math.cos(math.radians(diff)) > FACING_DOT
    return h["d"] * delta * (0.3 + 0.1 * level) * 1.5 * (1.0 if facing else 1.5), dist, facing


def main(path=None):
    path = path or sorted(glob.glob(str(__file__).split("tests/")[0] + ".local/golden/ownership/2*/events.jsonl"))[-1]
    print(path)
    for line in open(path):
        r = json.loads(line)
        if r.get("kind") != "chain_rows":
            continue
        hits = [parse(x) for x in r["rows"] if "|" in x]
        rel = r["relayed"]
        label = r["label"]
        w = r["weapon"]
        level = 0
        if label.startswith("skill."):
            level = max(0, int(label.split(".")[1]) - 1)
        ratios = []
        for h, R in zip(hits, rel):
            p, dist, facing = predict(h, level, REACH[w])
            ratios.append(R / p if p > 0 else float("nan"))
        ok = [x for x in ratios if x == x]
        print(f"{label:28s} n {len(ok):3d}  relayed/predicted mean {statistics.mean(ok):.4f} sd {statistics.pstdev(ok):.4f} min {min(ok):.3f} max {max(ok):.3f}")


if __name__ == "__main__":
    main(*sys.argv[1:])
