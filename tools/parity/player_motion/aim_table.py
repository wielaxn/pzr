#!/usr/bin/env python3
"""The aim grid: steady speed against the angle between the move direction and the facing, from position logs of the stock (or ours).

    python3 tools/parity/player_motion/aim_table.py .local/golden/player_motion/<set> [--ours DIR] [--out table.json]

Per scenario `aim_*` / `noaim_*` (`scripts.py`: the pointer a distance away towards a screen direction, the right button held or not, the keys
of a screen direction at walk or run): the mean speed over the steady part of the hold (updates 40 to the release), the mean facing
(radians, east 0, south a quarter turn) and the angle between the move direction and that facing. Several runs of a scenario are averaged
and their spread shown. Prints one table row per scenario, then a summary by angle and gait."""
import argparse
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import logs                # noqa: E402
import scripts as sc       # noqa: E402

HOLD_SKIP = 40
CLEAN_TF = 0.03        # updates whose time step was not a 60th of a second (a hitch of the real frame time: the stock's movement follows it) are left out
# the world direction (east, south) of each key set: W is screen up, A left, S down, D right
KEY_WORLD = {"W": (-1, -1), "S": (1, 1), "A": (-1, 1), "D": (1, -1)}


def world_move_angle(keys):
    x = sum(KEY_WORLD[k][0] for k in keys if k in KEY_WORLD)
    y = sum(KEY_WORLD[k][1] for k in keys if k in KEY_WORLD)
    return math.atan2(y, x)


def pointer_world_angle(offset):
    dx, dy = offset
    east, south = (dy / 16 + dx / 32) / 2, (dy / 16 - dx / 32) / 2
    return math.atan2(south, east)


def mean_angle(values):
    return math.atan2(sum(math.sin(v) for v in values), sum(math.cos(v) for v in values))


def runs_of(folder, name):
    return sorted(folder.glob(f"{name}.jsonl")) + sorted(folder.glob(f"{name}@*.jsonl"))


def row_of(folder, name, script):
    key_lines = [l for l in script[1:] if "keys" in l]
    keys = key_lines[0]["keys"]
    end = key_lines[1]["u"]
    pointer = next((l["mouse"] for l in script[1:] if "mouse" in l), None)
    speeds, facings = [], []
    for path in runs_of(folder, name):
        records = logs.load(path, script[0]["settle"])[1]
        window = [r for r in records if HOLD_SKIP <= r["su"] < end and (r.get("tf") is None or abs(r["tf"] - 0.5) <= CLEAN_TF)]
        if len(window) < 10:
            continue
        speeds.append(sum(r["speed"] for r in window) / len(window))
        facings.append(mean_angle([r["facing"] for r in window]))
    if not speeds:
        return None
    move = world_move_angle(keys)
    facing = mean_angle(facings)
    between = abs((move - facing + math.pi) % (2 * math.pi) - math.pi)
    wanted = pointer_world_angle(pointer) if pointer else None
    return {"scenario": name, "runs": len(speeds), "speed": sum(speeds) / len(speeds), "spread": max(speeds) - min(speeds), "facing": facing,
            "pointer_angle": wanted, "angle_move_facing_deg": math.degrees(between), "gait": "run" if "R" in keys else "walk"}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("golden", type=Path)
    ap.add_argument("--out", type=Path)
    args = ap.parse_args()
    cat = sc.catalog()
    rows = []
    for name in sc.select("aim,noaim,pan,armed,aimui"):
        row = row_of(args.golden, name, cat[name])
        if row:
            rows.append(row)
    print(f"{'scenario':24} {'runs':>4} {'speed':>7} {'spread':>7} {'facing':>7} {'pointer':>8} {'move-facing deg':>15}")
    for r in rows:
        pa = "-" if r["pointer_angle"] is None else f"{r['pointer_angle']:.3f}"
        print(f"{r['scenario']:24} {r['runs']:>4} {r['speed']:7.3f} {r['spread']:7.3f} {r['facing']:7.3f} {pa:>8} {r['angle_move_facing_deg']:15.1f}")
    print("\nsteady speed (squares a second) by angle between the move direction and the facing:")
    groups = {}
    for r in rows:
        kind = r["scenario"].split("_")[0]
        groups.setdefault((kind, r["gait"], round(r["angle_move_facing_deg"] / 45) * 45), []).append(r["speed"])
    for (kind, gait, angle), speeds in sorted(groups.items()):
        print(f"  {kind:14} {gait:5} {angle:4d} deg: {sum(speeds) / len(speeds):6.3f}  (n {len(speeds)}, range {min(speeds):.3f} to {max(speeds):.3f})")
    if args.out:
        args.out.write_text(json.dumps(rows, indent=1))


if __name__ == "__main__":
    main()
