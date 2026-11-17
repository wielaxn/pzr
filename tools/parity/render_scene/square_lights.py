#!/usr/bin/env python3
"""The light of every square of our pictures against the stock's listed squares.

    python3 tools/parity/render_scene/square_lights.py OURS_DIR GOLDEN_RUN [SHOT_PREFIX] [--vertices] [-v] [--limit 6]

OURS_DIR holds what `vanilla_offscreen --classes` wrote: `<shot>.lights.json` (`[x, y, level, red, green, blue]` per square of the light grid) and
`<shot>.vertices.json` (`[x, y, level, [4 floor vertex colours], [4 upper vertex colours]]`). GOLDEN_RUN is a folder of `.local/golden/screens`
whose sidecars list the squares (`visibility.squares`: colour as fractions of 1, and the eight vertex colours packed as alpha, blue, green, red).
A square counts as differing when a channel is more than `--limit` (default 6) of 255 off; a shot the golden run lacks is skipped, and so is a
square the stock lists with a colour below 0 or does not list.

Prints per shot (with `-v`) and in total how many squares (or, with `--vertices`, squares whose four floor or four upper vertex colours) differ.
Standard library only.
"""
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"


def unpack(packed):
    packed &= 0xFFFFFFFF
    return (packed & 255, (packed >> 8) & 255, (packed >> 16) & 255)


def stock_squares(run, shot):
    path = GOLDEN / run / f"{shot}.json"
    if not path.exists():
        return None
    return ((json.loads(path.read_text()).get("visibility") or {}).get("squares")) or None


def colour_differs(stock, ours, limit):
    return max(abs(a - b) for a, b in zip(stock, ours)) > limit


def square_row(ours_dir, shot, squares, limit):
    path = ours_dir / f"{shot}.lights.json"
    if not path.exists():
        return None
    ours = {(x, y, z): (r, g, b) for x, y, z, r, g, b in json.loads(path.read_text())}
    count = bad = 0
    for row in squares:
        x, y, z, _, r, g, b = row[:7]
        mine = ours.get((x, y, z))
        if mine is None or r < 0:
            continue
        count += 1
        bad += colour_differs((round(r * 255), round(g * 255), round(b * 255)), mine, limit)
    return count, bad


def vertex_row(ours_dir, shot, squares, limit):
    path = ours_dir / f"{shot}.vertices.json"
    if not path.exists():
        return None
    ours = {(x, y, z): (floor, upper) for x, y, z, floor, upper in json.loads(path.read_text())}
    count = bad_floor = bad_upper = 0
    for row in squares:
        if len(row) < 9 or (row[0], row[1], row[2]) not in ours:
            continue
        floor, upper = ours[(row[0], row[1], row[2])]
        stock = [unpack(p) for p in row[8]]
        count += 1
        bad_floor += any(colour_differs(stock[i], floor[i], limit) for i in range(4))
        bad_upper += any(colour_differs(stock[4 + i], upper[i], limit) for i in range(4))
    return count, bad_floor, bad_upper


def main(argv):
    flags = [a for a in argv if a.startswith("-")]
    values = [a for a in argv if not a.startswith("-")]
    limit = int(argv[argv.index("--limit") + 1]) if "--limit" in argv else 6
    if "--limit" in argv:
        values.remove(str(limit))
    if len(values) < 2:
        print(__doc__)
        return 2
    ours_dir, run = Path(values[0]), values[1]
    prefix = values[2] if len(values) > 2 else ""
    vertices = "--vertices" in flags
    totals = [0, 0, 0]
    shots = 0
    for name in sorted(os.listdir(ours_dir)):
        suffix = ".vertices.json" if vertices else ".lights.json"
        if not name.endswith(suffix) or not name.startswith(prefix):
            continue
        shot = name[: -len(suffix)]
        squares = stock_squares(run, shot)
        if squares is None:
            continue
        row = (vertex_row if vertices else square_row)(ours_dir, shot, squares, limit)
        if row is None:
            continue
        shots += 1
        for i, value in enumerate(row):
            totals[i] += value
        if "-v" in flags:
            print(f"{shot:40} squares {row[0]:5}  differing {row[1:]}")
    kind = "floor and upper vertices" if vertices else "squares"
    print(f"TOTAL {run}: {shots} shots, {totals[0]} {kind} listed, differing {totals[1:] if vertices else totals[1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
