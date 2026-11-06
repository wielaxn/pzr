#!/usr/bin/env python3
"""Tries variants of grid A* (our own code, spec writer research) against the zombie corner points of an arena result file, to find the rule that
chooses among routes of equal length.   python3 tests/oracle/sim/astar_fit.py RESULT CASES"""
import heapq
import itertools
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import model_paths as M  # noqa: E402
import nav_results as R  # noqa: E402
from fit_random import arena_of  # noqa: E402

def main():
    name, casefile = sys.argv[1], sys.argv[2]
    cases = {json.loads(ln)["id"]: json.loads(ln) for ln in Path(casefile).read_text().splitlines() if ln.strip()}
    rows = []
    for r in R.load(name):
        if r["actor"] != "zombie" or r["result"] != "HasPath":
            continue
        walls, solids, size = arena_of(cases[r["id"]])
        a, b = (r["sx"] + 0.5, r["sy"] + 0.5), (r["tx"] + 0.5, r["ty"] + 0.5)
        if M.run_is_clear(a, b, walls, solids):
            continue        # the straight run: no grid route involved
        rows.append((r, walls, solids, size))
    print(len(rows), "zombie routes with a grid route")
    results = []
    orders = {"ortho_first_a": [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)],
              "ortho_first_b": [(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)],
              "rowmajor": [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)],
              "colmajor": [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)],
              "diag_first": [(1, 1), (1, -1), (-1, 1), (-1, -1), (1, 0), (-1, 0), (0, 1), (0, -1)]}
    for (oname, order), heur, tie, rev, single, releq in itertools.product(orders.items(), ["euclid", "octile"], ["fifo", "lifo"], [False, True], [False, True], [False, True]):
        ok = 0
        for r, walls, solids, size in rows:
            cs = M.make_stepper(walls, solids, size)
            s, t = (r["sx"], r["sy"]), (r["tx"], r["ty"])
            if rev:
                p = M.astar(t, s, cs, order, heur, tie, False, single, releq)
                p = p[::-1] if p else None
            else:
                p = M.astar(s, t, cs, order, heur, tie, False, single, releq)
            if p is None:
                continue
            nodes = [(n[0] - 0.5, n[1] - 0.5) for n in [tuple(x[:2]) for x in r["nodes"]]]
            if M.merge_collinear(p) == nodes:
                ok += 1
        results.append((ok, oname, heur, tie, rev, single, releq))
    results.sort(reverse=True)
    for x in results[:10]:
        print(x)


if __name__ == "__main__":
    main()
