#!/usr/bin/env python3
"""Finds map squares that hold a table-like piece (tables, desks, counters, bars, picnic tables, workbenches, benches and stands: a `solidtrans` piece of the furniture
sheets whose name says so) and writes the target list of the `tbl_*` scenarios (`.local/object_collision/targets_tbl.json`, the format of `find_squares.py`).

    python3 tests/oracle/object_collision/table_squares.py [--cells 36:46:32:44] [--per-case-direction 3] [--list]

The case of a square is the neighbour case of the see-through-solid exception (OB2, `find_squares.Finder.case_holds`): `plain`, or the place of the hoppable piece or window.
Each (case, direction) gets up to PER squares, different tiles first, so that every kind of table is walked into from every side in every case. A square may hold other objects that
stop nothing (a lamp, a plant, items); a second solid piece or a wall piece on the crossed edge leaves it out. Same walk as `furniture_squares.py` (lane of LANE squares).
Python 3.11+, standard library only; the map reader is tools/oracle/pzmap.py.
"""
import argparse
import collections
import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap_dump                              # noqa: E402
import find_squares as fs                       # noqa: E402
import furniture_families as ff                 # noqa: E402
import furniture_squares as fq                  # noqa: E402

OUT = ROOT / ".local" / "object_collision" / "targets_tbl.json"
TABLE_WORDS = re.compile(r"table|desk|counter|bar\b|workbench|island|picknic|picnic", re.I)
CASES = ("plain", "south_hop", "east_hop", "own_hop", "own_window", "south_window", "east_window")


def is_table(rec):
    return "solidtrans" in rec["flags"] and "solid" not in rec["flags"] and not rec["high"] and bool(TABLE_WORDS.search(rec["custom"] + " " + rec["group"] + " " + rec["name"]))


def case_of(finder, cell):
    return next((case for case in CASES if finder.case_holds(case, cell)), "mixed")


class TableFinder(fq.FurnitureFinder):
    def candidates_of(self):
        found = []
        for (x, y), tiles in self.squares.items():
            held = [t for t in tiles if t in self.pieces]
            if len(held) != 1 or not self.has_floor(tiles) or not is_table(self.pieces[held[0]]):
                continue
            rec = self.pieces[held[0]]
            for dname, d in fs.DIRS.items():
                final = (x - d[0], y - d[1])
                if not self.own_other_tiles_ok((x, y), held[0], dname) or not self.crossed_edge_free((x, y), dname) or not self.edge_lane_ok(final, dname):
                    continue
                start = (final[0] - d[0] * fs.LANE, final[1] - d[1] * fs.LANE)
                found.append({"kind": "", "tile": held[0], "target": [x, y], "dir": dname, "final": list(final), "reach": [x, y], "start": list(start),
                              "edge": None, "facing": rec["facing"], "rule": rec["rule"], "expect": self.expected_walk((x, y)), "case": case_of(self, (x, y))})
        return found


# Squares kept per (case, direction): the hoppable cases are few and all kept, the plain and window ones are sampled.
CAP = {"plain": 2, "south_window": 3, "east_window": 3}


def choose(found, per, near):
    by_key = collections.defaultdict(list)
    for c in found:
        by_key[(c["case"], c["dir"])].append(dict(c, kind=f"{c['case']}_{c['dir']}"))
    chosen = []
    for key, cands in sorted(by_key.items()):
        cands = sorted(cands, key=lambda c: math.dist(c["target"], near))
        used = set()
        picked = []
        cap = CAP.get(key[0], 1000) if per == 0 else per
        for c in cands:
            if len(picked) < cap and c["tile"] not in used:
                picked.append(c)
                used.add(c["tile"])
        for c in cands:
            if len(picked) < cap and c not in picked:
                picked.append(c)
        chosen += picked
    return chosen


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--cells", default="36:46:32:44")
    ap.add_argument("--near", default="10690,9377")
    ap.add_argument("--lane", type=int, default=2)
    ap.add_argument("--per", type=int, default=3, help="squares per case and direction; 0: all of the hoppable cases, a few of the others (CAP)")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--out", type=Path, default=OUT)
    ap.add_argument("--only-exceptions", action="store_true", help="leave the plain squares out")
    args = ap.parse_args()
    fs.LANE = args.lane
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    items = ff.load_items(sprites)
    pieces = {r["name"]: r for recs in items.values() for r in recs}
    squares = fs.load_squares([int(v) for v in args.cells.split(":")])
    finder = TableFinder(sprites, squares, pieces)
    found = finder.candidates_of()
    squares_by_case = collections.Counter()
    seen = set()
    for c in found:
        if tuple(c["target"]) not in seen:
            seen.add(tuple(c["target"]))
            squares_by_case[c["case"]] += 1
    print("table squares with a clean lane by case:", dict(squares_by_case))
    print("walks by (case, direction):", dict(sorted(collections.Counter((c["case"], c["dir"]) for c in found).items())))
    if args.list:
        return 0
    targets = choose(found, args.per, tuple(float(v) for v in args.near.split(",")))
    if args.only_exceptions:
        targets = [t for t in targets if t["case"] != "plain"]
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps({"lane": fs.LANE, "targets": targets}, indent=1) + "\n")
    print(f"{len(targets)} targets -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
