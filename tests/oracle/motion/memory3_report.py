#!/usr/bin/env python3
"""Reads the mem3_* events of a client motion run (memory3.lua) and prints, per condition and memory option, how the zombies' targets ended.
Usage: memory3_report.py mod_output.jsonl"""
import collections, json, statistics, sys


def load(path):
    out = []
    for line in open(path):
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out


def summarise(events):
    cells = collections.defaultdict(lambda: collections.defaultdict(list))
    starts = collections.defaultdict(list)
    for e in events:
        if e.get("ev") == "mem3_start":
            starts[e["case"]].append((e["targets"], e["zombies"], e.get("los_to_hidden")))
        if e.get("ev") == "mem3_zombie":
            cells[e["case"]][e["option"]].append(e)
    return starts, cells


def describe(group):
    tally = collections.Counter(e["how"] for e in group)
    lost = sorted(e["updates"] for e in group if e["how"] == "lost")
    reached = sorted(e["updates"] for e in group if e["how"] == "reached")
    text = ", ".join(f"{k} {v}" for k, v in sorted(tally.items()))
    if lost:
        text += f"; lost at {lost[0]}..{lost[-1]} (median {statistics.median(lost):.0f})"
    if reached:
        text += f"; reached at {reached[0]}..{reached[-1]}"
    return text


def main(path):
    starts, cells = summarise(load(path))
    for case in cells:
        t = starts[case]
        print(f"{case}: trials {len(t)}, targets at the hiding {sum(a for a, _, _ in t)} of {sum(b for _, b, _ in t)}, line to the hidden player {sorted(set(c for _, _, c in t))}")
        for option in sorted(cells[case]):
            print(f"   memory option {option}: {describe(cells[case][option])}")


if __name__ == "__main__":
    main(sys.argv[1])
