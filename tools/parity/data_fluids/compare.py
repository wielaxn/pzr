#!/usr/bin/env python3
"""Exact comparison of the engine's fluid and energy dump with the oracle's golden dump (harness data_fluids).

    python3 tools/parity/data_fluids/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--show N] [--json OUT]
    python3 tools/parity/data_fluids/compare.py --self-test

Both files are JSON lines. Lines with "kind" "fluid_script", "fluid" or "energy_script" have "name" and "props"
(encoded values as in data_recipes and data_items). The comparison itself (values, nested objects, deferrals) is the
one of tools/parity/data_recipes/compare.py; this script only reads the fluid line kinds. Exit status 0: no
difference. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN_DIR = ROOT / ".local" / "golden" / "fluids_dump"
KINDS = ("fluid_script", "fluid", "energy_script")

_spec = importlib.util.spec_from_file_location("data_recipes_compare", ROOT / "tools/parity/data_recipes/compare.py")
core = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(core)


def load_lines(path):
    """{'<kind>:<name>': props} from a JSON-lines dump; raises ValueError on a malformed or repeated line."""
    lines = {}
    for n, text in enumerate(Path(path).read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") not in KINDS:
            continue
        if not isinstance(row.get("name"), str) or not isinstance(row.get("props"), dict):
            raise ValueError(f"{path}:{n}: {row.get('kind')} line needs string 'name' and object 'props'")
        key = f"{row['kind']}:{row['name']}"
        if key in lines:
            raise ValueError(f"{path}:{n}: duplicate {key}")
        lines[key] = row["props"]
    return lines


def deferrals():
    cfg = tomllib.loads((Path(__file__).with_name("scenario.toml")).read_text()).get("compare", {})
    return core.deferrals(cfg)


def self_test():
    golden = load_lines(core.newest_valid_run(GOLDEN_DIR))
    assert {k.split(":")[0] for k in golden} == set(KINDS), "every line kind must be present"
    assert not any(core.compare(golden, golden).values()), "golden vs itself must pass"
    mutated = json.loads(json.dumps(golden))
    fluid = next(k for k in sorted(golden) if k.startswith("fluid:") and "getProperties" in golden[k])
    mutated[fluid]["getProperties"]["props"]["getCalories"] = "n:-1"
    gone = sorted(golden)[0]
    del mutated[gone]
    mutated["fluid:ZzInvented"] = {"getDisplayName": "s:x"}
    diff = core.compare(golden, mutated)
    assert diff["different"] == [(fluid, "getProperties")], diff["different"]
    assert diff["missing_lines"] == [gone] and diff["extra_lines"] == ["fluid:ZzInvented"]
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text(json.dumps({"kind": "fluid", "name": "Zz", "props": {"getColor": "o:c"}}) + "\n"
                     + json.dumps({"kind": "meta"}) + "\n")
        assert load_lines(p) == {"fluid:Zz": {"getColor": "o:c"}}
    deferrals()
    print("self-test OK: identical passes; a changed nested value, a removed line and an extra line are found;"
          " engine lines are read by kind and name")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=None, help="golden run directory or snapshots.jsonl")
    ap.add_argument("--engine", type=Path, default=ROOT / ".local" / "engine" / "fluids_dump.jsonl")
    ap.add_argument("--show", type=int, default=10, help="differences listed per kind")
    ap.add_argument("--json", type=Path, default=None, help="write the differences here as JSON")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    golden_path = args.golden or core.newest_valid_run(GOLDEN_DIR)
    if golden_path.is_dir():
        golden_path = golden_path / "snapshots.jsonl"
    try:
        golden, engine = load_lines(golden_path), load_lines(args.engine)
    except (OSError, ValueError) as e:
        print(f"unreadable input: {e}")
        return 1
    deferred, known = deferrals()
    diff = core.compare(golden, engine, None, frozenset(), deferred)
    still, stale = core.split_known(diff, known)
    stale_count = core.report_deferrals(deferred, core.count_deferred(golden, deferred), known, still, stale)
    total = core.report(diff, golden, engine, args.show) + stale_count
    if args.json:
        args.json.write_text(json.dumps({**diff, "known_differences": still, "stale_known": stale}, indent=1))
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
