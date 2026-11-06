#!/usr/bin/env python3
"""Compare step of the sim_items harness: reads the report the Rust case runner wrote (see README.md).

    python3 tools/parity/sim_items/compare.py [--clear]

Exit status 0: all 1,199 cases agree. 1: a difference or a count mismatch. 3: BLOCKED (goldens or install missing).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from sim_report import Group, Harness, main  # noqa: E402

FILES = (
    ("capacity", "capacity"), ("weights", "weights"), ("room", "room"), ("transfer", "transfer"),
    ("food_state", "food"), ("food_weight", "food"), ("food_aging", "food"), ("food_fridge", "food"),
    ("fluids", "fluids"), ("drainable", "drainables"), ("condition", "condition"),
)
HARNESS = Harness(
    name="sim_items",
    groups=tuple(Group(name, f"items/{name}", f"items_{name}", area) for name, area in FILES),
    expected_cases=1199,
    report_is_folder=False,
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
