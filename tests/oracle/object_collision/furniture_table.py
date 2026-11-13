#!/usr/bin/env python3
"""The table of the furniture walks (`furn_*`, `furn2_*`, `furn3_*`): per kind, the tiles walked into, what the data rule says (OB1 to OB3, `expect` of the target list),
the stock's verdicts, ours, and the stop distances short of the square's edge.

    python3 tests/oracle/object_collision/check_object_collision.py --stock .local/motion/furn-RUN --ours .local/golden/player_motion/furn-ours \
        --prefix furn_,furn2_,furn3_ --json OUT.json
    python3 tests/oracle/object_collision/furniture_table.py OUT.json [--differences]

Rows are `kind | tiles | data | stock | ours | stop (stock, ours)`. With --differences only the rows where the stock, ours and the data do not all agree are printed.
Python 3.11+, standard library only.
"""
import argparse
import collections
import json
import re
import sys
from pathlib import Path

DATA_TO_VERDICT = {"block": "BLOCK", "free": "PASS", "pass": "PASS"}


def count_text(values):
    return " ".join(f"{k} {v}" for k, v in sorted(collections.Counter(values).items()))


def stops(rows, side):
    values = [r[f"{side}_stop"] for r in rows if r[side] == "BLOCK" and r.get(f"{side}_stop")]
    return f"{min(values):.3f}-{max(values):.3f}" if values else ""


def short_tile(name):
    return re.sub(r"^(location_|appliances_|furniture_)", "", name).replace("_01_", "_")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("result", type=Path)
    ap.add_argument("--differences", action="store_true")
    args = ap.parse_args()
    rows = [r for r in json.loads(args.result.read_text()) if r["stock"] != "NONE"]
    by_kind = collections.defaultdict(list)
    for r in rows:
        by_kind[r["kind"]].append(r)
    print("| kind | tiles | data | stock | ours | stop stock | stop ours |")
    print("|---|---|---|---|---|---|---|")
    shown = 0
    for kind, group in by_kind.items():
        data = count_text(r["expect"] for r in group)
        agree = all(r["stock"] == r["ours"] == DATA_TO_VERDICT[r["expect"]] for r in group)
        if args.differences and agree:
            continue
        tiles = ", ".join(sorted({short_tile(r["tile"]) for r in group}))
        print(f"| {kind} | {tiles} | {data} | {count_text(r['stock'] for r in group)} | {count_text(r['ours'] for r in group)} | {stops(group, 'stock')} | {stops(group, 'ours')} |")
        shown += 1
    print(f"\n{len(by_kind)} kinds, {len(rows)} walks, {shown} rows shown", file=sys.stderr)


if __name__ == "__main__":
    main()
