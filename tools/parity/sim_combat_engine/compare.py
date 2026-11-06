#!/usr/bin/env python3
"""Compare step of the sim_combat_engine harness: reads the reports the engine path's case runner wrote (see README.md).

    python3 tools/parity/sim_combat_engine/compare.py [--clear]

Exit status 0: all 179 cases agree (the 49 jam cases at 5 sigma). 1: a difference or a count mismatch. 3: BLOCKED.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from sim_report import Group, Harness, main  # noqa: E402

FILES = ("config", "crit", "jam")
HARNESS = Harness(
    name="sim_combat_engine",
    groups=tuple(Group(f"combat/{name}", f"combat/{name}", f"combat_{name}", "combat") for name in FILES),
    expected_cases=179,
    report_is_folder=True,
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
