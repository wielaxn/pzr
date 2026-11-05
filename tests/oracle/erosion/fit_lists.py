#!/usr/bin/env python3
"""Fits, from erosion dumps, the per-soil choice lists of trees, bushes and plants and the spawn chance by noise value.

    python3 tests/oracle/erosion/fit_lists.py DUMP_NAME [DUMP_NAME ...]

For each square record the oracle gives the soil class, the draw number r of the square's position (the 90 by 90 table of
tables.jsonl) and the kind chosen. A list of length n picks entry floor(r n / 100); a soil's list is the shortest list
consistent with every observation. Also prints, per category, the spawn decision against the noise value. Research tool.
"""
import collections
import json
import re
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402

CATEGORIES = ("NatureTrees", "NatureBush", "NaturePlants")


def draw(r, n):
    """The pick from a list of n entries for table value r (32-bit float arithmetic, capped at n - 1)."""
    return min(int(np.float32(np.float32(r) / np.float32(100.0)) * np.float32(n)), n - 1)


def records(names, magic):
    for name in names:
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] != "chunk":
                continue
            for s in d["sq"]:
                x, y, e_int, _, soil, _, do_nothing, _, regs, _ = s[:10]
                r = magic[(abs(x) % 90) + (abs(y) % 90) * 90]
                for reg in regs.split("/") if regs else []:
                    cls, fields = reg.split("|")
                    f = dict(kv.split("=") for kv in fields.split(";"))
                    yield cls, x, y, e_int, soil, r, f


def fit_lists(obs):
    out = {}
    for soil, pairs in sorted(obs.items()):
        found = None
        for n in range(1, 41):
            slots = {}
            ok = True
            for r, k in pairs:
                slot = draw(r, n)
                if slots.setdefault(slot, k) != k:
                    ok = False
                    break
            if ok:
                found = (n, [slots.get(i) for i in range(n)])
                break
        out[soil] = (found, len(pairs))
    return out


def main(names):
    _, _, _, magic = nm.load_tables()
    obs = {c: collections.defaultdict(set) for c in CATEGORIES}
    chance = {c: collections.defaultdict(lambda: [0, 0]) for c in CATEGORIES}
    for cls, x, y, e_int, soil, r, f in records(names, magic):
        if cls in CATEGORIES and int(f["spawnTime"]) > 0:       # a new spawn (a later growth), not a replaced map object
            obs[cls][soil].add((r, int(f["gameObj"])))
    for cls in CATEGORIES:
        print(f"== {cls}: list per soil class from new-spawn records")
        for soil, (found, n_obs) in fit_lists(obs[cls]).items():
            print(f"  soil {soil:2d}: {n_obs:4d} distinct (r, kind) observations ->",
                  f"length {found[0]} {found[1]}" if found else "no consistent list")


if __name__ == "__main__":
    main(sys.argv[1:])
