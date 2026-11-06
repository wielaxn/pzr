"""Daylight flowing into buildings (spec/render/lighting.md Li19): a reference model of the spec writer, not engine code.

A room square that no lamp reaches reads the ground light minus 16 bytes for every orthogonal step on the cheapest path from an outdoor square. A step is allowed
where the sight test of vision.md (walls, open and closed windows, curtains, doors) lets sight pass between the two squares; a diagonal step is never cheaper than two
orthogonal ones. Uses the vision reference model (`tests/oracle/vision/model.py`) for the edge rules.

    python3 tests/oracle/render/flow_light.py RUN SHOT_PREFIX [--doors-pass]
"""
import argparse
import collections
import heapq
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "vision"))
import light_reader as L  # noqa: E402
import model  # noqa: E402

STEP_BYTES = 16
ORTHOGONAL = [(1, 0), (-1, 0), (0, 1), (0, -1)]
OUTSIDE, ROOM, SEEN = 16, 32, 8


def steps_from_outside(grid, doors_pass=False, z=0):
    """Cheapest number of orthogonal steps from any outdoor square to each square (squares the light cannot reach are missing)."""
    dist, queue = {}, []
    for (x, y, sz), s in grid.sq.items():
        if sz == z and s.exists and s.flags & OUTSIDE:
            dist[(x, y)] = 0
            queue.append((0, x, y))
    heapq.heapify(queue)
    while queue:
        d, x, y = heapq.heappop(queue)
        if d > dist[(x, y)]:
            continue
        here = grid.get(x, y, z)
        for dx, dy in ORTHOGONAL:
            there = grid.get(x + dx, y + dy, z)
            if there is None or grid.test_adjacent(here, dx, dy, 0, True, doors_pass) == model.BLOCKED:
                continue
            if d + 1 < dist.get((x + dx, y + dy), 1 << 30):
                dist[(x + dx, y + dy)] = d + 1
                heapq.heappush(queue, (d + 1, x + dx, y + dy))
    return dist


def value_flood(grid_shut, grid_open, ground, curtain_share=1 / 3, z=0):
    """The light value (bytes) of each square: outdoor squares carry the ground; every orthogonal step into a square loses 16 bytes; an edge that only a shut curtain blocks
    lets through `curtain_share` of the light first. `grid_open` is the same listing with every curtain taken as open."""
    value, queue = {}, []
    for (x, y, sz), s in grid_shut.sq.items():
        if sz == z and s.exists and s.flags & OUTSIDE:
            value[(x, y)] = ground
            queue.append((-ground, x, y))
    heapq.heapify(queue)
    while queue:
        neg, x, y = heapq.heappop(queue)
        v = -neg
        if v < value.get((x, y), -1):
            continue
        for dx, dy in ORTHOGONAL:
            a, b = grid_shut.get(x, y, z), grid_shut.get(x + dx, y + dy, z)
            if a is None or b is None:
                continue
            blocked = grid_shut.test_adjacent(a, dx, dy, 0, True, False) == model.BLOCKED
            if blocked:
                if grid_open.test_adjacent(grid_open.get(x, y, z), dx, dy, 0, True, False) == model.BLOCKED:
                    continue
                nv = v * curtain_share
            else:
                nv = v - STEP_BYTES
            if nv > value.get((x + dx, y + dy), 0):
                value[(x + dx, y + dy)] = nv
                heapq.heappush(queue, (-nv, x + dx, y + dy))
    return value


def open_curtains(vis, sprites):
    """The grid of a listing with every curtain open."""
    grid = model.Grid(vis, sprites)
    for s in grid.sq.values():
        for o in s.special:
            if o.kind == "curtain":
                o.open = True
    return grid


def outdoor_ground(sq):
    """The ground light (red byte): the most common value of the seen, could-see outdoor squares that carry no object but the floor."""
    import numpy as np
    mask = ((sq.flags & 4) > 0) & ((sq.flags & 8) > 0) & ((sq.flags & 16) > 0) & sq.read()
    values = np.rint(sq.rgb[mask][:, 0] * 255).astype(int)
    return int(np.bincount(values).argmax())


def compare(run, shot, ground, sprites, doors_pass=False):
    """Counts for the seen room squares of one shot: equal to the model, brighter (another source), darker, not reached by the flood."""
    vis = run.sidecars[shot]["visibility"]
    dist = steps_from_outside(model.Grid(vis, sprites), doors_pass)
    c = collections.Counter()
    unmatched = []
    for x, y, z, f, r, g, b, o in vis["squares"]:
        if not (f & ROOM and f & SEEN):
            continue
        v, d = round(r * 255), dist.get((x, y))
        if d is None:
            c["unreached"] += 1
            unmatched.append((x, y, v, None))
            continue
        p = max(0, ground - STEP_BYTES * d)
        key = "equal" if v == p else "brighter" if v > p else "darker"
        c[key] += 1
        if v != p:
            unmatched.append((x, y, v, p))
    return c, unmatched


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("prefix")
    ap.add_argument("--doors-pass", action="store_true")
    args = ap.parse_args()
    run, sprites = L.open_run(args.run), model.load_sprites()
    total = collections.Counter()
    for shot in sorted(run.sidecars):
        if shot.startswith(args.prefix):
            ground = outdoor_ground(L.squares(run, shot))
            c, bad = compare(run, shot, ground, sprites, args.doors_pass)
            total.update(c)
            print(shot, ground, dict(c), bad[:6])
    print("TOTAL", dict(total))


if __name__ == "__main__":
    main()
