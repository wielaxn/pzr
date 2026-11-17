#!/usr/bin/env python3
"""The standing gate of the unit-test suite (task UNIT-TESTS): the tests that pass in the stock and in ours must never go down.

    python3 tools/parity/unit_tests/check.py                 run the gate against the latest run of ours (exit 1 on a regression)
    python3 tools/parity/unit_tests/check.py --update        raise the baseline to the passing set of the latest run (refuses to drop a test)
    python3 tools/parity/unit_tests/check.py --update --allow-lower "reason"   lower it, with the reason written into the baseline

`baseline.json` (committed; test names only) holds `stock_pass` (the tests the stock passes: the gate's universe, kept so that the gate works without a stock run) and `ours_pass`
(the tests of that universe ours passes). The gate fails when a test of `ours_pass` is not passing in the latest run of ours, or the count of passing tests is lower. Tests the stock
does not pass are never in the universe. Run `run_ours.py` first (a window client; it takes the client lock).
Standard library only.
"""
import argparse
import json
import sys
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare  # noqa: E402
import catalog  # noqa: E402

BASELINE = Path(__file__).resolve().parent / "baseline.json"


def load_baseline():
    return json.loads(BASELINE.read_text()) if BASELINE.exists() else {"stock_pass": [], "ours_pass": [], "updated": None, "note": ""}


def passing_sets(stock, ours, baseline):
    """(universe, ours_pass_now): the tests the stock passes (the latest stock run, else the baseline's list) and those of them ours passes now."""
    if stock is not None and not stock.get("blocked"):
        universe = [n for n in catalog.TESTS if compare.result_of(stock, n) == "pass"]
    else:
        universe = list(baseline["stock_pass"])
    now = [n for n in universe if compare.result_of(ours, n) == "pass"]
    return universe, now


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--update", action="store_true")
    ap.add_argument("--allow-lower", default="", metavar="REASON")
    ap.add_argument("--stock", default=None)
    ap.add_argument("--ours", default=None)
    args = ap.parse_args()
    baseline = load_baseline()
    stock, ours = compare.load_side("stock", args.stock), compare.load_side("ours", args.ours)
    if ours is None:
        print("no run of ours: run tools/parity/unit_tests/run_ours.py first")
        return 3
    universe, now = passing_sets(stock, ours, baseline)
    dropped = sorted(set(baseline["ours_pass"]) - set(now))
    print(f"universe (stock pass) {len(universe)}; ours pass now {len(now)}; baseline {len(baseline['ours_pass'])}")
    if args.update:
        if dropped and not args.allow_lower:
            print("refusing to lower the baseline; dropped:", ", ".join(dropped))
            return 1
        baseline.update({"stock_pass": universe, "ours_pass": now, "updated": date.today().isoformat(), "note": args.allow_lower or baseline.get("note", "")})
        BASELINE.write_text(json.dumps(baseline, indent=1) + "\n")
        print(f"baseline written: {len(now)} of {len(universe)}")
        return 0
    if dropped or len(now) < len(baseline["ours_pass"]):
        print("REGRESSION: these tests passed in the baseline and do not now:", ", ".join(dropped) or "(count lower)")
        return 1
    new = sorted(set(now) - set(baseline["ours_pass"]))
    print("OK" + (f"; newly passing (run --update to keep them): {', '.join(new)}" if new else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
