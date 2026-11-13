#!/usr/bin/env python3
"""Why the stock's steady walking speed depends on the key direction, and the gate for the fix (QUESTIONS Q-LM1 answered, spec sim/player-locomotion.md
PL-R1 to PL-R4, queue task LM4).

The rule under test: the player's place is kept in single precision (x, y, z all 32-bit floats) and every update adds the update's movement to it in single
precision (round to nearest, ties to even). At the start place (x 10690.5, y 9377.5) the spacing of single-precision numbers is 2^-10 tile, so a movement of
26.3 spacings is added as 26 and one of 26.6 as 27: the mean speed over a whole number of steps is that of the rounded steps, which depends on the direction.

Part 1 (the rule on the stock's own rows): for every update of every clean stretch, no obstacle, no contact, a movement logged, the next place equals the
single-precision sum of the place and the logged movement. Counts exact matches.
Part 2 (the fix, on our logs): rounds OUR per-update movement the same way (starting from our first logged place, adding in single precision) and compares the
matrix's `steady` value (mean speed over the steady stretch of the long holds) of ours before and after the rounding with the stock's, in every scenario that
has a hold. Gate: `after` within 0.005 tile/s of the stock's in every scenario the matrix compares (the matrix's own tolerance for `steady`).

    python3 tests/oracle/anim/check_steady_speed_rounding.py [--ours DIR] [--show] [--part1-only]
`--ours` defaults to `.local/matrix/ours` (the logs of the last matrix run). Exit 1 when the gate of part 2 fails for a scenario that is not an obstacle case.
Python 3.11+, standard library only; it uses the matrix's own reading functions (tools/parity/player_motion/matrix.py)."""
import argparse
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import matrix as mx  # noqa: E402
import logs  # noqa: E402

GATE = 0.005   # tile/s, TOLERANCE["steady"] of the matrix
# scenarios whose steady speed differs for a reason other than the rounding, left out of the gate and counted apart:
#   objcol*, fencebody*: the stock walks along or into an object (a slide, a push) that the matrix's obstacle detector does not see;
#   aim_*, noaim_*, pan_*, pose_aim_*, sneakpose_aim_*: the aiming strafe and the pointer (queue LM7).
OTHER_CAUSES = ("objcol", "fencebody", "aim_", "noaim_", "pan_", "pose_aim_", "sneakpose_aim_")


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


def part1(folders, names):
    """Exact matches of place(n+1) = f32(place(n) + logged movement(n)) over the clean steady-state updates of the stock."""
    total = exact = 0
    misses = []
    for name in names:
        lines = mx.script_lines_of(name, ROOT / ".local" / "matrix" / "ours")
        if lines is None or lines[0].get("equip") or lines[0].get("ui") or lines[0].get("input") == "keys":
            continue
        for path in mx.stock_runs(folders, name)[:1]:
            if not logs.is_clean(path):
                continue
            _, _, recs = mx.read_run(path, lines[0]["settle"])
            end = mx.obstacle_update(recs, True)
            end = (end - mx.OBSTACLE_MARGIN) if end is not None else 10**9
            for a, b in zip(recs, recs[1:]):
                if b["su"] != a["su"] + 1 or b["su"] >= end or a["root"] is None or a["hit"] or b["hit"]:
                    continue
                if math.hypot(*a["root"]) < 0.01:
                    continue
                px, py = f32(f32(a["x"]) + f32(a["root"][0])), f32(f32(a["y"]) + f32(a["root"][1]))
                total += 1
                if abs(px - b["x"]) < 1e-6 and abs(py - b["y"]) < 1e-6:
                    exact += 1
                elif len(misses) < 5:
                    misses.append((name, b["su"], a["root"], (px - b["x"], py - b["y"])))
    return total, exact, misses


def rounded_records(ours_path, settle):
    """Our records with the place re-accumulated in single precision from our own per-update movement."""
    lines = logs.read_lines(ours_path)
    updates = [l for l in lines if l.get("kind") == "update"]
    px, py = f32(updates[0]["pos"][0]), f32(updates[0]["pos"][1])
    prev = updates[0]["pos"]
    places = {}
    for l in updates:
        mxv, myv = l["pos"][0] - prev[0], l["pos"][1] - prev[1]
        prev = l["pos"]
        px, py = f32(px + f32(mxv)), f32(py + f32(myv))
        places[l["n"]] = (px, py)
    _, _, recs = mx.read_run(ours_path, settle)
    out, last = [], None
    for l, r in zip([l for l in updates if l["n"] - 1 - settle >= 0], recs):
        x, y = places[l["n"]]
        speed = 0.0 if last is None else math.hypot(x - last[0], y - last[1]) * mx.UPS
        last = (x, y)
        out.append({**r, "x": x, "y": y, "speed": speed})
    return out


def hold_values(records, lines, end, skip_updates):
    """{hold start: mean speed over the steady stretch} of the long holds with no turn flag up, the updates in `skip_updates` left out
    (the stock's hitch double steps and stalls: an update whose stock speed is under half or over 1.5 times the hold's median)."""
    values = {}
    for first, last in mx.hold_segments(lines, end):
        window = [r for r in records if first <= r["su"] <= last and r["su"] not in skip_updates]
        if len(window) >= mx.HOLD_MIN - mx.HOLD_SKIP and not any(any(r["flags"]) for r in window):
            values[first] = sum(r["speed"] for r in window) / len(window)
    return values


def hitch_updates(ref, lines, end):
    skip = set()
    for first, last in mx.hold_segments(lines, end):
        window = [r for r in ref if first <= r["su"] <= last]
        if not window:
            continue
        median = sorted(r["speed"] for r in window)[len(window) // 2]
        skip |= {r["su"] for r in window if not 0.5 * median < r["speed"] < 1.5 * median}
    return skip


def part2(folders, names, ours_dir, show):
    rows = []
    for name in names:
        lines = mx.script_lines_of(name, ours_dir)
        ours_path = ours_dir / f"{name}.jsonl"
        if lines is None or not ours_path.exists() or lines[0].get("equip") or lines[0].get("ui") or lines[0].get("input") == "keys" or name.startswith("keysmode_"):
            continue
        settle = lines[0]["settle"]
        clean = [mx.read_run(p, settle)[2] for p in mx.stock_runs(folders, name) if logs.is_clean(p)]
        if not clean or not clean[0]:
            continue
        ref = clean[0]
        _, _, ours = mx.read_run(ours_path, settle)
        if not ours:
            continue
        obstacles = [x for x in (mx.obstacle_update(ref, True), mx.obstacle_update(ours, False)) if x is not None]
        end = min(max(r["su"] for r in ref), max(r["su"] for r in ours)) + 1
        if obstacles:
            end = min(end, min(obstacles) - mx.OBSTACLE_MARGIN)
        if end < mx.MIN_UPDATES or not mx.hold_segments(lines, end):
            continue
        win = lambda recs: [r for r in recs if r["su"] < end]
        skip = hitch_updates(win(ref), lines, end)
        stock_h = hold_values(win(ref), lines, end, skip)
        ours_h = hold_values(win(ours), lines, end, skip)
        rounded_h = hold_values(win(rounded_records(ours_path, settle)), lines, end, skip)
        common = sorted(set(stock_h) & set(ours_h) & set(rounded_h))
        if common:
            mean = lambda h: sum(h[k] for k in common) / len(common)
            rows.append((name, mean(stock_h), mean(ours_h), mean(rounded_h)))
    return rows


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ours", type=Path, default=ROOT / ".local" / "matrix" / "ours")
    ap.add_argument("--show", action="store_true")
    ap.add_argument("--part1-only", action="store_true")
    args = ap.parse_args()
    folders = mx.golden_folders([])
    names = sorted(mx.stock_names(folders))
    total, exact, misses = part1(folders, names)
    print(f"part 1: {exact} of {total} updates have place(n+1) equal to the single-precision sum of place(n) and the logged movement ({100.0 * exact / max(total, 1):.2f} percent)")
    for m in misses:
        print("   miss", m)
    if args.part1_only:
        return 0
    rows = part2(folders, names, args.ours, args.show)
    other_causes = [r for r in rows if r[0].startswith(OTHER_CAUSES)]
    rows = [r for r in rows if not r[0].startswith(OTHER_CAUSES)]
    ok_before = sum(1 for _, s, b, a in rows if abs(b - s) <= GATE)
    ok_after = sum(1 for _, s, b, a in rows if abs(a - s) <= GATE)
    print(f"part 2: {len(rows)} scenarios with a steady stretch (and {len(other_causes)} more left out: objects and aiming); within {GATE} tile/s of the stock before the rounding {ok_before}, after {ok_after}")
    ob = sum(1 for _, st, b, a in other_causes if abs(b - st) <= GATE)
    oa = sum(1 for _, st, b, a in other_causes if abs(a - st) <= GATE)
    print(f"        the {len(other_causes)} left-out scenarios (objects, aiming), informational: within the gate before {ob}, after {oa}")
    worst = sorted(rows, key=lambda r: -abs(r[3] - r[1]))
    for name, s, b, a in (worst if args.show else worst[:12]):
        print(f"   {name:34s} stock {s:.4f}  ours {b:.4f} ({b - s:+.4f})  ours rounded {a:.4f} ({a - s:+.4f})")
    failing = [r for r in rows if abs(r[3] - r[1]) > GATE]
    print("RESULT", "PASS" if not failing else f"{len(failing)} scenarios outside the gate")
    return 1 if failing else 0


if __name__ == "__main__":
    sys.exit(main())
