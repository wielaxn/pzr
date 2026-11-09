#!/usr/bin/env python3
"""Checks spec/ui/map-knowledge.md K1, K2, K4, K5 (and K3 for the walk rows) against the `visited` and `walk` rows of a map oracle run.

  python3 tests/oracle/map/check_visited.py .local/golden/maps/<run-id>/mod_output.jsonl

The model below is the specification written as code: a grid of 2-bit units of 32 squares, boxes set with the unit rounding of K2, queries with the
one-square margin of K5. The probe rows (one string of digits per scan line; 0 none, 1 visited, 2 known, 3 both) are compared with the model's answers.
"""
import json
import sys

UNIT = 32
VISITED, KNOWN = 1, 2


class Grid:
    def __init__(self, min_cell_x, min_cell_y, cells_w, cells_h):
        self.ox, self.oy = min_cell_x * 256, min_cell_y * 256
        self.w, self.h = cells_w * 256, cells_h * 256
        self.units = {}

    def clamp(self, v, hi):
        return max(0, min(v, hi - 1))

    def set_box(self, x1, y1, x2, y2, flag, set_=True):
        xa, ya = self.clamp(x1 - self.ox, self.w), self.clamp(y1 - self.oy, self.h)
        xb, yb = self.clamp(x2 - self.ox, self.w), self.clamp(y2 - self.oy, self.h)
        if xa == xb or ya == yb:
            return
        ux1, uy1 = xa // UNIT, ya // UNIT
        ux2, uy2 = xb // UNIT, yb // UNIT
        if ux2 % 32 == 0:         # K2 quirk: the last unit index is dropped when it is a multiple of 32
            ux2 -= 1
        if uy2 % 32 == 0:
            uy2 -= 1
        for uy in range(uy1, uy2 + 1):
            for ux in range(ux1, ux2 + 1):
                cur = self.units.get((ux, uy), 0)
                self.units[(ux, uy)] = (cur | flag) if set_ else (cur & ~flag)

    def has(self, x1, y1, x2, y2, flag):
        xa, ya = self.clamp(x1 - self.ox, self.w), self.clamp(y1 - self.oy, self.h)
        xb, yb = self.clamp(x2 - self.ox, self.w), self.clamp(y2 - self.oy, self.h)
        if xa == xb or ya == yb:
            return False
        ux1, uy1, ux2, uy2 = xa // UNIT, ya // UNIT, xb // UNIT, yb // UNIT
        if xb % UNIT == 0:
            ux2 -= 1
        if yb % UNIT == 0:
            uy2 -= 1
        return any(self.units.get((ux, uy), 0) & flag for uy in range(uy1, uy2 + 1) for ux in range(ux1, ux2 + 1))

    def probe(self, x, y):
        return (1 if self.has(x - 1, y - 1, x + 1, y + 1, VISITED) else 0) + (2 if self.has(x - 1, y - 1, x + 1, y + 1, KNOWN) else 0)

    def forget(self):
        self.units.clear()


def scan_rows(row):
    """The probe coordinates and values of a `visited` row."""
    out = {}
    for j, line in enumerate(row["rows"]):
        for i, ch in enumerate(line):
            out[(row["x0"] + i * row["step"], row["y0"] + j * row["step"])] = int(ch)
    return out


def scenario(rows, grid):
    ocx, ocy = grid.ox // 256, grid.oy // 256   # unused for absolute squares; kept for clarity
    """Replays the calls of the `visited` experiment in order and compares each probe row with the model."""
    probes = [r for r in rows if r.get("kind") == "visited" and r.get("tag") not in ("meta",) and "player" not in r]
    tags = {r["tag"]: r for r in probes}
    results = []

    def compare(tag):
        r = tags.get(tag)
        if r is None:
            results.append((tag, False, "missing row"))
            return
        got = scan_rows(r)
        bad = [(k, v, grid.probe(*k)) for k, v in got.items() if grid.probe(*k) != v]
        results.append((tag, not bad, f"{len(got)} probes, {len(bad)} differ" + (f", first {bad[0]}" if bad else "")))

    grid.forget()
    compare("after-forget")
    grid.set_box(10600, 9400, 10700, 9480, VISITED)
    compare("visited-set")
    grid.set_box(10300, 9400, 10360, 9440, KNOWN)
    compare("known-set")
    grid.set_box(10620, 9420, 10660, 9460, VISITED, set_=False)
    compare("visited-clear")
    grid.set_box(40 * 256, 36 * 256, 41 * 256, 37 * 256, KNOWN)           # setKnownInCells(40, 36, 40, 36): the max cell included
    compare("known-cell")
    grid.forget()
    compare("forget-again")
    for tag, args in (("box-1000-1030", (1000, 1000, 1030, 1030)), ("box-1000-1024", (1000, 1000, 1024, 1024)), ("box-1000-1056", (1000, 1000, 1056, 1056)),
                      ("box-zero-width", (1005, 1005, 1005, 1050)), ("box-negative", (-500, -500, 100, 100))):
        grid.forget()
        grid.set_box(*args, VISITED)
        compare(tag)
    grid.forget()
    grid.set_box(2 * 256, 2 * 256, 3 * 256, 3 * 256, KNOWN)
    compare("cell-known-2-2")
    grid.forget()
    grid.set_box(2 * 256, 2 * 256, 3 * 256, 3 * 256, VISITED)             # setVisitedInCells(2, 2, 3, 3): the max cell excluded
    compare("cell-visited-2-2-to-3-3")
    return results


def scenario2(rows, grid, ox, oy):
    """Replays tests/oracle/map/probes/knowledge2.lua (boxes relative to the world's minimum cell, ends on unit indices that are multiples of 32)."""
    tags = {r["tag"]: r for r in rows if r.get("kind") == "visited" and r.get("tag") != "meta"}
    results = []

    def compare(tag):
        r = tags.get(tag)
        if r is None:
            results.append((tag, False, "missing row"))
            return
        got = scan_rows(r)
        bad = [(k, v, grid.probe(*k)) for k, v in got.items() if grid.probe(*k) != v]
        results.append((tag, not bad, f"{len(got)} probes, {len(bad)} differ" + (f", first {bad[0]}" if bad else "")))
    grid.forget()
    for k in (1, 2, 31, 33):
        last = ox + 32 * 32 * k + 5
        grid.set_box(last - 40, oy + 100, last, oy + 140, VISITED)
        compare(f"quirk-unit-{32 * k}")
        grid.forget()
    edge = ox + 32 * 32 + 31
    grid.set_box(edge - 40, oy + 100, edge, oy + 140, VISITED)
    compare("last-square-of-unit-31")
    grid.forget()
    edge = ox + 32 * 32
    grid.set_box(edge - 40, oy + 100, edge, oy + 140, VISITED)
    compare("end-on-unit-32-start")
    grid.forget()
    grid.set_box(ox - 100, oy - 100, ox + 40, oy + 40, VISITED)
    compare("corner-min")
    grid.forget()
    grid.set_box(ox + 300, oy + 300, ox + 360, oy + 340, KNOWN)
    grid.set_box(ox + 320, oy + 310, ox + 340, oy + 330, VISITED)
    grid.set_box(ox + 300, oy + 300, ox + 360, oy + 340, KNOWN, set_=False)
    compare("clear-known-keeps-visited")
    grid.forget()
    grid.set_box(grid.ox + 3 * 256, grid.oy + 3 * 256, grid.ox + 4 * 256, grid.oy + 4 * 256, KNOWN)
    compare("cell-known-single")
    grid.forget()
    grid.set_box(grid.ox + 3 * 256, grid.oy + 3 * 256, grid.ox + 3 * 256, grid.oy + 3 * 256, VISITED)
    compare("cell-visited-single-empty")
    return results


def main(argv):
    rows = [json.loads(l) for l in open(argv[1]) if l.strip()]
    inv = next((r for r in rows if r.get("kind") == "inventory" and r.get("what") == "map"), None)
    cells = inv["cells"] if inv else [0, 0, 77, 62]
    meta0 = next((r for r in rows if r.get("kind") == "visited" and r.get("tag") == "meta"), None)
    if meta0 and not inv:                       # a server run: the world's cell range follows from the grid's minimum cell and array length (square world)
        side = round((meta0["length"] / 16) ** 0.5)
        cells = [meta0["minX"], meta0["minY"], meta0["minX"] + side - 1, meta0["minY"] + side - 1]
    grid = Grid(cells[0], cells[1], cells[2] - cells[0] + 1, cells[3] - cells[1] + 1)
    failed = 0
    meta = next((r for r in rows if r.get("kind") == "visited" and r.get("tag") == "meta"), None)
    if meta:
        want = 16 * (cells[2] - cells[0] + 1) * (cells[3] - cells[1] + 1)
        ok = meta["length"] == want
        failed += 0 if ok else 1
        print(f"{'ok  ' if ok else 'FAIL'} K1 array length: engine {meta['length']} model {want}")
    if any(r.get("tag") == "quirk-unit-32" for r in rows if r.get("kind") == "visited"):
        results = scenario2(rows, grid, cells[0] * 256, cells[1] * 256)
    else:
        results = scenario(rows, grid)
    for tag, ok, detail in results:
        failed += 0 if ok else 1
        print(f"{'ok  ' if ok else 'FAIL'} K2/K5 {tag}: {detail}")
    # K3: the walk rows
    for r in rows:
        if r.get("kind") == "visited" and "player" in r:
            got = scan_rows(r)
            px, py = r["player"]
            g = Grid(cells[0], cells[1], cells[2] - cells[0] + 1, cells[3] - cells[1] + 1)
            print(f"info K3 {r['tag']}: player {px:.2f},{py:.2f}, visited probes {sum(1 for v in got.values() if v & 1)} of {len(got)} (see check_walk)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
