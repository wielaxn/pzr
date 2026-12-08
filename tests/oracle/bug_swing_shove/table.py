#!/usr/bin/env python3
"""The table of ours against the stock, per trial: the swing starts (the update a swing's clip starts at, the trial's own count), the number of `OnWeaponSwing` events and
`OnPlayerAttackFinished` events, and the update the movement keys were let go at.

    python3 tests/oracle/bug_swing_shove/table.py --ours RESULT.json [...] --stock RESULT.json [...] [--trial REGEX]

Rows are matched by trial name. A swing START counts again when the same swing's clip begins anew (the swing plays twice); `events` are the Lua's own events (`OnWeaponSwing`
count / `OnPlayerAttackFinished` count). The `keys up` column is the update of the last movement key released (the answered update of the real event).
"""
import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from report import swing_starts  # noqa: E402

MOVE_KEYS = ("shift", "s", "a")


def facts(trial):
    origin = trial.get("start_update") or 0
    starts = [n - origin for n, _ in swing_starts(trial["rows"])]
    text = trial.get("events", "")
    ups = [s["answered_update"] - origin for s in trial["steps"] if s["step"][1] == "key" and s["step"][2] in MOVE_KEYS and not s["step"][3]]
    return {"starts": starts, "swing_events": text.count("OnWeaponSwing@"), "finished_events": text.count("OnPlayerAttackFinished@"), "keys_up": max(ups) if ups else None}


def load(paths):
    out = {}
    for path in paths:
        for trial in json.loads(Path(path).read_text())["trials"]:
            out[trial["name"]] = facts(trial)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--ours", nargs="+", required=True)
    parser.add_argument("--stock", nargs="+", required=True)
    parser.add_argument("--trial", default="")
    args = parser.parse_args()
    ours, stock = load(args.ours), load(args.stock)
    print(f"{'trial':<34} {'ours starts':<24} {'ev':<5} {'keys up':<8} | {'stock starts':<24} {'ev':<5} {'keys up':<8}")
    for name in sorted(set(ours) | set(stock)):
        if args.trial and not re.search(args.trial, name):
            continue
        o, s = ours.get(name), stock.get(name)
        def cell(f):
            if not f:
                return f"{'-':<24} {'-':<5} {'-':<8}"
            return f"{str(f['starts']):<24} {str(f['swing_events']) + '/' + str(f['finished_events']):<5} {str(f['keys_up']):<8}"
        print(f"{name:<34} {cell(o)} | {cell(s)}")


if __name__ == "__main__":
    main()
