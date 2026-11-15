#!/usr/bin/env python3
"""Stock against ours, per update from the command of a scenario: what the cone's axis (the look) does on each side.

    python3 tools/parity/vision_smooth/compare.py --stock .local/golden/vision_smooth/<set> [--ours .local/golden/vision_smooth/<set>/ours] [--ours-flags DIR] [--scenarios turn90_aim_r0,...]

Stock: the Lua look vector of each update (what the polygon of the frame uses: vision.md V37 f) and the axis the can-see flags fit (the flags the cut-aways and the
light read: V37 h). Ours: the facing of the position log (the axis our cone takes), the body angle and the twist. Prints, per scenario, the angle turned from the
start at fixed updates after the command and the update each curve reaches 10, 50 and 90 percent of the turn, then for the walks the first update the place moves.
Python 3.11+, numpy."""
import argparse
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import analyse  # noqa: E402
import ours as ours_mod  # noqa: E402
import series  # noqa: E402

AT = (0, 1, 2, 3, 4, 6, 8, 10, 12, 16, 20, 30, 40, 60)


def deg(rad):
    return math.degrees(rad) % 360.0


def turned(angles, base):
    return series.wrap180(np.asarray(angles) - base)


def reach(curve, frac, total, start):
    """First update index >= start where |curve| reaches frac of |total|."""
    for u in range(start, len(curve)):
        if abs(curve[u]) >= frac * abs(total):
            return u
    return None


def flag_axis_series(run, u0, u1):
    out = {}
    for u in range(u0, u1 + 1):
        pts, can = [], []
        for yy in range(run.h):
            for xx in range(run.w):
                if not run.exists[u, yy, xx]:
                    continue
                dx, dy = run.sx[yy, xx] - run.rows[u]["x"], run.sy[yy, xx] - run.rows[u]["y"]
                d = math.hypot(dx, dy)
                if analyse.R_MIN <= d <= analyse.R_MAX:
                    pts.append((dx, dy))
                    can.append(bool(run.can[u, yy, xx]))
        angs = np.array([math.degrees(math.atan2(dy, dx)) % 360.0 for dx, dy in pts])
        can = np.array(can)
        best, cand = None, []
        for a in np.arange(0.0, 360.0, 1.0):
            inside = np.abs((angs - a + 180) % 360 - 180) <= analyse.HALF_DEG
            wrong = int(np.sum(inside != can))
            if best is None or wrong < best:
                best, cand = wrong, [a]
            elif wrong == best:
                cand.append(a)
        out[u] = float(np.median(cand))
    return out


def flag_log_columns(name, flags_dir, cmd, base_index, length):
    """The look and the flags' axis of ours from a flag log (`--flag-log`), per update of the scenario, turned from the look before the command."""
    run = series.load(flags_dir / f"{name}.jsonl")
    look = run.look_deg()
    n = min(run.updates, length)
    axis = flag_axis_series(run, max(cmd - 2, 0), min(cmd + 70, n - 1))
    axis_arr = np.full(n, np.nan)
    for u, a in axis.items():
        axis_arr[u] = a
    base = look[max(cmd - 1, 0)]
    return {"ours look (flag log)": turned(look[:n], base), "ours flags' axis": turned(axis_arr, base)}


def compare_turn(name, stock_dir, ours_dir, flags_dir=None):
    run = series.load(stock_dir / f"{name}.jsonl")
    lines = analyse.script_lines(name)
    settle = lines[0]["settle"]
    trig = analyse.triggers(run)
    cmd = trig["cmd"]
    look = run.look_deg()
    base = look[max(cmd - 1, 0)]
    total_target = None
    ucap = min(cmd + 70, run.updates - 1)
    axis = flag_axis_series(run, max(cmd - 2, 0), ucap)
    axis_arr = np.full(run.updates, np.nan)
    for u, a in axis.items():
        axis_arr[u] = a
    stock_look = turned(look, base)
    stock_flags = turned(axis_arr, base)
    total = float(stock_look[min(cmd + 60, run.updates - 1)])
    ours_path = ours_dir / f"{name}.pos.jsonl"
    print(f"\n== {name}: command at update {cmd}; the stock's look turns {total:.0f} degrees; look first moves at +{(trig.get('look') or 0) - cmd}")
    cols = {"stock look": stock_look, "stock flags' axis": stock_flags}
    if ours_path.exists():
        _, ups = ours_mod.read_log(ours_path)
        by_su = {u["n"] - settle - 1: u for u in ups}
        o_face = np.array([deg(by_su[u]["facing"]) if u in by_su else np.nan for u in range(run.updates)])
        o_body = np.array([deg(by_su[u]["body"]) if u in by_su else np.nan for u in range(run.updates)])
        cols["ours facing"] = turned(o_face, o_face[max(cmd - 1, 0)])
        cols["ours body"] = turned(o_body, o_body[max(cmd - 1, 0)])
    if flags_dir is not None and (flags_dir / f"{name}.jsonl").exists():
        cols.update(flag_log_columns(name, flags_dir, cmd, max(cmd - 1, 0), run.updates))
    print("   updates after the command: " + " ".join(f"{k:>6d}" for k in AT))
    for label, c in cols.items():
        print(f"   {label:18s}      " + " ".join(f"{c[cmd + k]:6.0f}" if cmd + k < len(c) and not np.isnan(c[cmd + k]) else "     -" for k in AT))
    for label, c in cols.items():
        r = [reach(np.nan_to_num(c), f, total, cmd - 2) for f in (0.1, 0.5, 0.9)]
        print(f"   {label:18s} reaches 10/50/90 % at +{[None if v is None else v - cmd for v in r]}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", required=True, type=Path)
    ap.add_argument("--ours", type=Path, default=Path("/nonexistent"), help="the position logs of ours (ours.py log)")
    ap.add_argument("--ours-flags", type=Path, default=None, help="the flag logs of ours (ours.py flags): the look and the flags' axis of our viewer")
    ap.add_argument("--scenarios", default="")
    args = ap.parse_args()
    names = [p.stem for p in sorted(args.stock.glob("turn*.jsonl")) + sorted(args.stock.glob("keyturn*.jsonl"))]
    if args.scenarios:
        names = [n for n in names if n in args.scenarios.split(",")]
    for n in names:
        compare_turn(n, args.stock, args.ours, args.ours_flags)


if __name__ == "__main__":
    main()
