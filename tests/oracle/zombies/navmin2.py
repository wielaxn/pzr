#!/usr/bin/env python3
"""Shrinks an arena in which the oracle's corner list differs from the model's grid route (equal length: a tie) to a few obstacles (spec writer
tool, our own code).   python3 tests/oracle/zombies/navmin2.py CASEFILE CASE_ID SX SY [--actor zombie]
Like navmin.py, but the test is the corner list (the model is model_paths.grid_route) and not the length."""
import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "oracle" / "sim"))
import model_paths as M  # noqa: E402
import nav_results as R  # noqa: E402
from navmin import things_to_arena, run_batch  # noqa: E402


def corner_squares(r):
    return [(int(n[0] - 0.5), int(n[1] - 0.5)) for n in r["nodes"]]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("casefile")
    ap.add_argument("case_id")
    ap.add_argument("sx", type=int)
    ap.add_argument("sy", type=int)
    args = ap.parse_args()
    case = next(json.loads(ln) for ln in Path(args.casefile).read_text().splitlines() if ln.strip() and json.loads(ln)["id"] == args.case_id)
    arena = case["setup"]["arena"]
    things = [{"kind": "wall", "x": w[0], "y": w[1], "dir": w[2]} for w in arena["walls"]] + list(arena["things"])
    step = next(s for s in case["steps"] if s.get("actor") == "zombie" and s["from"] == [args.sx, args.sy])
    q = [step["from"][0], step["from"][1], step["to"][0], step["to"][1], "zombie"]

    def differs(r, subset):
        walls, solids = things_to_arena(subset)
        m = M.grid_route((q[0], q[1]), (q[2], q[3]), walls, solids, 14)
        return m is not None and corner_squares(r) != m

    chunk = max(1, len(things) // 2)
    rounds = 0
    while chunk >= 1 and rounds < 60:
        rounds += 1
        cand = {f"m{rounds}_{i}": things[:i] + things[i + chunk:] for i in range(0, len(things), chunk)}
        res = run_batch(f"min2_{args.case_id}", [{"id": k, "things": v, "queries": [q]} for k, v in cand.items()])
        kept = next((k for k, v in cand.items() if k in res and res[k]["result"] == "HasPath" and differs(res[k], v)), None)
        if kept:
            things = cand[kept]
            print(f"round {rounds}: {len(things)} obstacles left", flush=True)
            chunk = min(chunk, max(1, len(things) // 2))
        else:
            chunk //= 2
    print(json.dumps(things), q)


if __name__ == "__main__":
    main()
