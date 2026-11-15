#!/usr/bin/env python3
"""ASCII view of the stock map's squares (offline, from the install's lotpack files through tools/oracle/pzmap.py), for choosing the places of the
vision-smoothing scenarios: where the ground is open (nothing but ground tiles), and where a building's walls, doors and windows are.

    python3 tools/parity/vision_smooth/map_view.py X0 X1 Y0 Y1 [--level 0]

Legend: '.' ground only (grass, blends, dirt), '#' a wall tile, 'D' a door, 'w' a window, 'f' a fence, 'T' a tree or vegetation, 'o' any other object,
' ' no tile at all. Python 3.11+, standard library only."""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap  # noqa: E402

GROUND = ("blends_", "e_newgrass", "floors_", "vegetation_groundcover", "blends_natural")


def classify(tiles):
    kinds = set()
    for t in tiles:
        if "doors" in t or "garage" in t:
            kinds.add("D")
        elif "windows" in t or "window" in t:
            kinds.add("w")
        elif t.startswith("walls_") and "decoration" not in t:
            kinds.add("#")
        elif t.startswith("fencing"):
            kinds.add("f")
        elif t.startswith(("vegetation_trees", "vegetation_foliage", "jumbo")) or "tree" in t:
            kinds.add("T")
        elif t.startswith(GROUND):
            pass
        else:
            kinds.add("o")
    for k in "DwTf#o":
        if k in kinds:
            return k
    return "."


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("x0", type=int)
    ap.add_argument("x1", type=int)
    ap.add_argument("y0", type=int)
    ap.add_argument("y1", type=int)
    ap.add_argument("--level", type=int, default=0)
    args = ap.parse_args()
    folder = pzmap.MapFolder(pzmap.install_media() / "maps" / "Muldraugh, KY")
    cache = {}

    def chunk(cx, cy):
        key = (cx, cy)
        if key not in cache:
            cellx, celly = cx // pzmap.CELL_SQUARES, cy // pzmap.CELL_SQUARES
            data = folder.pack(cellx, celly)
            if data is None:
                cache[key] = None
            else:
                h = folder.header(cellx, celly)
                lx, ly = (cx % pzmap.CELL_SQUARES) // 8, (cy % pzmap.CELL_SQUARES) // 8
                cache[key] = pzmap.read_chunk(data, h, lx, ly)[0]
        return cache[key]

    print("      " + "".join(str((x // 10) % 10) if x % 10 == 0 else " " for x in range(args.x0, args.x1 + 1)))
    for y in range(args.y0, args.y1 + 1):
        row = []
        for x in range(args.x0, args.x1 + 1):
            sq = chunk(x - x % 8, y - y % 8)
            if sq is None:
                row.append("?")
                continue
            tiles = sq.get((x % 8, y % 8, args.level))
            row.append(" " if not tiles else classify(tiles))
        print(f"{y:5d} " + "".join(row))


if __name__ == "__main__":
    main()
