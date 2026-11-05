#!/usr/bin/env python3
"""How well do the dumps cover each entry of the choice lists? Prints, per category and soil class, the entries (slots) of the list
that at least one new-growth record (spawn time above 0) has exercised, and the number of records.

    python3 tests/oracle/erosion/coverage.py RULES_JSON DUMP_NAME [DUMP_NAME ...]
Research tool (spec writer).
"""
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402
from fit_lists import draw, records  # noqa: E402

CATS = {"NatureTrees": "trees", "NatureBush": "bush", "NaturePlants": "plants"}


def main(rules_path, names):
    rules = json.loads(Path(rules_path).read_text())
    _, _, _, magic = nm.load_tables()
    slots = {c: collections.defaultdict(collections.Counter) for c in CATS}
    wrong = collections.Counter()
    for cls, x, y, e, soil, r, f in records(names, magic):
        if cls not in CATS or int(f["spawnTime"]) == 0:
            continue
        lst = rules[CATS[cls]][str(soil)]
        slot = draw(r, len(lst))
        if lst[slot] - 1 != int(f["gameObj"]):
            wrong[(cls, soil)] += 1
        slots[cls][soil][slot] += 1
    for cls, key in CATS.items():
        print("==", cls, "slots never seen / total, records, wrong")
        for soil in range(12):
            n = len(rules[key][str(soil)])
            seen = slots[cls][soil]
            missing = [i for i in range(n) if seen[i] == 0]
            print(f"  soil {soil:2d}: list {n:2d}, missing slots {missing}, records {sum(seen.values())}, list wrong {wrong[(cls, soil)]}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
