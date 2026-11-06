#!/usr/bin/env python3
"""Fit of the sound pull: for each sound trial, the arrivals (new zombies after the last census of the trial) against the expected number of records
outside the loaded box within D tiles of the sound (stored intensity times the per-chunk chance of the spec rule P2).
python3 soundfit.py LABEL JOB [TRIAL_TAG_PREFIX_LIST]"""
import json, math, sys, an
W = {1: 0.67, 2: 0.47, 3: 0.44}
def weight(v): return W.get(v, 0.45)

def trials(label, job):
    sets, order, ev = an.load(label)
    d = an.folder(label)
    rows = [json.loads(l) for l in open(d / "lines.jsonl")]
    sounds = [e for e in ev if e.get("kind") == "sound" and e.get("job") == job]
    trial_ev = [e for e in ev if e.get("kind") in ("sound_trial", "pull_trial") and e.get("job") == job]
    out = []
    for e in trial_ev:
        if e["kind"] == "sound_trial":
            tag = e["place"] + e["label"]
            if e.get("dx") is None:
                continue
            sx, sy = e["x"] + e["dx"], e["y"] + e["dy"]
            pre = sets.get(f"{job}.{tag}_pre")
            intset = f"{job}.{tag}_int"
        else:
            tag = e["place"] + e["side"]
            sx, sy = e["sx"], e["sy"]
            pre = sets.get(f"{job}.{e['place']}_pre")
            intset = f"{job}.{e['place']}_int"
        ch = [(r["cx"], r["cy"], r["int"]) for r in rows if r.get("set") == intset and r.get("t") == "ichunk"]
        last = None
        for k in (60, 40, 36, 25, 24):
            last = sets.get(f"{job}.{tag}_t{k}")
            if last: break
        if not pre or not last or not ch: continue
        # for the pull job the baseline of later sides is the end census of the previous side
        out.append((tag, sx, sy, pre, last, ch, e))
    return out

def main():
    label, job = sys.argv[1], sys.argv[2]
    Ds = (40, 60, 80, 100, 120, 150, 200, 300)
    print("trial          sound(x,y)       box                       arrivals | expected within D = " + " ".join(f"{D:4d}" for D in Ds))
    for tag, sx, sy, pre, last, ch, e in trials(label, job):
        box = an.box(last)
        if not box: continue
        same, gone, new = an.pair(pre, last)
        x0, x1, y0, y1 = box
        row = []
        for D in Ds:
            tot = 0.0
            for cx, cy, v in ch:
                px, py = cx * 8 + 4, cy * 8 + 4
                if x0 <= px < x1 and y0 <= py < y1:
                    continue
                if math.hypot(px - sx, py - sy) <= D:
                    tot += weight(v)
            row.append(tot)
        print(f"{tag:10s} {sx:8.0f},{sy:8.0f} {str(box):28s} {len(new):4d}     | " + " ".join(f"{v:4.0f}" for v in row))
main()
