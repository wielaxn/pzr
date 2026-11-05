#!/usr/bin/env python3
"""Growth after the start from clock dumps of one box (dump_region.py with --clock-steps): which squares change between clocks.

    python3 tests/oracle/erosion/analyze_growth.py NAME_PREFIX CLOCK [CLOCK ...]     (dumps NAME_PREFIX<clock>)
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load(name):
    out, etick = {}, None
    for line in open(ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
        d = json.loads(line)
        if d["kind"] == "header":
            etick = d["etick"]
        elif d["kind"] == "chunk":
            for s in d["sq"]:
                out[(s[0], s[1])] = s
    return etick, out


def family(sprite):
    return re.sub(r"_\d+$", "", sprite.split("~")[0])


def main(prefix, clocks):
    runs = [("a_default", *load("a_default"))] + [(f"{prefix}{c}", *load(f"{prefix}{c}")) for c in clocks]
    prev = None
    for name, etick, sq in runs:
        fam = collections.Counter()
        for s in sq.values():
            for o in s[-1].split("|"):
                fam[family(o)] += 1
        changed = 0
        kinds = collections.Counter()
        if prev:
            for k, s in sq.items():
                if s[-1] != prev[k][-1]:
                    changed += 1
                    a, b = prev[k][-1].split("|"), s[-1].split("|")
                    kinds[(len(b) - len(a))] += 1
        veg = {f: fam[f] for f in ("f_bushes_1", "d_plants_1", "e_newgrass_1", "d_streetcracks_1", "f_wallvines_1", "e_americanholly_1", "e_canadianhemlock_1", "e_virginiapine_1")}
        print(f"{name:10s} clock {etick:4d}  changed since previous {changed:5d} (object count change {dict(kinds)})  {veg}")
        prev = sq


if __name__ == "__main__":
    main(sys.argv[1], [int(c) for c in sys.argv[2:]])
