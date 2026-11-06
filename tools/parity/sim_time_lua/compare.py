#!/usr/bin/env python3
"""Compare step of the sim_time_lua harness: reads the reports the Lua path's case runner wrote (see README.md).

    python3 tools/parity/sim_time_lua/compare.py [--clear]

Exit status 0: all 466 cases agree. 1: a difference or a count mismatch. 3: BLOCKED (goldens missing).
"""
import sys
from pathlib import Path

PARITY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PARITY))

from sim_report import Group, Harness, main  # noqa: E402

FILES = ("start", "step", "midnight", "nights", "age", "calendar", "long")
HARNESS = Harness(
    name="sim_time_lua",
    groups=tuple(Group(f"time/{name}", f"time/{name}", f"time_{name}", "time") for name in FILES),
    expected_cases=466,
    report_is_folder=True,
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
