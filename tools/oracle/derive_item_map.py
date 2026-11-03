#!/usr/bin/env python3
"""Derive the item script key -> dumped property map from the oracle dumps and the install's scripts.

Inputs (all under .local/, never committed): an items_dump_inst golden run (item getters plus the runtime object's
getters), the install's media/scripts, and spec/data/item-key-kinds.tsv (integer or float typed keys, from
tools/oracle/probe_item_key_types.py). For every script key it finds the dumped property whose value follows
the key's value in the items that set it, and writes spec/data/item-property-map.tsv (identifiers and types only,
plus the engine default of the property). Prints coverage and the unexplained keys and properties.

    python3 tools/oracle/derive_item_map.py [--run <run dir>] [--out spec/data/item-property-map.tsv]

Python 3.11+, standard library only.
"""
import argparse
import collections
import glob
import json
import struct
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzscript  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
MIN_MATCH = 0.9          # a key is explained by a property when it matches in at least this share of items
MIN_VALUE_ONLY_ITEMS = 30   # a match with no name resemblance needs at least this many items to count
MIN_EXACT_ITEMS = 3          # ... or 3 items when every one matches exactly and the value is not a flag
MIN_PRESENT = 0.3        # ... and the property must exist on at least this share of the items that set the key
SCALES = (1.0, 0.01, 0.001, 100.0, 1000.0, 60.0, 1 / 60.0, 24.0, 1 / 24.0, 1 / 255.0)
# Properties that identify the item or come from the block header rather than from a key.
IDENTITY_PROPS = {"getFullName", "getName", "getModuleName", "getScriptObjectFullType", "getScriptObjectName",
                  "getFileName", "getModID", "getLoadedScriptBodyCount", "getRegistry_id", "getScriptVersion",
                  "getDisplayNameDebug", "getExistsAsVanilla", "getEntityFullTypeDebug", "getFullType", "getType"}


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def latest_run(scenario):
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / scenario / "2*")))
    if not runs:
        sys.exit(f"no valid run of {scenario} under .local/golden")
    return Path(runs[-1])


def load_dump(run):
    items = {}
    for line in (run / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") == "item":
            items[row["full"]] = row
    return items


def elements(encoded):
    """Plain element strings of an encoded list or set value (type prefix removed)."""
    if isinstance(encoded, dict) and "set" in encoded:
        encoded = encoded["set"]
    return [e.partition(":")[2] if isinstance(e, str) else None for e in encoded]


def number_of(text):
    try:
        return float(text.strip().rstrip("fFdD"))
    except ValueError:
        return None


def matches(value, encoded):
    """Scale at which the script value text equals the encoded dumped value, or None."""
    if encoded is None:
        return None
    if isinstance(encoded, str):
        kind, _, body = encoded.partition(":")
        if kind == "b":
            return 1.0 if value.strip().lower() == body else None
        if kind == "n":
            return matches_number(value, body)
        if kind in ("s", "o"):
            if value.strip().lower() == body.lower() or body.lower().endswith("." + value.strip().lower()):
                return 1.0       # equal, or the dumped text carries the module prefix the script leaves out
            return None
        return None
    parts = [p.strip().lower() for p in value.split(";") if p.strip()]
    want = [e.lower() for e in elements(encoded) if e is not None]
    if not want:
        return None
    if isinstance(encoded, dict):
        return 1.0 if set(parts) == set(want) or set(w.split(":")[-1] for w in want) == set(p.split(":")[-1] for p in parts) else None
    return 1.0 if [p.split(":")[-1] for p in parts] == [w.split(":")[-1] for w in want] else None


def matches_number(value, body):
    v, want = number_of(value), number_of(body)
    if v is None or want is None:
        return None
    for s in SCALES:
        got = v * s
        if got == want or f32(got) == want or abs(got - want) <= 1e-6 * max(1.0, abs(want)):
            return s
    return None


def key_kinds():
    """{key: integer|float|other} from the key probe (tools/oracle/probe_item_key_types.py), if its file exists."""
    path = ROOT / "spec" / "data" / "item-key-kinds.tsv"
    if not path.exists():
        return {}
    return dict(line.split("\t") for line in path.read_text().splitlines()[1:])


def value_type(values, kind=None):
    if kind == "integer":
        return "int"
    if kind == "float":
        return "float"
    low = [v.strip().lower() for v in values]
    if all(v in ("true", "false") for v in low):
        return "bool"
    if all(number_of(v) is not None for v in values):
        return "int" if all(v.strip().lstrip("+-").isdigit() for v in values) else "float"
    if any(";" in v for v in values):
        return "list"
    return "string"


def encoded_kind(encoded):
    if isinstance(encoded, dict):
        return "set"
    if isinstance(encoded, list):
        return "list"
    return {"b": "bool", "n": "number", "s": "string", "o": "object"}.get(str(encoded).partition(":")[0], "?")


def collect(items, defs):
    """Per key: items that set it, with merged values. Per item: the property table (item + instance)."""
    keyed = collections.defaultdict(dict)
    for full, blocks in defs.items():
        if full in items:
            for key, value in pzscript.merged_entries(blocks).items():
                keyed[key][full] = value
    return keyed


def props_of(row):
    table = {f"item:{k}": v for k, v in row["props"].items()}
    inst = row.get("inst", {}).get("props", {})
    table.update({f"inst:{k}": v for k, v in inst.items()})
    return table


def bare_name(prop):
    name = prop.partition(":")[2].lower()
    for prefix in ("get", "is", "can", "has"):
        if name.startswith(prefix):
            return name[len(prefix):]
    return name


def name_related(key, prop):
    """The property name and the key name contain one another (after removing the accessor prefix)."""
    name, stem = bare_name(prop), key.replace("_", "")
    return len(name) >= 4 and len(stem) >= 4 and (name in stem or stem in name)


def score_key(key, values_by_item, props):
    """Best (property, scale, match share) for a key over the items that set it."""
    counts = collections.Counter()
    present = collections.Counter()
    scales = collections.defaultdict(collections.Counter)
    for full, value in values_by_item.items():
        for prop, encoded in props[full].items():
            if prop.partition(":")[2] in IDENTITY_PROPS:
                continue
            present[prop] += 1
            s = matches(value, encoded)
            if s is not None:
                counts[prop] += 1
                scales[prop][s] += 1
    if not counts:
        return None
    n = len(values_by_item)

    def rank(prop):
        return (name_related(key, prop), counts[prop], prop.startswith("item:"))

    usable = [p for p in counts if present[p] >= MIN_PRESENT * n] or list(counts)
    best = max(usable, key=rank)
    return best, scales[best].most_common(1)[0][0], counts[best] / present[best], present[best] / n


def default_of(prop, props, set_items):
    """Most common encoded value of the property over items that do not set the key, and its share."""
    seen = collections.Counter(json.dumps(p[prop]) for full, p in props.items() if full not in set_items and prop in p)
    if not seen:
        return "", 0.0
    text, count = seen.most_common(1)[0]
    return text, count / sum(seen.values())


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--run", type=Path, default=None, help="items_dump_inst run directory (default: newest)")
    ap.add_argument("--out", type=Path, default=ROOT / "spec" / "data" / "item-property-map.tsv")
    args = ap.parse_args()
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    scripts = Path(cfg["install"]["oracle"]) / "media" / "scripts"
    run = args.run or latest_run("items_dump_inst")
    items = load_dump(run)
    defs = pzscript.item_definitions(scripts)
    keyed = collect(items, defs)
    props = {full: props_of(row) for full, row in items.items()}

    kinds = key_kinds()
    rows, unexplained = [], []
    for key in sorted(keyed):
        best = score_key(key, keyed[key], props)
        related = best and name_related(key, best[0])
        if best and not related and (best[1] != 1.0 or len({json.dumps(t.get(best[0])) for t in props.values()}) < 2):
            best = None          # a value-only match must be unscaled and on a property that varies
        text_like = value_type(list(keyed[key].values()), kinds.get(key)) != "bool"
        sure = related or (text_like and (len(keyed[key]) >= MIN_VALUE_ONLY_ITEMS or (
            best and best[2] == 1.0 and len(keyed[key]) >= MIN_EXACT_ITEMS)))
        if best and best[2] >= MIN_MATCH and best[3] >= MIN_PRESENT and sure:
            prop, scale, share, _ = best
            default, default_share = default_of(prop, props, set(keyed[key]))
            kind = value_type(list(keyed[key].values()), kinds.get(key))
            basis = "name" if related else "value"
            rows.append((key, prop, kind, default, scale, round(share, 3), round(default_share, 3), len(keyed[key]), basis))
        else:
            unexplained.append((key, len(keyed[key]), best))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    header = ("key", "property", "type", "default", "scale", "match", "default_share", "items", "basis")
    with open(args.out, "w") as fh:
        fh.write("\t".join(header) + "\n")
        for r in rows:
            fh.write("\t".join(str(c) for c in r) + "\n")

    all_props = {p for table in props.values() for p in table}
    explained_props = {r[1] for r in rows}
    identity = {p for p in all_props if p.partition(":")[2] in IDENTITY_PROPS}
    covered = explained_props | identity
    total_uses = sum(len(v) for v in keyed.values())
    explained_uses = sum(r[7] for r in rows)
    print(f"run {run.name}: items {len(items)}, script keys {len(keyed)}, property names {len(all_props)}")
    print(f"keys explained {len(rows)}/{len(keyed)} = {100 * len(rows) / len(keyed):.1f}%; "
          f"by use {explained_uses}/{total_uses} = {100 * explained_uses / total_uses:.1f}%")
    print(f"properties explained by a key {len(explained_props)}, identity {len(identity)}; "
          f"covered {len(covered)}/{len(all_props)} = {100 * len(covered) / len(all_props):.1f}%")
    item_props = {p for p in all_props if p.startswith("item:")}
    print(f"  item getters covered {len(item_props & covered)}/{len(item_props)}; "
          f"instance getters covered {len((all_props - item_props) & covered)}/{len(all_props - item_props)}")
    print("unexplained keys (key, items, best partial):")
    for key, n, best in sorted(unexplained, key=lambda t: -t[1]):
        part = f"{best[0]} @{best[2]:.2f} present {best[3]:.2f}" if best else "-"
        print(f"  {key}\t{n}\t{part}")
    print("item getters not explained:")
    print("  " + " ".join(sorted(p.partition(':')[2] for p in item_props - covered)))
    print(f"wrote {args.out} ({len(rows)} rows)")


if __name__ == "__main__":
    main()
