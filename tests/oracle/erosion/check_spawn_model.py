#!/usr/bin/env python3
"""Checks a reference model of the new-growth decision (trees, bushes, plants) against server erosion dumps.

    python3 tests/oracle/erosion/check_spawn_model.py RULES_JSON DUMP_NAME [DUMP_NAME ...]

RULES_JSON (kept in .local, never committed) holds the per-soil choice lists. The model: a plain natural-floor square (the
floor is its only object) that gets a growth record has a kind chosen by the square's draw number, a first appearance time
from its noise value, and for trees and bushes a last growth step from its noise value. Prints how many squares the model
predicts exactly. The lists are confirmed (or corrected) by this comparison; the thresholds come out of it as measured chances.
"""
import collections
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402

F32 = np.float32


def clerp(t, a, b):
    t2 = F32(F32(1.0 - math.cos(float(F32(t)) * math.pi)) / F32(2.0))
    return F32(F32(a) * F32(F32(1.0) - t2) + F32(b) * t2)


def chances():
    tree, bush, plant = [0] * 100, [0] * 100, [0] * 100
    for i in range(100):
        if i >= 50:
            tree[i] = int(clerp((i - 50) / 50.0, 0.0, 90.0))
        if 45 <= i < 60:
            bush[i] = int(clerp((i - 45) / 15.0, 0.0, 20.0))
        if 60 <= i < 90:
            bush[i] = int(clerp((i - 60) / 30.0, 20.0, 0.0))
        if 20 <= i < 50:
            plant[i] = int(clerp((i - 20) / 30.0, 0.0, 8.0))
        elif 50 <= i < 80:
            plant[i] = int(clerp((i - 50) / 30.0, 8.0, 0.0))
    return tree, bush, plant


def draw(r, n):
    return min(int(F32(F32(r) / F32(100.0)) * F32(n)), n - 1)


def predict(rules, chance, soil, e, r):
    tree, bush, plant = chance
    if tree[e] > 0 and draw(r, 101) < tree[e]:
        lst = rules["trees"][soil]
        return ("NatureTrees", lst[draw(r, len(lst))] - 1, 2 + (e - 50) // 17 - 1, 130 - e)
    if draw(r, 101) < bush[e]:
        lst = rules["bush"][soil]
        return ("NatureBush", lst[draw(r, len(lst))] - 1, e // 60, 100 - e)
    if draw(r, 101) < plant[e]:
        lst = rules["plants"][soil]
        return ("NaturePlants", lst[draw(r, len(lst))] - 1, None, 100 - e)
    return None


def main(rules_path, names):
    rules = json.loads(Path(rules_path).read_text())
    rules = {k: {int(s): v for s, v in d.items()} for k, d in rules.items()}
    _, _, _, magic = nm.load_tables()
    chance = chances()
    stats = collections.Counter()
    bad = []
    for name in names:
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] != "chunk":
                continue
            for s in d["sq"]:
                x, y, e, _, soil, _, _, _, regs, sprites = s[:10]
                objs = sprites.split("|")
                if len(objs) != 1 or not objs[0].startswith("blends_natural_01"):
                    continue
                if soil not in rules["trees"]:
                    stats["soil without list"] += 1
                    continue
                r = magic[(abs(x) % 90) + (abs(y) % 90) * 90]
                want = predict(rules, chance, soil, e, r)
                got = None
                for reg in regs.split("/") if regs else []:
                    cls, fields = reg.split("|")
                    if cls in ("NatureTrees", "NatureBush", "NaturePlants"):
                        f = dict(kv.split("=") for kv in fields.split(";"))
                        got = (cls, int(f["gameObj"]), int(f["maxStage"]) if "maxStage" in f else None, int(f["spawnTime"]))
                        break
                stats["plain natural squares"] += 1
                if want == got:
                    stats["exact"] += 1
                    stats["exact with a growth" if got else "exact with none"] += 1
                else:
                    stats["different"] += 1
                    if len(bad) < 8:
                        bad.append((x, y, soil, e, r, want, got))
    for k, v in stats.items():
        print(f"{k}: {v}")
    for b in bad:
        print("  mismatch", b)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
