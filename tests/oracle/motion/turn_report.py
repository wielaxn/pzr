#!/usr/bin/env python3
"""Turn trials (turn.lua): for each tag the animation angle (degrees) at every update after the new direction keys are pressed. Reports the angle swept,
the time from the first change of the angle to within 5 degrees of the facing held at the end of the key press, and the mean and maximum angular rate.
Usage: turn_report.py OUTFILE [prefix]   (golden.py imports `turns` for the golden summary)"""
import json, sys
from collections import defaultdict

HOLD_MARGIN = 3          # updates before the release at which the held facing is read (after the release the character settles to a resting facing)
STAND_HOLD_END, WALK_HOLD_END = 150, 90      # update (after the switch mark) at which the new keys are released
SETTLE_FROM = 55         # standing: the resting facing is reached by this update after the switch; the new keys go down at 60
CLOSE_ENOUGH = 5.0


def wrap(a):
    return (a + 180) % 360 - 180


def load(path, prefix="turn_"):
    rows, switch = defaultdict(list), {}
    for line in open(path):
        if '"row"' in line:
            r = json.loads(line)
            if r["tag"].startswith(prefix):
                rows[r["tag"]].append(r)
        elif '"switch"' in line:
            e = json.loads(line)
            switch[e["tag"]] = e["n"]
    return rows, switch


def one_turn(tag, rs, n_sw):
    hold_end = STAND_HOLD_END if tag.startswith("turn_stand") else WALK_HOLD_END
    target = [r for r in rs if r["n"] - n_sw <= hold_end - HOLD_MARGIN][-1]["p"]["aa"]
    start_idx = next(i for i, r in enumerate(rs) if r["n"] >= n_sw)
    base = rs[start_idx + 1]["p"]["aa"] if tag.startswith("turn_walk") else rs[start_idx]["p"]["aa"]
    series = [(r["n"] - n_sw, r["p"]["aa"], r["tf"] / 30.0) for r in rs[start_idx:]]
    if tag.startswith("turn_stand"):
        series = [s for s in series if s[0] >= SETTLE_FROM]
    prev, t0, rates = series[0][1], None, []
    for k, a, dt in series[1:]:
        d = wrap(a - prev)
        if t0 is None and abs(d) > 0.01:
            t0 = k
        if t0 is not None and abs(wrap(target - a)) > CLOSE_ENOUGH:
            rates.append(abs(d) / dt)
        prev = a
    end_k = next((k for k, a, dt in series if t0 is not None and k > t0 and abs(wrap(target - a)) <= CLOSE_ENOUGH), None)
    total = abs(wrap(target - series[0][1]))
    if t0 is None or end_k is None:
        return None
    seconds = (end_k - t0) / 60.0
    return {"from": series[0][1], "to": target, "angle": total, "start_delay_updates": t0, "updates": end_k - t0, "seconds": seconds,
            "mean_rate": total / seconds if seconds else 0.0, "max_rate": max(rates) if rates else 0.0, "base": base}


def turns(path, prefix="turn_"):
    rows, switch = load(path, prefix)
    out = {}
    for tag, rs in rows.items():
        if tag in switch:
            t = one_turn(tag, rs, switch[tag])
            if t:
                out[tag] = t
    return out


if __name__ == "__main__":
    for tag, t in turns(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "turn_").items():
        print(f"{tag}: from {t['from']:.1f} to {t['to']:.1f} ({t['angle']:.0f} deg), starts {t['start_delay_updates']} updates after the switch mark, "
              f"within {CLOSE_ENOUGH:.0f} deg after {t['updates']} updates = {t['seconds']:.3f} s, mean {t['mean_rate']:.0f} deg/s, max rate {t['max_rate']:.0f} deg/s")
