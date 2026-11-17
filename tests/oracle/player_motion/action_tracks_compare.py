#!/usr/bin/env python3
"""The animation tracks of the timed actions, stock against ours (spec/sim/action-animations.md AA-A, AA-D; gate of task A of the ANIM-HELD queue).

    python3 tests/oracle/player_motion/action_tracks_compare.py STOCK_RUN OURS_RUN [--case SUBSTRING] [--verbose] [--ours-strip PREFIX]

Both arguments are a `.local/motion/<run>` folder or a `mod_output.jsonl` of `action_move.lua` rows (ours: `PZR_ACTION_LOG=DIR cargo test -p pz-client --test
action_motion`, same rows). Per case present in both, the rows are aligned at the first update with the action queued and the tracks above the legs
(layer 1 and up) are compared update by update: the set of clip names must be equal, and the weight of each clip must agree within the tolerance of the
locomotion harness (`tools/parity/player_motion/metrics/player_move.py`: rms 0.02, max 0.05). The stock rows of a case with a frame-time hitch
are shifted by a whole update; the comparison reports the number of updates compared. Standard library only.
"""
import argparse
import json
import math
import sys
from pathlib import Path

RMS_TOLERANCE = 0.02
MAX_TOLERANCE = 0.05
ACTION_LAYERS_FROM = 1
SPAN = 120                      # updates compared from the action's first row (the ramp, then the steady pose)


def load(path, strip_prefix=""):
    path = Path(path)
    if path.is_dir():
        path = path / "mod_output.jsonl"
    cases = {}
    for line in path.read_text().splitlines():
        if line.startswith("{"):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("ev") == "u":
                tag = row["tag"][len(strip_prefix):] if row["tag"].startswith(strip_prefix) else row["tag"]
                cases.setdefault(tag, []).append(row)
    return cases


def action_weights(row):
    weights = {}
    for layer, clip, _time, weight in row["tr"]:
        if layer >= ACTION_LAYERS_FROM:
            weights[clip] = weights.get(clip, 0.0) + weight
    return weights


def first_action_row(rows):
    return next((i for i, r in enumerate(rows) if r["doing"]), None)


def compare_case(tag, stock, ours, verbose):
    a, b = first_action_row(stock), first_action_row(ours)
    if a is None or b is None:
        return f"{tag:34s} no action in {'stock' if a is None else ''}{' and ' if a is None and b is None else ''}{'ours' if b is None else ''}: nothing to compare", None
    count = min(SPAN, len(stock) - a, len(ours) - b)
    errors = []
    name_problems = []
    for k in range(count):
        s, o = action_weights(stock[a + k]), action_weights(ours[b + k])
        names_s = {n for n, w in s.items() if w > 0.01}
        names_o = {n for n, w in o.items() if w > 0.01}
        if names_s != names_o:
            name_problems.append((k, sorted(names_s ^ names_o)))
        for name in set(s) | set(o):
            errors.append(abs(s.get(name, 0.0) - o.get(name, 0.0)))
            if verbose and errors[-1] > MAX_TOLERANCE:
                print(f"   {tag} +{k} {name}: stock {s.get(name, 0.0):.3f} ours {o.get(name, 0.0):.3f}")
    rms = math.sqrt(sum(e * e for e in errors) / len(errors)) if errors else 0.0
    worst = max(errors, default=0.0)
    ok = rms <= RMS_TOLERANCE and worst <= MAX_TOLERANCE and not name_problems
    clips = sorted({c for r in stock[a:a + count] for layer, c, _t, w in r["tr"] if layer >= ACTION_LAYERS_FROM and w > 0.01})
    line = f"{tag:34s} {'ok  ' if ok else 'DIFF'} updates {count:3d} start stock u{a} ours u{b}  rms {rms:.4f} max {worst:.4f}  clips {clips}"
    if name_problems:
        line += f"  name differences at +{name_problems[0][0]}: {name_problems[0][1]} ({len(name_problems)} updates)"
    return line, ok


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("stock")
    ap.add_argument("ours")
    ap.add_argument("--case", default="")
    ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--ours-strip", default="", help="a prefix of the case tags of ours to drop (ours is `k_eat_walk_moving`, the auto-walk run's `eat_walk_moving`)")
    args = ap.parse_args()
    stock, ours = load(args.stock), load(args.ours, args.ours_strip)
    failed = 0
    compared = 0
    for tag in sorted(set(stock) & set(ours)):
        if args.case not in tag:
            continue
        line, ok = compare_case(tag, stock[tag], ours[tag], args.verbose)
        print(line)
        if ok is not None:
            compared += 1
            failed += 0 if ok else 1
    print(f"{compared} cases compared, {failed} differ")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
