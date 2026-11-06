#!/usr/bin/env python3
"""Compares the models with a golden run of a random scenario file made by tests/sim/gen_random.py.
  python3 tests/oracle/sim/check_random.py --area items --seed 1"""
import argparse, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_items, model_body, model_skills

MODELS = {"items": model_items.run_model, "body": model_body.run_model, "skills": model_skills.run_model}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--area", required=True)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--show", type=int, default=12)
    a = ap.parse_args()
    path = simcheck.ROOT / ".local" / "sim" / "random" / f"{a.area}-{a.seed}.jsonl"
    run_id, results = simcheck.load_results(f"random_{a.area}_{a.seed}")
    bad = 0
    shown = 0
    cases = simcheck.load_cases(a.area, str(path))
    for case in cases:
        try:
            reads = MODELS[a.area](case, results.get(case["id"]))
            msg = simcheck.compare(case, reads, results.get(case["id"]))
        except Exception as e:
            msg = f"model raised {type(e).__name__}: {e}"
        if msg:
            bad += 1
            if shown < a.show:
                print(f"  {case['id']}: {msg}")
                shown += 1
    print(f"random {a.area} seed {a.seed}: {len(cases)} cases, golden {run_id}, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
