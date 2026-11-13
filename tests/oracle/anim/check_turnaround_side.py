#!/usr/bin/env python3
"""Rebuilds which turn-around clip (left or right) the stock plays from the logged directions and checks it against the stock's own rows
(spec/render/animation-state.md AS25a, QUESTIONS anim.state.turnaround.straightback.001).

    python3 tests/oracle/anim/check_turnaround_side.py [--stock FOLDER ...] [--show 30] [--all-births]

The rule rebuilt (single precision all through, radians; see AS25a): the twist the nodes test is the shortest signed angle from the body angle to
the wanted direction, taken from RADIANS (not from the logged degrees), with the wrap into the half-open range [-pi, pi): an exact half turn is
-pi, so the left clip (`...180L`, condition twist below 0). The wanted direction of a key set is rebuilt from the keys (isometric rotation of the
move vector, `key_direction`), the body angle at the start of the update is the previous row's `animangle` (when it is the angle of a key set, the
body rests on that direction and the radians are the key set's; otherwise the float radian whose degrees are the logged value). When the wanted direction did not change in this
update the nodes see the twist that was left at the end of the update before (the logged `targettwist` of the previous row), whose sign is taken.

Reversal rows = an update where the movement keys change from a set to the opposite set (D/A, W/S, W+D/S+A, W+A/S+D, the run and sprint modifiers
ignored), taking the first of that update and the 3 after it that makes a turn-around node (`turn_*_180L`/`180R` in a layer above the root) that was
not in the update before. Rows where the twist at the change is exactly a half turn are the "ties" (the body rests on the old direction). Reports
agreement over all reversal rows, over the ties alone, and (--all-births) over every birth of a turn-around node after any key change.
Python 3.11+, numpy-free. Exit status 1 when a tie row disagrees."""
import argparse
import collections
import glob
import json
import math
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FOLDERS = ["core-b", "mash-a", "circle-a", "circle-b", "adspam-a", "adspam-b", "adspam-c", "owner2-a"]
WINDOW = 4
OPPOSITE = {"D": "A", "A": "D", "W": "S", "S": "W", "AW": "DS", "DS": "AW", "DW": "AS", "AS": "DW"}
TURN_NODE = re.compile(r"^turn_.*180([LR])$")


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


PI = f32(math.pi)
TWO_PI = f32(math.pi * 2)
NEG_PI = f32(-math.pi)
RAD_TO_DEG = f32(f32(180.0) / PI)


def frac(v):
    return f32(v - f32(math.floor(v)))


def wrap_range(v, rng):
    if rng <= 0.0:
        return 0.0
    if v < 0.0:
        return f32(f32(1.0 - frac(f32(-v / rng))) * rng)
    return f32(frac(f32(v / rng)) * rng)


def wrap_between(v, lo, hi):
    low, high = min(lo, hi), max(lo, hi)
    return f32(low + wrap_range(f32(v - low), f32(high - low)))


def closest_angle(from_rad, to_rad):
    """Shortest signed angle from one angle to another, in [-pi, pi): an exact half turn is -pi."""
    a, b = wrap_range(from_rad, TWO_PI), wrap_range(to_rad, TWO_PI)
    return wrap_between(f32(b - a), NEG_PI, PI)


def degrees(rad):
    return f32(RAD_TO_DEG * rad)


def key_direction(moves, running):
    """The forward direction (radians) the move keys give: key vector, set to the walk or run rate, rotated by the isometric view, normalised, atan2."""
    x = y = 0.0
    if "W" in moves:
        y = -1.0
    elif "S" in moves:
        y = 1.0
    if "A" in moves:
        x = -1.0
    elif "D" in moves:
        x = 1.0
    if x == 0.0 and y == 0.0:
        return None
    x, y = normalise(x, y)
    rate = f32(2.0 if running else 1.95)
    x, y = f32(x * rate), f32(y * rate)
    x, y = normalise(f32(y + x), f32(y - x))
    return wrap_between(f32(math.atan2(y, x)), NEG_PI, PI)


def normalise(x, y):
    length_sq = f32(f32(x * x) + f32(y * y))
    if abs(f32(1.0 - length_sq)) < 1e-5 or length_sq == 0.0:
        return x, y
    length = f32(math.sqrt(length_sq))
    return f32(x / length), f32(y / length)


KEY_SETS = ["W", "S", "A", "D", "AW", "DW", "AS", "DS"]
KEY_RADIANS = {(k, run): key_direction(k, run) for k in KEY_SETS for run in (False, True)}
RADIAN_OF_DEGREES = {}
for (_k, _run), _r in KEY_RADIANS.items():
    RADIAN_OF_DEGREES.setdefault(degrees(_r), _r)


def radians_of(deg_text):
    """The radian a logged degree value stands for: the key set's own when it is one, else the nearest float radian that prints to it."""
    deg = f32(float(deg_text))
    if deg in RADIAN_OF_DEGREES:
        return RADIAN_OF_DEGREES[deg]
    guess = f32(deg / RAD_TO_DEG)
    best = None
    for step in range(-4, 5):
        cand = struct.unpack("f", struct.pack("I", struct.unpack("I", struct.pack("f", guess))[0] + step))[0]
        if degrees(cand) == deg and (best is None or abs(cand - deg / RAD_TO_DEG) < abs(best - deg / RAD_TO_DEG)):
            best = cand
    return best if best is not None else guess


def movement(keys):
    return "".join(sorted(ch for ch in (keys or "") if ch in "WASD"))


def turn_sides(anim):
    sides = set()
    for layer in (anim.get("layers") or [])[1:]:
        for node in layer.get("nodes") or []:
            m = TURN_NODE.match(node)
            if m:
                sides.add(m.group(1))
    return sides


def load(path):
    rows = []
    for text in Path(path).read_text().splitlines():
        try:
            row = json.loads(text)
        except json.JSONDecodeError:
            continue
        if row.get("kind") == "update":
            rows.append(row)
    return rows


DEGREES_TO_RADIANS = f32(math.pi / 180.0)
VIA_DEGREES = False     # --degrees: the route of the flag check (logged degrees to radians), which does not reproduce the sign at a half turn


def seen_twist_sign(rows, j):
    """Sign (-1 left, +1 right, 0 none) of the twist the animator reads in update j, whether it is an exact half turn, and the twist in degrees."""
    now, before = rows[j]["anim"]["debug_vars"], rows[j - 1]["anim"]["debug_vars"]
    target, target_before = radians_of(now["angle"]), radians_of(before["angle"])
    if target != target_before:
        if VIA_DEGREES:
            twist = closest_angle(f32(DEGREES_TO_RADIANS * f32(float(before["animangle"]))), f32(DEGREES_TO_RADIANS * f32(float(now["angle"]))))
        else:
            twist = closest_angle(radians_of(before["animangle"]), target)
        return (twist > 0) - (twist < 0), abs(twist) == PI or abs(abs(degrees(twist)) - 180.0) < 1e-4 and VIA_DEGREES, degrees(twist), True
    left_over = f32(float(before["targettwist"]))
    return (left_over > 0) - (left_over < 0), False, left_over, False


def births(rows, start):
    """First update in [start, start + WINDOW) that makes a turn-around node absent in the update before: (index, sides)."""
    for j in range(start, min(start + WINDOW, len(rows))):
        new = turn_sides(rows[j]["anim"]) - turn_sides(rows[j - 1]["anim"])
        if new:
            return j, new
    return None, set()


def check(folders, all_births):
    stats = collections.Counter()
    pairs = collections.defaultdict(collections.Counter)
    bad = []
    for folder in folders:
        for path in sorted(glob.glob(str(ROOT / ".local/golden/player_motion" / folder / "*.jsonl"))):
            rows = load(path)
            for i in range(1, len(rows) - WINDOW):
                before, after = movement(rows[i - 1].get("keys")), movement(rows[i].get("keys"))
                if not before or not after or before == after:
                    continue
                reversal = OPPOSITE.get(before) == after
                if not reversal and not all_births:
                    continue
                j, new = births(rows, i)
                if j is None or len(new) != 1:
                    stats["no single new clip"] += 1
                    continue
                sign, tie, twist, computed = seen_twist_sign(rows, j)
                shown = "L" if "L" in new else "R"
                ok = (sign < 0) == (shown == "L") and sign != 0
                kind = "reversal" if reversal else "other"
                stats[kind, "rows"] += 1
                stats[kind, "agree"] += ok
                stats["computed", "rows"] += computed
                stats["computed", "agree"] += computed and ok
                if tie:
                    stats["tie", "rows"] += 1
                    stats["tie", "agree"] += ok
                    pairs[before + ">" + after][shown] += 1
                if not ok:
                    bad.append((kind, Path(path).parent.name + "/" + Path(path).name, rows[j]["su"], before + ">" + after, shown, f"{twist:.5f}", tie))
    return stats, pairs, bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--stock", action="append")
    ap.add_argument("--show", type=int, default=30)
    ap.add_argument("--degrees", action="store_true", help="take the twist through the logged degrees instead of radians (shows why that route is wrong at a half turn)")
    ap.add_argument("--all-births", action="store_true", help="also every other key change that makes a turn-around node")
    args = ap.parse_args()
    global VIA_DEGREES
    VIA_DEGREES = args.degrees
    folders = [Path(p).name for p in args.stock] if args.stock else FOLDERS
    stats, pairs, bad = check(folders, args.all_births)
    for kind in ("reversal", "other"):
        n = stats[kind, "rows"]
        if n or kind == "reversal":
            print(f"{kind:8} rows with one new clip: {n}, side agrees {stats[kind, 'agree']}, disagrees {n - stats[kind, 'agree']}")
    print(f"  of those, the twist computed from the body and the new direction in this update: {stats['computed', 'rows']}, agree {stats['computed', 'agree']}"
          " (the others read the twist left at the end of the update before)")
    print(f"exact half turn (tie) rows: {stats['tie', 'rows']}, agree {stats['tie', 'agree']}")
    for pair, count in sorted(pairs.items()):
        print(f"  tie {pair}: left {count['L']}, right {count['R']}")
    print(f"update windows with no or two new clips (not judged): {stats['no single new clip']}")
    for line in bad[: args.show]:
        print("disagree:", *line)
    return 1 if stats["tie", "rows"] != stats["tie", "agree"] else 0


if __name__ == "__main__":
    sys.exit(main())
