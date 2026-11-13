#!/usr/bin/env python3
"""Checks the leftover of the bone mix against the stock's own dumps: when the weights of the live tracks for a bone do not add up to 1, the rest is taken
from the bone's pose of the update before (spec animation-clips AC12, "source only" until this check). Needs two dumps of consecutive updates.

    python3 tools/parity/player_motion/leftover_check.py .local/oracle-hooks/out/armleft-a/armleft_pose_b600_a_walk_z25_tapp8 --updates 18:25

DIR/<scenario>_<update>.json are the dumps (the java agent of `.local/oracle-hooks/`, `docs/parity/oracle.md` "Bone dumps"); `--updates a:b` names the first
and the last of the consecutive updates. For every pair (u, u+1) and every bone that is neither twisted nor re-parented (the arms, forearms, hands, fingers
and the legs below the thighs: the twist and the re-parenting move the others after the mix, so only their final matrices are in the dump), the bone's local
matrix of u+1 is rebuilt from the tracks of u+1 with the share `budget` left over taken from the bone's local matrix of u in the dump (its final local
matrix), by two readings of the rule: `fraction_total` (the rotation is blended from the track mix toward the previous with the fraction budget / (total +
budget), the position is the weighted sum), and `fraction_budget` (the fraction is the budget alone). The error is the largest difference of a matrix
element. A pair counts only when a bone had weight left over; the table says which reading the stock follows.
Python 3.11+ and numpy; the maths of `twist_check.py` (same folder).
"""
import argparse
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import twist_check as tc  # noqa: E402

TOLERANCE = 2e-3
READINGS = ("fraction_total", "fraction_budget")
NOT_MIXED = {name for name, _ in tc.REPARENTED} | tc.ROOT_BONES | set(tc.TWIST_BONES)


def rebuilt_local(data, previous_local, bone_index, reading):
    """The local matrix of one bone of `data` with the leftover taken from `previous_local` (a 4 by 4), or (None, 0) when no track touches the bone."""
    budget, total, position, rotation = 1.0, 0.0, None, None
    for track in reversed(data["tracks"]):
        raw = track["weight"] * track["bw"][bone_index]
        if track["bw"][bone_index] <= tc.NEGLIGIBLE_WEIGHT or raw <= tc.NEGLIGIBLE_WEIGHT:
            continue
        weight = min(max(raw, 0.0), budget)
        budget = max(0.0, budget - raw)
        m = track["locals"][bone_index]
        p, q = m[3, :3].copy(), tc.to_quaternion(m[:3, :3])
        if position is None:
            position, rotation, total = p * weight, q, weight
        else:
            fraction = weight / (weight + total)
            total += weight
            position = position + p * weight
            rotation = tc.blend(rotation, q, fraction)
        if budget <= tc.NEGLIGIBLE_WEIGHT:
            break
    if budget <= tc.NEGLIGIBLE_WEIGHT:
        return tc.rotation_and_position(rotation, position), 0.0
    previous_p, previous_q = previous_local[3, :3].copy(), tc.to_quaternion(previous_local[:3, :3])
    if position is None:
        return previous_local, budget
    position = position + previous_p * budget
    fraction = budget / (total + budget) if reading == "fraction_total" else budget
    rotation = tc.blend(rotation, previous_q, fraction)
    return tc.rotation_and_position(rotation, position), budget


def check_pair(before, after):
    """{reading: [(bone, budget, error)]} for the bones with weight left over in `after`."""
    out = {reading: [] for reading in READINGS}
    for bone in after["bones"]:
        if bone["name"] in NOT_MIXED:
            continue
        previous = before["by_name"][bone["name"]]["local_matrix"]
        for reading in READINGS:
            rebuilt, budget = rebuilt_local(after, previous, bone["i"], reading)
            if budget > 0.01 and rebuilt is not None:
                out[reading].append((bone["name"], budget, float(np.abs(rebuilt - bone["local_matrix"]).max())))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("prefix", help="DIR/<scenario>: the dumps are <prefix>_<update>.json")
    ap.add_argument("--updates", required=True, help="first:last of the consecutive dumps")
    ap.add_argument("--verbose", action="store_true")
    args = ap.parse_args()
    first, last = (int(x) for x in args.updates.split(":"))
    totals = {reading: [] for reading in READINGS}
    for u in range(first, last):
        a, b = f"{args.prefix}_{u}.json", f"{args.prefix}_{u + 1}.json"
        if not (os.path.exists(a) and os.path.exists(b)):
            continue
        result = check_pair(tc.load(a), tc.load(b))
        for reading in READINGS:
            rows = result[reading]
            totals[reading] += rows
            worst = max((e for _, _, e in rows), default=0.0)
            budget = max((w for _, w, _ in rows), default=0.0)
            print(f"{u}->{u + 1} {reading:16s} {len(rows):3d} bones with leftover (largest {budget:.2f}); worst error {worst:.5f}")
            if args.verbose:
                for name, w, e in sorted(rows, key=lambda r: -r[2])[:5]:
                    print(f"      {name} leftover {w:.3f} error {e:.5f}")
    for reading in READINGS:
        rows = totals[reading]
        within = sum(1 for _, _, e in rows if e <= TOLERANCE)
        print(f"{reading}: {within} of {len(rows)} bone rebuilds within {TOLERANCE}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
