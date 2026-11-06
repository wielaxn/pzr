#!/usr/bin/env python3
"""Compare step of the sim_items_lua harness: reads the reports the Lua path's case runner wrote (see README.md).

    python3 tools/parity/sim_items_lua/compare.py [--clear]

Exit status 0: all 1,199 cases agree. 1: a difference or a count mismatch. 3: BLOCKED (goldens or inputs missing).
"""
import sys
from pathlib import Path

PARITY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PARITY))

from sim_report import engine_variant, main  # noqa: E402

HARNESS = engine_variant(PARITY / "sim_items" / "compare.py", "sim_items_lua")

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
