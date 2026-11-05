#!/usr/bin/env python3
"""Checks the spring and autumn plant picture cycle (Q065) against server dumps in load order.

    python3 tests/oracle/erosion/check_plant_cycle.py DUMP_NAME [DUMP_NAME ...]

A plant shows one of 8 spring pictures (0-7) or 8 autumn pictures (8-15). Rule under test: for each plant kind and each of the two
lists, a counter that every placement advances twice shows the picture 2n+1 mod 8 (n = placements of that kind and list so far,
in the order the dump loads the squares: chunks in file order, rows y then x). Prints equal / different counts. Research tool.
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main(names):
    for name in names:
        counters = collections.Counter()
        stats = collections.Counter()
        for line in open(ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] != "chunk":
                continue
            for s in d["sq"]:
                for reg in s[8].split("/") if s[8] else []:
                    cls, fields = reg.split("|")
                    if cls != "NaturePlants":
                        continue
                    kind = int(dict(kv.split("=") for kv in fields.split(";"))["gameObj"])
                    shown = [o for o in s[9].split("|") if "~" in o]
                    if not shown:
                        continue
                    m = re.match(r"d_plants_1_(\d+)~", shown[0])
                    if not m:
                        stats["blank (winter picture)"] += 1
                        continue
                    pic = int(m.group(1))
                    if pic >= 16:
                        stats["summer picture"] += 1
                        continue
                    lst = pic // 8
                    n = counters[(kind, lst)]
                    counters[(kind, lst)] += 1
                    want = 8 * lst + (2 * n + 1) % 8
                    stats["equal" if pic == want else "DIFFERENT"] += 1
        print(name, dict(stats))


if __name__ == "__main__":
    main(sys.argv[1:])
