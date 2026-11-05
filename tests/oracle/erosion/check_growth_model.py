#!/usr/bin/env python3
"""Checks the growth step rule of trees and bushes against clock dumps (dump_region.py --clock-steps).

    python3 tests/oracle/erosion/check_growth_model.py CYCLE NAME[:CLOCK] ...

A growth record gives the first clock at which the plant shows (spawn time) and its last growth step. The shown step is
floor((clock - spawn time) / (CYCLE / (last step + 1))) capped at the last step, never lower than a step already shown. The
step of a tree picture `e_<kind>_1_<n>` is n mod 4; of a bush picture `f_bushes_1_<n>` it is 1 if (n mod 16) >= 8 else 0.
Prints how many records the rule predicts (shown or not shown, and the step) at each dump. Research tool.
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main(cycle, items):
    cycle = float(cycle)
    for item in items:
        name, _, clock = item.partition(":")
        etick = None
        stats = collections.Counter()
        for line in open(ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] == "header":
                etick = d["etick"]
            if d["kind"] != "chunk":
                continue
            for s in d["sq"]:
                sprites = s[9].split("|")
                for reg in s[8].split("/") if s[8] else []:
                    cls, fields = reg.split("|")
                    if cls not in ("NatureTrees", "NatureBush"):
                        continue
                    f = dict(kv.split("=") for kv in fields.split(";"))
                    spawn, last = int(f["spawnTime"]), int(f["maxStage"])
                    if spawn == 0:
                        continue                              # a map object re-dressed at once, not a growth
                    shown = [o for o in sprites[1:] if "~" in o]
                    if etick < spawn:
                        stats[f"{cls} not yet: rule agrees" if not shown else f"{cls} not yet: rule WRONG"] += 1
                        continue
                    want = min(last, int((etick - spawn) // (cycle / (last + 1))))
                    if not shown:
                        stats[f"{cls} shown by rule, absent"] += 1
                        continue
                    n = int(re.search(r"_(\d+)~", shown[0]).group(1))
                    got = n % 4 if cls == "NatureTrees" else (1 if n % 16 >= 8 else 0)
                    stats[f"{cls} step {'equal' if got == want else 'DIFFERENT'}"] += 1
        print(name, "clock", etick, dict(sorted(stats.items())))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
