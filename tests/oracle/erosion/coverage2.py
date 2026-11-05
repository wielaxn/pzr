#!/usr/bin/env python3
"""Coverage of the choice lists (spec/data/erosion-lists.tsv) by version 2 oracle dumps.

    python3 tests/oracle/erosion/coverage2.py DUMP_NAME [DUMP_NAME ...]

A record that picks its kind from a list (a new growth with a first appearance above 0, a map foliage or tree stand-in) is a sample
of the list entry at the slot its draw number selects. Prints per category and soil class: list length, samples, slots never
sampled, samples that disagree with the list (must be 0), and the count of distinct draw numbers (0 to 99) seen. Research tool.
"""
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import erosion_model as em  # noqa: E402
import noise_model as nm  # noqa: E402

CAT = {"NatureTrees": "tree", "NatureBush": "bush", "NaturePlants": "plant"}


def main(names):
    table = em.load_draw_table()
    slots = collections.defaultdict(collections.Counter)
    rs = collections.defaultdict(set)
    bad = collections.Counter()
    chunks_by_soil = collections.Counter()
    for name in names:
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] != "chunk":
                continue
            chunks_by_soil[d["soil"]] += 1
            for s in d["sq"]:
                x, y, e, _, soil, _, _, _, regs, _, ext, _, pre, _ = s[:14]
                r = table[(abs(x) % 90) + (abs(y) % 90) * 90]
                for reg in regs.split("/") if regs else []:
                    cls, fields = reg.split("|")
                    if cls not in CAT:
                        continue
                    f = dict(kv.split("=") for kv in fields.split(";"))
                    from_list = int(f["spawnTime"]) > 0 or "vegetation_trees" in pre or "vegetation_foliage" in pre or "jumbo_tree_01" in pre
                    if not from_list:
                        continue
                    lst = em.LISTS[(CAT[cls], soil)]
                    slot = em.draw_pick(r, len(lst))
                    slots[(CAT[cls], soil)][slot] += 1
                    rs[(CAT[cls], soil)].add(r)
                    if lst[slot] - 1 != int(f["gameObj"]):
                        bad[(CAT[cls], soil)] += 1
    print("chunks by soil class:", dict(sorted(chunks_by_soil.items())))
    for cat in ("tree", "bush", "plant"):
        print("==", cat)
        for soil in range(12):
            n = len(em.LISTS[(cat, soil)])
            seen = slots[(cat, soil)]
            miss = [i for i in range(n) if seen[i] == 0]
            print(f"  soil {soil:2d}: list {n:2d} samples {sum(seen.values()):4d} unsampled slots {miss} disagree {bad[(cat, soil)]} distinct draws {len(rs[(cat, soil)])}")


if __name__ == "__main__":
    main(sys.argv[1:])
