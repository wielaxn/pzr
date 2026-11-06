#!/usr/bin/env python3
"""Shrinks an arena case that the model gets wrong to a small one that still shows the difference (spec writer tool, our own code).
python3 tests/oracle/zombies/navmin.py CASEFILE CASE_ID [--actor zombie|player] [--tol 0.01]
Each round asks the oracle (persistent server of navrun.py, through navq) about the case with chunks of its obstacles removed and keeps a
smaller case when the oracle's length still differs from the model's. Prints the reduced obstacle list."""
import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "oracle" / "sim"))
import model_paths as M  # noqa: E402
import nav_results as R  # noqa: E402


def model_len(actor, q, walls, solids, size):
    f = M.zombie_length if actor == "zombie" else M.player_length
    return f((q[0], q[1]), (q[2], q[3]), walls, solids, size)


def things_to_arena(things):
    walls = [(t["x"], t["y"], t["dir"]) for t in things if t["kind"] == "wall"]
    solids = [(t["x"], t["y"]) for t in things if t["kind"] == "solid"]
    return walls, solids


def run_batch(name, cases):
    spec = {"size": 14, "cases": cases}
    path = R.RESULTS.parent / "specs" / f"{name}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(spec))
    subprocess.run([sys.executable, str(HERE / "navq.py"), "cases", name, str(path), "--show", "0", "--wait", "900"], check=True, capture_output=True)
    return {r["id"]: r for r in R.load(name)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("casefile")
    ap.add_argument("case_id")
    ap.add_argument("--actor", default="zombie")
    ap.add_argument("--tol", type=float, default=0.01)
    args = ap.parse_args()
    case = next(json.loads(ln) for ln in Path(args.casefile).read_text().splitlines() if ln.strip() and json.loads(ln)["id"] == args.case_id)
    arena = case["setup"]["arena"]
    things = [{"kind": "wall", "x": w[0], "y": w[1], "dir": w[2]} for w in arena["walls"]] + list(arena["things"])
    step = next(s for s in case["steps"] if s.get("actor") == args.actor)
    q = [step["from"][0], step["from"][1], step["to"][0], step["to"][1], args.actor]

    def differs(r, subset):
        walls, solids = things_to_arena(subset)
        m = model_len(args.actor, q, walls, solids, 14)
        return m is None or abs(m - r["len"]) > args.tol

    chunk = max(1, len(things) // 2)
    rounds = 0
    while chunk >= 1 and rounds < 40:
        rounds += 1
        cand = {}
        for i in range(0, len(things), chunk):
            sub = things[:i] + things[i + chunk:]
            cand[f"m{rounds}_{i}"] = sub
        res = run_batch(f"min_{args.case_id}", [{"id": k, "things": v, "queries": [q]} for k, v in cand.items()])
        kept = next((k for k, v in cand.items() if k in res and res[k]["result"] == "HasPath" and differs(res[k], v)), None)
        if kept:
            things = cand[kept]
            print(f"round {rounds}: {len(things)} obstacles left", flush=True)
            chunk = min(chunk, max(1, len(things) // 2))
        else:
            chunk //= 2
    print(json.dumps(things))


if __name__ == "__main__":
    main()
