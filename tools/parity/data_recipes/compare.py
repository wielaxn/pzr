#!/usr/bin/env python3
"""Exact comparison of the engine's craft recipe dump with the oracle's golden dump (harness data_recipes).

    python3 tools/parity/data_recipes/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--props a,b|@file]
                                                 [--ignore a,b] [--show N] [--json OUT]
    python3 tools/parity/data_recipes/compare.py --self-test

Both files are JSON lines. Lines with "kind":"recipe" have "source" ("craftRecipe" or "entity"), "full" (module and
name), "props" and "extra"; lines with "kind":"item" have "full" and "props". Encoded values as in data_items:
"b:true", "n:<number text>", "s:<text>", "o:<text>", a JSON list (ordered), {"set":[...]} (unordered), or
{"class":C,"props":{...}} (nested object). See README.md.
Exit status 0: no difference. 1: differences (or unreadable input). Python 3.11+, standard library only.
"""
import argparse
import collections
import json
import math
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN_DIR = ROOT / ".local" / "golden" / "recipes_dump"
EXTRA_PREFIX = "extra:"


def newest_valid_run(base):
    runs = sorted(p for p in base.glob("2*") if (p / "snapshots.jsonl").exists())
    if not runs:
        sys.exit(f"no golden run under {base}")
    return runs[-1] / "snapshots.jsonl"


def line_key(row):
    """Comparison key of a dump line: 'recipe:<source>:<full>' or 'item:<full>'; None for other lines."""
    if row.get("kind") == "recipe":
        return f"recipe:{row.get('source')}:{row.get('full')}"
    if row.get("kind") == "item":
        return f"item:{row.get('full')}"
    return None


def load_lines(path):
    """{key: props} from a JSON-lines dump; a recipe's "extra" fields join its props as 'extra:<name>'."""
    lines = {}
    for n, text in enumerate(Path(path).read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        key = line_key(row)
        if key is None:
            continue
        props = row.get("props")
        if not isinstance(row.get("full"), str) or not isinstance(props, dict):
            raise ValueError(f"{path}:{n}: {row.get('kind')} line needs string 'full' and object 'props'")
        if key in lines:
            raise ValueError(f"{path}:{n}: duplicate {key}")
        merged = dict(props)
        for name, value in (row.get("extra") or {}).items():
            merged[EXTRA_PREFIX + name] = value
        lines[key] = merged
    return lines


def number_of(text):
    try:
        return float(text)
    except ValueError:
        return None


def same_number(a, b):
    x, y = number_of(a), number_of(b)
    if x is None or y is None:
        return a == b
    return (math.isnan(x) and math.isnan(y)) or x == y


def same_value(a, b):
    """Equality of two encoded values; numbers as f64, sets as multisets, lists in order, objects recursively."""
    if isinstance(a, str) and isinstance(b, str):
        if a.startswith("n:") and b.startswith("n:"):
            return same_number(a[2:], b[2:])
        return a == b
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same_value(x, y) for x, y in zip(a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        if "set" in a or "set" in b:
            if "set" not in a or "set" not in b or len(a["set"]) != len(b["set"]):
                return False
            key = lambda v: json.dumps(v, sort_keys=True)  # noqa: E731
            return all(same_value(x, y) for x, y in zip(sorted(a["set"], key=key), sorted(b["set"], key=key)))
        return a.keys() == b.keys() and all(same_value(a[k], b[k]) for k in a)
    return same_plain_json(a, b)


def same_plain_json(a, b):
    """Plain JSON scalars inside extra objects (null, true, false, counts): equal when of the same kind and value;
    numbers compare as f64."""
    if isinstance(a, bool) or isinstance(b, bool):
        return a is b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return float(a) == float(b)
    return a is None and b is None


def without_nested(value, names):
    """A copy of an encoded value with the listed property names removed from every nested object's props."""
    if isinstance(value, list):
        return [without_nested(v, names) for v in value]
    if isinstance(value, dict):
        if "set" in value:
            return {"set": [without_nested(v, names) for v in value["set"]]}
        if "class" in value and isinstance(value.get("props"), dict):
            props = {k: without_nested(v, names) for k, v in value["props"].items() if k not in names}
            return {"class": value["class"], "props": props}
    return value


def applies(entry, key):
    """Whether a deferral entry covers a line key ('applies_to' is a key prefix such as 'recipe:entity')."""
    return key.startswith(entry.get("applies_to", ""))


def compare(golden, engine, only=None, ignore=frozenset(), deferred=None):
    """Differences between two {key: props} maps as a dict of lists; empty lists mean equal."""
    deferred = deferred or {}
    diff = {"missing_lines": [], "extra_lines": [], "missing_props": [], "extra_props": [], "different": []}
    diff["missing_lines"] = sorted(set(golden) - set(engine))
    diff["extra_lines"] = sorted(set(engine) - set(golden))
    for key in sorted(set(golden) & set(engine)):
        skipped = {p for p, e in deferred.items() if applies(e, key)}
        nested = frozenset(p for p in skipped if deferred[p].get("nested"))
        names = lambda props: {k for k in props if (only is None or k in only)  # noqa: E731
                               and k not in ignore and k not in skipped}
        g, e = names(golden[key]), names(engine[key])
        diff["missing_props"] += [(key, p) for p in sorted(g - e)]
        diff["extra_props"] += [(key, p) for p in sorted(e - g)]
        for p in sorted(g & e):
            a, b = golden[key][p], engine[key][p]
            if nested:
                a, b = without_nested(a, nested), without_nested(b, nested)
            if not same_value(a, b):
                diff["different"].append((key, p))
    return diff


def report(diff, golden, engine, show):
    total = sum(len(v) for v in diff.values())
    kinds = lambda d: collections.Counter(k.split(":")[0] for k in d)  # noqa: E731
    print(f"golden lines {dict(kinds(golden))}, engine lines {dict(kinds(engine))}")
    for kind, entries in diff.items():
        print(f"{kind}: {len(entries)}")
        by_prop = collections.Counter(e[1] for e in entries if isinstance(e, tuple))
        if by_prop:
            top = ", ".join(f"{p} x{n}" for p, n in by_prop.most_common(8))
            print(f"  by property: {top}")
        for e in entries[:show]:
            print("  " + (" ".join(e) if isinstance(e, tuple) else e))
    print("RESULT: " + ("PASS" if total == 0 else f"FAIL ({total} differences)"))
    return total


def scenario_config():
    return tomllib.loads((Path(__file__).with_name("scenario.toml")).read_text()).get("compare", {})


def deferrals(cfg=None):
    """Owner-accepted deferrals from scenario.toml: {property: entry} and {(line key, property): entry}."""
    cfg = scenario_config() if cfg is None else cfg
    deferred = {d["property"]: d for d in cfg.get("deferred", [])}
    known = {(k["line"], k["property"]): k for k in cfg.get("known_differences", [])}
    for entry in [*deferred.values(), *known.values()]:
        if not entry.get("reason") or not entry.get("closes_in"):
            raise ValueError(f"deferral without reason or closes_in: {entry}")
    return deferred, known


def split_known(diff, known):
    """Moves listed (line, property) differences out of diff; returns (still differing, now equal) lists."""
    still = []
    for kind in ("missing_props", "extra_props", "different"):
        hits = [e for e in diff[kind] if e in known]
        diff[kind] = [e for e in diff[kind] if e not in known]
        still += [(kind, *e) for e in hits]
    differing = {(e[1], e[2]) for e in still}
    stale = sorted(k for k in known if k not in differing)
    return still, stale


def count_deferred(golden, deferred):
    """Golden values not compared at the top level because their property is deferred, by property."""
    return collections.Counter(p for key, props in golden.items() for p in props
                               if p in deferred and applies(deferred[p], key))


def report_deferrals(deferred, skipped, known, still, stale):
    """Prints the deferrals so they stay visible; returns the number of stale known differences (a failure)."""
    print(f"deferred: {len(deferred)} properties, {sum(skipped.values())} golden top-level values not compared")
    for prop, entry in sorted(deferred.items()):
        where = (f" in {entry['applies_to']} lines" if entry.get("applies_to") else "") + \
                (", also inside nested objects" if entry.get("nested") else "")
        print(f"  {prop} x{skipped[prop]}{where}: {entry['reason']} (closes in {entry['closes_in']})")
    print(f"known_differences: {len(known)} listed, {len(still)} still differ, {len(stale)} now equal")
    for kind, line, prop in still:
        entry = known[(line, prop)]
        print(f"  {line} {prop} ({kind}): {entry['reason']} (closes in {entry['closes_in']})")
    for line, prop in stale:
        print(f"  {line} {prop}: no longer differs; remove it from scenario.toml")
    return len(stale)


def parse_names(text):
    if text is None:
        return None
    if text.startswith("@"):
        text = Path(text[1:]).read_text().replace("\n", ",")
    return {t.strip() for t in text.split(",") if t.strip()}


def self_test():
    """The golden dump against itself passes; against mutated copies each kind of difference is found."""
    golden = load_lines(newest_valid_run(GOLDEN_DIR))
    assert not any(compare(golden, golden).values()), "golden vs itself must pass"
    recipes = sorted(k for k in golden if k.startswith("recipe:"))
    items = sorted(k for k in golden if k.startswith("item:"))
    mutated = json.loads(json.dumps(golden))
    first = recipes[0]
    mutated[first]["getTime"] = "n:-12345"
    gone = recipes[1]
    del mutated[gone]
    mutated["item:Zzz.Invented"] = {"isUsedInRecipes": "b:false"}
    dropped_from = items[0]
    del mutated[dropped_from]["getUsedInRecipes"]
    mutated[items[1]]["getInvented"] = "n:1"
    diff = compare(golden, mutated)
    assert diff["different"] == [(first, "getTime")], diff["different"][:3]
    assert diff["missing_lines"] == [gone] and diff["extra_lines"] == ["item:Zzz.Invented"]
    assert diff["missing_props"] == [(dropped_from, "getUsedInRecipes")]
    assert diff["extra_props"] == [(items[1], "getInvented")]
    # a changed value inside a nested input object is found, and a nested deferral hides only that property
    nested_key = next(k for k in recipes if golden[k].get("getInputs"))
    mutated = json.loads(json.dumps(golden))
    line = mutated[nested_key]["getInputs"][0]["props"]
    line["getOriginalLine"] = "s:__mutated__"
    assert compare(golden, mutated)["different"] == [(nested_key, "getInputs")]
    nested_only = {"getOriginalLine": {"property": "getOriginalLine", "nested": True, "reason": "r", "closes_in": "s"}}
    assert compare(golden, mutated, deferred=nested_only)["different"] == []
    # a deferral limited to entity recipe lines leaves craft recipe lines compared
    mutated = json.loads(json.dumps(golden))
    entity_key = next(k for k in recipes if k.startswith("recipe:entity:"))
    craft_key = next(k for k in recipes if k.startswith("recipe:craftRecipe:"))
    mutated[entity_key]["getTranslationName"] = "s:__x__"
    mutated[craft_key]["getTranslationName"] = "s:__x__"
    only_entity = {"getTranslationName": {"property": "getTranslationName", "applies_to": "recipe:entity",
                                          "reason": "r", "closes_in": "s"}}
    assert compare(golden, mutated, deferred=only_entity)["different"] == [(craft_key, "getTranslationName")]
    # number text may differ if the value is equal; sets compare as multisets
    a, b = {"x": {"n": "n:3", "s": {"set": ["o:a", "o:b"]}}}, {"x": {"n": "n:3.0", "s": {"set": ["o:b", "o:a"]}}}
    assert not any(compare(a, b).values())
    # plain JSON scalars inside extra objects compare by kind and value
    plain = {"x": {"faces": [None, {"width": 3, "ok": True}]}}
    assert not any(compare(plain, json.loads(json.dumps(plain))).values())
    for changed in ({"faces": [{"width": 3, "ok": True}, {"width": 3, "ok": True}]},
                    {"faces": [None, {"width": 4, "ok": True}]}, {"faces": [None, {"width": 3, "ok": 1}]}):
        assert compare(plain, {"x": changed})["different"] == [("x", "faces")]
    # file round trip, with extra fields folded into the props
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text(json.dumps({"kind": "recipe", "source": "craftRecipe", "full": "T.R", "props": {"getTime": "n:5"},
                                 "extra": {"xpAward": []}}) + "\n")
        assert load_lines(p) == {"recipe:craftRecipe:T.R": {"getTime": "n:5", "extra:xpAward": []}}
    self_test_deferrals(golden)
    print("self-test OK: identical passes; changed value, removed line, extra line, removed and extra property found;"
          " nested values compared and nested deferrals applied; source-limited deferrals applied; known"
          " differences split out; stale known differences found")
    return 0


def self_test_deferrals(golden):
    keys = sorted(golden)
    first, second = keys[0], keys[1]
    prop = sorted(golden[first])[0]
    other = next(p for p in sorted(golden[second]) if p != prop)
    cfg = {"deferred": [{"property": prop, "reason": "r", "closes_in": "s"}],
           "known_differences": [{"line": second, "property": other, "reason": "r", "closes_in": "s"},
                                 {"line": first, "property": "getNothing", "reason": "r", "closes_in": "s"}]}
    deferred, known = deferrals(cfg)
    mutated = json.loads(json.dumps(golden))
    mutated[first][prop] = "s:__deferred__"
    mutated[second][other] = "s:__known__"
    diff = compare(golden, mutated, deferred=deferred)
    assert diff["different"] == [(second, other)], diff["different"][:3]
    still, stale = split_known(diff, known)
    assert not any(diff.values()), "deferred and known differences must not remain in the diff"
    assert still == [("different", second, other)] and stale == [(first, "getNothing")]
    assert count_deferred(golden, deferred)[prop] == sum(1 for p in golden.values() if prop in p)
    try:
        deferrals({"deferred": [{"property": "x"}]})
        raise AssertionError("a deferral without a reason must be rejected")
    except ValueError:
        pass


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=None, help="golden run directory or snapshots.jsonl")
    ap.add_argument("--engine", type=Path, default=ROOT / ".local" / "engine" / "recipes_dump.jsonl")
    ap.add_argument("--props", default=None, help="compare only these property names (comma list or @file)")
    ap.add_argument("--ignore", default=None, help="do not compare these property names (comma list or @file)")
    ap.add_argument("--show", type=int, default=10, help="differences listed per kind")
    ap.add_argument("--json", type=Path, default=None, help="write the differences here as JSON")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    golden_path = args.golden or newest_valid_run(GOLDEN_DIR)
    if golden_path.is_dir():
        golden_path = golden_path / "snapshots.jsonl"
    try:
        golden, engine = load_lines(golden_path), load_lines(args.engine)
    except (OSError, ValueError) as e:
        print(f"unreadable input: {e}")
        return 1
    deferred, known = deferrals()
    ignore = frozenset(parse_names(args.ignore) or ())
    diff = compare(golden, engine, parse_names(args.props), ignore, deferred)
    still, stale = split_known(diff, known)
    stale_count = report_deferrals(deferred, count_deferred(golden, deferred), known, still, stale)
    total = report(diff, golden, engine, args.show) + stale_count
    if stale_count:
        print(f"RESULT: FAIL ({stale_count} known differences no longer differ)")
    if args.json:
        args.json.write_text(json.dumps({**diff, "known_differences": still, "stale_known": stale}, indent=1))
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
