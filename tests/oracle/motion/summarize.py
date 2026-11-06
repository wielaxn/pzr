#!/usr/bin/env python3
"""Summary of the gait segments of a pzr_motion run: per tag the steady speed (tiles per second: median of the per-update displacement over the
update's own frame time, over the updates in which the character moved, after the first 60), the per-update step, the variables and the
animation names. Writes summary.json beside the output when given --write. Usage: summarize.py OUTFILE [--write DIR] [--prefix P]"""
import json, math, statistics as st, sys

def load(path):
    rows = {}
    for line in open(path):
        if '"row"' not in line:
            continue
        r = json.loads(line)
        rows.setdefault(r["tag"], []).append(r)
    return rows

def segment(rs):
    steps = []
    for a, b in zip(rs, rs[1:]):
        d = math.hypot(b["p"]["x"] - a["p"]["x"], b["p"]["y"] - a["p"]["y"])
        steps.append((d, b["tf"] / 30.0, b))
    return steps

def summarise(tag, rs, warm=60):
    steps = segment(rs)
    if len(steps) < warm + 30:
        return {"tag": tag, "rows": len(rs), "moving": 0}
    big = [x for x in steps if x[0] > 0.004]
    if len(big) < warm + 30:
        return {"tag": tag, "rows": len(rs), "moving": len(big)}
    body = big[warm:]
    hist = {}
    for d, t, _ in body:
        k = round(d / t, 2)
        hist[k] = hist.get(k, 0) + 1
    # the commonest speed (neighbouring 0.01 bins joined): the free-running value; slower stretches (objects in the way) are left out
    ref = max(hist, key=lambda k: hist[k] + hist.get(round(k + 0.01, 2), 0) + hist.get(round(k - 0.01, 2), 0))
    steady = [(d, t, b) for d, t, b in body if abs(d / t - ref) < 0.02 * ref]
    if len(steady) < 10:
        return {"tag": tag, "rows": len(rs), "moving": len(big), "steady": len(steady)}
    sp = [d / t for d, t, _ in steady]
    v = steady[len(steady) // 2][2]["p"]
    return {"tag": tag, "rows": len(rs), "moving": len(big), "steady": len(steady), "speed": st.median(sp), "mean": sum(d for d, _, _ in steady) / sum(t for _, t, _ in steady),
            "min": min(sp), "max": max(sp), "step": st.median(d for d, _, _ in steady), "vars": v["vars"], "anim": sorted({b["p"]["an"] for _, _, b in steady}),
            "state": sorted({b["p"]["st"] for _, _, b in steady}), "end_start": rs[0]["p"]["end_"], "end_stop": rs[-1]["p"]["end_"],
            "dir": sorted({b["p"]["dir"] for _, _, b in steady}), "flags": {k: x for k, x in v["flags"].items() if x}, "tf_med": st.median(r["tf"] for r in rs),
            "zombies_max": max(r.get("nz", 0) for r in rs)}

if __name__ == "__main__":
    rows = load(sys.argv[1])
    prefix = sys.argv[sys.argv.index("--prefix") + 1] if "--prefix" in sys.argv else ""
    out = {t: summarise(t, rs) for t, rs in rows.items() if t.startswith(prefix)}
    for t, s in out.items():
        if "speed" in s:
            print(f"{t:34s} {s['speed']:.4f} t/s step {s['step']:.5f} n {s['steady']:4d} vars W{s['vars'].get('WalkSpeed')} R{s['vars'].get('RunSpeed')} {','.join(s['anim'])} {','.join(s['dir'])} z{s['zombies_max']}")
        else:
            print(f"{t:34s} no steady motion ({s})")
    if "--write" in sys.argv:
        d = sys.argv[sys.argv.index("--write") + 1]
        open(d, "w").write(json.dumps(out, indent=1))
