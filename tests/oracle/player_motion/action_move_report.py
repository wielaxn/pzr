#!/usr/bin/env python3
"""Report of tests/oracle/player_motion/action_move.lua (spec/sim/action-animations.md AA-M1 to AA-M8): per case the speed per update before the action, during it and
after it ended, whether and when the action stopped, the gait flags, the animation state and the animation track names of the action layer.

    python3 tests/oracle/player_motion/action_move_report.py RUN_OR_FILE [--case TAG] [--rows TAG]

RUN_OR_FILE is a `.local/motion/<run>` folder (mod_output.jsonl) or the raw `pzr_motion_out.txt` of a scratch profile. A case is "moving" (the action is queued at update 40
of a steady walk) or "standing" (queued at update 0, the walk starts at update 30). Standard library only.
"""
import argparse
import json
import math
import sys
from pathlib import Path


def load(path):
    path = Path(path)
    if path.is_dir():
        path = path / "mod_output.jsonl"
    rows = []
    for line in path.read_text().splitlines():
        if line.startswith("{"):
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    return rows


def cases(rows):
    out = {}
    for r in rows:
        if r.get("ev") == "u":
            out.setdefault(r["tag"], []).append(r)
    return out


def speeds(rs):
    return [math.hypot(rs[i]["x"] - rs[i - 1]["x"], rs[i]["y"] - rs[i - 1]["y"]) for i in range(1, len(rs))]


def mean(v):
    return sum(v) / len(v) if v else float("nan")


def summarise(tag, rs):
    sp = speeds(rs)
    doing = [r["doing"] for r in rs]
    start = next((i for i, d in enumerate(doing) if d), None)
    stop = None
    if start is not None:
        stop = next((i for i in range(start, len(doing)) if not doing[i]), None)
    moving = tag.endswith("moving")
    pre = sp[20:40] if moving else []
    walk_end = len(sp) - 30            # the walk is released 30 updates before the case ends
    during = sp[(start or 0) + 5:min(stop or walk_end, walk_end)] if start is not None else sp[60:walk_end]
    gaits = {(r["run"], r["spr"]) for r in rs[45:150]}
    states = sorted({r["st"] for r in rs[(start or 0):(stop or len(rs))]})
    perf = sorted({str(r.get("perf")) for r in rs if r.get("perf")})
    ws = sorted({round(r["ws"], 4) for r in rs[45:150]})
    return (f"{tag:30s} act start u{start} stop u{stop} ended_at_window_end={stop is None or stop >= len(rs) - 31}  speed pre {mean(pre):.4f}  during {mean(during):.4f}"
            f" (min {min(during, default=float('nan')):.4f} max {max(during, default=float('nan')):.4f})  run/spr {sorted(gaits)}  WalkSpeed {ws}  states {states}  perf {perf}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--case")
    ap.add_argument("--rows")
    args = ap.parse_args()
    rows = load(args.run)
    cs = cases(rows)
    if args.rows:
        for r in cs[args.rows]:
            print(r["i"], round(r["x"], 4), round(r["y"], 4), r["st"], r["an"], "doing" if r["doing"] else "-", r.get("jd"), r.get("perf"), r["run"], r["spr"], r["mov"], r["ws"])
        return 0
    for tag, rs in cs.items():
        if args.case and args.case not in tag:
            continue
        print(summarise(tag, rs))
    bad = [r for r in rows if r.get("kind") == "error" or (r.get("ev") == "queued" and not r.get("ok"))]
    for b in bad:
        print("PROBLEM", b)
    return 0


if __name__ == "__main__":
    sys.exit(main())
