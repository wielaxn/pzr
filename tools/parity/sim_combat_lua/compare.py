#!/usr/bin/env python3
"""Compare step of the sim_combat_lua harness: reads the reports the Lua path's case runner wrote (see README.md).

    python3 tools/parity/sim_combat_lua/compare.py [--clear]

Exit status 0: all 130 configuration and critical chance cases agree. 1: a difference or a count mismatch. 3: BLOCKED.
The 49 jam cases are statistical and are not run through Lua yet (sim_combat_engine runs them).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from sim_report import Group, Harness, main  # noqa: E402

FILES = ("config", "crit")
HARNESS = Harness(
    name="sim_combat_lua",
    groups=tuple(Group(f"combat/{name}", f"combat/{name}", f"combat_{name}", "combat") for name in FILES),
    expected_cases=130,
    report_is_folder=True,
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
