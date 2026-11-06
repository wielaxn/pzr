#!/usr/bin/env python3
"""Compares the fitted route models (model_paths.zombie_length, player_length) with the oracle's lengths on a result file of arena cases.
python3 tests/oracle/sim/fit_random.py RESULT_NAME CASES_FILE [--show N]   (our own code, standard library only)"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import model_paths as M  # noqa: E402
import nav_results as R  # noqa: E402


def arena_of(case):
    a = case["setup"]["arena"]
    walls = [tuple(w) for w in a["walls"]]
    solids = [(t["x"], t["y"]) for t in a["things"] if t["kind"] == "solid"] + [tuple(b) for b in a["blocks"]]
    return walls, solids, a["size"]


def main():
    name, casefile = sys.argv[1], sys.argv[2]
    show = int(sys.argv[sys.argv.index("--show") + 1]) if "--show" in sys.argv else 10
    cases = {}
    for ln in Path(casefile).read_text().splitlines():
        if ln.strip():
            c = json.loads(ln)
            cases[c["id"]] = c
    stats = {"zombie": [0, 0], "player": [0, 0]}
    shown = 0
    for r in R.load(name):
        if r["result"] != "HasPath":
            continue
        walls, solids, size = arena_of(cases[r["id"]])
        a, b = (r["sx"], r["sy"]), (r["tx"], r["ty"])
        m = (M.zombie_length if r["actor"] == "zombie" else M.player_route_length)(a, b, walls, solids, size)
        stats[r["actor"]][0] += 1
        if m is None or abs(m - r["len"]) > 0.002:
            stats[r["actor"]][1] += 1
            if shown < show:
                shown += 1
                print("DIFF", r["id"], r["actor"], "oracle", r["len"], "model", None if m is None else round(m, 3), r["nodes"])
    for k, (n, bad) in stats.items():
        print(f"{k}: {n} routes, {bad} differ")


if __name__ == "__main__":
    main()
