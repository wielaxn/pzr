#!/usr/bin/env python3
"""Reads chain_rows of net_chain.py: the server's own roll (damage number of the hit event) per batch. A roll is the script range's uniform draw times a state multiplier and times 2 for the first hit of a swing (else 1);
the two groups are separated by the gap in log space. Prints per batch: the multiplier m of the first-hit group (mean of d / (2 x 0.5 (lo + hi)), min and max over the range limits), the share of first hits and the same for the others."""
import glob, json, math, statistics, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
from chain_report import parse

RANGE = {"Base.BaseballBat": (0.8, 1.1), "Base.Axe": (0.8, 2.0), "Base.Machete": (2.0, 3.0), "Base.KitchenKnife": (0.3, 0.7), "Base.Sledgehammer": (2.0, 3.0), "Base.Crowbar": (0.6, 1.15)}


def split(values):
    s = sorted(math.log(v) for v in values)
    gaps = [(s[i + 1] - s[i], i) for i in range(len(s) - 1)]
    g, i = max(gaps)
    cut = math.exp((s[i] + s[i + 1]) / 2)
    return [v for v in values if v >= cut], [v for v in values if v < cut], g


def main():
    path = sorted(glob.glob(str(__file__).split("tests/")[0] + ".local/golden/ownership/2*/events.jsonl"))[-1]
    for line in open(path):
        r = json.loads(line)
        if r.get("kind") != "chain_rows":
            continue
        hits = [parse(x) for x in r["rows"] if "|" in x]
        lo, hi = RANGE[r["weapon"]]
        d = [h["d"] for h in hits]
        first, rest, gap = split(d)
        mid = (lo + hi) / 2
        mf = statistics.mean(first) / (2 * mid) if first else float("nan")
        mr = statistics.mean(rest) / mid if rest else float("nan")
        print(f"{r['label']:22s} n {len(d):3d} first {len(first):3d} (m {mf:.3f}, range {min(first)/(2*lo):.3f}..{max(first)/(2*hi):.3f} of 2 lo..2 hi)  others {len(rest):3d} (m {mr:.3f})  gap {gap:.2f}")


if __name__ == "__main__":
    main()
