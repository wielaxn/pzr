#!/usr/bin/env python3
"""Why the stock's idle blend holds 0.011 of `Bob_Idle_HeavyBreathing` in some runs and nothing in others (QUESTIONS Q-LM2 answered; spec
render/animation-state.md AS34; queue task LM5).

The mechanism (rule AS34), rebuilt here with no sample fitted:
  * The idle node's blend field has three points: (0, 0) `Bob_Idle`, (0, 1) `Bob_Idle_HeavyBreathing`, (0, 0.04) `Bob_Idle`, and ONE triangle. Its three points are on
    one line (x = 0), so no pick ever lies inside it; the pick falls back to the hull of the points (the picked point scaled by 1.1 first).
  * The hull is a list of the three points ordered by a comparison that ranks (0, 1) first and ties the two (0, y < centre) points. The list is made from an
    unordered set whose iteration order is arbitrary and differs between game starts, and the sort keeps the order of ties. So the LAST point of the hull is
    either (0, 0) (variant X) or (0, 0.04) (variant Y), by the luck of the game start.
  * The pick for the point (IdleSpeed, IdleSpeed) * 1.1 projects onto the line from the first hull point (0, 1) to the last: variant X (last (0, 0)): weights
    (idle 1 - 1.1 v, heavy 1.1 v, idle2 0) = 0.989 / 0.011 / 0 at v = IdleSpeed = 0.01; variant Y (last (0, 0.04)): the projection falls past the end for v under
    about 0.0364, so ONE point is used: (0, 0, 1): all the weight on the second `Bob_Idle` track.
This script (1) enumerates the six iteration orders of the three points through the comparison and shows that exactly two outcomes exist, (2) classifies
every stock capture session (one game start each) from its rows into X or Y, checks that no session has both and that every pure-idle update of a session equals
its variant's weights to 0.0005, (3) prints the frequency of X with its standard error and the exact two-sided binomial p against 1/2.

    python3 tests/oracle/anim/check_idle_blend_variant.py
Exit 1 when a session shows both variants, or any pure-idle update differs from its session's variant by more than 0.0005.
Python 3.11+, standard library only."""
import itertools
import json
import math
import struct
import sys
from functools import cmp_to_key
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "player_motion"
TOLERANCE = 0.0005
IDLE_SPEED = 0.01                    # 0.01 + 0.25 x endurance moodle level; level 0 in every capture
HULL_SCALE = 1.1                     # the picked point is scaled by this before the hull is searched
POINTS = {"A": (0.0, 0.0), "B": (0.0, 1.0), "C": (0.0, 0.04)}   # A and C are `Bob_Idle`, B is `Bob_Idle_HeavyBreathing`
TRACK_OF = {"A": 0, "B": 1, "C": 2}  # order of the three tracks in the logged layer


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def centre_int(v):
    return int(f32(v) * f32(1000.0))


def make_comparison(points):
    cx = centre_int(sum(p[0] for p in points) / len(points))
    cy = centre_int(sum(p[1] for p in points) / len(points))

    def less(o1, o2):
        v1x, v1y = centre_int(o1[0]) - cx, centre_int(o1[1]) - cy
        v2x, v2y = centre_int(o2[0]) - cx, centre_int(o2[1]) - cy
        if v1y == 0 and v1x > 0:
            return True
        if v2y == 0 and v2x > 0:
            return False
        if v1y > 0 and v2y < 0:
            return True
        if v1y < 0 and v2y > 0:
            return False
        return v1x * v2y - v1y * v2x > 0

    return lambda a, b: -1 if less(a, b) else (1 if less(b, a) else 0)


def pick_weights(order, speed):
    """Weights (A, B, C) of the pick at the point (speed, speed) for a hull made from `order` (an iteration order of the set), stable sort."""
    compare = make_comparison(list(POINTS.values()))
    hull = sorted(order, key=cmp_to_key(lambda a, b: compare(POINTS[a], POINTS[b])))
    x, y = f32(speed * HULL_SCALE), f32(speed * HULL_SCALE)
    centre_ok = True
    dummy = (x, y)
    # lower bound over the hull with the comparison, the dummy point compared first
    cmp = make_comparison(list(POINTS.values()))
    lo, hi = 0, len(hull)
    while lo != hi:
        mid = (lo + hi) // 2
        if cmp(dummy, POINTS[hull[mid]]) < 0:
            hi = mid
        else:
            lo = mid + 1
    idx = 0 if lo == len(hull) else lo
    idx2 = idx - 1 if idx > 0 else len(hull) - 1
    n1, n2 = hull[idx], hull[idx2]
    p1, p2 = POINTS[n1], POINTS[n2]
    to_end = (p2[0] - p1[0], p2[1] - p1[1])
    to_pos = (x - p1[0], y - p1[1])
    s = (to_end[0] * to_pos[0] + to_end[1] * to_pos[1]) / (to_end[0] ** 2 + to_end[1] ** 2)
    w = {"A": 0.0, "B": 0.0, "C": 0.0}
    if s < 0.0:
        w[n1] = 1.0
    elif s > 1.0:
        w[n2] = 1.0
    else:
        w[n1], w[n2] = 1.0 - s, s
    return tuple(w[k] for k in "ABC"), centre_ok


def outcomes():
    found = {}
    for order in itertools.permutations("ABC"):
        weights, _ = pick_weights(order, IDLE_SPEED)
        key = tuple(round(v, 4) for v in weights)
        found.setdefault(key, []).append("".join(order))
    return found


def session_variant_rows():
    """{(folder, run): {variant: updates}} over the pure-idle updates of the stock goldens, and the worst difference from the variant's weights."""
    expected = {}
    for name, order in (("X", "BCA"), ("Y", "BAC")):
        expected[name] = pick_weights(tuple(order), IDLE_SPEED)[0]
    sessions = {}
    worst = 0.0
    for path in sorted(GOLDEN.glob("*/*.jsonl")):
        folder = path.parent.name
        if folder in ("current", "frames") or folder.startswith("pose-smoke") or "bones" in path.name:
            continue
        try:
            lines = [json.loads(l) for l in open(path)]
        except (OSError, ValueError):
            continue
        run = lines[0].get("run")
        for r in lines:
            if r.get("kind") != "update" or not r.get("anim") or not r["anim"].get("layers"):
                continue
            layer = r["anim"]["layers"][0]
            if layer["nodes"] != ["Idle"] or len(layer["tracks"]) < 3:
                continue
            weights = [layer["tracks"][i][1] for i in range(3)]
            total = sum(weights)
            if total < 0.9:
                continue
            shares = tuple(w / total for w in weights)
            variant = min(expected, key=lambda v: max(abs(a - b) for a, b in zip(shares, expected[v])))
            diff = max(abs(a - b) for a, b in zip(shares, expected[variant]))
            worst = max(worst, diff)
            sessions.setdefault((folder, run), {}).setdefault(variant, 0)
            sessions[(folder, run)][variant] += 1
    return sessions, worst


def binomial_two_sided(k, n):
    prob = [math.comb(n, i) / 2 ** n for i in range(n + 1)]
    return sum(p for p in prob if p <= prob[k] + 1e-12)


def main():
    ok = True
    found = outcomes()
    print("iteration orders of the three points -> weights (Bob_Idle (0,0), Heavy (0,1), Bob_Idle (0,0.04)) at IdleSpeed 0.01:")
    for weights, orders in sorted(found.items()):
        print(f"   {weights}  from {len(orders)} of 6 orders: {' '.join(orders)}")
    if len(found) != 2:
        print("FAIL: the mechanism should give exactly two outcomes")
        ok = False
    sessions, worst = session_variant_rows()
    # one stock run (one run id) is one game start; the folder `current` repeats `core-c`
    counts = {"X": 0, "Y": 0}
    for (folder, run), variants in sorted(sessions.items()):
        if len(variants) != 1:
            print(f"FAIL: {folder} {run} shows both variants {variants}")
            ok = False
            continue
        v = next(iter(variants))
        counts[v] += 1
        print(f"   {folder:12s} {run:36s} variant {v}  pure-idle updates {variants[v]}")
    n = counts["X"] + counts["Y"]
    p = counts["X"] / n
    print(f"sessions: X {counts['X']}, Y {counts['Y']} of {n}; X share {p:.2f} +- {math.sqrt(p * (1 - p) / n):.2f}; exact two-sided binomial p against 1/2 = {binomial_two_sided(counts['X'], n):.3f}")
    print(f"largest difference of a pure-idle update from its session's variant: {worst:.5f} (tolerance {TOLERANCE})")
    if worst > TOLERANCE:
        ok = False
    print("RESULT", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
