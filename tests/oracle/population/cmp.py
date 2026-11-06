#!/usr/bin/env python3
"""Compare two censuses of one run: python3 cmp.py RUNDIR SETA SETB -> counts, matched by id and by position, displacement histogram."""
import json, math, sys, glob
from pathlib import Path
def load(d, name):
    zs = []
    for l in (Path(d) / "lines.jsonl").read_text().splitlines():
        r = json.loads(l)
        if r.get("set") == name and r.get("t") == "z": zs.append(r)
    return zs
def main():
    d = glob.glob(str(Path(__file__).resolve().parents[3] / ".local/golden/zombies" / (sys.argv[1] + "-*")))[-1]
    a, b = load(d, sys.argv[2]), load(d, sys.argv[3])
    print(len(a), len(b))
    rem = list(b); same = 0; moved = []
    for z in a:
        best = min(rem, key=lambda w: math.hypot(w["x"]-z["x"], w["y"]-z["y"]), default=None)
        if best and math.hypot(best["x"]-z["x"], best["y"]-z["y"]) < 0.2: same += 1; rem.remove(best)
        else: moved.append(z)
    print("same position (0.2):", same, " in A not at same place in B:", len(moved), " new in B:", len(rem))
    for z in rem[:10]: print(" new", round(z["x"],1), round(z["y"],1), z["out"], z["hp"])
    for z in moved[:10]: print(" gone", round(z["x"],1), round(z["y"],1), z["out"], z["hp"])
main()
