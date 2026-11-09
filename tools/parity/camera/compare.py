#!/usr/bin/env python3
"""Compare step of the camera harness: reads the report the replay tests wrote.

    python3 tools/parity/camera/compare.py [--clear]

The report is `.local/engine/new/camera/report.jsonl` (one JSON line per check: name, ok, detail; or {"skipped": why}).
Exit status 0: every expected check ran and passed. 1: a check failed or an expected group is missing. 3: BLOCKED (the golden trace is
missing, so the tests skipped).
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
REPORT = ROOT / ".local" / "engine" / "new" / "camera" / "report.jsonl"
GOLDEN = ROOT / ".local" / "golden" / "camera" / "camsuite3" / "mod_output.jsonl"

# The groups of checks the replays must have run (a prefix of the check names), and the least number of checks in each.
EXPECTED_GROUPS = {
    "F1 O2 f_": 8,        # the follow legs: draw-time offsets and the one-frame-old tick value
    "F3 to F8 ": 10,      # camera level, render offset, stairs, teleport, car at rest, body states
    "Z2 Z3 Z7 ": 20,      # scrolls and zoom steps at 30, 60 and 144 Hz and three game speeds, the wheel and the keys
    "Z4 ": 4,             # the automatic zoom
    "Z8 Z9 ": 9,          # resize: zoom reset and the reported zoom of a wider window
    "Z8 offsets ": 12,    # offsets in a resized window
    "P3 ": 17,            # the aim pan at the mouse positions, zooms and frame rates of the suite
    "P8 ": 2,             # the option off
    "P5 ": 1,             # paused game
    "P4 ": 3,             # the pan key
    "speed ": 4,          # walk, run, sprint speeds
}


def main(argv):
    if "--clear" in argv:
        REPORT.parent.mkdir(parents=True, exist_ok=True)
        REPORT.write_text("")
        return 0
    if not GOLDEN.is_file():
        print("result: BLOCKED, the golden camera trace is missing")
        return 3
    if not REPORT.is_file():
        print("FAIL: no report; the replay tests did not run")
        return 1
    lines = [json.loads(line) for line in REPORT.read_text().splitlines() if line.strip()]
    if any("skipped" in line for line in lines):
        print("result: BLOCKED, a replay skipped:", [line["skipped"] for line in lines if "skipped" in line][0])
        return 3
    checks = [line for line in lines if "name" in line]
    failed = [c for c in checks if not c["ok"]]
    status = 0
    for prefix, least in EXPECTED_GROUPS.items():
        ran = sum(1 for c in checks if c["name"].startswith(prefix))
        if ran < least:
            print(f"FAIL: only {ran} checks '{prefix}' ran, {least} expected")
            status = 1
    for check in failed:
        print(f"FAIL {check['name']}: {check['detail']}")
        status = 1
    print(f"result: {len(checks) - len(failed)} of {len(checks)} checks pass" + ("" if status == 0 else " (see FAIL lines)"))
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
