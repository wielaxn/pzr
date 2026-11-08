#!/usr/bin/env python3
"""Compare step of the nav_map_paths harness: the Rust path finder over the real map against the stock game's routes in the same places.

    python3 tools/parity/nav_map_paths/compare.py [--engine DIR] [--show]

The engine side is `cargo run -p pz-nav --release --example nav_map_probe`: it builds the world of the install with `pz-world`, asks the path finder
through the `NavView` of that world for every route of the three case files that need the stock map (`map_openings`: 22 doors and windows of real
buildings, `map_levels`: the stairs of two buildings, `map_distance`: routes from 5 to 126,000 squares), and writes the answers in the format of the oracle's
goldens (`NAV2_<case file>-rust/lines.jsonl`). This script compares those rows with the goldens `.local/golden/zombies/NAV2_<case file>-<run>` one by one
(result, updates until the answer, length, corner list), with the row comparison of the `nav_paths` harness (imported, not copied).

Exit status 0: the gates hold. 1: a gate fails. 3: the goldens or the engine rows are missing (BLOCKED).
Python 3.11+, standard library only. Our own code.
"""
import argparse
import importlib.util
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
ENGINE = engine_out(ROOT) / "nav_map_paths"


def load_row_comparison():
    """The row-by-row comparison of the nav_paths harness."""
    path = ROOT / "tools" / "parity" / "nav_paths" / "compare.py"
    spec = importlib.util.spec_from_file_location("nav_paths_compare", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["nav_paths_compare"] = module
    spec.loader.exec_module(module)
    return module


P = load_row_comparison()
STEMS = ["map_openings", "map_levels", "map_distance"]
# The least number of rows per case file that must agree with the oracle in result and updates, in length, and in the corner list. A miss below
# a gate is a failure; every miss above it is named in KNOWN_MISSES.
GATES = {
    "map_openings": (132, 132, 132),
    "map_levels": (9, 8, 8),
    "map_distance": (27, 14, 14),
}
KNOWN_MISSES = {
    "map_levels": "1 length, `stairs.B` request 3 (a zombie coming down the double-wide stairs): the oracle uses the link on the first row only (7.828), "
                  "the engine takes the straight way down the second row (7.000); the landing square of the second row holds one untyped carpentry tile "
                  "(sim.nav.stairswidth.001)",
    "map_distance": "13 lengths, `distance.120` to `distance.far`: the oracle's routes go round two obstacles at x 10951 to 10975 (+1.2 on 120 squares) "
                    "that the engine's world does not have there (trees of erosion of another age or other objects of its run; the first 94 squares and "
                    "the routes of 5 to 90 squares agree); the two unloaded goals (30000 and far) are answered, the corner list is not the same "
                    "(sim.nav.erosiontree.001)",
}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", type=Path, default=ENGINE)
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    failed = []
    totals = [0, 0, 0, 0]
    for stem in STEMS:
        counts = P.compare_stem(stem, args.engine, args.show)
        if counts is None:
            print(f"result: BLOCKED ({stem}: the oracle golden or the engine rows are missing)")
            return 3
        n, answers, lengths, corners = counts
        totals = [t + c for t, c in zip(totals, counts)]
        print(f"   {stem}: {n} rows, answers {answers}, lengths {lengths}, corner lists {corners}")
        gate_answers, gate_lengths, gate_corners = GATES[stem]
        for what, value, gate in (("answers", answers, gate_answers), ("lengths", lengths, gate_lengths), ("corner lists", corners, gate_corners)):
            if value < gate:
                failed.append(f"{stem}: {what} {value} below the gate {gate}")
    print(f"   total: {totals[0]} rows, answers {totals[1]}, lengths {totals[2]}, corner lists {totals[3]}")
    for stem, why in KNOWN_MISSES.items():
        print(f"   known: {stem}: {why}")
    for failure in failed:
        print("   FAIL", failure)
    print(f"result: {'PASS' if not failed else 'FAIL'}: {totals[0]} rows, {totals[2]} lengths and {totals[3]} corner lists agree with the oracle"
          if not failed else f"result: FAIL: {len(failed)} gates fail")
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
