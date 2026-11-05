#!/usr/bin/env python3
"""Exact comparison of the engine's basement world with the oracle's golden `map_basements` runs (harness
map_basements; spec map-extras B6 to B9).

    python3 tools/parity/map_basements/compare.py --case NAME --golden RUN_DIR [--engine FILE] [--show N]
    python3 tools/parity/map_basements/compare.py --self-test

A case is one engine output file against one golden run. Compared as in harness map_files (cells, buildings, rooms,
chunks and squares by key, every listed field equal), plus: the added buildings end the building list in the golden's
order (the order of the map files' own buildings is informative, spec R6),
the placements the engine drew equal the saved placement file (cases that draw), the buildings the placements made
equal the saved building records, and, when the engine file has them, every saved world's placement drawn from its
seed text equals the saved file (the stock worlds of `.local/golden/basement_saves`, at least MIN_SAVED_WORLDS).
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MIN_SAVED_WORLDS = 55
MAP_FILES_COMPARE = ROOT / "tools" / "parity" / "map_files" / "compare.py"


def map_files_module():
    spec = importlib.util.spec_from_file_location("map_files_compare", MAP_FILES_COMPARE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def read_extra(path, kinds):
    """The engine's own lines of the given kinds, in file order."""
    out = {k: [] for k in kinds}
    for text in Path(path).read_text().splitlines():
        if not text.strip():
            continue
        row = json.loads(text)
        if row.get("kind") in out:
            out[row["kind"]].append(row)
    return out


def golden_order(golden_path):
    """The golden's listed building ids in list order (field `order`)."""
    rows = []
    for text in Path(golden_path).read_text().splitlines():
        if '"kind":"building"' in text:
            row = json.loads(text)
            rows.append((row["order"], row["id"]))
    return [i for _, i in sorted(rows)]


def problems_of(engine_path, golden_path, case, mf, show):
    problems = []
    golden, gmeta = mf.load(golden_path)
    engine, emeta = mf.load(engine_path)
    diff = mf.compare(golden, engine)
    mf.report(diff, golden, engine, show)
    if mf.any_difference(diff):
        problems.append("lines differ from the golden")
    bad = mf.meta_differences(gmeta, emeta)
    if bad:
        problems.append(f"meta differs in {bad}")
    extra = read_extra(engine_path, ("order", "placements", "buildings_made", "saved_world"))
    made = extra["buildings_made"]
    added = made[0]["added"] if len(made) == 1 else 0
    if not extra["order"]:
        problems.append("no order line")
    elif extra["order"][0]["buildings"][len(extra["order"][0]["buildings"]) - added:] != golden_order(golden_path)[-added:]:
        # The order of the map files' own buildings is informative (spec R6); the added ones end the list in order.
        problems.append("the added buildings are not at the end of the list in the golden's order")
    placements = extra["placements"]
    if len(placements) != 1:
        problems.append("no placements line")
    else:
        p = placements[0]
        print(f"{case}: world from {p['world_from']}, {p['count']} drawn, {p['saved_count']} saved, equal {p['equal']}")
        if p["world_from"] == "seed" and not p["equal"]:
            problems.append(f"the drawn placements differ from the saved file (first difference at {p['first_difference']})")
    if len(made) != 1 or not made[0]["equal"]:
        problems.append("the buildings made from the placements differ from the saved building records")
    else:
        m = made[0]
        print(f"{case}: buildings made {m['created']}, added {m['added']}, merged {m['merged']} "
              f"(across cells {m['merged_across_cells']}, moved {m['moved_to_lower_cell']}), lost {m['lost']}")
    worlds = extra["saved_world"]
    if worlds:
        wrong = [w["run"] for w in worlds if not w["equal"]]
        print(f"{case}: saved worlds {len(worlds)}, drawn from their seed text equal to the file: {len(worlds) - len(wrong)}")
        if wrong:
            problems.append(f"{len(wrong)} saved worlds differ from the draw: {wrong[:5]}")
        if len(worlds) < MIN_SAVED_WORLDS:
            problems.append(f"only {len(worlds)} saved worlds were checked (need {MIN_SAVED_WORLDS})")
    return problems


def newest_run(base):
    mf = map_files_module()
    return mf.newest_valid_run(base).parent


def self_test():
    mf = map_files_module()
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        golden = d / "snapshots.jsonl"
        lines = [{"kind": "building", "id": "5", "order": 1, "x": 1, "y": 1, "x2": 2, "y2": 2, "min_level": 0,
                  "max_level": 0, "basement": False, "rooms": [], "emptyoutside": []},
                 {"kind": "building", "id": "4", "order": 0, "x": 1, "y": 1, "x2": 2, "y2": 2, "min_level": 0,
                  "max_level": 0, "basement": False, "rooms": [], "emptyoutside": []},
                 {"kind": "meta", "lot_directories": ["A"], "cell_squares": 256, "chunk_squares": 8, "cell_chunks": 32}]
        golden.write_text("".join(json.dumps(x, separators=(",", ":")) + "\n" for x in lines))
        assert golden_order(golden) == ["4", "5"]
        engine = d / "engine.jsonl"
        good = [dict(lines[0]), dict(lines[1]), lines[2],
                {"kind": "order", "buildings": ["4", "5"]},
                {"kind": "placements", "count": 2, "saved_count": 2, "equal": True, "first_difference": -1, "world_from": "seed"},
                {"kind": "buildings_made", "created": 2, "saved": 2, "equal": True, "added": 1, "merged": 1,
                 "merged_across_cells": 0, "moved_to_lower_cell": 0, "lost": 0}]
        engine.write_text("".join(json.dumps(x) + "\n" for x in good))
        assert problems_of(engine, golden, "t", mf, 3) == []
        swapped = [dict(good[0]), dict(good[1]), good[2], {"kind": "order", "buildings": ["5", "4"]}] + good[4:]
        engine.write_text("".join(json.dumps(x) + "\n" for x in swapped))
        assert any("end of the list" in p for p in problems_of(engine, golden, "t", mf, 3))
        unequal = good[:4] + [dict(good[4], equal=False)] + good[5:]
        engine.write_text("".join(json.dumps(x) + "\n" for x in unequal))
        assert any("drawn placements" in p for p in problems_of(engine, golden, "t", mf, 3))
        moved = [dict(good[0], x2=9)] + good[1:]
        engine.write_text("".join(json.dumps(x) + "\n" for x in moved))
        assert any("lines differ" in p for p in problems_of(engine, golden, "t", mf, 3))
    print("self-test OK: equal files pass; a different list order, a different draw and a changed bound are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--case", default="case")
    ap.add_argument("--golden", type=Path)
    ap.add_argument("--engine", type=Path)
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.golden or not args.engine:
        ap.error("--golden and --engine are required")
    if not args.engine.exists():
        print(f"engine output {args.engine} not found (run the probe first)")
        return 1
    mf = map_files_module()
    golden = args.golden / "snapshots.jsonl" if args.golden.is_dir() else args.golden
    problems = problems_of(args.engine, golden, args.case, mf, args.show)
    for p in problems:
        print(f"{args.case}: PROBLEM {p}")
    print(f"{args.case}: {'PASS' if not problems else 'FAIL'}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
