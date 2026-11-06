"""Shortest legal path in a small arena (spec writer research, our own code). The arena is a set of thin wall segments on square edges and
blocked squares; the model gives the length of the shortest polyline between two points that touches no wall and no blocked square
(a lower bound for a mover with no width). Used by tests/oracle/sim/check_paths.py. Standard library only."""
import heapq
import itertools
import math
import struct


def edge_segment(x, y, side):
    """The segment of a wall on the north ('N') or west ('W') edge of square (x, y)."""
    return ((x, y), (x + 1, y)) if side == "N" else ((x, y), (x, y + 1))


def block_segments(x, y):
    return [((x, y), (x + 1, y)), ((x + 1, y), (x + 1, y + 1)), ((x + 1, y + 1), (x, y + 1)), ((x, y + 1), (x, y))]


def _orient(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])


def _proper_cross(p, q, a, b, eps=1e-9):
    """True when open segment pq crosses open segment ab at a point interior to both."""
    d1, d2 = _orient(p, q, a), _orient(p, q, b)
    d3, d4 = _orient(a, b, p), _orient(a, b, q)
    return d1 * d2 < -eps and d3 * d4 < -eps


def _touch_through(p, q, a, b, eps=1e-9):
    """True when pq passes through the interior of ab collinearly or through its endpoint between two blocking segments is handled by blocks."""
    if abs(_orient(p, q, a)) < eps and abs(_orient(p, q, b)) < eps:
        # collinear: overlapping interior counts as blocked
        def t(r):
            dx, dy = q[0] - p[0], q[1] - p[1]
            return ((r[0] - p[0]) * dx + (r[1] - p[1]) * dy) / (dx * dx + dy * dy)
        lo, hi = sorted((t(a), t(b)))
        return hi > eps and lo < 1 - eps and hi - lo > eps and max(lo, 0) < min(hi, 1) - eps
    return False


def _inside_block(pt, blocks, eps=1e-9):
    return any(bx + eps < pt[0] < bx + 1 - eps and by + eps < pt[1] < by + 1 - eps for bx, by in blocks)


def visible(p, q, segs, blocks):
    if any(_proper_cross(p, q, a, b) for a, b in segs):
        return False
    # a segment through the interior of a blocked square is caught by crossing its sides; check the midpoint for a chord from corner to corner
    mid = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
    return not _inside_block(mid, blocks)


def merge_walls(walls):
    """Edge walls joined end to end on the same line become one segment (a path may not pass through the joint)."""
    horizontal, vertical = {}, {}
    for x, y, side in walls:
        (horizontal.setdefault(y, set()) if side == "N" else vertical.setdefault(x, set())).add(y if False else (x if side == "N" else y))
    segs = []
    for y, xs in horizontal.items():
        run = None
        for x in sorted(xs):
            if run and x == run[1]:
                run[1] = x + 1
            else:
                if run:
                    segs.append(((run[0], y), (run[1], y)))
                run = [x, x + 1]
        if run:
            segs.append(((run[0], y), (run[1], y)))
    for x, ys in vertical.items():
        run = None
        for y in sorted(ys):
            if run and y == run[1]:
                run[1] = y + 1
            else:
                if run:
                    segs.append(((x, run[0]), (x, run[1])))
                run = [y, y + 1]
        if run:
            segs.append(((x, run[0]), (x, run[1])))
    return segs


def shortest(start, goal, walls, blocks, size):
    """Length of the shortest path from start to goal (points in square units); None when no path exists inside the 0..size box."""
    segs = merge_walls(walls)
    for bx, by in blocks:
        segs += block_segments(bx, by)
    pts = [start, goal]
    for a, b in segs:
        pts += [a, b]
    pts = [p for p in dict.fromkeys(pts)]
    dist = {start: 0.0}
    heap = [(0.0, start)]
    done = set()
    while heap:
        d, p = heapq.heappop(heap)
        if p in done:
            continue
        done.add(p)
        if p == goal:
            return d
        for q in pts:
            if q == p or q in done:
                continue
            if not (-0.001 <= q[0] <= size + 0.001 and -0.001 <= q[1] <= size + 0.001):
                continue
            if visible(p, q, segs, blocks):
                nd = d + math.dist(p, q)
                if nd < dist.get(q, 1e18):
                    dist[q] = nd
                    heapq.heappush(heap, (nd, q))
    return None


if __name__ == "__main__":
    # self-test on three arenas whose answers are known by hand
    assert abs(shortest((0.5, 0.5), (5.5, 0.5), [], [], 10) - 5.0) < 1e-9
    wall = [(3, y, "W") for y in range(1, 6)]       # a wall on the west edge of column 3, rows 1..5 (y from 1 to 6)
    got = shortest((1.5, 3.5), (4.5, 3.5), wall, [], 10)
    want = 2 * math.dist((1.5, 3.5), (3, 1))
    assert abs(got - want) < 1e-9, (got, want)
    box = [(4, 4)]
    got = shortest((3.5, 4.5), (5.5, 4.5), [], box, 10)
    want = math.dist((3.5, 4.5), (4, 4)) + 1 + math.dist((5, 4), (5.5, 4.5))
    assert abs(got - want) < 1e-9, (got, want)
    print("model_paths self-test ok")


def octile(start_sq, goal_sq, walls, blocks, size):
    """Shortest 8-neighbour path between square centres (spec writer model): a step to a neighbour square is refused when an edge wall or a
    blocked square is in the way; a diagonal step is refused when an edge wall lies on either two-step way round (no cutting across a wall tip); blocked squares beside a diagonal step do not refuse it.
    Returns the length (1 per straight step, sqrt 2 per diagonal step) or None."""
    wall_set = {(x, y, s) for x, y, s in walls}
    block_set = set(blocks)

    def edge_blocked(x, y, dx, dy):
        # moving from (x, y) to (x + dx, y + dy), one orthogonal step
        if dx == 1:
            return (x + 1, y, "W") in wall_set
        if dx == -1:
            return (x, y, "W") in wall_set
        if dy == 1:
            return (x, y + 1, "N") in wall_set
        return (x, y, "N") in wall_set

    def can_step(x, y, dx, dy):
        nx, ny = x + dx, y + dy
        if not (0 <= nx < size and 0 <= ny < size) or (nx, ny) in block_set:
            return False
        if dx == 0 or dy == 0:
            return not edge_blocked(x, y, dx, dy)
        # a diagonal step looks only at the edge walls round the two squares beside it, not at blocked squares
        return not (edge_blocked(x, y, dx, 0) or edge_blocked(x + dx, y, 0, dy) or edge_blocked(x, y, 0, dy) or edge_blocked(x, y + dy, dx, 0))

    dist = {start_sq: 0.0}
    heap = [(0.0, start_sq)]
    while heap:
        d, (x, y) = heapq.heappop(heap)
        if (x, y) == goal_sq:
            return d
        if d > dist.get((x, y), 1e18):
            continue
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if (dx or dy) and can_step(x, y, dx, dy):
                    nd = d + (math.sqrt(2) if dx and dy else 1.0)
                    if nd < dist.get((x + dx, y + dy), 1e18):
                        dist[(x + dx, y + dy)] = nd
                        heapq.heappush(heap, (nd, (x + dx, y + dy)))
    return None


# ---------------------------------------------------------------------------------------------------------------------------------
# Models fitted to the oracle's route corner points (navigation spec rules N7 onward).

OUTSIDE = 1               # squares beyond the arena that the models may use (the world goes on outside the built block)
BODY_HALF_WIDTH = 0.3     # half width of the swept box a straight run must clear: measured to lie in (0.28, 0.30]


def _cheb_gap_point_rect(px, py, rect):
    x0, y0, x1, y1 = rect
    return max(x0 - px, 0.0, px - x1), max(y0 - py, 0.0, py - y1)


def run_is_clear(a, b, walls, solids, half=BODY_HALF_WIDTH, eps=1e-9):
    """A straight run between two points is clear when a box of the given half width swept along it overlaps no solid square and
    comes no closer than the half width to any edge wall (touching at exactly the half width is allowed)."""
    for sx, sy in solids:
        if _seg_hits_open_rect(a, b, (sx - half, sy - half, sx + 1 + half, sy + 1 + half), eps):
            return False
    for x, y, side in walls:
        c, d = ((x, y), (x + 1, y)) if side == "N" else ((x, y), (x, y + 1))
        if _seg_hits_open_rect(a, b, _grow_segment(c, d, half), eps):
            return False
    return True


def _grow_segment(c, d, half):
    return (min(c[0], d[0]) - half, min(c[1], d[1]) - half, max(c[0], d[0]) + half, max(c[1], d[1]) + half)


def _seg_hits_open_rect(a, b, rect, eps):
    """Does the segment ab pass through the interior of the rectangle (Liang-Barsky on the open rectangle)?"""
    x0, y0, x1, y1 = rect
    dx, dy = b[0] - a[0], b[1] - a[1]
    t0, t1 = 0.0, 1.0
    for p, q in ((-dx, a[0] - x0), (dx, x1 - a[0]), (-dy, a[1] - y0), (dy, y1 - a[1])):
        if abs(p) < 1e-12:
            if q <= eps:
                return False
        else:
            t = q / p
            if p < 0:
                if t > t1:
                    return False
                t0 = max(t0, t)
            else:
                if t < t0:
                    return False
                t1 = min(t1, t)
    return t1 - t0 > eps


def arena_dims(size):
    """An arena is `size` squares each way, or a pair (width, height) for a block that is not square."""
    return (size, size) if isinstance(size, int) else (size[0], size[1])


def octile_steps(start_sq, goal_sq, walls, solids, size, passable=lambda sq: True):
    """Shortest route of steps to the eight neighbours: a step is refused when it crosses an edge wall or enters a solid square, and a diagonal
    step is also refused when either square beside it is solid or any of the four edges that meet at its corner carries a wall."""
    wall_set = {(x, y, s) for x, y, s in walls}
    solid_set = set(solids)
    width, height = arena_dims(size)

    def edge_wall(x, y, dx, dy):
        if dx == 1:
            return (x + 1, y, "W") in wall_set
        if dx == -1:
            return (x, y, "W") in wall_set
        if dy == 1:
            return (x, y + 1, "N") in wall_set
        return (x, y, "N") in wall_set

    def can_step(x, y, dx, dy):
        nx, ny = x + dx, y + dy
        if not (-OUTSIDE <= nx < width + OUTSIDE and -OUTSIDE <= ny < height + OUTSIDE) or (nx, ny) in solid_set or not passable((nx, ny)):
            return False
        if dx == 0 or dy == 0:
            return not edge_wall(x, y, dx, dy)
        if (x + dx, y) in solid_set or (x, y + dy) in solid_set:
            return False
        return not (edge_wall(x, y, dx, 0) or edge_wall(x + dx, y, 0, dy) or edge_wall(x, y, 0, dy) or edge_wall(x, y + dy, dx, 0))

    dist = {start_sq: 0.0}
    heap = [(0.0, start_sq)]
    while heap:
        d, (x, y) = heapq.heappop(heap)
        if (x, y) == goal_sq:
            return d
        if d > dist.get((x, y), 1e18):
            continue
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if (dx or dy) and can_step(x, y, dx, dy):
                    nd = d + (math.sqrt(2) if dx and dy else 1.0)
                    if nd < dist.get((x + dx, y + dy), 1e18):
                        dist[(x + dx, y + dy)] = nd
                        heapq.heappush(heap, (nd, (x + dx, y + dy)))
    return None


def zombie_length(start_sq, goal_sq, walls, solids, size):
    """The fitted rule for a zombie: the straight run when it is clear, else the shortest route of neighbour steps."""
    a = (start_sq[0] + 0.5, start_sq[1] + 0.5)
    b = (goal_sq[0] + 0.5, goal_sq[1] + 0.5)
    if run_is_clear(a, b, walls, solids):
        return math.dist(a, b)
    return octile_steps(start_sq, goal_sq, walls, solids, size)


def player_length(start_sq, goal_sq, walls, solids, size, nodes=None):
    """The player's route (hypothesis): the shortest polyline through square centres whose every run is clear (any two centres may be joined)."""
    solid_set = set(solids)
    centres = nodes or [(x, y) for x in range(-OUTSIDE, size + OUTSIDE) for y in range(-OUTSIDE, size + OUTSIDE) if (x, y) not in solid_set]
    pos = {c: (c[0] + 0.5, c[1] + 0.5) for c in centres}
    dist = {start_sq: 0.0}
    heap = [(0.0, start_sq)]
    done = set()
    while heap:
        d, c = heapq.heappop(heap)
        if c in done:
            continue
        done.add(c)
        if c == goal_sq:
            return d
        for o in centres:
            if o in done or o == c:
                continue
            if run_is_clear(pos[c], pos[o], walls, solids):
                nd = d + math.dist(pos[c], pos[o])
                if nd < dist.get(o, 1e18):
                    dist[o] = nd
                    heapq.heappush(heap, (nd, o))
    return None


def run_clearance(a, b, walls, solids, samples=400):
    """The smallest Chebyshev gap between the straight run ab and any solid square or edge wall (0 when they overlap)."""
    best = 1e9
    obstacles = [((sx, sy), (sx + 1, sy), (sx + 1, sy + 1), (sx, sy + 1)) for sx, sy in solids]
    boxes = [(sx, sy, sx + 1, sy + 1) for sx, sy in solids]
    for x, y, side in walls:
        c, d = ((x, y), (x + 1, y)) if side == "N" else ((x, y), (x, y + 1))
        boxes.append((min(c[0], d[0]), min(c[1], d[1]), max(c[0], d[0]), max(c[1], d[1])))
    for i in range(samples + 1):
        t = i / samples
        px, py = a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])
        for x0, y0, x1, y1 in boxes:
            gap = max(x0 - px, 0.0, px - x1, y0 - py, 0.0, py - y1)
            best = min(best, gap)
    return best


# ---------------------------------------------------------------------------------------------------------------------------------
# The grid route itself (A* over the eight neighbours with the straight-line distance as the guide, equal-cost ties kept in the order they were found)
# and the player's smoothing of it.

SQ2 = math.sqrt(2)


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]
DIRS = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]


def make_stepper(walls, solids, size):
    wall_set, solid_set = set(walls), set(solids)
    width, height = arena_dims(size)

    def edge_wall(x, y, dx, dy):
        if dx == 1:
            return (x + 1, y, "W") in wall_set
        if dx == -1:
            return (x, y, "W") in wall_set
        if dy == 1:
            return (x, y + 1, "N") in wall_set
        return (x, y, "N") in wall_set

    def can_step(x, y, dx, dy):
        nx, ny = x + dx, y + dy
        if not (-OUTSIDE <= nx < width + OUTSIDE and -OUTSIDE <= ny < height + OUTSIDE) or (nx, ny) in solid_set:
            return False
        if dx == 0 or dy == 0:
            return not edge_wall(x, y, dx, dy)
        if (x + dx, y) in solid_set or (x, y + dy) in solid_set:
            return False
        return not (edge_wall(x, y, dx, 0) or edge_wall(x + dx, y, 0, dy) or edge_wall(x, y, 0, dy) or edge_wall(x, y + dy, dx, 0))

    return can_step


def astar(start, goal, can_step, order, heur, tie, reverse_prefer, single=False, relax_eq=False, round_key=False):
    def h(p):
        dx, dy = abs(p[0] - goal[0]), abs(p[1] - goal[1])
        if heur == "octile":
            return (dx + dy) + (SQ2 - 2) * min(dx, dy)
        if heur == "euclid":
            return f32(math.hypot(dx, dy)) if single else math.hypot(dx, dy)
        if heur == "manhattan":
            return dx + dy
        return max(dx, dy)

    cnt = itertools.count()
    g = {start: 0.0}
    prev = {}
    heap = [(h(start), 0, next(cnt), start)]
    closed = set()
    while heap:
        f, t1, _, c = heapq.heappop(heap)
        if c in closed:
            continue
        closed.add(c)
        if c == goal:
            break
        for dx, dy in order:
            if can_step(c[0], c[1], dx, dy):
                n = (c[0] + dx, c[1] + dy)
                ng = g[c] + (SQ2 if dx and dy else 1.0)
                if single:
                    ng = f32(g[c] + f32(SQ2 if dx and dy else 1.0))
                eps = 0.0 if single else 1e-9
                if ng < g.get(n, 1e18) - eps or (relax_eq and ng == g.get(n, 1e18)):
                    g[n] = ng
                    prev[n] = c
                    key2 = {"h": h(n), "g": -ng, "-g": ng, "fifo": 0, "lifo": 0}[tie]
                    fv = f32(ng + h(n)) if (single or round_key) else ng + h(n)
                    heapq.heappush(heap, (fv, key2, next(cnt) if tie != "lifo" else -next(cnt), n))
    if goal not in prev and goal != start:
        return None
    path = [goal]
    while path[-1] != start:
        path.append(prev[path[-1]])
    return path[::-1]


def merge_collinear(path):
    out = [path[0]]
    for i in range(1, len(path) - 1):
        a, b, c = out[-1], path[i], path[i + 1]
        if (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) != 0 or (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) < 0:
            out.append(b)
    out.append(path[-1])
    return out




ROW_MAJOR = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)]


def grid_route(start_sq, goal_sq, walls, solids, size):
    """The neighbour-step route the fitted A* returns (corner squares only, collinear steps merged), or None. The queue key (cost so far plus the straight
    distance to the goal) is rounded to single precision, which makes near-equal keys equal and so lets the first-found rule decide them; it reproduces
    the corner list of 1,684 of the 1,817 measured zombie routes that are not a single straight run (92.7 percent; the others are other routes of the same length)."""
    cs = make_stepper(walls, solids, size)
    path = astar(start_sq, goal_sq, cs, ROW_MAJOR, "euclid", "fifo", False, round_key=True)
    return merge_collinear(path) if path else None


def smooth_once(points, clear):
    """One pass over the corner points: the point after the last kept one is dropped when the run from the last kept point to the point after it is clear."""
    kept = [points[0]]
    i = 1
    while i < len(points) - 1:
        if clear(kept[-1], points[i + 1]):
            i += 1
            continue
        kept.append(points[i])
        i += 1
    kept.append(points[-1])
    return kept


def player_route_length(start_sq, goal_sq, walls, solids, size):
    """The player's route: the grid route's corner points smoothed once (97 percent of the random routes measured; the rest differ where the grid route has ties)."""
    route = grid_route(start_sq, goal_sq, walls, solids, size)
    if route is None:
        return None
    pts = [(x + 0.5, y + 0.5) for x, y in route]
    if len(pts) == 1:
        return 0.0
    if run_is_clear(pts[0], pts[-1], walls, solids):
        return math.dist(pts[0], pts[-1])
    kept = smooth_once(pts, lambda a, b: run_is_clear(a, b, walls, solids))
    return sum(math.dist(a, b) for a, b in zip(kept, kept[1:]))


# ---------------------------------------------------------------------------------------------------------------------------------
# Vehicles (navigation rule N27): a parked vehicle is an oriented rectangle; routes either keep 0.3 clear of it (box rule) or run along its outline.

VEHICLE_MODEL_SCALE = 1.82          # the vehicle scripts' extents times the model scale of the vehicle models (all 11 scripts measured)
VEHICLE_OUTLINE_MARGIN = 0.15       # the outline a route follows lies this far outside the hull, all round


def vehicle_hull(pose, margin=0.0):
    """The four corners of the vehicle's hull rectangle grown by `margin` on every side. `pose` has the vehicle's position x, y (square units),
    the forward vector fx, fz (in the plane: x east, y south), the script extents `ext` (width, height, length) and the centre of mass offset `com`
    (its length component moves the rectangle along the forward vector)."""
    fx, fy = pose["fx"], pose["fz"]
    norm = math.hypot(fx, fy)
    fx, fy = fx / norm, fy / norm
    rx, ry = -fy, fx
    cx, cy = pose["x"] + fx * pose["com"][2], pose["y"] + fy * pose["com"][2]
    half_w = pose["ext"][0] / 2 + margin
    half_l = pose["ext"][2] / 2 + margin
    return [(cx + sw * rx * half_w + sl * fx * half_l, cy + sw * ry * half_w + sl * fy * half_l) for sw, sl in ((1, 1), (1, -1), (-1, -1), (-1, 1))]


def convex_hull(points):
    """Monotone chain convex hull of a point list (counter-clockwise, no repeated points)."""
    pts = sorted(set(points))

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def segment_enters_convex(a, b, poly, eps=1e-9):
    """Does the open segment ab pass through the interior of the convex polygon (Cyrus-Beck clipping)?"""
    n = len(poly)
    area = sum(poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1] for i in range(n))
    sign = 1 if area > 0 else -1
    t_in, t_out = 0.0, 1.0
    dx, dy = b[0] - a[0], b[1] - a[1]
    for i in range(n):
        p, q = poly[i], poly[(i + 1) % n]
        nx, ny = -(q[1] - p[1]) * sign, (q[0] - p[0]) * sign          # inward normal
        side = (a[0] - p[0]) * nx + (a[1] - p[1]) * ny
        rate = dx * nx + dy * ny
        if abs(rate) < 1e-12:
            if side <= eps:
                return False
            continue
        t = -side / rate
        if rate > 0:
            t_in = max(t_in, t)
        else:
            t_out = min(t_out, t)
        if t_in >= t_out - 1e-12:
            return False
    return t_out - t_in > 1e-9


def vehicle_run_is_clear(a, b, pose, half=BODY_HALF_WIDTH):
    """A straight run is clear of a vehicle when the box of half width 0.3 swept along it does not enter the hull (the hull grown by that box)."""
    raw = vehicle_hull(pose, 0.0)
    grown = convex_hull([(x + sx * half, y + sy * half) for x, y in raw for sx in (-1, 1) for sy in (-1, 1)])
    return not segment_enters_convex(a, b, grown)


def vehicle_route_length(start_sq, goal_sq, pose, size=14):
    """Length of the zombie's route past one vehicle on open ground: the straight run when it is clear (box rule), otherwise the shortest route in a graph of
    free squares (those that do not overlap the bounding box of the outline) joined by the usual steps, with the four outline corners linked to each other
    and to every free square that touches a blocked one, wherever the segment stays outside the outline."""
    a = (start_sq[0] + 0.5, start_sq[1] + 0.5)
    b = (goal_sq[0] + 0.5, goal_sq[1] + 0.5)
    if vehicle_run_is_clear(a, b, pose):
        return math.dist(a, b)
    outline = vehicle_hull(pose, VEHICLE_OUTLINE_MARGIN)
    x0, x1 = min(p[0] for p in outline), max(p[0] for p in outline)
    y0, y1 = min(p[1] for p in outline), max(p[1] for p in outline)
    squares = [(x, y) for x in range(-OUTSIDE, size + OUTSIDE) for y in range(-OUTSIDE, size + OUTSIDE)]
    free = {s for s in squares if s[0] + 1 <= x0 or s[0] >= x1 or s[1] + 1 <= y0 or s[1] >= y1}
    centre = lambda s: (s[0] + 0.5, s[1] + 0.5)
    edges = {}

    def link(u, v, p, q):
        w = math.dist(p, q)
        edges.setdefault(u, []).append((v, w))
        edges.setdefault(v, []).append((u, w))
    for (x, y) in free:
        for dx, dy in DIRS:
            n = (x + dx, y + dy)
            if n in free and not (dx and dy and ((x + dx, y) not in free or (x, y + dy) not in free)):
                if not segment_enters_convex(centre((x, y)), centre(n), outline):
                    edges.setdefault(("s", (x, y)), []).append((("s", n), math.dist(centre((x, y)), centre(n))))
    inside_arena = set(squares)
    touching = {s for s in free if any((s[0] + dx, s[1] + dy) in inside_arena and (s[0] + dx, s[1] + dy) not in free for dx, dy in DIRS)}
    for i, corner in enumerate(outline):
        for j in range(i + 1, len(outline)):
            if not segment_enters_convex(corner, outline[j], outline):
                link(("c", i), ("c", j), corner, outline[j])
        for s in touching:
            if not segment_enters_convex(centre(s), corner, outline):
                link(("c", i), ("s", s), corner, centre(s))
    start, goal = ("s", start_sq), ("s", goal_sq)
    best = {start: 0.0}
    heap = [(0.0, start)]
    done = set()
    while heap:
        d, node = heapq.heappop(heap)
        if node in done:
            continue
        done.add(node)
        if node == goal:
            return d
        for other, w in edges.get(node, []):
            if other not in done and d + w < best.get(other, 1e18):
                best[other] = d + w
                heapq.heappush(heap, (d + w, other))
    return None


# ---------------------------------------------------------------------------------------------------------------------------------
# A player-built full-square thumpable piece beside a diagonal step (navigation rule N24).

def thump_block_allows_diagonal(dx, dy, side):
    """May a zombie step diagonally (dx, dy are -1 or 1) from a square when one player-built full-square thumpable stands on the square beside the start along x
    (side "H") or along y (side "V")? Only when the step passes the piece's north-west corner: north-east past the east neighbour, south-west past the south neighbour."""
    return (dx, dy, side) in ((1, -1, "H"), (-1, 1, "V"))
