#!/usr/bin/env python3
"""Report of the zfollow3b.lua client run (spec writer, our own code): corner speeds of the s2 trials (speed in the three squares before, round and after the corner of the corridor),
the delay of the turn after a jump of the player in the l1 trials (a straight piece of 12 squares), and the door trials d4 to d6 (unlock event, door health, thumps).
    python3 tests/oracle/motion/zfollow3b_report.py MOD_OUTPUT.jsonl"""
import json
import math
import sys
from collections import defaultdict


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
        elif r.get("kind") == "ev" and r.get("ev") == "unlock":
            events["_unlock"].append(r)
    return rows, events


def track(rs):
    t, out = 0.0, []
    for r in rs:
        t += r["tf"] / 30.0
        z = r["z"][0]
        out.append((t, z["x"], z["y"], z.get("st"), r.get("n")))
    return out


def seg_speed(tr, pred):
    pts = [p for p in tr if pred(p)]
    if len(pts) < 2:
        return None
    d = sum(math.hypot(b[1] - a[1], b[2] - a[2]) for a, b in zip(pts, pts[1:]))
    return d / (pts[-1][0] - pts[0][0]) if pts[-1][0] > pts[0][0] else None


def main():
    rows, events = load(sys.argv[1])
    print("tags:", sorted(rows))
    for tag in sorted(rows):
        tr = track(rows[tag])
        ends = [e for e in events[tag] if e.get("ev") == "trial_end"]
        if tag.startswith("s2_"):
            ox = next((e.get("ox") for e in events[tag]), None)
            x0 = tr[0][1] - 1.5       # the zombie starts at column 1 of the arena: arena origin x = x0 - 1.5 + ... (square centre)
            y0 = tr[0][2] - 2.5
            def rel(p): return p[1] - x0 - 0.5, p[2] - y0 - 0.5
            before = seg_speed(tr, lambda p: 4 <= rel(p)[0] <= 7 and abs(rel(p)[1] - 2) < 0.3)
            around = seg_speed(tr, lambda p: 7 < rel(p)[0] <= 8.2 and rel(p)[1] < 3.2 or (abs(rel(p)[0] - 8) < 0.3 and 2 <= rel(p)[1] <= 4))
            after = seg_speed(tr, lambda p: abs(rel(p)[0] - 8) < 0.3 and 4 < rel(p)[1] <= 7)
            f = lambda v: "-" if v is None else f"{v:.2f}"
            print(f"{tag}: {len(tr)} updates {tr[-1][0]:.1f} s; speed before/around/after the corner {f(before)} {f(around)} {f(after)}")
        elif tag.startswith("l1_"):
            jumps = [e for e in events[tag] if e.get("ev") == "jump"]
            if not jumps:
                print(tag, "no jump event"); continue
            jn = jumps[0]["n"]
            pre = [p for p in tr if p[4] is not None and p[4] < jn][-30:]
            post = [p for p in tr if p[4] is not None and p[4] >= jn]
            if len(pre) < 2 or not post:
                print(tag, "too short"); continue
            h0 = (pre[-1][1] - pre[0][1], pre[-1][2] - pre[0][2])
            turn = None
            for a, b in zip(post, post[1:]):
                v = (b[1] - a[1], b[2] - a[2])
                if math.hypot(*v) > 0.004 and (v[0] * h0[0] + v[1] * h0[1]) < 0:
                    turn = a; break
            walked = pre[-1][2]
            print(f"{tag}: jump at n={jn}; heading before {h0[0]:.2f},{h0[1]:.2f}; turned {'after %.1f s at y=%.1f' % (turn[0] - post[0][0], turn[2]) if turn else 'not within the trial'}; zombie y at the jump {walked:.1f}")
        elif tag.startswith("d4") or tag.startswith("d5") or tag.startswith("d6"):
            w = [e for e in events[tag] if e.get("ev") == "watch"]
            print(f"{tag}: door health first/last {w[0].get('door_health')}/{w[-1].get('door_health')} open {set(e.get('door_open') for e in w)} locked {set(e.get('door_locked') for e in w)} thump {set(e.get('thump') for e in w)}")
    for e in events.get("_unlock", []):
        print("unlock event:", {k: e.get(k) for k in ("before", "after", "open")})


if __name__ == "__main__":
    main()
