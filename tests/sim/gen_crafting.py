#!/usr/bin/env python3
"""Chooses the recipes of the crafting sample from the recipe dump of the install (class B golden, never committed) and writes the
selection files under tests/sim/cases/crafting. Deterministic: sorted by name, evenly spaced picks.
  craft recipes: 23 categories x 6 (all 6 when a category has exactly 6), by index i*(n-1)//5 of the sorted names
  buildables (entity recipes): 40, by index i*(n-1)//39
  evolved recipes: 5 items of each of the 63 recipes, by index i*(n-1)//4 of the sorted item names (the recipe's own list, scripts dump)
  python3 tests/sim/gen_crafting.py [RECIPES_DUMP_RUN_DIR]"""
import glob, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sim" / "cases" / "crafting"
PER_CATEGORY, BUILDABLES = 6, 40


def load(run=None):
    run = run or sorted(glob.glob(str(ROOT / ".local/golden/recipes_dump/2026*")))[-1]
    crafts, builds = [], []
    for line in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") != "recipe":
            continue
        (crafts if d["source"] == "craftRecipe" else builds).append(d)
    return crafts, builds


def spaced(items, k):
    n = len(items)
    if n <= k:
        return list(items)
    return [items[i * (n - 1) // (k - 1)] for i in range(k)]


def evolved_list():
    run = sorted(glob.glob(str(ROOT / ".local/golden/scripts_dump/2026*")))[-1]
    rows = []
    for line in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") != "evolved_recipe":
            continue
        items = sorted(e.split("|")[0] for e in d["extra"]["items"])
        if not items:
            continue
        rows.append((d["name"], [items[i * (len(items) - 1) // 4] if len(items) > 4 else items[min(i, len(items) - 1)] for i in range(5)]))
    return sorted(rows)


def main():
    crafts, builds = load(sys.argv[1] if len(sys.argv) > 1 else None)
    by_cat = {}
    for d in sorted(crafts, key=lambda d: d["name"]):
        by_cat.setdefault(d["props"]["getCategory"][2:], []).append(d["name"])
    picked = []
    for cat in sorted(by_cat):
        picked += [(cat, name) for name in spaced(by_cat[cat], PER_CATEGORY)]
    built = [("Build", d["name"]) for d in spaced(sorted(builds, key=lambda d: d["name"]), BUILDABLES)]
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "sample_recipes.tsv").write_text("kind\tcategory\tname\n" + "".join(f"craft\t{c}\t{n}\n" for c, n in picked)
                                            + "".join(f"build\t{c}\t{n}\n" for c, n in built))
    ev = evolved_list()
    (OUT / "sample_evolved.tsv").write_text("".join(f"{n}\t{','.join(i.split('.')[-1] for i in items)}\n" for n, items in ev))
    (OUT / "sample_evolved_full.tsv").write_text("".join(f"{n}\t{','.join(items)}\n" for n, items in ev))
    print(len(ev), "evolved recipes x 5 items")
    print(len(picked), "craft recipes in", len(by_cat), "categories;", len(built), "buildables")


if __name__ == "__main__":
    main()
