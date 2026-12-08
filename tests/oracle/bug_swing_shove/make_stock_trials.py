#!/usr/bin/env python3
"""Writes `stock_trials.lua` (the trials of trials.py as a Lua table) for `stock_suite.lua`.

    python3 tests/oracle/bug_swing_shove/make_stock_trials.py [--only REGEX] [--shots OFFSETS]

`--shots 4,8,12` adds, to every shove trial, one shot per trial at those update offsets after the shove key (one picture per trial: a paused shot costs the next update a double step,
so a trial with a picture is not read for timing); the trial is repeated once per offset with the name `NAME@OFFSET`.
"""
import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import trials as T  # noqa: E402

OUT = HERE / "stock_trials.lua"


def lua_step(step):
    kind = step[1]
    if kind == "key":
        return f'{{{step[0]},"key","{step[2]}",{"true" if step[3] else "false"}}}'
    if kind == "button":
        return f'{{{step[0]},"button",{step[2]},{"true" if step[3] else "false"}}}'
    return f'{{{step[0]},"move",{step[2]},{step[3]}}}'


def lua_trial(trial, shot=None):
    name = trial["name"] + (f"@{shot}" if shot is not None else "")
    item = f'"{trial["item"]}"' if trial["item"] else "nil"
    shove = next((s[0] for s in trial["steps"] if s[1] == "key" and s[2] == "space" and s[3] == 1), None)
    shot_at = f",shot={shove + shot}" if shot is not None and shove is not None else ""
    steps = ",".join(lua_step(s) for s in sorted(trial["steps"], key=lambda s: s[0]))
    return f'{{name="{name}",item={item},x={trial["start"][0]},y={trial["start"][1]},updates={trial["updates"]}{shot_at},steps={{{steps}}}}}'


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--only", default="")
    parser.add_argument("--shots", default="")
    parser.add_argument("--out", default=str(OUT), help="the file to write (a run from a copy of this folder reads `stock_trials.lua` beside its suite)")
    parser.add_argument("--repeat", type=int, default=1, help="every non-picture trial this many times, the copies named NAME#1, NAME#2 ...")
    args = parser.parse_args()
    chosen = [t for t in T.all_trials() if re.search(args.only, t["name"])] if args.only else T.all_trials()
    offsets = [int(v) for v in args.shots.split(",") if v]
    rows = []
    for trial in chosen:
        if offsets and trial["name"].startswith("S_"):
            rows += [lua_trial(trial, off) for off in offsets]
        elif args.repeat > 1:
            rows += [lua_trial(dict(trial, name=f"{trial['name']}#{i + 1}")) for i in range(args.repeat)]
        else:
            rows.append(lua_trial(trial))
    Path(args.out).write_text("-- made by make_stock_trials.py from trials.py; do not edit\nreturn {\n  " + ",\n  ".join(rows) + "\n}\n")
    print(f"{len(rows)} trials -> {args.out}")


if __name__ == "__main__":
    main()
