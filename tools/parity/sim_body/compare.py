#!/usr/bin/env python3
"""Compare step of the sim_body harness: reads the reports the Rust case runner wrote (see README.md).

    python3 tools/parity/sim_body/compare.py [--clear]

Exit status 0: all 670 cases agree. 1: a difference or a count mismatch. 3: BLOCKED (goldens or inputs missing).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from sim_report import Group, Harness, main  # noqa: E402

FILES = (
    ("body/rates", "rates"), ("body/moodles", "moodles"), ("skills/xp", "xp"), ("skills/strength", "strength"),
)
HARNESS = Harness(
    name="sim_body",
    groups=tuple(Group(name, name, name.replace("/", "_"), area) for name, area in FILES),
    expected_cases=670,
    report_is_folder=True,
    # the experience cases read the professions' boosts from the install's script dump
    extra_inputs=(".local/golden/scripts_dump",),
)

if __name__ == "__main__":
    sys.exit(main(HARNESS, sys.argv[1:]))
