#!/usr/bin/env python3
"""Compare step of the sim_move_engine harness: reads the reports the engine path's case runner wrote (see README.md).

    python3 tools/parity/sim_move_engine/compare.py [--clear]

Exit status 0: all 374 cases agree. 1: a difference or a count mismatch. 3: BLOCKED (goldens or install missing).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from sim_report import Group, Harness, main  # noqa: E402

FILES = (
    "endurance", "load", "sprint", "shoes", "bags", "torso", "legs", "pain", "adrenaline", "combined",
)
HARNESS = Harness(
    name="sim_move_engine",
    groups=tuple(Group(f"move/{name}", f"move/{name}", f"move_{name}", "move") for name in FILES),
    expected_cases=374,
    report_is_folder=True,
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
