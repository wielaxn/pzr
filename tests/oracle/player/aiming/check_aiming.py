#!/usr/bin/env python3
"""Reads the mod output of aiming_grid.lua and prints, per cell, the steady speed (tiles per second), the angle between the move direction and the
facing, the state and the animation variables; then the speed against the angle, by equipment, aim input and gait.

    python3 tests/oracle/player/aiming/check_aiming.py MOD_OUTPUT.jsonl [--cells] [--part PART] [--csv OUT.csv]

Window: the last STEADY updates before the movement keys are released (the start-up of the clips is over by then). The speed is the distance walked in
the window divided by the time it took (the sum of the updates' frame multipliers over 30). The facing is the mean forward direction of the window, the
move direction is the direction of the displacement of the window. Standard library only."""
import json
import math
import sys
from collections import defaultdict

REC = 120
STEADY = 40
MOVE_MIN = 0.05           # tiles per second below which the character counts as not moving


def wrap(a):
    return (a + 180.0) % 360.0 - 180.0


def load(path):
    rows = defaultdict(list)
    cells, keys, xs = {}, {}, defaultdict(dict)
    events = []
    for line in open(path):
        if not line.startswith("{"):
            continue
        try:
            o = json.loads(line)
        except ValueError:
            continue
        k = o.get("kind")
        if k == "row" and o.get("tag", "").startswith("g_"):
            rows[o["tag"]].append(o)
        elif k == "ev":
            ev = o.get("ev")
            if ev == "cell":
                cells[o["tag"]] = o
            elif ev == "keys":
                keys[o["tag"]] = o["n"]
            elif ev == "x":
                xs[o["tag"]][o["n"]] = o
            else:
                events.append(o)
    return rows, cells, keys, xs, events


def analyse(tag, rs, cell, k0, xs):
    if k0 is None:
        return None
    win = [r for r in rs if k0 + REC - STEADY <= r["n"] <= k0 + REC]
    if len(win) < STEADY // 2:
        return None
    first, last = win[0]["p"], win[-1]["p"]
    t = sum(r["tf"] for r in win[1:]) / 30.0
    dx, dy = last["x"] - first["x"], last["y"] - first["y"]
    dist = math.hypot(dx, dy)
    speed = dist / t if t else 0.0
    fx = sum(r["p"].get("fx", 0.0) for r in win) / len(win)
    fy = sum(r["p"].get("fy", 0.0) for r in win) / len(win)
    face = math.degrees(math.atan2(fy, fx))
    mv = cell["move"]
    key_angle = math.degrees(math.atan2(mv[1], mv[0]))
    rel_nominal = abs(wrap(key_angle - face))
    move_angle = math.degrees(math.atan2(dy, dx)) if dist > 1e-6 else None
    rel_measured = abs(wrap(move_angle - face)) if move_angle is not None else None

    def mean(key, sub):
        vals = [r["p"][sub].get(key) for r in win if r["p"].get(sub) and r["p"][sub].get(key) is not None]
        return sum(vals) / len(vals) if vals else None

    states = defaultdict(int)
    for r in win:
        states[r["p"].get("st")] += 1
    anims = defaultdict(int)
    for r in win:
        anims[r["p"].get("an")] += 1
    aiming = sum(1 for r in win if r["p"].get("flags", {}).get("isAiming")) / len(win)
    strafing = [xs[r["n"]].get("strafing") for r in win if r["n"] in xs]
    weapon = [xs[r["n"]].get("weapon") for r in win if r["n"] in xs]
    aimvar = [xs[r["n"]].get("aimvar") for r in win if r["n"] in xs]
    pre = [r for r in rs if r["n"] <= k0]
    aiming_before = sum(1 for r in pre if r["p"].get("flags", {}).get("isAiming")) / len(pre) if pre else 0.0
    return {
        "tag": tag, "part": cell["part"], "equip": cell["equip"], "aim": cell["aim"], "gait": cell["gait"], "mouse": cell["mouse"], "dist": cell["dist"],
        "keys": cell["keys"], "speed": speed, "face": face, "rel_nominal": rel_nominal, "rel_measured": rel_measured,
        "state": max(states, key=states.get), "anim": max(anims, key=anims.get), "aiming": aiming, "aiming_before": aiming_before,
        "strafing": (sum(1 for s in strafing if s) / len(strafing)) if strafing else None,
        "weapon": max(set(weapon), key=weapon.count) if weapon else None,
        "aimvar": (sum(1 for s in aimvar if s) / len(aimvar)) if aimvar else None,
        "walkspeed": mean("WalkSpeed", "vars"), "runspeed": mean("RunSpeed", "vars"), "strafespeed": mean("StrafeSpeed", "vars"),
        "deltax": mean("DeltaX", "vars"), "deltay": mean("DeltaY", "vars"), "moving": sum(1 for r in win if r["p"].get("flags", {}).get("isMoving")) / len(win),
        "running": sum(1 for r in win if r["p"].get("flags", {}).get("isRunning")) / len(win),
        "sprinting": sum(1 for r in win if r["p"].get("flags", {}).get("isSprinting")) / len(win),
        "sneaking": sum(1 for r in win if r["p"].get("flags", {}).get("isSneaking")) / len(win),
        "n_rows": len(win),
    }


def bucket(a):
    return int(round(a / 45.0)) * 45


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 1
    path = args[0]
    want_cells = "--cells" in args
    part = args[args.index("--part") + 1] if "--part" in args else None
    csv_out = args[args.index("--csv") + 1] if "--csv" in args else None
    rows, cells, keys, xs, events = load(path)
    res = []
    for tag, rs in rows.items():
        if tag not in cells:
            continue
        if part and cells[tag]["part"] != part:
            continue
        a = analyse(tag, rs, cells[tag], keys.get(tag), xs[tag])
        if a:
            res.append(a)
    res.sort(key=lambda a: a["tag"])
    print(f"{len(res)} cells analysed of {len(cells)} started; errors: {[e.get('error') for e in events if e.get('ev') == 'cell_error'][:5]}")
    if want_cells:
        for a in res:
            print(f"{a['tag']:44s} speed {a['speed']:6.3f} face {a['face']:7.1f} rel {a['rel_nominal']:6.1f} ({a['rel_measured'] if a['rel_measured'] is None else round(a['rel_measured'],1)}) "
                  f"st {a['state']} an {a['anim']} aim {a['aiming']:.2f} str {a['strafing']} wpn {a['weapon']} ss {a['strafespeed']} ws {a['walkspeed']}")
    groups = defaultdict(lambda: defaultdict(list))
    refused = defaultdict(set)
    for a in res:
        if a["aim"] != "none" and a["aiming"] < 0.5:      # the input was held but the flag stayed off: the pointer was over a window of the interface
            refused[(a["equip"], a["aim"], a["part"])].add((cells[a["tag"]]["mx"], cells[a["tag"]]["my"]))
            continue
        groups[(a["equip"], a["aim"] + ("" if a["aim"] == "none" else "+aiming"), a["gait"])][bucket(a["rel_nominal"])].append(a["speed"])
    for k, v in sorted(refused.items()):
        print(f"input held, aiming flag off: {k} pointers {sorted(v)}")
    print("\nspeed (tiles per second) against the angle between the move direction and the facing: mean [min..max] (cells)")
    print(f"{'equip':8s} {'aim':5s} {'gait':6s} " + " ".join(f"{b:>22d}" for b in (0, 45, 90, 135, 180)))
    for key in sorted(groups):
        g = groups[key]
        cols = []
        for b in (0, 45, 90, 135, 180):
            v = g.get(b, [])
            cols.append(f"{sum(v)/len(v):6.3f} [{min(v):5.3f}..{max(v):5.3f}] ({len(v):2d})" if v else " " * 22)
        print(f"{key[0]:8s} {key[1]:5s} {key[2]:6s} " + " ".join(cols))
    if csv_out:
        with open(csv_out, "w") as f:
            names = list(res[0].keys()) if res else []
            f.write(",".join(names) + "\n")
            for a in res:
                f.write(",".join("" if a[n] is None else str(a[n]) for n in names) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
