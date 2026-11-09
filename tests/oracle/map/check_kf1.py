#!/usr/bin/env python3
"""Checks spec/ui/map-knowledge.md K1 and KF1 against a `map_visited.bin` the stock game wrote (probe tests/oracle/map/probes/knowledge.lua).

  python3 tests/oracle/map/check_kf1.py <path to map_visited.bin> [--all-known]

The probe set: visited [10000..10200] x [9000..9100], known [10400..10600] x [9000..9100], both [10800..11000] x [9000..9100] (squares). The model
computes the expected array with the unit rounding of K2 (including the quirk of the last unit) and compares it byte for byte.
"""
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_visited import Grid, VISITED, KNOWN  # noqa: E402



def pack(grid, CW, CH):
    span = CW * 8 // 4
    out = bytearray(span * CH * 8)
    for (ux, uy), flags in grid.units.items():
        if 0 <= ux < CW * 8 and 0 <= uy < CH * 8:
            out[ux // 4 + uy * span] |= flags << ((ux % 4) * 2)
    return bytes(out)


def main(argv):
    data = Path(argv[1]).read_bytes()
    all_known = "--all-known" in argv
    rel = "--rel" in argv                       # the second probe (knowledge2.lua) places the blocks relative to the minimum cell
    head = struct.unpack(">7i", data[:28])
    world, version, minx, miny, maxx, maxy, upc = head
    CW, CH = maxx - minx + 1, maxy - miny + 1
    ok_head = (world, version, upc) == (251, 2, 8)
    print(f"{'ok  ' if ok_head else 'FAIL'} KF1 header: {head}")
    body = data[28:]
    g = Grid(minx, miny, CW, CH)
    ox, oy = (minx * 256, miny * 256) if rel else (0, 0)
    blocks = [(1000, 1000, 1200, 1100, VISITED), (1400, 1000, 1600, 1100, KNOWN), (1800, 1000, 2000, 1100, KNOWN), (1800, 1000, 2000, 1100, VISITED)] if rel else \
             [(10000, 9000, 10200, 9100, VISITED), (10400, 9000, 10600, 9100, KNOWN), (10800, 9000, 11000, 9100, KNOWN), (10800, 9000, 11000, 9100, VISITED)]
    if all_known:
        g.set_box(minx * 256, miny * 256, (maxx + 1) * 256, (maxy + 1) * 256, KNOWN)
    for x1, y1, x2, y2, f in blocks:
        g.set_box(ox + x1, oy + y1, ox + x2, oy + y2, f)
    want = pack(g, CW, CH)
    same = body == want
    diff = [i for i in range(min(len(body), len(want))) if body[i] != want[i]]
    print(f"{'ok  ' if same else 'FAIL'} K1/KF1 array: {len(body)} bytes (model {len(want)}), {len(diff)} bytes differ" + (f", first at {diff[0]}: {body[diff[0]]} vs {want[diff[0]]}" if diff else ""))
    return 0 if ok_head and same else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
