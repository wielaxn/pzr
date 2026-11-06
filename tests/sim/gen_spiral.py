"""Spiral maze cases for tests/sim/gen_navigation.py (our own code): a corridor of width one winds from the outer ring of a 13 by 13 block to its
middle; one edge between two corridor squares that lie far apart along the corridor holds a test piece. The route is either through the piece
(short) or along the corridor (long); the corridor length at which the choice flips is the piece's cost."""
N = 13


def spiral_cells(n=N):
    cells, x, y, dx, dy = [], 0, 0, 1, 0
    seen = set()
    for _ in range(n * n):
        cells.append((x, y))
        seen.add((x, y))
        nx, ny = x + dx, y + dy
        if not (0 <= nx < n and 0 <= ny < n) or (nx, ny) in seen:
            dx, dy = -dy, dx
            nx, ny = x + dx, y + dy
        x, y = nx, ny
    return cells


def edge_between(a, b):
    (ax, ay), (bx, by) = a, b
    if ay == by:
        return [max(ax, bx), ay, "W"]
    return [ax, max(ay, by), "N"]


def spiral_walls(cells, n=N, leave=()):
    """Every edge between neighbouring squares that are not consecutive on the corridor, plus the outer boundary; `leave` lists edges left out."""
    index = {c: i for i, c in enumerate(cells)}
    walls = []
    for (x, y), i in index.items():
        for dx, dy in ((1, 0), (0, 1)):
            nb = (x + dx, y + dy)
            if nb in index and abs(index[nb] - i) != 1:
                walls.append(edge_between((x, y), nb))
    walls += [[x, 0, "N"] for x in range(n)] + [[x, n, "N"] for x in range(n)] + [[0, y, "W"] for y in range(n)] + [[n, y, "W"] for y in range(n)]
    return [w for w in walls if tuple(w) not in {tuple(e) for e in leave}]


def spiral_pairs(cells):
    """Neighbouring squares across a wall, with their distance along the corridor, shortest first."""
    index = {c: i for i, c in enumerate(cells)}
    out = []
    for (x, y), i in index.items():
        for dx, dy in ((1, 0), (0, 1)):
            nb = (x + dx, y + dy)
            if nb in index and abs(index[nb] - i) > 1:
                out.append((abs(index[nb] - i), (x, y), nb))
    return sorted(out)


def walls_for_path(path, extent=14):
    """A one square wide corridor along the squares of `path` (in order): a wall on every edge between neighbouring squares that are not
    consecutive on the path, and on every edge of a path square that faces a square off the path."""
    index = {c: i for i, c in enumerate(path)}
    walls = set()
    for (x, y) in path:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nb = (x + dx, y + dy)
            if nb in index and abs(index[nb] - index[(x, y)]) == 1:
                continue
            walls.add(tuple(edge_between((x, y), nb)))
    return [list(w) for w in sorted(walls)]


def loop_path(x0, y0, w, h):
    """The squares round a rectangle, starting at the top-left corner and ending just below it."""
    top = [(x0 + i, y0) for i in range(w)]
    right = [(x0 + w - 1, y0 + j) for j in range(1, h)]
    bottom = [(x0 + w - 1 - i, y0 + h - 1) for i in range(1, w)]
    left = [(x0, y0 + h - 1 - j) for j in range(1, h - 1)]
    return top + right + bottom + left
