#!/usr/bin/env python3
"""Rebuilds the stock's `isTurningAround` flag from the logged variables of the circle runs and reports how many rows agree
(spec/render/animation-state.md AS25 to AS28, QUESTIONS anim.state.turnaround.gap.001).

    python3 tests/oracle/anim/check_turnaround_flag.py [--stock .local/golden/player_motion/circle-a --stock .../circle-b]
                                                       [--no-restart-rule] [--show 20]

Inputs per update (all in the stock's per-update log, `debug_vars`): the direction angle (`angle`, degrees, float), the body angle at the end of the
update before (`animangle`), `isTurning` of this update and the logged flag. The rule rebuilt (single precision, the way the game computes it):
  1. the twist the rule sees = the shortest signed difference from the body angle (end of the previous update) to the direction angle now;
  2. wanted = isTurning and (|twist| > 45 when the flag was up, else |twist| > 110);
  3. flag up before and wanted now: the direction angle is compared with the one stored when the flag last rose; more than 90 degrees apart
     (shortest difference, computed in single precision from degrees to radians and back) cancels the flag for this update; otherwise it stays up;
  4. flag down before and wanted: the flag rises and the direction angle is stored.
Also rebuilds `isTurning` (moving player: the same twist above 1 degree) and `isTurning90` (isTurning and, once up, kept; else twist above 65) for the rows
where the player moved in this update and the one before. Reports the agreement over all rows after the first stored direction of a run, the cancel
rows (flag up the update before and wanted now, but the direction is more than 90 degrees from the stored one), the gaps (flag up before, down now, up
after) and the agreement per run quality (hitch-free runs and runs with a frame-time hitch). Exit status 1 when any hitch-free flag row disagrees.
Python 3.11+, numpy-free (single precision through struct)."""
import argparse
import json
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DEFAULT_STOCK = [ROOT / ".local/golden/player_motion/circle-a", ROOT / ".local/golden/player_motion/circle-b"]
START_ABOVE = 110.0
KEEP_ABOVE = 45.0
CANCEL_ABOVE = 90.0


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


PI = f32(math.pi)
TWO_PI = f32(math.pi * 2)
DEG_TO_RAD = f32(math.pi / 180.0)
RAD_TO_DEG = f32(f32(180.0) / PI)


def frac(v):
    return f32(v - f32(math.floor(v)))


def wrap(v, rng):
    if v < 0.0:
        return f32(f32(1.0 - frac(f32(-v / rng))) * rng)
    return f32(frac(f32(v / rng)) * rng)


def wrap_between(v, lo, hi):
    rng = f32(hi - lo)
    return f32(lo + wrap(f32(v - lo), rng))


def closest_degrees(a_deg, b_deg):
    a, b = wrap(f32(DEG_TO_RAD * f32(a_deg)), TWO_PI), wrap(f32(DEG_TO_RAD * f32(b_deg)), TWO_PI)
    return f32(RAD_TO_DEG * wrap_between(f32(b - a), f32(-PI), PI))


def load(path):
    rows, end = [], {}
    for text in Path(path).read_text().splitlines():
        try:
            line = json.loads(text)
        except json.JSONDecodeError:
            continue
        if line.get("kind") == "update":
            rows.append(line)
        elif line.get("kind") == "end":
            end = line
    return rows, end


def read(row):
    d = (row.get("anim") or {}).get("debug_vars") or {}
    return float(d["angle"]), float(d["animangle"]), d["isturning"] == "true", d["isturningaround"] == "true"


def run_rows(path, restart_rule=True):
    """Yield (su, keys, predicted, logged, prev_logged, next_logged, twist, cancelled) for every row after the first stored direction."""
    rows, end = load(path)
    data = [read(r) for r in rows]
    stored = None
    out = []
    flag = None
    for i, r in enumerate(rows):
        direction, _, turning, logged = data[i]
        if i == 0:
            flag = logged
            continue
        body_before = data[i - 1][1]
        twist = closest_degrees(body_before, direction)
        wanted = turning and (abs(twist) > (KEEP_ABOVE if flag else START_ABOVE))
        cancelled = False
        if flag and wanted:
            if stored is not None and restart_rule and abs(closest_degrees(stored, direction)) > CANCEL_ABOVE:
                new, cancelled = False, True
            else:
                new = True
        else:
            new = wanted
        if new and not flag:
            stored = direction
        if stored is not None:
            out.append((r.get("su"), r.get("keys"), new, logged, data[i - 1][3], data[i + 1][3] if i + 1 < len(data) else None, twist, cancelled))
        flag = new if stored is not None else logged       # until a rise is seen the stored direction is unknown: follow the log
    return out, end


def turning_rows(path):
    """(rows, isTurning agree, isTurning90 agree) for the rows of a run where the player moved in this update and the one before."""
    rows, _ = load(path)
    dvs = [(r.get("anim") or {}).get("debug_vars") or {} for r in rows]
    seen = t_ok = n90_ok = 0
    for i in range(1, len(rows)):
        dv, before = dvs[i], dvs[i - 1]
        if dv.get("ismoving") != "true" or before.get("ismoving") != "true":
            continue
        twist = closest_degrees(float(before["animangle"]), float(dv["angle"]))
        turning = dv["isturning"] == "true"
        seen += 1
        t_ok += (abs(twist) > 1.0) == turning
        n90_ok += (turning and (before["isturning90"] == "true" or abs(twist) > 65.0)) == (dv["isturning90"] == "true")
    return seen, t_ok, n90_ok


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--stock", action="append")
    ap.add_argument("--no-restart-rule", action="store_true", help="drop the cancel rule (shows what it explains)")
    ap.add_argument("--show", type=int, default=0, help="print the first N disagreeing rows")
    args = ap.parse_args()
    folders = [Path(p) for p in args.stock] if args.stock else DEFAULT_STOCK
    total = {"clean": [0, 0], "hitch": [0, 0]}
    gaps = {"clean": [0, 0], "hitch": [0, 0]}
    shown = 0
    files = 0
    turn_seen = turn_ok = turn90_ok = 0
    for folder in folders:
        for path in sorted(folder.glob("*.jsonl")):
            out, end = run_rows(path, not args.no_restart_rule)
            kind = "clean" if end.get("hitches", 0) == 0 and end.get("complete", True) else "hitch"
            files += 1
            seen, t_ok, n90_ok = turning_rows(path)
            turn_seen, turn_ok, turn90_ok = turn_seen + seen, turn_ok + t_ok, turn90_ok + n90_ok
            for su, keys, pred, logged, prev, nxt, twist, cancelled in out:
                total[kind][0] += 1
                total[kind][1] += pred == logged
                is_gap = prev and not logged and nxt
                if is_gap or cancelled:
                    gaps[kind][0] += 1
                    gaps[kind][1] += pred == logged
                if pred != logged and shown < args.show:
                    shown += 1
                    print(f"{path.name} su {su} keys {keys}: predicted {pred}, logged {logged}, twist {twist:.2f}")
    print(f"files {files}")
    for kind in ("clean", "hitch"):
        n, ok = total[kind]
        g, gok = gaps[kind]
        print(f"{kind:6} rows {n}: agree {ok} ({100.0 * ok / max(n, 1):.3f} %), disagree {n - ok}; gap or cancel rows {g}: agree {gok}")
    print(f"isTurning rows (moving) {turn_seen}: agree {turn_ok}; isTurning90 agree {turn90_ok}"
          " (the rows that differ are the fence-vault rows of the sprint runs, where the twist is 0 and the flag stays up)")
    return 1 if total["clean"][0] != total["clean"][1] else 0


if __name__ == "__main__":
    sys.exit(main())
