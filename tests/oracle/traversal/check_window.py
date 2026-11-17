#!/usr/bin/env python3
"""Reads a run of tests/oracle/traversal/window_climb.lua (the stock client climbing through a window) and prints, for each trial: the window's state, whether the
climb state was entered, when (updates from the first row of the trial) and for how long, where the character stood at the start and at the end, the order of the
climb variables (started, end, finished, outcome), the nodes the game reported, the noises the world heard and what the glass did to the body.

    python3 tests/oracle/traversal/check_window.py .local/motion/winclimb-*/mod_output.jsonl [--tag win_smashed_in_e45] [--rows]

`--rows` prints every update of the chosen trials (position, step, state, variables). Standard library only; writes nothing.
"""
import argparse
import glob
import json
import sys
from collections import OrderedDict

CLIMB_STATE = "ClimbThroughWindowState"
EDGE = 10725.0


def read(paths):
    rows = [json.loads(line) for path in paths for line in open(path) if line.strip()]
    trials = OrderedDict()
    for row in rows:
        tag = row.get("tag")
        if tag is None:
            continue
        trial = trials.setdefault(tag, {"start": None, "end": None, "rows": [], "tv": []})
        if row.get("ev") == "trial_start":
            trial["start"] = row
        elif row.get("ev") == "trial_end":
            trial["end"] = row
        elif row.get("ev") == "tv":
            trial["tv"].append(row)
        elif row.get("kind") == "row":
            trial["rows"].append(row)
    sounds = [row for row in rows if row.get("ev") == "world_sound"]
    return trials, sounds


def climb_span(trial):
    states = [row["p"]["st"] for row in trial["rows"]]
    if CLIMB_STATE not in states:
        return None
    begin = states.index(CLIMB_STATE)
    end = begin
    while end < len(states) and states[end] == CLIMB_STATE:
        end += 1
    return begin, end


def window_text(window):
    if not window:
        return "-"
    keys = ("open", "smashed", "glassRemoved", "barricaded", "curtain", "canClimb")
    return ",".join(f"{key}={window.get(key)}" for key in keys)


def variable_changes(trial):
    seen, out = {}, []
    for k, row in enumerate(trial["tv"]):
        now = (row.get("started"), row.get("wend"), row.get("finished"), row.get("outcome"), row.get("node"))
        if now != seen.get("last"):
            out.append((k, now))
            seen["last"] = now
    return out


def report(trials, sounds, only, rows):
    for tag, trial in trials.items():
        if only and tag not in only:
            continue
        start, end = trial["start"], trial["end"]
        span = climb_span(trial)
        line = f"{tag}: window[{window_text(start and start.get('window'))}]"
        if start:
            line += f" from x {start['x']:.3f} y {start['y']:.3f}"
        if span:
            begin, finish = span
            first, last = trial["rows"][begin]["p"], trial["rows"][finish - 1]["p"]
            line += f"; climb entered at update {begin}, lasted {finish - begin}, x {first['x']:.3f} -> {last['x']:.3f} ({last['x'] - EDGE:+.3f} past the line), y {last['y']:.3f}"
        else:
            line += "; no climb"
        if end:
            line += f"; ended x {end['x']:.3f} y {end['y']:.3f} z {end['z']:.2f} in {end.get('st') or end.get('state')}; window[{window_text(end.get('window'))}]"
            if start and end.get("scratches") != start.get("scratches"):
                line += f"; scratches {start.get('scratches')} -> {end.get('scratches')}, health {start.get('health')} -> {end.get('health')}"
        print(line)
        if span:
            print("   variables by update:", [(k, v) for k, v in variable_changes(trial)][:12])
        if rows:
            previous = None
            for k, row in enumerate(trial["rows"]):
                p = row["p"]
                step = 0.0 if previous is None else p["x"] - previous["x"]
                print(f"   {k:4d} x {p['x']:.4f} step {step:+.4f} y {p['y']:.4f} z {p['z']} {p['st'][:22]} {p['an']}")
                previous = p
    if sounds:
        print("world sounds:", [(s["n"], round(s["x"]), round(s["y"]), s["radius"], s["volume"]) for s in sounds][:40])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("files", nargs="+")
    parser.add_argument("--tag", action="append", default=[])
    parser.add_argument("--rows", action="store_true")
    args = parser.parse_args()
    paths = [path for pattern in args.files for path in sorted(glob.glob(pattern))]
    if not paths:
        sys.exit("no file")
    trials, sounds = read(paths)
    report(trials, sounds, set(args.tag), args.rows)


if __name__ == "__main__":
    main()
