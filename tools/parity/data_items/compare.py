#!/usr/bin/env python3
"""Exact comparison of the engine's item dump with the oracle's golden dump (harness data_items).

    python3 tools/parity/data_items/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--props a,b|@file]
                                               [--ignore a,b] [--strict] [--show N] [--json OUT]
    python3 tools/parity/data_items/compare.py --self-test

Both files are JSON lines. Only lines with "kind":"item" are read; each has "full" (full type) and "props"
(property name -> encoded value). Encoded values: "b:true", "n:<number text>", "s:<text>", "o:<text>", a JSON list
(ordered), {"set":[...]} (unordered), or {"class":C,"props":{...}} (nested object). See README.md.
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
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN_DIR = ROOT / ".local" / "golden" / "items_dump"


def newest_valid_run(base):
    runs = sorted(p for p in base.glob("2*") if (p / "snapshots.jsonl").exists())
    if not runs:
        sys.exit(f"no golden run under {base}")
    return runs[-1] / "snapshots.jsonl"


def load_items(path):
    """{full type: props} from a JSON-lines dump; raises ValueError on a malformed item line or duplicate type."""
    items = {}
    for n, line in enumerate(Path(path).read_text().splitlines(), 1):
        if not line.strip():
            continue
        row = json.loads(line)
        if row.get("kind") != "item":
            continue
        full, props = row.get("full"), row.get("props")
        if not isinstance(full, str) or not isinstance(props, dict):
            raise ValueError(f"{path}:{n}: item line needs string 'full' and object 'props'")
        if full in items:
            raise ValueError(f"{path}:{n}: duplicate full type {full}")
        items[full] = props
    return items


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
    return False


def compare(golden, engine, only=None, ignore=frozenset()):
    """Differences between two {full: props} maps as a dict of lists; empty lists mean equal."""
    diff = {"missing_items": [], "extra_items": [], "missing_props": [], "extra_props": [], "different": []}
    names = lambda props: {k for k in props if (only is None or k in only) and k not in ignore}  # noqa: E731
    diff["missing_items"] = sorted(set(golden) - set(engine))
    diff["extra_items"] = sorted(set(engine) - set(golden))
    for full in sorted(set(golden) & set(engine)):
        g, e = names(golden[full]), names(engine[full])
        diff["missing_props"] += [(full, p) for p in sorted(g - e)]
        diff["extra_props"] += [(full, p) for p in sorted(e - g)]
        diff["different"] += [(full, p) for p in sorted(g & e) if not same_value(golden[full][p], engine[full][p])]
    return diff


def report(diff, golden, engine, show):
    total = sum(len(v) for v in diff.values())
    print(f"golden items {len(golden)}, engine items {len(engine)}")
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
    """Owner-accepted deferrals from scenario.toml: {property: entry} and {(item, property): entry}."""
    cfg = scenario_config() if cfg is None else cfg
    deferred = {d["property"]: d for d in cfg.get("deferred", [])}
    known = {(k["item"], k["property"]): k for k in cfg.get("known_differences", [])}
    for entry in [*deferred.values(), *known.values()]:
        if not entry.get("reason") or not entry.get("closes_in"):
            raise ValueError(f"deferral without reason or closes_in: {entry}")
    return deferred, known


def split_known(diff, known):
    """Moves listed (item, property) differences out of diff; returns (still differing, now equal) lists."""
    still = []
    for kind in ("missing_props", "extra_props", "different"):
        hits = [e for e in diff[kind] if e in known]
        diff[kind] = [e for e in diff[kind] if e not in known]
        still += [(kind, *e) for e in hits]
    differing = {(e[1], e[2]) for e in still}
    stale = sorted(k for k in known if k not in differing)
    return still, stale


def count_deferred(golden, deferred):
    """Golden values not compared because their property is deferred, by property."""
    return collections.Counter(p for props in golden.values() for p in props if p in deferred)


def report_deferrals(deferred, skipped, known, still, stale):
    """Prints the deferrals so they stay visible; returns the number of stale known differences (a failure)."""
    print(f"deferred: {len(deferred)} properties, {sum(skipped.values())} golden values not compared")
    for prop, entry in sorted(deferred.items()):
        print(f"  {prop} x{skipped[prop]}: {entry['reason']} (closes in {entry['closes_in']})")
    print(f"known_differences: {len(known)} listed, {len(still)} still differ, {len(stale)} now equal")
    for kind, item, prop in still:
        entry = known[(item, prop)]
        print(f"  {item} {prop} ({kind}): {entry['reason']} (closes in {entry['closes_in']})")
    for item, prop in stale:
        print(f"  {item} {prop}: no longer differs; remove it from scenario.toml")
    return len(stale)


def pending_props():
    """Properties that scenario.toml lists as waiting on an open specification question."""
    cfg = tomllib.loads((Path(__file__).with_name("scenario.toml")).read_text())
    return frozenset(cfg.get("compare", {}).get("ignore_pending", []))


def parse_names(text):
    if text is None:
        return None
    if text.startswith("@"):
        text = Path(text[1:]).read_text().replace("\n", ",")
    return {t.strip() for t in text.split(",") if t.strip()}


def self_test():
    """The golden dump against itself passes; against mutated copies each kind of difference is found."""
    golden = load_items(newest_valid_run(GOLDEN_DIR))
    ok = compare(golden, golden)
    assert not any(ok.values()), "golden vs itself must pass"
    full = sorted(golden)[0]
    mutated = json.loads(json.dumps(golden))
    prop = sorted(mutated[full])[0]
    mutated[full][prop] = "s:__mutated__"
    gone = sorted(mutated)[1]
    del mutated[gone]
    mutated["Zzz.Invented"] = {"getName": "s:Invented"}
    dropped = sorted(mutated[sorted(mutated)[2]])[0]
    del mutated[sorted(mutated)[2]][dropped]
    mutated[sorted(mutated)[3]]["getInvented"] = "n:1"
    diff = compare(golden, mutated)
    assert diff["different"] and diff["different"][0] == (full, prop), diff["different"][:2]
    assert diff["missing_items"] == [gone] and diff["extra_items"] == ["Zzz.Invented"]
    assert len(diff["missing_props"]) == 1 and len(diff["extra_props"]) == 1
    assert compare(golden, mutated, only={"__none__"})["different"] == []
    # number text may differ if the value is equal; sets compare as multisets
    a, b = {"x": {"n": "n:3", "s": {"set": ["o:a", "o:b"]}}}, {"x": {"n": "n:3.0", "s": {"set": ["o:b", "o:a"]}}}
    assert not any(compare(a, b).values())
    # file round trip through the command line path
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text("".join(json.dumps({"kind": "item", "full": k, "props": v}) + "\n" for k, v in mutated.items()))
        assert load_items(p) == mutated
    self_test_deferrals(golden)
    print("self-test OK: identical passes; changed value, removed item, extra item, removed and extra property found;"
          " deferred properties skipped and counted; known differences split out; stale known differences found")
    return 0


def self_test_deferrals(golden):
    """Deferred properties are not compared but counted; a listed known difference is reported apart from the
    others, and one that no longer differs is found."""
    first, second = sorted(golden)[:2]
    prop = sorted(golden[first])[0]
    other = next(p for p in sorted(golden[second]) if p != prop)
    cfg = {"deferred": [{"property": prop, "reason": "r", "closes_in": "s"}],
           "known_differences": [{"item": second, "property": other, "reason": "r", "closes_in": "s"},
                                 {"item": first, "property": "getNothing", "reason": "r", "closes_in": "s"}]}
    deferred, known = deferrals(cfg)
    mutated = json.loads(json.dumps(golden))
    mutated[first][prop] = "s:__deferred__"
    mutated[second][other] = "s:__known__"
    diff = compare(golden, mutated, ignore=frozenset(deferred))
    assert not diff["different"] or diff["different"] == [(second, other)], diff["different"][:3]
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
    ap.add_argument("--engine", type=Path, default=engine_out(ROOT) / "items_dump.jsonl")
    ap.add_argument("--props", default=None, help="compare only these property names (comma list or @file)")
    ap.add_argument("--ignore", default=None, help="do not compare these property names (comma list or @file)")
    ap.add_argument("--strict", action="store_true", help="also compare the properties listed as pending in scenario.toml")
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
        golden, engine = load_items(golden_path), load_items(args.engine)
    except (OSError, ValueError) as e:
        print(f"unreadable input: {e}")
        return 1
    deferred, known = deferrals()
    ignore = frozenset(parse_names(args.ignore) or ()) | (frozenset() if args.strict else pending_props())
    diff = compare(golden, engine, parse_names(args.props), ignore | frozenset(deferred))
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
