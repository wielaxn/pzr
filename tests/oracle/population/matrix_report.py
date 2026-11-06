#!/usr/bin/env python3
"""Report of a `prun.py matrix` run: for every arrival census, compare with the last census taken at the same place.
python3 matrix_report.py LABEL   -> lines: tag, hours unseen, count before/after, share at the same position (0.2 tiles), share unchanged outfit, share with the same health,
number of zombies within 1.5 tiles of the edge of the loaded area (arrivals from outside)."""
import glob, json, math, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]

def load(label):
    d = sorted(glob.glob(str(ROOT / ".local/golden/zombies" / (label + "-*"))))[-1]
    sets = {}
    order = []
    for l in open(d + "/lines.jsonl"):
        r = json.loads(l)
        n = r.get("set")
        if n not in sets:
            sets[n] = {"z": [], "chunk": {}}
            order.append(n)
        if r.get("t") == "z":
            sets[n]["z"].append(r)
            sets[n]["bot"] = (r["bx"], r["by"]); sets[n]["ts"] = r["ts"]
        elif r.get("t") == "chunk":
            sets[n]["chunk"][(r["cx"], r["cy"])] = r["int"]
            sets[n].setdefault("bot", (r["bx"], r["by"]))
    ev = [json.loads(l) for l in open(d + "/events.jsonl")]
    ages = {e["tag"]: e["age"]["age"] for e in ev if e["kind"] == "census" and e.get("age")}
    return d, sets, order, ages

def place(bot):
    return round(bot[0] / 50), round(bot[1] / 50)

def edge_count(zs, chunks):
    cx = [k[0] for k in chunks]; cy = [k[1] for k in chunks]
    if not cx: return 0
    x0, x1, y0, y1 = min(cx) * 8, max(cx) * 8 + 8, min(cy) * 8, max(cy) * 8 + 8
    return sum(1 for z in zs if min(abs(z["x"] - x0), abs(z["x"] - x1), abs(z["y"] - y0), abs(z["y"] - y1)) < 1.5)

def main():
    d, sets, order, ages = load(sys.argv[1])
    last = {}
    print(d)
    for n in order:
        s = sets[n]
        zs = s["z"]
        bot = s.get("bot")
        pl = place(bot) if bot else None
        age = ages.get(n)
        line = f"{n:22s} age {age if age is None else round(age,1):>6} n {len(zs):3d} room {sum(1 for z in zs if z['room']):2d} edge {edge_count(zs, s['chunk']):2d}"
        if pl in last:
            pz, pa, pn = last[pl]
            same = []
            rem = list(zs)
            for z in pz:
                best = min(rem, key=lambda w: math.hypot(w["x"] - z["x"], w["y"] - z["y"]), default=None)
                if best and math.hypot(best["x"] - z["x"], best["y"] - z["y"]) < 0.2:
                    same.append((z, best)); rem.remove(best)
            hp_same = sum(1 for z, w in same if abs(z["hp"] - w["hp"]) < 0.002)
            line += f" | vs {pn}: unseen {None if age is None or pa is None else round(age - pa,1)} h, before {len(pz)} same pos {len(same)} same hp {hp_same} new {len(rem)}"
        last[pl] = (zs, age, n)
        print(line)

main()
