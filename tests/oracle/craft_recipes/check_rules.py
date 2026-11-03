#!/usr/bin/env python3
"""Recompute the recipe-derived item values of spec/data/craft-recipes.md from the install's scripts and compare
them with a golden recipes_dump run. Evidence tool for the spec writer; written from the spec's rules (no game
code). Python 3.11+, standard library only.

    python3 tests/oracle/craft_recipes/check_rules.py [--golden RUN_DIR] [--scripts DIR] [--mods-dir DIR --mods A,B]

Prints the number of recipes and items whose values differ from the golden, by property.
"""
import argparse
import collections
import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzscript  # noqa: E402

PRODUCT_EXCLUDED = {"packing", "ammunition"}


def java_hash(text):
    h = 0
    units = [int.from_bytes(text.encode("utf-16-le")[i:i + 2], "little") for i in range(0, 2 * len(text), 2)]
    for c in units:
        h = (31 * h + c) & 0xFFFFFFFF
    return h


def table_size(n):
    size = 16
    while n > 0.75 * size:
        size *= 2
    return size


def hash_order(names_in_first_seen_order):
    """Order of a hash table keyed by the names: ascending bucket, ties in first-seen order (spec rule O1)."""
    size = table_size(len(names_in_first_seen_order))
    def bucket(name):
        h = java_hash(name)
        return (h ^ (h >> 16)) & (size - 1)
    return sorted(names_in_first_seen_order, key=lambda n: bucket(n))  # stable: ties keep first-seen order


class Recipe:
    def __init__(self, name, source):
        self.name, self.source = name, source
        self.tags = []
        self.category = None
        self.need_to_be_learn = False
        self.inputs = []      # (items, tags) per input line
        self.outputs = []     # result full types per output line
        self.mappers = {}     # name -> [(result, [pattern])], default under key None


def load_recipe_body(recipe, block):
    for key, value in block.entries:
        if value is None or not key.strip() or not value.strip():
            continue
        k = key.strip().lower()
        if k == "tags":
            recipe.tags += [t.strip() for t in value.split(";")]
        elif k == "category":
            recipe.category = value.strip()
        elif k == "needtobelearn":
            recipe.need_to_be_learn = value.strip().lower() == "true"
    mapper_lines = []
    for child in block.children:
        kind = child.kind.lower()
        if kind == "itemmapper":
            m = recipe.mappers.setdefault(child.name.split()[0] if child.name else "", [])
            for key, value in child.entries:
                if value is None or not key.strip() or not value.strip():
                    continue
                if key.strip().lower() == "default":
                    m.append((None, value.strip()))
                else:
                    m.append((key.strip(), value.strip()))
        elif kind in ("inputs", "outputs"):
            for text, value in child.entries:
                line = text if value is None else text + "=" + value
                line = line.strip()
                if not line:
                    continue
                if kind == "inputs":
                    if line.startswith(("+", "-")) or line.lower().startswith("replace"):
                        continue
                    words = line.split()
                    if words[0].lower() != "item":
                        continue
                    items, tags, any_item = [], [], False
                    for w in words[2:]:
                        if w.startswith("["):
                            for e in w[1:w.index("]")].split(";"):
                                if e == "*":
                                    any_item = True
                                else:
                                    items.append(e.split(":")[1] if ":" in e else e)
                        elif w.startswith("tags"):
                            tags += [t for t in w[w.index("[") + 1:w.index("]")].split(";")]
                    recipe.inputs.append(([], []) if any_item else (items, tags))
                else:
                    if line.startswith("+"):
                        continue
                    words = line.split()
                    if words[0].lower() != "item":
                        continue
                    recipe.outputs.append(words[2])


def resolve_outputs(recipe, item_exists):
    """Result full types of the output lines in order: a mapper gives its default, then each entry's result."""
    results = []
    for target in recipe.outputs:
        if target.startswith("mapper:"):
            entries = recipe.mappers.get(target[len("mapper:"):], [])
            defaults = [v for k, v in entries if k is None]
            if defaults:
                results.append(defaults[-1])
            results += [k for k, v in entries if k is not None]
        else:
            results.append(target)
    return results


def tag_key(tag):
    tag = tag.strip().lower()
    return tag if ":" in tag else "base:" + tag


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--scripts", type=Path, default=ROOT / ".local" / "oracle-install" / "media" / "scripts")
    args = ap.parse_args()
    gdir = args.golden or sorted(p for p in (ROOT / ".local/golden/recipes_dump").glob("2*") if (p / "snapshots.jsonl").exists())[-1]
    rows = [json.loads(l) for l in open(gdir / "snapshots.jsonl")]
    gitems = {r["full"]: r["props"] for r in rows if r["kind"] == "item"}
    grecipes = {(r["source"], r["name"]): r for r in rows if r["kind"] == "recipe"}
    idump = sorted((ROOT / ".local/golden/items_dump").glob("2*"))[-1] / "snapshots.jsonl"
    iprops = {}
    for line in open(idump):
        r = json.loads(line)
        if r.get("kind") == "item":
            iprops[r["full"]] = r["props"]

    # scripts: craftRecipe blocks and entity CraftRecipe components, in file order
    craft, craft_seen, entity, entity_seen = {}, [], {}, []
    item_keys = collections.defaultdict(list)
    for _, path in pzscript.script_files(args.scripts):
        try:
            modules = pzscript.parse_file(open(path, encoding="latin-1").read())
        except EOFError:
            break
        for module in modules:
            for block in module.children:
                if block.kind == "craftRecipe":
                    if block.name not in craft:
                        craft[block.name] = Recipe(block.name, "craftRecipe")
                        craft_seen.append(block.name)
                    load_recipe_body(craft[block.name], block)
                elif block.kind == "entity":
                    for comp in block.children:
                        if comp.kind == "component" and comp.name == "CraftRecipe":
                            r = Recipe(block.name, "entity")
                            load_recipe_body(r, comp)
                            r.tags.append("EntityRecipe")
                            if block.name not in entity:
                                entity_seen.append(block.name)
                            entity[block.name] = r
                elif block.kind == "item":
                    item_keys[module.name + "." + block.name].append(block)
    # all entities count for the entity table size, not only those with a recipe
    all_entities = []
    for _, path in pzscript.script_files(args.scripts):
        for module in pzscript.parse_file(open(path, encoding="latin-1").read()):
            for block in module.children:
                if block.kind == "entity" and block.name not in all_entities:
                    all_entities.append(block.name)
    entity_order = [n for n in hash_order(all_entities) if n in entity]
    craft_order = hash_order(craft_seen)

    problems = collections.Counter()
    for source, order in (("craftRecipe", craft_order), ("entity", entity_order)):
        for i, name in enumerate(order, 1):
            if grecipes.get((source, name), {}).get("order") != i:
                problems[f"{source} order"] += 1

    items = set(gitems)
    tag_items = collections.defaultdict(list)
    for full in sorted(items):
        for t in iprops[full].get("getTags", {}).get("set", []):
            tag_items[t[2:]].append(full)

    def lookup(name):
        full = name if "." in name else "Base." + name
        if full in items:
            return full
        module, _, short = name.partition(".")
        return "Base." + short if short and "Base." + short in items else None

    used = collections.defaultdict(list)
    build = set()
    product = set()
    research = {f: [] for f in items}
    # key part first (item load), then recipe outputs in processing order
    for full in items:
        for block in item_keys.get(full, []):
            for key, value in block.entries:
                if key.lower() == "researchablerecipes" and value:
                    for n in value.split(";"):
                        n = n.strip()
                        if n not in research[full]:
                            research[full].append(n)
    for recipes, order in ((entity, entity_order), (craft, craft_order)):
        for name in order:
            r = recipes[name]
            for names, tags in r.inputs:
                for n in names:
                    full = lookup(n)
                    if full:
                        used[full].append(name)
                        if "EntityRecipe" in r.tags:
                            build.add(full)
                for t in tags:
                    for full in tag_items.get(tag_key(t), []):
                        used[full].append(name)
                        if "EntityRecipe" in r.tags:
                            build.add(full)
            researchable = r.need_to_be_learn and "CannotBeResearched" not in r.tags
            category = (r.category or "").strip() or "Miscellaneous"
            for res in resolve_outputs(r, lookup):
                full = lookup(res)
                if not full:
                    problems["output not found " + res] += 1
                    continue
                if category.lower() not in PRODUCT_EXCLUDED:
                    product.add(full)
                if researchable and name not in research[full]:
                    research[full].append(name)

    # lazy merge of linked items, in the dump's read order
    merged = set()
    def linked(full):
        p = iprops[full]
        out = [s[2:] for s in p.get("getClothingItemExtra", [])] if isinstance(p.get("getClothingItemExtra"), list) else []
        after = p.get("getItemAfterCleaning")
        if after:
            out.append(after[2:])
        return [lookup(x) for x in out if lookup(x)]
    for full in sorted(items):
        if full not in merged:
            for other in linked(full):
                for n in research[other]:
                    if n not in research[full]:
                        if n in craft and not (craft[n].need_to_be_learn and "CannotBeResearched" not in craft[n].tags):
                            continue
                        research[full].append(n)
            merged.add(full)
        if full not in product and any(o in product for o in linked(full)):
            product.add(full)
        want = gitems[full]
        got = {
            "getResearchableRecipes": ["s:" + n for n in research[full]],
            "getUsedInRecipes": ["s:" + n for n in used[full]],
            "hasResearchableRecipes": "b:" + str(bool(research[full])).lower(),
            "isCraftRecipeProduct": "b:" + str(full in product).lower(),
            "isUsedInBuildRecipes": "b:" + str(full in build).lower(),
            "isUsedInRecipes": "b:" + str(bool(used[full])).lower(),
        }
        for k, v in got.items():
            if want.get(k) != v:
                problems[k] += 1
                if problems[k] <= 3:
                    print("DIFF", full, k, "golden", json.dumps(want.get(k))[:300], "model", json.dumps(v)[:300])
    hashes_path = ROOT / "spec" / "data" / "item-tag-hashes.tsv"
    tag_hashes = dict(l.split("\t")[:2] for l in hashes_path.read_text().splitlines()[1:] if l and not l.startswith(("#", "tag\t")))
    item_names = []
    for _, path in pzscript.script_files(args.scripts):
        for module in pzscript.parse_file(open(path, encoding="latin-1").read()):
            item_names += [b.name for b in module.children if b.kind == "item" and b.name not in item_names]
    all_items_order = ["Base." + n for n in hash_order(item_names) if "Base." + n in items]
    if check_script_versions(rows):
        problems["getScriptVersion"] += 1
    if check_possible_items(rows, iprops, tag_hashes, all_items_order):
        problems["getPossibleInputItems"] += 1
    print(f"recipes {len(craft)} craftRecipe + {len(entity)} entity; items {len(items)}; golden {gdir.name}")
    print("differences:", dict(problems) or "none")
    return 1 if problems else 0




def tag_order(line_text, tag_hashes):
    """Rule T2: the line's distinct tags in the order its items are grouped."""
    m = re.search(r"tags\[([^\]]*)\]", line_text)
    order = []
    for t in (m.group(1).split(";") if m else []):
        t = t.lower()
        t = t if ":" in t else "base:" + t
        if t not in order:
            order.append(t)
    size = table_size(len(order))
    def bucket(t):
        h = int(tag_hashes[t]) & 0xFFFFFFFF
        return (h ^ (h >> 16)) & (size - 1)
    return sorted(order, key=bucket)  # stable: ties keep written order


def check_possible_items(golden_rows, item_props, tag_hashes, all_items_order):
    """Rule L4: the possible items of every main item input line; returns the number of lines that differ."""
    tags_of = {f: {t[2:] for t in p.get("getTags", {}).get("set", [])} for f, p in item_props.items()}
    fluid_items = [f for f in all_items_order
                   if any("FluidContainer" in json.dumps(c) for c in item_props[f].get("getComponentScripts", []))]
    lines = bad = 0
    for row in golden_rows:
        if row.get("kind") != "recipe":
            continue
        for line in row["props"]["getInputs"]:
            p = line["props"]
            if p["getResourceType"] != "o:Item":
                continue
            lines += 1
            got = [s[len("o:Item:"):] for s in p["getPossibleInputItems"]]
            if p["isAcceptsAnyItem"] == "b:true":
                fluid = "ItemIsFluid" in p["getOriginalLine"] or p.get("hasConsumeFromItem") == "b:true"
                want = fluid_items if fluid else list(all_items_order)
            else:
                texts, want = [], []
                for s in p["getItems"]:
                    name = s[2:]
                    full = name if "." in name else "Base." + name
                    if full not in item_props:
                        short = name.partition(".")[2]
                        full = "Base." + short if short and "Base." + short in item_props else None
                    if full and name not in texts:
                        texts.append(name)
                        want.append(full)
                for t in tag_order(p["getOriginalLine"][2:], tag_hashes):
                    for f in all_items_order:
                        if t in tags_of[f] and f not in texts:
                            texts.append(f)
                            want.append(f)
            if got != want:
                bad += 1
                if bad <= 3:
                    print("L4 DIFF", row["full"], p["getOriginalLine"], len(got), len(want))
    print(f"possible input items: {lines} item input lines, {bad} differ")
    return bad


def murmur64a(data, seed=0xE17A1465):
    """MurmurHash64A (public algorithm, aappleby/smhasher) as a signed 64-bit integer."""
    m, r, mask = 0xc6a4a7935bd1e995, 47, (1 << 64) - 1
    h = (seed ^ (len(data) * m)) & mask
    blocks = len(data) // 8
    for i in range(blocks):
        k = struct.unpack_from("<Q", data, i * 8)[0]
        k = (k * m) & mask
        k ^= k >> r
        k = (k * m) & mask
        h ^= k
        h = (h * m) & mask
    tail = data[blocks * 8:]
    if tail:
        for i in range(len(tail) - 1, -1, -1):
            h ^= tail[i] << (8 * i)
        h = (h * m) & mask
    h ^= h >> r
    h = (h * m) & mask
    h ^= h >> r
    return h - (1 << 64) if h >= 1 << 63 else h


def check_script_versions(golden_rows):
    """Rule M3: script version of every craftRecipe recipe from its full name and its definitions."""
    bad = total = 0
    for row in golden_rows:
        if row.get("kind") == "recipe" and row["source"] == "craftRecipe":
            total += 1
            value = float(murmur64a((row["full"] + "".join(row["bodies"])).encode("utf-8")))
            if value != float(row["props"]["getScriptVersion"][2:]):
                bad += 1
    print(f"script versions: {total} recipes, {bad} differ")
    return bad


if __name__ == "__main__":
    sys.exit(main())
