#!/usr/bin/env python3
"""Checks of the cutout audit (spec/render/cutout-audit.md): the stock's listings of the scenes `r_co_*` (tools/oracle/screen_scenes/make_cutout_audit_scenes.py).

    python3 tests/oracle/cutout/check_cutout.py roof  RUN [--ours DIR]   cut flags and roof piece alphas of the roof scenes (CO-W9, CO-L5)
    python3 tests/oracle/cutout/check_cutout.py peek  RUN               the flags of the doorway scenes against the strip rule of CO-W8
    python3 tests/oracle/cutout/check_cutout.py bed   RUN               the per-frame alpha of the bed squares: steps up and down (CO-F1, CO-O7)
    python3 tests/oracle/cutout/check_cutout.py night RUN               the targets of the windows of the cut walls at night against the formula (CO-O2)

RUN is a golden screenshot run under .local/golden/screens. With --ours DIR the flags of our frames (`<scene>.squares.json`, key `cuts`) are compared square by
square with the stock's. The stock's rows are `visibility.cuts` ([x, y, z, cutflag, ...]) and `visibility.squares` ([x, y, z, flags, r, g, b, objects]).
"""
import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"


def sidecar(run, scene):
    return json.loads((GOLDEN / run / f"{scene}.json").read_text())


def stock_flags(side):
    return {(r[0], r[1], r[2]): r[3] for r in side["visibility"]["cuts"] if r[3]}


def our_flags(ours, scene):
    mine = json.loads((Path(ours) / f"{scene}.squares.json").read_text())
    return {(r[0], r[1], r[2]): r[3] for r in mine["cuts"] if r[3]}


def objects_of(side):
    out = {}
    for row in side["visibility"]["squares"]:
        for text in row[7].split("|") if row[7] else []:
            name, alpha, target = (text.split("#")[0].split(":") + ["1", "1"])[:3]
            out.setdefault((row[0], row[1], row[2]), []).append((name, float(alpha), float(target)))
    return out


def roof(run, ours):
    for scene in sorted(p.stem for p in (GOLDEN / run).glob("r_co_roof_*.json")):
        side = sidecar(run, scene)
        flags = stock_flags(side)
        print(f"{scene}: stock flagged squares {len(flags)}; by level {sorted({k[2] for k in flags})}")
        level_one = sorted(k for k in flags if k[2] == 1)
        print("  level 1:", ", ".join(f"({x},{y}):{flags[(x, y, z)]}" for x, y, z in level_one[:40]))
        pieces = [(k, n, a, t) for k, objs in objects_of(side).items() for n, a, t in objs if n.startswith("roofs_") and k[2] == 1]
        faded = [p for p in pieces if p[3] < 1]
        print(f"  roof pieces on level 1: {len(pieces)}, with a target below 1: {len(faded)}; alphas {sorted({p[2] for p in faded})[:6]} targets {sorted({p[3] for p in faded})[:6]}")
        if ours:
            mine = our_flags(ours, scene)
            only_stock = sorted(set(flags) - set(mine))
            only_ours = sorted(set(mine) - set(flags))
            print(f"  ours: {len(mine)} flagged; not in ours {len(only_stock)} {only_stock[:12]}; not in stock {len(only_ours)} {only_ours[:12]}")


def strip_prediction(px, py, level, facing):
    """CO-W8 (source only): the squares of the strip for a player at (px, py): north walls on rows y - 1 and y at x in [floor(px), floor(px) + 1]; west walls mirrored."""
    fx, fy = math.floor(px), math.floor(py)
    north = {(x, y) for x in (fx, fx + 1) for y in (fy - 1, fy)}
    west = {(x, y) for y in (fy, fy + 1) for x in (fx - 1, fx)}
    return north, west


def peek(run):
    for scene in sorted(p.stem for p in (GOLDEN / run).glob("r_co_peek_*.json")):
        side = sidecar(run, scene)
        flags = stock_flags(side)
        player = side["visibility"]["characters"][0]
        px, py = player[1], player[2]
        north, west = strip_prediction(px, py, 0, scene[-1].upper())
        near = {k: v for k, v in flags.items() if abs(k[0] - px) <= 3 and abs(k[1] - py) <= 3}
        print(f"{scene}: player ({px}, {py}); flagged squares {len(flags)}; within 3 squares of the player {len(near)}: {sorted(near.items())[:16]}")
        hits_n = sorted(k for k, v in flags.items() if (k[0], k[1]) in north and v & 1)
        hits_w = sorted(k for k, v in flags.items() if (k[0], k[1]) in west and v & 2)
        print(f"  strip squares predicted north {sorted(north)} west {sorted(west)}; flagged: north {hits_n} west {hits_w}")


def bed(run):
    lines = [json.loads(l) for l in (GOLDEN / run / "mod_output.jsonl").read_text().splitlines() if '"kind": "fade"' in l]
    if not lines:
        print("no fade lines")
        return
    series = {}
    for line in lines:
        for x, y, z, i, name, alpha, target in line["objs"]:
            series.setdefault((x, y, z, name), []).append((line["frame"], alpha, target))
    for key, rows in sorted(series.items()):
        if name_is_flat(key[3]):
            continue
        alphas = [a for _, a, _ in rows]
        if max(alphas) == min(alphas) and rows[0][2] == rows[-1][2]:
            continue
        steps = sorted({round(b - a, 4) for a, b in zip(alphas, alphas[1:]) if b != a})
        print(f"{key}: {len(rows)} frames, alpha {alphas[0]} to {alphas[-1]}, targets {sorted({t for _, _, t in rows})}, distinct steps {steps[:10]}")


def name_is_flat(name):
    return name.startswith(("floors_", "blends_", "walls_"))


def night(run):
    side = sidecar(run, "r_co_night_a1")
    flags = stock_flags(side)
    px, py = side["visibility"]["characters"][0][1:3]
    for key, objs in sorted(objects_of(side).items()):
        for name, alpha, target in objs:
            if name.startswith("fixtures_windows") and flags.get((key[0], key[1], key[2]), 0):
                d2 = (key[0] + 0.5 - px) ** 2 + (key[1] + 0.5 - py) ** 2
                formula = max(0.1, 0.1 + 0.65 * (1 - min(d2, 25) / 25))
                print(f"{key} {name}: alpha {alpha} target {target}, noon formula {formula:.3f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("check", choices=["roof", "peek", "bed", "night"])
    ap.add_argument("run")
    ap.add_argument("--ours")
    args = ap.parse_args()
    {"roof": lambda: roof(args.run, args.ours), "peek": lambda: peek(args.run), "bed": lambda: bed(args.run), "night": lambda: night(args.run)}[args.check]()


if __name__ == "__main__":
    sys.exit(main())
