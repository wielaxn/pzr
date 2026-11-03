#!/usr/bin/env python3
"""Exact comparison of the engine's sprite dump with the oracle's golden tiles_dump (harness data_tiles).

    python3 tools/parity/data_tiles/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--show N] [--json OUT]
    python3 tools/parity/data_tiles/compare.py --self-test

Both files are JSON lines; lines with "kind" "sprite" are compared by "name": fields id, values (each getter;
numbers as 64-bit floats), props (ordered list of [name, value]), flags (ordered list), grid (object or absent).
The deferrals of scenario.toml (spec rules L3, L4) are removed from the golden first and printed with their counts.
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import re
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN_DIR = ROOT / ".local" / "golden" / "tiles_dump"
FIELDS = ("id", "values", "props", "flags", "grid")
LOOKUP_ID = 20000000
MISSING_TILE = "media/ui/missing-tile.png"


def newest_valid_run(base):
    for d in sorted((p for p in Path(base).glob("2*") if p.is_dir()), reverse=True):
        try:
            if json.loads((d / "meta.json").read_text()).get("valid"):
                return d / "snapshots.jsonl"
        except (OSError, ValueError):
            continue
    raise SystemExit(f"no valid golden run under {base}")


def load_sprites(path):
    """{name: row} of the sprite lines; raises ValueError on a malformed or repeated line."""
    path = Path(path)
    if path.is_dir():
        path = path / "snapshots.jsonl"
    sprites = {}
    for n, text in enumerate(path.read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") != "sprite":
            continue
        name = row.get("name")
        if not isinstance(name, str) or not isinstance(row.get("values", {}), dict):
            raise ValueError(f"{path}:{n}: sprite line needs a string 'name' and an object 'values'")
        if name in sprites:
            raise ValueError(f"{path}:{n}: duplicate sprite {name!r}")
        sprites[name] = row
    return sprites


def same_number(a, b):
    try:
        return float(a[2:]) == float(b[2:])
    except ValueError:
        return False


def same_values(a, b):
    """Getter maps: same keys; numbers ("n:") compare as floats, everything else as text."""
    if set(a) != set(b):
        return False
    for k, v in a.items():
        w = b[k]
        if isinstance(v, str) and isinstance(w, str) and v.startswith("n:") and w.startswith("n:"):
            if not same_number(v, w):
                return False
        elif v != w:
            return False
    return True


def field_equal(field, a, b):
    if field == "values":
        return same_values(a or {}, b or {})
    return a == b


def custom_tile_prop_names(install_media):
    """Sprite names the shipped start-up Lua edits (spec L3), read from its three tables (comments removed)."""
    path = install_media / "lua" / "shared" / "Util" / "CustomTileProps.lua"
    if not path.exists():
        return set()
    text = path.read_text(encoding="latin-1")
    text = re.sub(r"--\[\[.*?\]\]", "", text, flags=re.S)
    text = re.sub(r"--[^\n]*", "", text)
    return set(re.findall(r'CustomTileProps_(?:SetPair|RemovePair|SetFlag)\["([^"]+)"\]', text))


def is_lookup_sprite(name, row):
    """Spec L4: an empty, nameless sprite added by a lookup of a missing name."""
    return (name != MISSING_TILE and row.get("id") == LOOKUP_ID and not row.get("props") and not row.get("flags")
            and "getName" not in row.get("values", {}))


def split_deferred(golden, custom_names):
    kept, deferred = {}, {"L3": [], "L4": []}
    for name, row in golden.items():
        if name in custom_names:
            deferred["L3"].append(name)
        elif is_lookup_sprite(name, row):
            deferred["L4"].append(name)
        else:
            kept[name] = row
    return kept, deferred


def compare(golden, engine, deferred_names=frozenset()):
    """{'missing': [...], 'extra': [...], 'different': [(name, field)]}. Engine lines for deferred names are ignored."""
    diff = {"missing": sorted(set(golden) - set(engine)),
            "extra": sorted(set(engine) - set(golden) - set(deferred_names)), "different": []}
    for name in sorted(set(golden) & set(engine)):
        for field in FIELDS:
            if not field_equal(field, golden[name].get(field), engine[name].get(field)):
                diff["different"].append((name, field))
    return diff


def install_media():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"]) / "media"


def report(diff, golden, engine, show):
    print(f"golden sprites compared {len(golden)}, engine sprites {len(engine)}")
    for kind in ("missing", "extra"):
        if diff[kind]:
            print(f"  {kind} sprite lines: {len(diff[kind])}, first {diff[kind][:show]}")
    by_field = {}
    for name, field in diff["different"]:
        by_field.setdefault(field, []).append(name)
    for field, names in sorted(by_field.items()):
        print(f"  {field}: {len(names)} sprites differ")
        for name in names[:show]:
            print(f"    {name}: golden {json.dumps(golden[name].get(field))[:300]}")
            print(f"    {' ' * len(name)}  engine {json.dumps(engine[name].get(field))[:300]}")


def self_test():
    golden_all = load_sprites(newest_valid_run(GOLDEN_DIR))
    custom = custom_tile_prop_names(install_media())
    golden, deferred = split_deferred(golden_all, custom)
    assert len(deferred["L3"]) == 47 and len(deferred["L4"]) == 90, {k: len(v) for k, v in deferred.items()}
    assert "" in golden and MISSING_TILE in golden, "the empty-name sprite and the missing-tile sprite are compared"
    assert not any(compare(golden, golden_all, set(golden_all)).values()), "golden vs itself must pass"
    engine = json.loads(json.dumps(golden))
    name = "walls_exterior_house_01_0"
    engine[name]["flags"] = engine[name]["flags"][::-1]
    engine[name]["values"]["getID"] = "n:78848.0"            # same number, other text: equal
    engine["fixtures_doors_01_0"]["props"].append(["Zz", ""])
    gone = sorted(golden)[5]
    del engine[gone]
    engine["zz_invented_0"] = {"kind": "sprite", "name": "zz_invented_0", "id": 1}
    diff = compare(golden, engine)
    assert diff["different"] == [("fixtures_doors_01_0", "props"), (name, "flags")], diff["different"]
    assert diff["missing"] == [gone] and diff["extra"] == ["zz_invented_0"], diff
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text(json.dumps({"kind": "sprite", "name": "a_0", "id": 0, "values": {}}) + "\n"
                     + json.dumps({"kind": "meta"}) + "\n")
        assert set(load_sprites(p)) == {"a_0"}
    print("self-test OK: identical passes; flag order, an extra property, a missing and an extra line are found;"
          " numbers compare as values; deferrals L3 (47) and L4 (90) are recognised")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--engine", type=Path, default=ROOT / ".local" / "engine" / "tiles_dump.jsonl")
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--json", type=Path, default=None, help="write the differences as JSON")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    golden_all = load_sprites(args.golden or newest_valid_run(GOLDEN_DIR))
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    engine = load_sprites(args.engine)
    golden, deferred = split_deferred(golden_all, custom_tile_prop_names(install_media()))
    for rule, names in deferred.items():
        print(f"deferred {rule}: {len(names)} golden sprites not compared (see scenario.toml)")
    diff = compare(golden, engine, set(deferred["L3"]) | set(deferred["L4"]))
    report(diff, golden, engine, args.show)
    if args.json:
        args.json.write_text(json.dumps(diff, indent=1))
    ok = not any(diff.values())
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
