#!/usr/bin/env python3
"""Prints the transition entries of the animation set files of the install as one table (spec/render/animation-state.md AS14, AS30, AS31):
set, state (folder), from node, to node (`-` for the node's own exit entry), clip, blend in, blend out, speed, conditions.

    python3 tests/oracle/anim/dump_transitions.py [--set player] [--to defaultRun] [--from Idle] [--state turningMovement180]
                                                  [--kinds] [--no-sneak-variants]

`--kinds` prints only the counts of the entries by kind: with or without a clip, with a blend-in time, with a blend-out time, and what the entry
gives a node that is made through it (AS30: the rise time) and a node that is left through it (AS31: the fall time).
The nodes come with `x_extends` resolved (tests/oracle/anim/anim_nodes.py), so a node that inherits its entries from a parent file lists them.
Standard library only."""
import argparse
import collections
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anim_nodes as nodes_mod  # noqa: E402

DASH = "-"


def seconds(value):
    return DASH if value is None else f"{value:g}"


def rise_given(entry):
    """AS30: what a node made through this entry takes as its rise time."""
    if entry.clip:
        return "blend-out of the entry while its clip lives, else the node's blend time" if entry.blend_out is not None else "the node's blend time"
    if entry.blend_in is not None:
        return "blend-in"
    return "blend-out" if entry.blend_out is not None else "the node's blend time"


def fall_given(entry):
    """AS31: what a node left through this entry takes as its fall time."""
    if entry.clip:
        return "blend-in" if entry.blend_in is not None else "the node's own fall time"
    if entry.blend_out is not None:
        return "blend-out"
    return "blend-in" if entry.blend_in is not None else "the node's own fall time"


def rows(states, args):
    for state, nodes in sorted(states.items()):
        if args.state and state != args.state.lower():
            continue
        for node in nodes:
            if args.from_node and node.name.lower() != args.from_node.lower():
                continue
            if args.no_sneak_variants and "sneak" in node.name.lower():
                continue
            for entry in node.entries:
                if args.to and entry.target.lower() != args.to.lower():
                    continue
                yield state, node, entry


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--set", default="player")
    parser.add_argument("--to")
    parser.add_argument("--from", dest="from_node")
    parser.add_argument("--state")
    parser.add_argument("--kinds", action="store_true")
    parser.add_argument("--no-sneak-variants", action="store_true")
    args = parser.parse_args()
    states = nodes_mod.nodes_by_state(args.set)
    if args.kinds:
        kinds = collections.Counter()
        for _, _, entry in rows(states, args):
            kinds[(bool(entry.clip), entry.blend_in is not None, entry.blend_out is not None, bool(entry.target))] += 1
        print(f"{'clip':5} {'in':3} {'out':3} {'target':6} {'entries':>7}  rise time of the node made through it | fall time of the node left through it")
        for (clip, blend_in, blend_out, target), count in sorted(kinds.items()):
            entry = nodes_mod.Entry.__new__(nodes_mod.Entry)
            entry.clip, entry.blend_in, entry.blend_out = "c" if clip else None, 1.0 if blend_in else None, 1.0 if blend_out else None
            print(f"{str(clip):5} {str(blend_in):3} {str(blend_out):3} {str(target):6} {count:7}  {rise_given(entry)} | {fall_given(entry)}")
        print(f"total {sum(kinds.values())} entries of {sum(len(v) for v in states.values())} nodes in {len(states)} states of the set `{args.set}`")
        return
    print("set\tstate\tfrom\tto\tclip\tin\tout\tspeed\tconditions")
    for state, node, entry in rows(states, args):
        conditions = " and ".join(f"{c.name} {c.type} {c.value}" for c in entry.conditions) or DASH
        print("\t".join([args.set, state, node.name, entry.target or DASH, entry.clip or DASH, seconds(entry.blend_in),
                         seconds(entry.blend_out), seconds(entry.speed), conditions]))


if __name__ == "__main__":
    main()
