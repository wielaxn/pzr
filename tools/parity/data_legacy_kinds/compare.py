#!/usr/bin/env python3
"""Comparison of the engine's reading of the E33 scripts with the oracle's dump (harness data_legacy_kinds).

    python3 tools/parity/data_legacy_kinds/compare.py [--engine FILE] [--golden RUN_DIR] [--show N]
    python3 tools/parity/data_legacy_kinds/compare.py --self-test

Exact, by kind and name, over every script of the experiment (names starting with Zz): string list values, the items
each item filter lets through, fluid filter kind / single flag / categories / fluids, unique recipe base, items and
bonuses, legacy recipe ingredient lines; a script the game did not keep is absent from the engine's list too; the stock
counts of the five kinds are zero. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "explore" / "20261103T204622Z-d68207"
DEFAULT_ENGINE = ROOT / ".local" / "engine" / "data_legacy_kinds.jsonl"
PREFIX = "Zz"


def number(text):
    assert text.startswith("n:"), text
    return float(text[2:])


def strings(values):
    assert all(v.startswith("s:") for v in values), values
    return [v[2:] for v in values]


def golden_facts(run):
    """{(kind, name): fields} in the engine's field names, and the stock counts (total minus the invented ones)."""
    facts, counts = {}, None
    for raw in (Path(run) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") != "out":
            continue
        text = row["text"]
        if text.startswith("stock counts"):
            counts = dict(p.split("=") for p in text.split(" ")[2:])
        if not text.startswith("{"):
            continue
        d = json.loads(text)
        kind, name, props, extra = d["kind"], d["name"], d.get("props", {}), d.get("extra", {})
        if kind == "string_list":
            fields = {"values": extra["values"]}
        elif kind == "item_filter":
            fields = {"allowed": [e.split("=")[0] for e in extra["allows"] if e.endswith("=true")]}
        elif kind == "fluid_filter":
            match = re.search(r"<cats=\[(.*?)\]><fluids=\[(.*?)\]><strings=(\d+)>", props["getFilter"])
            split = lambda s: [x for x in s.split(", ") if x]  # noqa: E731
            fields = {"whitelist": extra["filter"]["getFilterType"] == "o:Whitelist", "single": extra["single"],
                      "categories": split(match.group(1)), "fluids": split(match.group(2)), "strings": int(match.group(3))}
        elif kind == "unique_recipe":
            fields = {"base": props["getBaseRecipe"][2:], "items": strings(props["getItems"]), "hunger": number(props["getHungerBonus"]),
                      "happiness": number(props["getHapinessBonus"]), "boredom": number(props["getBoredomBonus"])}
        elif kind == "legacy_recipe":
            fields = {"sources": [[strings(s["props"]["getItems"]), number(s["props"]["getCount"]), number(s["props"]["getUse"]),
                                   s["props"]["isKeep"] == "b:true", s["props"]["isDestroy"] == "b:true"] for s in props["getSource"]]}
        else:
            continue
        facts[(kind, name)] = fields
    zz = lambda kind: sum(1 for k, n in facts if k == kind and n.startswith(PREFIX))  # noqa: E731
    stock = {"recipes": int(counts["recipes"]) - zz("legacy_recipe"), "unique": int(counts["unique"]) - zz("unique_recipe"),
             "filters": int(counts["filters"]) - zz("item_filter")}
    return facts, stock


def engine_facts(path):
    facts, stock = {}, None
    for text in Path(path).read_text().splitlines():
        if not text.strip():
            continue
        d = json.loads(text)
        kind, name = d.pop("kind"), d.pop("name")
        if kind == "stock_counts":
            stock = {k: int(v) for k, v in d.items()}
            continue
        if kind == "fluid_filter":
            d["strings"] = len(d["fluids"])
        facts[(kind, name)] = d
    return facts, stock


def differences(golden, engine, show=5):
    (gf, gs), (ef, es) = golden, engine
    problems = []
    for key in sorted(set(gf) | set(ef)):
        if gf.get(key) != ef.get(key):
            problems.append(f"{key}: golden {gf.get(key)}, engine {ef.get(key)}")
    if gs != es:
        problems.append(f"stock counts: golden {gs}, engine {es}")
    return problems[:show] if show else problems


def self_test():
    golden = golden_facts(GOLDEN)
    kinds = {k for k, _ in golden[0]}
    assert kinds == {"string_list", "item_filter", "fluid_filter", "unique_recipe", "legacy_recipe"}, kinds
    assert golden[1] == {"recipes": 0, "unique": 0, "filters": 0}, golden[1]
    assert not differences(golden, (dict(golden[0]), dict(golden[1])))
    changed = {k: dict(v) for k, v in golden[0].items()}
    changed[("string_list", "ZzListBasic")]["values"] = ["x"]
    del changed[("unique_recipe", "ZzUnique")]
    assert len(differences(golden, (changed, dict(golden[1])), 0)) == 2
    assert differences(golden, (dict(golden[0]), {"recipes": 1, "unique": 0, "filters": 0}))
    print(f"self-test OK: {len(golden[0])} invented scripts; equal passes; a changed list, a missing script and a stock count are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, default=DEFAULT_ENGINE)
    ap.add_argument("--golden", type=Path, default=GOLDEN)
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    golden = golden_facts(args.golden)
    problems = differences(golden, engine_facts(args.engine), args.show)
    print(f"legacy kinds: {len(golden[0])} scripts compared, {len(problems)} differences")
    for p in problems:
        print("  " + p[:1000])
    print("FAIL" if problems else "PASS")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
