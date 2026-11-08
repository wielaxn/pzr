#!/usr/bin/env python3
"""Exact comparison of the engine's script dump with the oracle's golden dump (harness data_scripts).

    python3 tools/parity/data_scripts/compare.py [--golden RUN_DIR|FILE] [--engine FILE] [--kinds a,b] [--show N]
                                                 [--json OUT]
    python3 tools/parity/data_scripts/compare.py --self-test

Both files are JSON lines. Lines whose "kind" is one of the harness kinds (scenario.toml [compare] kinds) have
"name", "props" (encoded values as in data_recipes and data_items) and optionally "extra" (fields compared as
'extra:<name>'). The comparison itself (values, nested objects, deferrals) is the one of
tools/parity/data_recipes/compare.py. Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN_DIR = ROOT / ".local" / "golden" / "scripts_dump"

_spec = importlib.util.spec_from_file_location("data_recipes_compare", ROOT / "tools/parity/data_recipes/compare.py")
core = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(core)


def scenario():
    return tomllib.loads((Path(__file__).with_name("scenario.toml")).read_text())


def load_lines(path, kinds):
    """{'<kind>:<name>': props} from a JSON-lines dump; extra fields join the props as 'extra:<name>'."""
    lines = {}
    for n, text in enumerate(Path(path).read_text().splitlines(), 1):
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") not in kinds:
            continue
        if not isinstance(row.get("name"), str) or not isinstance(row.get("props"), dict):
            raise ValueError(f"{path}:{n}: {row.get('kind')} line needs string 'name' and object 'props'")
        key = f"{row['kind']}:{row['name']}"
        if key in lines:
            raise ValueError(f"{path}:{n}: duplicate {key}")
        merged = dict(row["props"])
        for name, value in (row.get("extra") or {}).items():
            merged[core.EXTRA_PREFIX + name] = value
        lines[key] = merged
    return lines


def deferrals():
    return core.deferrals(scenario().get("compare", {}))


def self_test():
    kinds = scenario()["compare"]["kinds"]
    golden = load_lines(core.newest_valid_run(GOLDEN_DIR), kinds)
    assert {k.split(":")[0] for k in golden} == set(kinds), "every harness kind must be present"
    assert not any(core.compare(golden, golden).values()), "golden vs itself must pass"
    mutated = json.loads(json.dumps(golden))
    recipe = next(k for k in sorted(golden) if k.startswith("evolved_recipe:") and golden[k]["extra:items"])
    mutated[recipe]["extra:items"] = mutated[recipe]["extra:items"][1:]
    gone = next(k for k in sorted(golden) if k.startswith("timed_action:"))
    del mutated[gone]
    mutated["fixing:Zz Invented"] = {"getName": "s:Zz Invented"}
    diff = core.compare(golden, mutated)
    assert diff["different"] == [(recipe, "extra:items")], diff["different"]
    assert diff["missing_lines"] == [gone] and diff["extra_lines"] == ["fixing:Zz Invented"]
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "engine.jsonl"
        p.write_text(json.dumps({"kind": "fixing", "name": "Zz", "props": {"getName": "s:Zz"}, "extra": {"fixes": ["a"]}})
                     + "\n" + json.dumps({"kind": "meta"}) + "\n")
        assert load_lines(p, kinds) == {"fixing:Zz": {"getName": "s:Zz", "extra:fixes": ["a"]}}
    deferrals()
    print("self-test OK: identical passes; a changed extra value, a removed line and an extra line are found;"
          " engine lines are read by kind and name")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", type=Path, default=None, help="golden run directory or snapshots.jsonl")
    ap.add_argument("--engine", type=Path, default=engine_out(ROOT) / "scripts_dump.jsonl")
    ap.add_argument("--kinds", default=None, help="compare only these line kinds (comma list)")
    ap.add_argument("--pending", action="store_true",
                    help="also compare the kinds of [compare] pending_kinds (golden kinds the probe may not write yet)")
    ap.add_argument("--show", type=int, default=10, help="differences listed per kind")
    ap.add_argument("--json", type=Path, default=None, help="write the differences here as JSON")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    cfg = scenario()["compare"]
    kinds = args.kinds.split(",") if args.kinds else cfg["kinds"] + (cfg.get("pending_kinds", []) if args.pending else [])
    golden_path = args.golden or core.newest_valid_run(GOLDEN_DIR)
    if golden_path.is_dir():
        golden_path = golden_path / "snapshots.jsonl"
    try:
        golden, engine = load_lines(golden_path, kinds), load_lines(args.engine, kinds)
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
