#!/usr/bin/env python3
"""Finds open ground windows on the stock map (offline): squares of level 0 that hold nothing but ground tiles, in square windows of a given side, so
that the vision-smoothing scenarios can use fresh ground (squares the player has never seen) at every repeat.

    python3 tools/parity/vision_smooth/find_open.py --x 10300 11000 --y 9000 10300 --side 44 [--min-gap 70] [--count 12]

Prints the windows with no object at all, best first, spread at least --min-gap squares apart (Chebyshev). Python 3.11+, standard library only."""
import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import map_view  # noqa: E402,F401  (classification and the chunk reader)
sys.path.insert(0, str(HERE.parents[2] / "tools" / "oracle"))
import pzmap  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--x", nargs=2, type=int, required=True)
    ap.add_argument("--y", nargs=2, type=int, required=True)
    ap.add_argument("--side", type=int, default=44)
    ap.add_argument("--min-gap", type=int, default=70)
    ap.add_argument("--count", type=int, default=12)
    args = ap.parse_args()
    folder = pzmap.MapFolder(pzmap.install_media() / "maps" / "Muldraugh, KY")
    x0, x1 = args.x
    y0, y1 = args.y
    w, h = x1 - x0 + 1, y1 - y0 + 1
    bad = [[0] * w for _ in range(h)]
    cs = pzmap.CELL_SQUARES
    for cy in range(y0 - y0 % 8, y1 + 1, 8):
        for cx in range(x0 - x0 % 8, x1 + 1, 8):
            data = folder.pack(cx // cs, cy // cs)
            if data is None:
                for dy in range(8):
                    for dx in range(8):
                        x, y = cx + dx, cy + dy
                        if x0 <= x <= x1 and y0 <= y <= y1:
                            bad[y - y0][x - x0] = 1
                continue
            hdr = folder.header(cx // cs, cy // cs)
            sq = pzmap.read_chunk(data, hdr, (cx % cs) // 8, (cy % cs) // 8)[0]
            for dy in range(8):
                for dx in range(8):
                    x, y = cx + dx, cy + dy
                    if not (x0 <= x <= x1 and y0 <= y <= y1):
                        continue
                    tiles = sq.get((dx, dy, 0))
                    if tiles is None:
                        bad[y - y0][x - x0] = 1          # no tile: not loaded ground
                    elif map_view.classify(tiles) != ".":
                        bad[y - y0][x - x0] = 1
                    if any(sq.get((dx, dy, z)) for z in (1, 2)):
                        bad[y - y0][x - x0] = 1
    # integral image
    ii = [[0] * (w + 1) for _ in range(h + 1)]
    for y in range(h):
        for x in range(w):
            ii[y + 1][x + 1] = bad[y][x] + ii[y][x + 1] + ii[y + 1][x] - ii[y][x]
    s = args.side
    found = []
    for y in range(0, h - s + 1, 2):
        for x in range(0, w - s + 1, 2):
            if ii[y + s][x + s] - ii[y][x + s] - ii[y + s][x] + ii[y][x] == 0:
                found.append((x0 + x, y0 + y))
    chosen = []
    for fx, fy in found:
        if all(max(abs(fx - cx), abs(fy - cy)) >= args.min_gap for cx, cy in chosen):
            chosen.append((fx, fy))
        if len(chosen) >= args.count:
            break
    print(f"{len(found)} clean windows of {s}x{s}; chosen (corner x, y, centre):")
    for fx, fy in chosen:
        print(f"  {fx} {fy}  centre {fx + s // 2}.5 {fy + s // 2}.5")


if __name__ == "__main__":
    main()
