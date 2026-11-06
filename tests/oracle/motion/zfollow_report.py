#!/usr/bin/env python3
"""Report of the zfollow.lua client run (spec writer, our own code): per trial the time to arrive, the state runs of the zombie with their
durations, speeds in one-second windows and the watch events (door and window health, path target).
    python3 tests/oracle/motion/zfollow_report.py MOD_OUTPUT.jsonl [tag-prefix]"""
import json
import math
import statistics as st
import sys
from collections import defaultdict

SECOND_WINDOW = 1.0


def load(path):
    rows, events = defaultdict(list), defaultdict(list)
    for line in open(path):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "row" and r.get("z"):
            rows[r["tag"]].append(r)
        elif r.get("kind") == "ev" and r.get("tag"):
            events[r["tag"]].append(r)
    return rows, events


def trajectory(rs):
    """(time in seconds, x, y, state, record) per update; time from the update multiplier of the game (30 per second)."""
    t, out = 0.0, []
    for r in rs:
        z = r["z"][0]
        t += r["tf"] / 30.0
        out.append((t, z["x"], z["y"], z.get("st"), z))
    return out


def state_runs(tr):
    runs, cur = [], None
    for t, x, y, s, z in tr:
        if cur is None or cur[0] != s:
            if cur:
                runs.append(cur)
            cur = [s, t, t, x, y, x, y]
        cur[2], cur[5], cur[6] = t, x, y
    if cur:
        runs.append(cur)
    return runs


def speeds(tr, state_name="WalkTowardState"):
    out = []
    i = 0
    while i < len(tr):
        j = i
        while j < len(tr) and tr[j][0] - tr[i][0] < SECOND_WINDOW:
            j += 1
        if j >= len(tr):
            break
        window = tr[i:j + 1]
        if all(w[3] == state_name for w in window):
            d = math.hypot(window[-1][1] - window[0][1], window[-1][2] - window[0][2])
            out.append((window[0][0], d / (window[-1][0] - window[0][0]), window[0][1], window[0][2]))
        i = j
    return out


def main():
    path = sys.argv[1]
    prefix = sys.argv[2] if len(sys.argv) > 2 else ""
    rows, events = load(path)
    for tag in sorted(rows):
        if not tag.startswith(prefix):
            continue
        tr = trajectory(rows[tag])
        ends = [e for e in events[tag] if e.get("ev") == "trial_end"]
        print(f"== {tag}: {len(tr)} updates, {tr[-1][0]:.1f} s, trial end {ends[-1] if ends else None}")
        for s, t0, t1, x0, y0, x1, y1 in state_runs(tr):
            if t1 - t0 >= 0.2:
                print(f"   {str(s):28s} {t0:6.2f} to {t1:6.2f} s ({t1 - t0:5.2f} s)  ({x0:.1f},{y0:.1f}) -> ({x1:.1f},{y1:.1f})")
        sp = [v for _, v, _, _ in speeds(tr)]
        if len(sp) >= 3:
            q = st.quantiles(sp, n=4)
            print(f"   walking speed windows n={len(sp)} median {st.median(sp):.3f} q1 {q[0]:.3f} q3 {q[-1]:.3f} min {min(sp):.3f} max {max(sp):.3f}")
        watch = [e for e in events[tag] if e.get("ev") == "watch"]
        if watch:
            keys = [k for k in watch[0] if k not in ("kind", "ev", "tag", "ms", "n", "k")]
            print(f"   watch ({len(watch)} events), first/last: {[{k: w.get(k) for k in keys} for w in (watch[0], watch[-1])]}")


if __name__ == "__main__":
    main()
