#!/usr/bin/env python3
"""The table of the object kinds of `kinds.py` with what the install's tile definitions say about each sprite (from the `tiles_dump` golden):
which sprites carry a collision flag, which carry only placement or vehicle properties, and the verdict the data alone gives under the grid rule of
spec/sim/object-collision.md OB1 to OB3. Prints a markdown table; with `--check-stock RESULT.json` (the output of check_object_collision.py --json)
adds the stock's and our measured verdicts per kind and marks the kinds where the data prediction and the stock disagree.

    python3 tests/oracle/object_collision/kind_table.py [--check-stock .local/golden/player_motion/objcol-a/result.json]
"""
import argparse
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap_dump       # noqa: E402
from kinds import KINDS, KINDS_B  # noqa: E402

VEHICLE_ONLY = ("HitByCar", "StopCar", "PhysicsShape")
PLACEMENT = ("BlocksPlacement",)
EDGE_FLAGS = ("collideN", "collideW")
FILL_FLAGS = ("solid", "solidtrans")
HOP_FLAGS = ("HoppableN", "HoppableW", "TallHoppableN", "TallHoppableW", "CantClimb")


def data_verdict(sprites, edge):
    """block when any sprite of the kind fills its square (solid, solidtrans) or sits on an edge that collides; free when none does; mixed otherwise."""
    marks = [bool(set(FILL_FLAGS) & s.flags) or bool(set(EDGE_FLAGS) & s.flags) for s in sprites]
    if all(marks):
        return "block"
    if not any(marks):
        return "free"
    return "mixed"


def properties_of(sprites):
    counts = collections.Counter()
    for s in sprites:
        for flag in sorted(set(FILL_FLAGS + EDGE_FLAGS + HOP_FLAGS) & s.flags):
            counts[flag] += 1
        for prop in PLACEMENT + VEHICLE_ONLY + ("IsMoveAble", "container", "IsLow", "IsHigh"):
            if prop in s.props:
                counts[prop] += 1
        if s.type not in ("MAX", ""):
            counts["type=" + s.type] += 1
    return counts


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check-stock", type=Path)
    args = ap.parse_args()
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    measured = collections.defaultdict(lambda: collections.defaultdict(list))
    if args.check_stock:
        for row in json.loads(args.check_stock.read_text()):
            measured[row["kind"]]["stock"].append(row["stock"] + ("(" + row["gait"] + ")" if row["gait"] == "run" else ""))
            measured[row["kind"]]["ours"].append(row["ours"] + ("(" + row["gait"] + ")" if row["gait"] == "run" else ""))
    print("| kind | what | tiles (n) | collision tile flags | other properties | data verdict | stock | ours |")
    print("|---|---|---|---|---|---|---|---|")
    for kind, spec in {**KINDS, **KINDS_B}.items():
        what, names, edge = spec[0], spec[1], spec[2]
        if isinstance(names, str):         # a case of the see-through-solid exception: every tile with the flag
            flag = "solidtrans" if names == "SOLIDTRANS" else "solid"
            stock = " ".join(f"{k} {v}" for k, v in sorted(collections.Counter(measured[kind]["stock"]).items())) if kind in measured else ""
            ours = " ".join(f"{k} {v}" for k, v in sorted(collections.Counter(measured[kind]["ours"]).items())) if kind in measured else ""
            verdict = "block" if spec[3] in ("plain",) or flag == "solid" else "free (OB2 exception)"
            print(f"| {kind} | {what} | any | {flag} | none | {verdict} | {stock} | {ours} |")
            continue
        have = [sprites.by_name[n] for n in names if n in sprites.by_name]
        counts = properties_of(have)
        flags = ", ".join(f"{k} {counts[k]}/{len(have)}" for k in FILL_FLAGS + EDGE_FLAGS + HOP_FLAGS if counts[k]) or "none"
        other = ", ".join(f"{k}" for k in PLACEMENT + VEHICLE_ONLY + ("IsMoveAble", "container", "IsLow", "IsHigh") if counts[k]) or "none"
        stock = " ".join(f"{k} {v}" for k, v in sorted(collections.Counter(measured[kind]["stock"]).items())) if kind in measured else ""
        ours = " ".join(f"{k} {v}" for k, v in sorted(collections.Counter(measured[kind]["ours"]).items())) if kind in measured else ""
        print(f"| {kind} | {what} | {len(have)} | {flags} | {other} | {data_verdict(have, edge)} | {stock} | {ours} |")


if __name__ == "__main__":
    main()
