#!/usr/bin/env python3
"""Writes tests/sim/cases/navigation/arena_*.jsonl (spec writer, our own code). One scenario per line, format pzr-sim-scenario/1 with the
arena extension of spec/sim/navigation.md: setup.arena {size, walls [[x,y,"N"|"W"]], blocks [[x,y]], doors [[x,y,"N"|"W",open,locked]],
windows [[x,y,"N"|"W"]]} in square units from the arena corner; steps {"op":"path","from":[x,y],"to":[x,y],"actor":"zombie"|"player"}."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

OUT = Path(__file__).resolve().parent / "cases" / "navigation"


def case(cid, rule, note, arena, paths, tier="exact"):
    arena = {"size": 14, "walls": [], "blocks": [], "doors": [], "windows": [], "things": [], **arena}
    steps = [{"op": "path", "from": list(a), "to": list(b), "actor": actor} for a, b, actor in paths]
    return {"format": "pzr-sim-scenario/1", "id": cid, "area": "navigation", "rule": rule, "tier": tier, "note": note,
            "setup": {"arena": arena}, "steps": steps}


def write(name, cases):
    (OUT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    print(name, len(cases))


def room(x0, y0, w, h):
    """Walls round the squares x0..x0+w-1, y0..y0+h-1 (north, south, west, east edges)."""
    walls = [[x, y0, "N"] for x in range(x0, x0 + w)] + [[x, y0 + h, "N"] for x in range(x0, x0 + w)]
    walls += [[x0, y, "W"] for y in range(y0, y0 + h)] + [[x0 + w, y, "W"] for y in range(y0, y0 + h)]
    return walls


def edge_wall(a, b):
    """The wall that lies on the edge between two orthogonally adjacent squares a and b."""
    (ax, ay), (bx, by) = a, b
    if ay == by:
        return [max(ax, bx), ay, "W"]
    return [ax, max(ay, by), "N"]


def corner_cases(actors=("zombie", "player")):
    """The local rule of a diagonal step: a start S at (5, 5), the goal G one square away on the diagonal, and every combination of
    blocked side squares (H beside S along x, V beside S along y) and walls on the four edges that meet at the corner point."""
    cases = []
    for dx, dy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
        s, g, h, v = (5, 5), (5 + dx, 5 + dy), (5 + dx, 5), (5, 5 + dy)
        edges = {"SH": (s, h), "HG": (h, g), "SV": (s, v), "VG": (v, g)}
        for blocks in range(4):
            for mask in range(16):
                names = [n for i, n in enumerate(edges) if mask >> i & 1]
                arena = {"blocks": ([list(h)] if blocks & 1 else []) + ([list(v)] if blocks & 2 else []), "walls": [edge_wall(*edges[n]) for n in names]}
                tag = f"{'+'.join(names) or 'none'}"
                cid = f"nav.corner.d{dx:+d}{dy:+d}.b{blocks}.{tag}"
                cases.append(case(cid, "N7", f"diagonal step {dx:+d},{dy:+d}: blocked sides {blocks} (1 = beside along x, 2 = beside along y), walls on {tag}", arena,
                                  [(s, g, a) for a in actors]))
    return cases


LOS_OFFSETS = [(6, 0), (6, 1), (6, 2), (6, 3), (5, 2), (4, 1), (3, 1), (2, 1), (8, 3), (7, 2), (5, 4), (3, 2), (4, 3)]


def los_cases(with_walls):
    """Is a straight run from S to G accepted, with one obstacle near the line? One solid square (or one edge wall) at each position
    within a square of the box S..G; the answer is read from the length (straight = the distance) and the corner points."""
    cases = []
    s = (3, 3)
    for ox, oy in LOS_OFFSETS:
        g = (s[0] + ox, s[1] + oy)
        for x in range(s[0] - 1, g[0] + 2):
            for y in range(s[1] - 1, g[1] + 2):
                if with_walls:
                    kinds = [("N", {"walls": [[x, y, "N"]]}), ("W", {"walls": [[x, y, "W"]]})]
                else:
                    if (x, y) in (s, g):
                        continue
                    kinds = [("sq", {"things": [{"kind": "solid", "x": x, "y": y}]})]
                for tag, arena in kinds:
                    cases.append(case(f"nav.los.{'wall' if with_walls else 'sq'}.o{ox}_{oy}.p{x}_{y}{tag if with_walls else ''}", "N8",
                                      f"straight run {s} to {g}, one {'edge wall' if with_walls else 'solid square'} at {x},{y}", arena,
                                      [(s, g, "zombie"), (s, g, "player")]))
    return cases


def random_cases(count, seed, solids=(8, 26), walls=(6, 20)):
    """Random fields of solid squares and edge walls with random start/goal pairs: the model of the rules is tested on shapes nobody drew by hand."""
    import random
    rng = random.Random(seed)
    cases = []
    for i in range(count):
        sq = {(rng.randrange(14), rng.randrange(14)) for _ in range(rng.randint(*solids))}
        wl = set()
        for _ in range(rng.randint(*walls)):
            x, y, side = rng.randrange(14), rng.randrange(14), rng.choice("NW")
            run = rng.randint(1, 4)
            for k in range(run):
                wl.add((x + (k if side == "N" else 0), y + (k if side == "W" else 0), side))
        wl = {w for w in wl if w[0] < 14 and w[1] < 14}
        paths = []
        for _ in range(3):
            while True:
                a, b = (rng.randrange(14), rng.randrange(14)), (rng.randrange(14), rng.randrange(14))
                if a != b and a not in sq and b not in sq and abs(a[0] - b[0]) + abs(a[1] - b[1]) >= 4:
                    break
            paths += [(a, b, "zombie"), (a, b, "player")]
        arena = {"things": [{"kind": "solid", "x": x, "y": y} for x, y in sorted(sq)], "walls": [list(w) for w in sorted(wl)]}
        cases.append(case(f"nav.random.s{seed}.{i:03d}", "N7", "random field of solid squares and edge walls", arena, paths))
    return cases


def corner_solid_cases():
    """The diagonal step past solid squares (a container): beside the start along x, along y, or both; no walls."""
    cases = []
    for dx, dy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
        s, g, h, v = (5, 5), (5 + dx, 5 + dy), (5 + dx, 5), (5, 5 + dy)
        for b in (1, 2, 3):
            sq = ([h] if b & 1 else []) + ([v] if b & 2 else [])
            cases.append(case(f"nav.cornersolid.d{dx:+d}{dy:+d}.b{b}", "N9", f"diagonal step {dx:+d},{dy:+d}, solid squares {b} (1 = beside along x, 2 = along y)",
                              {"things": [{"kind": "solid", "x": q[0], "y": q[1]} for q in sq]}, [(s, g, "zombie"), (s, g, "player")]))
    return cases


def main_original():
    OUT.mkdir(parents=True, exist_ok=True)
    write("arena_random.jsonl", random_cases(120, 1))
    write("arena_corner.jsonl", corner_cases())
    write("arena_los_square.jsonl", los_cases(False))
    write("arena_los_wall.jsonl", los_cases(True))
    open_cases = []
    for i, (a, b) in enumerate([((2, 2), (4, 2)), ((2, 2), (10, 2)), ((1, 1), (12, 1)), ((2, 2), (10, 10)), ((2, 10), (11, 3)), ((5, 5), (5, 5))]):
        for actor in ("zombie", "player"):
            open_cases.append(case(f"nav.open.{i:03d}.{actor}", "N1", f"open ground {a} to {b}", {}, [(a, b, actor)]))
    write("arena_open.jsonl", open_cases)

    wall_cases = []
    for n in (3, 5, 7, 9):
        walls = [[6, y, "W"] for y in range(2, 2 + n)]
        for actor in ("zombie", "player"):
            wall_cases.append(case(f"nav.wall.len{n}.{actor}", "N2", f"a wall of {n} edges between start and goal", {"walls": walls},
                                   [((3, 2 + n // 2), (9, 2 + n // 2), actor)]))
    # a wall on a north edge too, and a corner (L shape)
    wall_cases.append(case("nav.wall.north.zombie", "N2", "wall on north edges", {"walls": [[x, 6, "N"] for x in range(3, 10)]}, [((6, 3), (6, 9), "zombie")]))
    wall_cases.append(case("nav.wall.ell.zombie", "N2", "L shaped wall", {"walls": [[6, y, "W"] for y in range(2, 8)] + [[x, 8, "N"] for x in range(6, 11)]},
                           [((3, 5), (8, 5), "zombie")]))
    write("arena_walls.jsonl", wall_cases)

    block_cases = []
    block_cases.append(case("nav.block.single.zombie", "N3", "one blocked square between start and goal", {"blocks": [[6, 5]]}, [((3, 5), (9, 5), "zombie")]))
    block_cases.append(case("nav.block.row.zombie", "N3", "a row of five blocked squares", {"blocks": [[6, y] for y in range(3, 8)]}, [((3, 5), (9, 5), "zombie")]))
    block_cases.append(case("nav.block.diagonal_gap.zombie", "N3", "two blocked squares touching at a corner (diagonal gap)", {"blocks": [[6, 5], [7, 6]]},
                            [((5, 6), (8, 5), "zombie")]))
    block_cases.append(case("nav.block.gap1.zombie", "N3", "wall of blocks with a one-square gap", {"blocks": [[6, y] for y in range(2, 9) if y != 5]}, [((3, 5), (9, 5), "zombie")]))
    block_cases.append(case("nav.block.gap1.player", "N3", "wall of blocks with a one-square gap", {"blocks": [[6, y] for y in range(2, 9) if y != 5]}, [((3, 5), (9, 5), "player")]))
    write("arena_blocks.jsonl", block_cases)

    room_cases = []
    base = room(4, 4, 5, 5)
    goal_in, start_out = (6, 6), (1, 6)
    for actor in ("zombie", "player"):
        room_cases.append(case(f"nav.room.sealed.{actor}", "N4", "a sealed room: no path", {"walls": base}, [(start_out, goal_in, actor)]))
        door_n = {"walls": [w for w in base if not (w[0] == 4 and w[1] == 6 and w[2] == "W")], "doors": [[4, 6, "W", False, False]]}
        room_cases.append(case(f"nav.room.door_closed.{actor}", "N4", "a closed unlocked door in the west wall", door_n, [(start_out, goal_in, actor)]))
        door_o = {"walls": door_n["walls"], "doors": [[4, 6, "W", True, False]]}
        room_cases.append(case(f"nav.room.door_open.{actor}", "N4", "an open door in the west wall", door_o, [(start_out, goal_in, actor)]))
        door_l = {"walls": door_n["walls"], "doors": [[4, 6, "W", False, True]]}
        room_cases.append(case(f"nav.room.door_locked.{actor}", "N4", "a closed locked door in the west wall", door_l, [(start_out, goal_in, actor)]))
        win = {"walls": [w for w in base if not (w[0] == 4 and w[1] == 6 and w[2] == "W")], "windows": [[4, 6, "W"]]}
        room_cases.append(case(f"nav.room.window.{actor}", "N5", "a closed window in the west wall", win, [(start_out, goal_in, actor)]))
        # from inside to outside
        room_cases.append(case(f"nav.room.door_closed_out.{actor}", "N4", "closed door, from inside to outside", door_n, [(goal_in, start_out, actor)]))
    write("arena_rooms.jsonl", room_cases)


# ---------------------------------------------------------------------------------------------------------------------------------
# Families added for rules N7 onward (objects, openings, costs, failures, characters, the map's own buildings).

EDGE_PIECES = {
    "thump_wall": {"kind": "wall"}, "low_fence": {"kind": "lowfence"}, "tall_fence": {"kind": "tallfence"}, "broken_fence": {"kind": "brokenfence"},
    "map_wall": {"kind": "mapwall"}, "partition": {"kind": "cubicle"}, "window_frame": {"kind": "mapwindow"}, "door_frame": {"kind": "mapdoorframe"},
    "sash_closed": {"kind": "window", "state": "closed"}, "sash_open": {"kind": "window", "state": "open"}, "sash_smashed": {"kind": "window", "state": "smashed"},
    "door_closed": {"kind": "door", "open": False}, "door_open": {"kind": "door", "open": True}, "door_locked": {"kind": "door", "open": False, "locked": True},
}
SQUARE_PIECES = {
    "bush": {"kind": "bush"}, "small_tree": {"kind": "tree", "sprite": "vegetation_trees_01_0"}, "tree": {"kind": "tree"}, "big_tree": {"kind": "bigtree"},
    "solid_container": {"kind": "solid"}, "low_table": {"kind": "lowtable"}, "bed": {"kind": "bed"}, "wardrobe": {"kind": "wardrobe"}, "water": {"kind": "water"},
    "fire": {"kind": "fire"}, "plant": {"kind": "plant"}, "campfire": {"kind": "campfire"}, "campfire_lit": {"kind": "campfire_lit"}, "vehicle": {"kind": "vehicle"},
}
# the opening pieces as the map builds them: the wall tile with the hole and the object in it
MAP_PIECES = {
    "window_closed": {"kind": "windowfull", "state": "closed"}, "window_open": {"kind": "windowfull", "state": "open"},
    "window_smashed": {"kind": "windowfull", "state": "smashed"}, "window_locked": {"kind": "windowfull", "state": "locked"},
    "window_barricaded": {"kind": "windowfull", "state": "barricaded_a"}, "door_closed": {"kind": "doorfull", "open": False},
    "door_open": {"kind": "doorfull", "open": True}, "door_locked": {"kind": "doorfull", "open": False, "locked": True},
    "door_barricaded": {"kind": "doorfull", "open": False, "barricade": "a"},
}


def thing_line(piece, x, ys, edge=True):
    out = []
    for y in ys:
        t = dict(piece)
        t.update({"x": x, "y": y})
        if edge:
            t["dir"] = "W"
        out.append(t)
    return out


def object_line_cases():
    """A line of one kind of piece across the straight way from (3, 5) to (9, 5), half length k = 0 to 6: the route goes through (length 6) or round."""
    cases = []
    for name, piece in list(EDGE_PIECES.items()) + list(SQUARE_PIECES.items()):
        edge = name in EDGE_PIECES
        for k in range(7):
            if name == "vehicle" and k > 2:
                continue
            c = case(f"nav.line.{name}.k{k}", "N12", f"line of {name}, half length {k}, between (3, 5) and (9, 5)",
                     {"things": thing_line(piece, 6, range(5 - k, 5 + k + 1), edge)}, [((3, 5), (9, 5), "zombie"), ((3, 5), (9, 5), "player")])
            if name.startswith("campfire"):
                c["settle"] = 90
            cases.append(c)
    return cases


def opening_cases():
    """A sealed room 5 by 5 whose west wall has an opening piece: the route in and out, for walls of three kinds."""
    cases = []
    base = [w for w in room(4, 4, 5, 5) if not (w[0] == 4 and w[1] == 6 and w[2] == "W")]
    for wall_name, wall in (("map_wall", {"kind": "mapwall"}), ("thump_wall", {"kind": "wall"})):
        things = []
        for w in base:
            t = dict(wall)
            t.update({"x": w[0], "y": w[1], "dir": w[2]})
            things.append(t)
        pieces = dict(MAP_PIECES)
        pieces.update({"gap": None, "partition": {"kind": "cubicle"}, "low_fence": {"kind": "lowfence"}, "tall_fence": {"kind": "tallfence"},
                       "window_frame": {"kind": "mapwindow"}, "door_frame": {"kind": "mapdoorframe"}, "sash_only_closed": {"kind": "window", "state": "closed"}})
        for name, piece in pieces.items():
            ts = list(things)
            if piece:
                t = dict(piece)
                t.update({"x": 4, "y": 6, "dir": "W"})
                ts.append(t)
            cases.append(case(f"nav.opening.{wall_name}.{name}", "N12", f"sealed room, {wall_name}, opening {name}", {"things": ts},
                              [((1, 6), (6, 6), "zombie"), ((1, 6), (6, 6), "player"), ((6, 6), (1, 6), "zombie"), ((6, 6), (1, 6), "player")]))
    cases.append(case("nav.opening.sealed.map_wall", "N12", "a room of map walls with no opening", {"things": [
        {"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in room(5, 4, 3, 3)]}, [((1, 5), (6, 5), "zombie"), ((1, 5), (6, 5), "player")]))
    return cases


def loop_cost_cases():
    """The cost of a piece: it sits in the wall between two ends of a one-square-wide corridor that goes round a rectangle; the route crosses the piece
    when the corridor is longer than the piece's cost (lengths 5 to 27 squares)."""
    import gen_spiral as G
    cases = []
    pieces = {"thump_wall": {"kind": "wall"}, "sash_closed": {"kind": "windowfull", "state": "closed"}, "sash_open": {"kind": "windowfull", "state": "open"},
              "sash_smashed": {"kind": "windowfull", "state": "smashed"}, "sash_locked": {"kind": "windowfull", "state": "locked"},
              "window_frame": {"kind": "mapwindow"}, "tall_fence": {"kind": "tallfence"}, "low_fence": {"kind": "lowfence"}, "door_locked": {"kind": "doorfull", "open": False, "locked": True}}
    for name, piece in pieces.items():
        for s in range(5, 17):
            w = min(s - 2, 12)
            h = s - w
            path = G.loop_path(1, 1, w, h)
            a, b = path[0], path[-1]
            e = G.edge_between(a, b)
            walls = [x for x in G.walls_for_path(path) if tuple(x) != tuple(e)]
            things = [{"kind": "mapwall", "x": x[0], "y": x[1], "dir": x[2]} for x in walls]
            t = dict(piece)
            t.update({"x": e[0], "y": e[1], "dir": e[2]})
            things.append(t)
            cases.append(case(f"nav.loop.{name}.len{len(path) - 1}", "N12", f"{name} between the ends of a corridor of {len(path) - 1} squares", {"things": things},
                              [(a, b, "zombie"), (a, b, "player")]))
    return cases


def hairpin_cases():
    """The same cost test with a hairpin corridor: both ends of the corridor lie beside the piece."""
    cases = []
    for L in range(3, 13):
        xe = 1 + L
        walls = [[x, 5, "N"] for x in range(1, xe + 1)] + [[x, 7, "N"] for x in range(1, xe + 1)]
        walls += [[1, 5, "W"], [1, 6, "W"], [xe + 1, 5, "W"], [xe + 1, 6, "W"]] + [[x, 6, "N"] for x in range(2, xe)]
        things = [{"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in walls] + [{"kind": "wall", "x": 1, "y": 6, "dir": "N"}]
        cases.append(case(f"nav.hairpin.thump_wall.L{L}", "N12", f"thumpable wall between the two arms of a hairpin corridor, arm length {L}", {"things": things},
                          [((1, 5), (1, 6), "zombie"), ((1, 5), (1, 6), "player")]))
    return cases


def far_room_cases():
    """A room of map walls with the test piece in its west wall and an open door in its east wall; the start is outside the west wall."""
    cases = []
    pieces = {"thump_wall": {"kind": "wall"}, "sash_closed": {"kind": "windowfull", "state": "closed"}, "tall_fence": {"kind": "tallfence"},
              "window_frame": {"kind": "mapwindow"}, "low_fence": {"kind": "lowfence"}, "door_locked": {"kind": "doorfull", "open": False, "locked": True}}
    for name, piece in pieces.items():
        for n in range(3, 11):
            x0, y0 = 2, (14 - n) // 2
            mid = y0 + n // 2
            ws = [w for w in room(x0, y0, n, n) if not (w[2] == "W" and w[1] == mid and w[0] in (x0, x0 + n))]
            things = [{"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in ws]
            t = dict(piece)
            t.update({"x": x0, "y": mid, "dir": "W"})
            things.append(t)
            things.append({"kind": "doorfull", "open": True, "x": x0 + n, "y": mid, "dir": "W"})
            cases.append(case(f"nav.farroom.{name}.n{n}", "N12", f"room {n} by {n}, {name} in the west wall, open door in the east wall", {"things": things},
                              [((0, mid), (x0 + n // 2, mid), "zombie"), ((0, mid), (x0 + n // 2, mid), "player")]))
    return cases


def failure_cases():
    cases = []
    spec = [("goal_in_solid", [{"kind": "solid", "x": 6, "y": 5}]), ("goal_in_big_tree", [{"kind": "bigtree", "x": 6, "y": 5}]), ("goal_in_bush", [{"kind": "bush", "x": 6, "y": 5}]),
            ("goal_in_thump_block", [{"kind": "block", "x": 6, "y": 5}]), ("goal_in_water", [{"kind": "water", "x": 6, "y": 5}]),
            ("goal_in_lit_campfire", [{"kind": "campfire_lit", "x": 6, "y": 5}])]
    for name, things in spec:
        c = case(f"nav.fail.{name}", "N15", name, {"things": things}, [((3, 5), (6, 5), "zombie"), ((3, 5), (6, 5), "player")])
        if "campfire" in name:
            c["settle"] = 90
        cases.append(c)
    cases.append(case("nav.fail.start_in_solid", "N15", "start inside a solid square", {"things": [{"kind": "solid", "x": 3, "y": 5}]}, [((3, 5), (8, 5), "zombie"), ((3, 5), (8, 5), "player")]))
    for name, kind in (("map_wall", "mapwall"), ("tall_fence", "tallfence"), ("thump_wall", "wall")):
        cases.append(case(f"nav.fail.sealed_{name}", "N15", f"goal inside a sealed ring of {name}", {"things": [
            {"kind": kind, "x": w[0], "y": w[1], "dir": w[2]} for w in room(5, 4, 3, 3)]}, [((1, 5), (6, 5), "zombie"), ((1, 5), (6, 5), "player")]))
    return cases


def character_cases():
    """Characters and fire in the way: a line of standing zombies, script-made players, flames; the route ignores them."""
    cases = []
    for name in ("zombie_at", "player_at", "fire2", "fire"):
        for k in (0, 1, 3):
            c = case(f"nav.chars.{name}.k{k}", "N14", f"line of {name} across the straight way, half length {k}",
                     {"things": [{"kind": name, "x": 6, "y": y} for y in range(5 - k, 5 + k + 1)]}, [((3, 5), (9, 5), "zombie"), ((3, 5), (9, 5), "player")])
            c["settle"] = 90
            cases.append(c)
    return cases


def spiral_cases():
    import gen_spiral as G
    cells = G.spiral_cells()
    cases = []
    pairs = G.spiral_pairs(cells)
    chosen = []
    for d in (8, 16, 24, 32, 40):
        cand = [p for p in pairs if p[0] >= d]
        if cand:
            chosen.append(cand[0])
    for pn, piece in (("thump_wall", {"kind": "wall"}), ("sash_closed", {"kind": "windowfull", "state": "closed"}), ("tall_fence", {"kind": "tallfence"})):
        for d, a, b in chosen:
            e = G.edge_between(a, b)
            things = [{"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in G.spiral_walls(cells, leave=[e])]
            t = dict(piece)
            t.update({"x": e[0], "y": e[1], "dir": e[2]})
            things.append(t)
            c = case(f"nav.spiral.{pn}.d{d}", "N12", f"{pn} between two squares {d} apart along a winding corridor", {"things": things}, [(a, b, "zombie"), (a, b, "player")])
            c["ticks"] = 300
            cases.append(c)
    return cases


def tight_cases():
    """Straight runs whose clearance to one solid square lies close to 0.3: where does the swept box start to matter."""
    import random
    rng = random.Random(11)

    def clearance(a, b, sq, n=4000):
        best = 1e9
        for i in range(n + 1):
            t = i / n
            px, py = a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])
            best = min(best, max(sq[0] - px, 0, px - sq[0] - 1, sq[1] - py, 0, py - sq[1] - 1))
        return best

    found = {}
    for _ in range(20000):
        s, g = (rng.randrange(1, 6), rng.randrange(1, 13)), (rng.randrange(6, 13), rng.randrange(1, 13))
        sq = (rng.randrange(0, 14), rng.randrange(0, 14))
        if sq in (s, g):
            continue
        c = clearance((s[0] + .5, s[1] + .5), (g[0] + .5, g[1] + .5), sq)
        if 0.265 <= c <= 0.335:
            found.setdefault(round(c, 3), (s, g, sq))
    cases = []
    for t in (0.27, 0.275, 0.28, 0.285, 0.29, 0.292, 0.294, 0.296, 0.298, 0.299, 0.2995, 0.3, 0.3005, 0.301, 0.302, 0.304, 0.306, 0.309, 0.312, 0.318, 0.325, 0.33):
        best = min(found, key=lambda v: abs(v - t))
        if abs(best - t) < 0.004:
            s, g, sq = found[best]
            cases.append(case(f"nav.tight.c{round(best * 10000)}", "N8", f"straight run {s} to {g} with one solid square at {sq}, clearance {best}",
                              {"things": [{"kind": "solid", "x": sq[0], "y": sq[1]}]}, [(s, g, "zombie"), (s, g, "player")]))
    return cases


# openings of real buildings of the pinned map near the first spawn (x 10600 to 10640, y 9360 to 9450): class, x, y, edge, outside square, inside square
MAP_OPENINGS = [
    ("IsoDoor", 10601, 9410, "W", (10600, 9410), (10601, 9410)), ("IsoDoor", 10607, 9385, "N", (10607, 9385), (10607, 9384)),
    ("IsoDoor", 10609, 9368, "W", (10609, 9368), (10608, 9368)), ("IsoDoor", 10609, 9369, "W", (10609, 9369), (10608, 9369)),
    ("IsoDoor", 10609, 9372, "W", (10609, 9372), (10608, 9372)), ("IsoDoor", 10609, 9373, "W", (10609, 9373), (10608, 9373)),
    ("IsoDoor", 10609, 9376, "W", (10609, 9376), (10608, 9376)), ("IsoDoor", 10609, 9377, "W", (10609, 9377), (10608, 9377)),
    ("IsoWindow", 10601, 9407, "W", (10600, 9407), (10601, 9407)), ("IsoWindow", 10601, 9408, "W", (10600, 9408), (10601, 9408)),
    ("IsoWindow", 10601, 9409, "W", (10600, 9409), (10601, 9409)), ("IsoWindow", 10601, 9411, "W", (10600, 9411), (10601, 9411)),
    ("IsoWindow", 10601, 9412, "W", (10600, 9412), (10601, 9412)), ("IsoWindow", 10612, 9444, "N", (10612, 9444), (10612, 9443)),
    ("IsoWindow", 10613, 9444, "N", (10613, 9444), (10613, 9443)), ("IsoWindow", 10614, 9444, "N", (10614, 9444), (10614, 9443)),
    ("IsoWindow", 10615, 9444, "N", (10615, 9444), (10615, 9443)), ("IsoWindow", 10616, 9444, "N", (10616, 9444), (10616, 9443)),
    ("IsoWindow", 10619, 9435, "N", (10619, 9434), (10619, 9435)), ("IsoWindow", 10620, 9444, "N", (10620, 9444), (10620, 9443)),
    ("IsoWindow", 10622, 9444, "N", (10622, 9444), (10622, 9443)), ("IsoWindow", 10623, 9444, "N", (10623, 9444), (10623, 9443)),
]


def series_cost_cases():
    """Costs above 40: the piece X under test sits in the shortcut between the two ends of a one-square-wide corridor; k pieces Y of a known cost
    (20 each: an open window for the player, a thumpable wall for the zombie; 5 each for the bush) sit in the corridor itself, one on each of k edges
    between consecutive corridor squares. The route takes the shortcut (through X) when X costs less than the corridor's length plus k times Y's cost,
    so the flip point measures X's cost up to the corridor length plus 20 k (the arena is 14 squares, so a plain detour reaches 41)."""
    import gen_spiral as G
    cases = []
    xs = {"player": {"sash_closed": {"kind": "windowfull", "state": "closed"}, "sash_locked": {"kind": "windowfull", "state": "locked"},
                     "window_frame": {"kind": "mapwindow"}, "tall_fence": {"kind": "tallfence"}},
          "zombie": {"tall_fence": {"kind": "tallfence"}, "thump_wall": {"kind": "wall"}}}
    ys = {"player": ("open_window", {"kind": "windowfull", "state": "open"}), "zombie": ("thump_wall", {"kind": "wall"})}
    shapes = [(4, 3), (5, 3), (5, 4), (6, 4), (7, 4), (6, 6), (8, 5), (9, 6)]
    for actor in ("player", "zombie"):
        yname, ypiece = ys[actor]
        for xname, xpiece in xs[actor].items():
            for k in (0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 14, 16):
                for w, h in (shapes if k <= 6 else [(8, 5), (9, 6)]):
                    path = G.loop_path(1, 1, w, h)
                    a, b = path[0], path[-1]
                    e = G.edge_between(a, b)
                    walls = [x for x in G.walls_for_path(path) if tuple(x) != tuple(e)]
                    things = [{"kind": "mapwall", "x": x[0], "y": x[1], "dir": x[2]} for x in walls]
                    t = dict(xpiece)
                    t.update({"x": e[0], "y": e[1], "dir": e[2]})
                    things.append(t)
                    n = len(path) - 1
                    spots = [round((i + 1) * n / (k + 1)) for i in range(k)]
                    for i in spots:
                        ye = G.edge_between(path[i - 1], path[i]) if i > 0 else G.edge_between(path[0], path[1])
                        t = dict(ypiece)
                        t.update({"x": ye[0], "y": ye[1], "dir": ye[2]})
                        things.append(t)
                    c = case(f"nav.series.{actor}.{xname}.{yname}{k}.len{n}", "N12", f"{xname} in the shortcut of a corridor of {n} squares holding {k} {yname}", {"things": things}, [(a, b, actor)])
                    cases.append(c)
    return cases


def tie_cases():
    """Which of several routes of equal length is given: 60 small random fields (1 to 6 solid squares, up to 6 runs of edge walls), 25 zombie routes each
    that cannot be a straight run (1,500 routes; the same fields as the research run `ties2`, seed 5)."""
    import random
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "oracle" / "sim"))
    import model_paths as M
    rng = random.Random(5)
    n = 14
    cases = []
    for f in range(60):
        solids = {(rng.randrange(1, n - 1), rng.randrange(1, n - 1)) for _ in range(rng.randint(1, 6))}
        walls = set()
        for _ in range(rng.randint(0, 6)):
            x, y, d, ln = rng.randrange(1, n - 1), rng.randrange(1, n - 1), rng.choice("NW"), rng.randint(1, 4)
            for i in range(ln):
                walls.add((x + (i if d == "N" else 0), y + (i if d == "W" else 0), d))
        walls = {w for w in walls if w[0] < n and w[1] < n}
        paths = []
        tries = 0
        while len(paths) < 25 and tries < 2000:
            tries += 1
            s, g = (rng.randrange(n), rng.randrange(n)), (rng.randrange(n), rng.randrange(n))
            if s in solids or g in solids or s == g:
                continue
            if M.run_is_clear((s[0] + .5, s[1] + .5), (g[0] + .5, g[1] + .5), list(walls), list(solids)):
                continue
            if M.octile_steps(s, g, list(walls), list(solids), n) is None:
                continue
            paths.append((s, g, "zombie"))
        arena = {"walls": [list(w) for w in sorted(walls)], "things": [{"kind": "solid", "x": x, "y": y} for x, y in sorted(solids)]}
        cases.append(case(f"nav.ties.{f:03d}", "N10", "random field with few obstacles, routes that need the grid search", arena, paths))
    return cases


def diag_piece_cases():
    """A diagonal step past one piece beside it: four kinds of piece (a player-built full-square thumpable, a solid container, a low table, a tree), the piece on
    the square beside the start along x ('H') or along y ('V'), four directions, eleven start squares in the arena."""
    cases = []
    starts = [(3, 3), (4, 4), (5, 5), (7, 6), (8, 5), (9, 9), (12, 10), (11, 3), (6, 11), (10, 12), (2, 9)]
    for kind in ("block", "solid", "lowtable", "tree"):
        for sx, sy in starts:
            for dx, dy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
                for cfg in ("H", "V"):
                    px, py = (sx + dx, sy) if cfg == "H" else (sx, sy + dy)
                    cases.append(case(f"nav.diagpiece.{kind}.{sx}_{sy}.{dx:+d}{dy:+d}.{cfg}", "N24", f"{kind} beside a diagonal step ({dx:+d},{dy:+d}) from ({sx}, {sy}), on the {cfg} square",
                                      {"things": [{"kind": kind, "x": px, "y": py}]}, [((sx, sy), (sx + dx, sy + dy), "zombie"), ((sx, sy), (sx + dx, sy + dy), "player")]))
    return cases


def vehicle_hull_cases():
    """Eleven vehicle scripts, four facings each, on the square (6, 6): seven straight ways along x and seven along y; the golden also records the pose of the vehicle."""
    cases = []
    for script in ("CarNormal", "SmallCar", "PickUpVan", "VanSpiffo", "CarStationWagon", "PickUpTruck", "StepVan", "Van", "OffRoad", "SportsCar", "ModernCar"):
        for facing in "NESW":
            paths = [((1, y), (12, y), "zombie") for y in (3, 4, 5, 6, 7, 8, 9)] + [((x, 1), (x, 12), "zombie") for x in (3, 4, 5, 6, 7, 8, 9)]
            c = case(f"nav.hull.{script}.{facing}", "N27", f"Base.{script} on the square (6, 6) facing {facing}",
                     {"things": [{"kind": "vehicle", "x": 6, "y": 6, "script": "Base." + script, "facing": facing}]}, paths)
            c["settle"] = 30
            cases.append(c)
    return cases


# animals the stock game defines (first breed of each); the walker of a route request may be any of them
ANIMAL_TYPES = ["cow", "bull", "cowcalf", "ewe", "ram", "lamb", "hen", "cockerel", "chick", "sow", "boar", "piglet", "buck", "doe", "fawn", "rabbuck", "rabdoe", "rabkitten",
                "mouse", "rat", "raccoonboar", "turkeyhen", "gobblers"]


def animal_cases():
    """Routes of animals: open ground and a wall for every animal type; for five types a line of each kind of piece across the way (half length 0 and 3), with the zombie's
    route on the same arena beside it."""
    cases = []
    for a in ANIMAL_TYPES:
        cases.append(case(f"nav.animal.open.{a}", "N26", f"{a} across open ground", {}, [((2, 5), (9, 5), a)]))
        cases.append(case(f"nav.animal.wall.{a}", "N26", f"{a} round a wall of 5 thumpable edges",
                          {"walls": [[6, y, "W"] for y in range(3, 8)]}, [((3, 5), (9, 5), a), ((3, 5), (9, 5), "zombie")]))
    pieces = {"lowfence": {"kind": "lowfence"}, "tallfence": {"kind": "tallfence"}, "door_closed": {"kind": "doorfull", "open": False}, "window_closed": {"kind": "windowfull", "state": "closed"},
              "window_open": {"kind": "windowfull", "state": "open"}, "thump_wall": {"kind": "wall"}, "bush": {"kind": "bush"}, "map_wall": {"kind": "mapwall"},
              "thump_block": {"kind": "block"}, "water": {"kind": "water"}, "plant": {"kind": "plant"}}
    for a in ("cow", "ewe", "hen", "sow", "rabbuck"):
        for pn, pc in pieces.items():
            for k in (0, 3):
                edge = pc["kind"] not in ("bush", "block", "water", "plant")
                things = thing_line(pc, 6, range(5 - k, 5 + k + 1), edge)
                c = case(f"nav.animal.line.{a}.{pn}.k{k}", "N26", f"line of {pn}, half length {k}, between (3, 5) and (9, 5), animal {a}", {"things": things},
                         [((3, 5), (9, 5), a), ((3, 5), (9, 5), "zombie")])
                if pc["kind"] == "plant":
                    c["settle"] = 30
                cases.append(c)
    return cases


# Two blocks of the pinned map's open ground that are clear of objects (checked with a scan of the loaded squares), used where the place relative to the 8 by 8 chunk
# grid matters: WINDOW_BLOCK_A is 19 by 24 squares, WINDOW_BLOCK_B is 13 by 75.
WINDOW_BLOCK_A = {"origin": [10619, 9404], "size": 19, "height": 24}
WINDOW_BLOCK_B = {"origin": [10586, 9369], "size": 13, "height": 75}


def window_hook_cases():
    """The hook: a goal square whose west edge and the three edges of the square north of it (a wall of 3 edges and a solid square) force the route round the east side
    through the column just beyond the goal; the goal column is the last column of a chunk, and the starts lie to the west on the row two above the goal. Goal rows 9408 to 9415,
    goal column 10619 + 12 to 10619 + 17, thirteen starts each (the research run `scan1`)."""
    ox, oy = WINDOW_BLOCK_A["origin"]
    cases = []
    for px in range(ox + 1, ox + WINDOW_BLOCK_A["size"] - 1):
        for py in range(9408, 9416):
            walls = [[px - ox, py - oy + i, "W"] for i in range(3)]
            paths = [((sx - ox, py - 2 - oy), (px - ox, py - oy), "zombie") for sx in range(max(ox, px - 13), px)]
            c = case(f"nav.window.hook.{px}_{py}", "N25", f"goal ({px}, {py}) with a hook of walls, starts on row {py - 2}",
                     {**WINDOW_BLOCK_A, "walls": walls, "things": [{"kind": "solid", "x": px - ox, "y": py - oy - 1}]}, paths)
            cases.append(c)
    return cases


def window_pocket_cases():
    """A pocket of map wall (three walls round the goal square, open to the south, extended south by e squares) in the tall block; starts to the north at 2 to 20 squares and
    three columns; the route has to go round the pocket and come back up the open end. Goal rows 9392 to 9399, e = 0 to 11 (the research run `mpocket_10592`)."""
    ox, oy = WINDOW_BLOCK_B["origin"]
    px = 10592
    cases = []
    for py in range(9392, 9400):
        for e in range(12):
            gx, gy = px - ox, py - oy
            things = [{"kind": "mapwall", "x": gx, "y": gy, "dir": "N"}]
            for y in range(gy, gy + e + 1):
                things += [{"kind": "mapwall", "x": gx, "y": y, "dir": "W"}, {"kind": "mapwall", "x": gx + 1, "y": y, "dir": "W"}]
            paths = [((gx + dx, gy - d), (gx, gy), "zombie") for d in (2, 5, 9, 14, 20) for dx in (-3, 0, 3)]
            cases.append(case(f"nav.window.pocket.{py}.e{e}", "N25", f"pocket with its closed end at ({px}, {py}) and {e + 1} squares long", {**WINDOW_BLOCK_B, "things": things}, paths))
    return cases


def series_square_cases():
    """The cost of a square with a plant or a bush for the player: the shortcut between the ends of a corridor is an open window (cost 20), and k squares of the corridor hold
    the plant (or bush); the route takes the shortcut when the corridor's length plus k times the square's cost exceeds the window's."""
    import gen_spiral as G
    cases = []
    for yname, ypiece in (("plant", {"kind": "plant"}), ("bush", {"kind": "bush"})):
        for k in (1, 2, 3):
            for w, h in [(3, 2), (3, 3), (4, 2), (4, 3), (5, 3), (5, 4), (6, 4), (7, 4), (6, 6), (8, 5), (9, 6)]:
                path = G.loop_path(1, 1, w, h)
                a, b = path[0], path[-1]
                e = G.edge_between(a, b)
                walls = [x for x in G.walls_for_path(path) if tuple(x) != tuple(e)]
                things = [{"kind": "mapwall", "x": x[0], "y": x[1], "dir": x[2]} for x in walls]
                t = {"kind": "windowfull", "state": "open", "x": e[0], "y": e[1], "dir": e[2]}
                things.append(t)
                n = len(path) - 1
                for i in [round((j + 1) * n / (k + 1)) for j in range(k)]:
                    things.append(dict(ypiece, x=path[i][0], y=path[i][1]))
                c = case(f"nav.series2.player.sash_open.{yname}{k}.len{n}", "N12", f"open window in the shortcut of a corridor of {n} squares holding {k} {yname} squares", {"things": things}, [(a, b, "player")])
                c["settle"] = 30
                cases.append(c)
    # a window frame (cost about 200) as the shortcut against corridors holding many plant squares: the flip count gives the plant's cost
    for k in range(1, 11):
        for w, h in [(8, 5), (9, 6)]:
            path = G.loop_path(1, 1, w, h)
            a, b = path[0], path[-1]
            e = G.edge_between(a, b)
            walls = [x for x in G.walls_for_path(path) if tuple(x) != tuple(e)]
            things = [{"kind": "mapwall", "x": x[0], "y": x[1], "dir": x[2]} for x in walls]
            things.append({"kind": "mapwindow", "x": e[0], "y": e[1], "dir": e[2]})
            n = len(path) - 1
            for i in [round((j + 1) * n / (k + 1)) for j in range(k)]:
                things.append({"kind": "plant", "x": path[i][0], "y": path[i][1]})
            c = case(f"nav.series2.player.window_frame.plant{k}.len{n}", "N12", f"window frame in the shortcut of a corridor of {n} squares holding {k} plant squares", {"things": things}, [(a, b, "player")])
            c["settle"] = 30
            cases.append(c)
    return cases


def animal_cost_cases():
    """Which pieces an animal crosses and at what cost: the loop test of rule N12 (a piece between the two ends of a corridor of 5 to 26 squares) for a cow and a hen, and a
    sealed room 5 by 5 with one opening of each piece."""
    import gen_spiral as G
    cases = []
    pieces = {"thump_wall": {"kind": "wall"}, "sash_closed": {"kind": "windowfull", "state": "closed"}, "sash_open": {"kind": "windowfull", "state": "open"},
              "window_frame": {"kind": "mapwindow"}, "tall_fence": {"kind": "tallfence"}, "low_fence": {"kind": "lowfence"}, "broken_fence": {"kind": "brokenfence"},
              "door_closed": {"kind": "doorfull", "open": False}, "door_open": {"kind": "doorfull", "open": True}, "door_frame": {"kind": "mapdoorframe"}}
    for actor in ("cow", "hen"):
        for name, piece in pieces.items():
            for s in range(5, 17):
                w = min(s - 2, 12)
                h = s - w
                path = G.loop_path(1, 1, w, h)
                a, b = path[0], path[-1]
                e = G.edge_between(a, b)
                walls = [x for x in G.walls_for_path(path) if tuple(x) != tuple(e)]
                things = [{"kind": "mapwall", "x": x[0], "y": x[1], "dir": x[2]} for x in walls]
                t = dict(piece)
                t.update({"x": e[0], "y": e[1], "dir": e[2]})
                things.append(t)
                cases.append(case(f"nav.animalloop.{actor}.{name}.len{len(path) - 1}", "N26", f"{name} between the ends of a corridor of {len(path) - 1} squares, {actor}", {"things": things}, [(a, b, actor)]))
        base = [w for w in room(4, 4, 5, 5) if not (w[0] == 4 and w[1] == 6 and w[2] == "W")]
        for name, piece in dict(pieces, gap=None).items():
            ts = [{"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in base]
            if piece:
                t = dict(piece)
                t.update({"x": 4, "y": 6, "dir": "W"})
                ts.append(t)
            cases.append(case(f"nav.animalroom.{actor}.{name}", "N26", f"sealed room, opening {name}, {actor}", {"things": ts}, [((1, 6), (6, 6), actor), ((6, 6), (1, 6), actor)]))
    return cases


def stairs_cases():
    """Stairs built from the tiles of the six kinds (west and north, bottom, middle and top) in the clear block A: routes up and down for the zombie, the player and a cow; a stairs without an upper floor;
    and the cost of a stairs: a route up one stairs, over the upper floor and down another stairs against the flat way into a room through k pieces in series (thumpable walls for the zombie, open windows or
    bush squares for the player and the cow). The first case of a run is a dummy: the path finder sees new stairs late (N29)."""
    def west(x0, y0):
        return [{"kind": "stairsTW", "x": x0, "y": y0}, {"kind": "stairsMW", "x": x0 + 1, "y": y0}, {"kind": "stairsBW", "x": x0 + 2, "y": y0}]

    def north(x0, y0):
        return [{"kind": "stairsTN", "x": x0, "y": y0}, {"kind": "stairsMN", "x": x0, "y": y0 + 1}, {"kind": "stairsBN", "x": x0, "y": y0 + 2}]

    def floors(xs, ys):
        return [{"kind": "upperfloor", "x": x, "y": y, "z": 1} for x in xs for y in ys]

    def step(a, b, actor, lv, tl):
        return {"op": "path", "from": list(a), "to": list(b), "actor": actor, "level": lv, "to_level": tl}

    def line(cid, note, things, steps):
        arena = {"size": 14, "walls": [], "blocks": [], "doors": [], "windows": [], "things": things, **WINDOW_BLOCK_A}
        return {"format": "pzr-sim-scenario/1", "id": cid, "area": "navigation", "rule": "N29", "tier": "exact", "note": note, "setup": {"arena": arena}, "steps": steps, "settle": 100}
    cases = []
    w_things = west(6, 6) + floors(range(1, 6), range(5, 8))
    n_things = north(6, 6) + floors(range(5, 8), range(1, 6))
    cases.append(line("nav.stairs.dummy", "dummy first case", w_things, [step((10, 6), (3, 6), "zombie", 0, 1)]))
    for name, things, ends in (("W", w_things, ((10, 6), (3, 6))), ("N", n_things, ((6, 10), (6, 3)))):
        a, b = ends
        steps = [step(a, b, actor, 0, 1) for actor in ("zombie", "player", "cow")] + [step(b, a, actor, 1, 0) for actor in ("zombie", "player")]
        cases.append(line(f"nav.stairs.{name}", f"{name} stairs up and down", things, steps))
    cases.append(line("nav.stairs.W.nofloor", "west stairs with no upper floor", west(6, 6), [step((10, 6), (3, 6), "zombie", 0, 1)]))

    def room(a, k, piece):
        things = west(a, 6) + west(10, 6) + floors(range(a - 1, 10), (5, 7)) + [{"kind": "upperfloor", "x": a - 1, "y": 6, "z": 1}, {"kind": "upperfloor", "x": 9, "y": 6, "z": 1}]
        for x in range(9, 15):
            things += [{"kind": "mapwall", "x": x, "y": 5, "dir": "N"}, {"kind": "mapwall", "x": x, "y": 10, "dir": "N"}]
        for y in range(5, 10):
            if y != 8:
                things.append({"kind": "mapwall", "x": 9, "y": y, "dir": "W"})
            things.append({"kind": "mapwall", "x": 15, "y": y, "dir": "W"})
        for i in range(k):
            if piece == "bush":
                things.append({"kind": "bush", "x": 9 - i, "y": 8})
            elif piece == "sealed":
                things.append({"kind": "mapwall", "x": 9 - i, "y": 8, "dir": "W"})
            else:
                things.append({"kind": "windowfull", "state": "open", "x": 9 - i, "y": 8, "dir": "W"} if piece == "window" else {"kind": "wall", "x": 9 - i, "y": 8, "dir": "W"})
        for x in range(10 - k, 10 if piece == "bush" else 9):
            things += [{"kind": "mapwall", "x": x, "y": 8, "dir": "N"}, {"kind": "mapwall", "x": x, "y": 9, "dir": "N"}]
        return things
    for a in (2, 3, 4):
        cases.append(line(f"nav.stairs.sealed.a{a}", "the flat way sealed: the stairs route is the only one", room(a, 1, "sealed"), [step((a + 3, 6), (13, 8), actor, 0, 0) for actor in ("zombie", "player", "cow")]))
        for k in range(1, 9):
            if k > 4 and a != 4:
                continue
            cases.append(line(f"nav.stairs.thump.a{a}.k{k}", f"{k} thumpable walls in series on the flat way", room(a, k, "thump"), [step((a + 3, 6), (13, 8), "zombie", 0, 0)]))
        for k in range(1, 5):
            cases.append(line(f"nav.stairs.window.a{a}.k{k}", f"{k} open windows in series on the flat way", room(a, k, "window"), [step((a + 3, 6), (13, 8), "player", 0, 0)]))
        for m in range(1, 6):
            cases.append(line(f"nav.stairs.bush.a{a}.m{m}", f"{m} bush squares in a row on the flat way", room(a, m, "bush"), [step((a + 3, 6), (13, 8), actor, 0, 0) for actor in ("player", "cow")]))
    return cases


def tie_hook_cases():
    """The tie test of rule N23, designed so that only the choice among equal routes decides: one obstacle (a solid square, a pair of solid squares, or a wall of 3 or 5 edges)
    in the middle of the clear block A and routes across it in all eight directions at 2 to 5 squares from the middle, the line offset by -1, 0 and +1 squares sideways;
    only requests whose straight run is blocked are kept."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "oracle" / "sim"))
    import model_paths as M
    cx, cy = 9, 10
    patterns = {
        "solid": ([], [(cx, cy)]),
        "pairh": ([], [(cx, cy), (cx + 1, cy)]),
        "pairv": ([], [(cx, cy), (cx, cy + 1)]),
        "wallN3": ([[cx - 1, cy, "N"], [cx, cy, "N"], [cx + 1, cy, "N"]], []),
        "wallW3": ([[cx, cy - 1, "W"], [cx, cy, "W"], [cx, cy + 1, "W"]], []),
        "wallN5": ([[cx - 2 + i, cy, "N"] for i in range(5)], []),
        "wallW5": ([[cx, cy - 2 + i, "W"] for i in range(5)], []),
    }
    dirs = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
    cases = []
    for name, (walls, solids) in patterns.items():
        paths = []
        for dx, dy in dirs:
            for r in (2, 3, 4, 5):
                for o in (-1, 0, 1):
                    px, py = -dy, dx            # sideways
                    a = (cx - r * dx + o * px, cy - r * dy + o * py)
                    b = (cx + r * dx + o * px, cy + r * dy + o * py)
                    if M.run_is_clear((a[0] + .5, a[1] + .5), (b[0] + .5, b[1] + .5), [tuple(w) for w in walls], solids):
                        continue
                    if a in solids or b in solids:
                        continue
                    paths.append((a, b, "zombie"))
        arena = {"walls": walls, "things": [{"kind": "solid", "x": x, "y": y} for x, y in solids], **WINDOW_BLOCK_A}
        arena = {"size": 19, "blocks": [], "doors": [], "windows": [], **arena}
        cases.append({"format": "pzr-sim-scenario/1", "id": f"nav.tiehook.{name}", "area": "navigation", "rule": "N23", "tier": "exact", "note": f"{name} in the middle of block A, eight directions",
                      "setup": {"arena": arena}, "steps": [{"op": "path", "from": list(a), "to": list(b), "actor": ac} for a, b, ac in paths], "settle": 30})
    return cases


def chunk_scan_cases():
    """The search-window scan of rule N25: a pocket of map wall (a corridor of e + 1 squares open at its far end, the goal at the closed end) in the clear block A, the goal at nine places of a
    chunk, the corridor going north, south, east or west for 2, 4 or 6 squares beyond the goal; starts in all nine chunks round the goal's chunk (two squares in each), so that the route has to go
    round the pocket and use the chunks along the corridor. The oracle's length against the unrestricted shortest route says which chunks the search could use."""
    import gen_spiral as G
    ox, oy = WINDOW_BLOCK_A["origin"]
    width, height = WINDOW_BLOCK_A["size"], WINDOW_BLOCK_A["height"]
    # chunk columns of block A: x 10619 to 10623 | 10624 to 10631 | 10632 to 10637; rows: 9404 to 9407 | 9408 to 9415 | 9416 to 9423 | 9424 to 9427
    col_ranges = [(0, 4), (5, 12), (13, 18)]
    row_ranges = [(0, 3), (4, 11), (12, 19), (20, 23)]
    dirs = {"N": (0, -1), "S": (0, 1), "E": (1, 0), "W": (-1, 0)}
    cases = []
    for gx in (6, 9, 12):
        for gy in (13, 16, 19):
            for dname, (dx, dy) in dirs.items():
                for e in (2, 4, 6):
                    squares = [(gx + k * dx, gy + k * dy) for k in range(e + 1)]
                    if any(not (2 <= x <= 16 and 2 <= y <= 21) for x, y in squares):
                        continue
                    walls = set()
                    for (x, y) in squares:
                        for lx, ly in ((dy, dx), (-dy, -dx)):
                            walls.add(tuple(G.edge_between((x, y), (x + lx, y + ly))))
                    walls.add(tuple(G.edge_between(squares[0], (squares[0][0] - dx, squares[0][1] - dy))))
                    occupied = set(squares)
                    paths = []
                    for ci, (x0, x1) in enumerate(col_ranges):
                        for ri, (y0, y1) in enumerate(row_ranges):
                            cands = [(x, y) for x in range(max(x0, 1), min(x1, width - 2) + 1) for y in range(max(y0, 1), min(y1, height - 2) + 1)
                                     if all(abs(x - sx) + abs(y - sy) > 1 for sx, sy in squares)]
                            if not cands:
                                continue
                            picks = {cands[len(cands) // 4], cands[(3 * len(cands)) // 4]}
                            for a in sorted(picks):
                                if a not in occupied:
                                    paths.append((a, (gx, gy), "zombie"))
                    things = [{"kind": "mapwall", "x": w[0], "y": w[1], "dir": w[2]} for w in sorted(walls)]
                    arena = {"size": width, "walls": [], "blocks": [], "doors": [], "windows": [], "things": things, **WINDOW_BLOCK_A}
                    cases.append({"format": "pzr-sim-scenario/1", "id": f"nav.chunkscan.g{gx}_{gy}.{dname}{e}", "area": "navigation", "rule": "N25", "tier": "exact",
                                  "note": f"pocket with its closed end at ({ox + gx}, {oy + gy}), going {dname} for {e} squares, starts in the chunks round it",
                                  "setup": {"arena": arena}, "steps": [{"op": "path", "from": list(a), "to": list(b), "actor": ac} for a, b, ac in paths], "settle": 20})
    return cases


def stairs_flight_cases():
    """Flights of 2 to 6 tiles (top, middle tiles, bottom), the order reversed (going up to the east or the south), only middle tiles, and top and middle without a bottom (N29)."""
    def row(kinds, x0, y0, vertical=False):
        return [{"kind": k, "x": x0 + (0 if vertical else i), "y": y0 + (i if vertical else 0)} for i, k in enumerate(kinds)]

    def floors(xs, ys):
        return [{"kind": "upperfloor", "x": x, "y": y, "z": 1} for x in xs for y in ys]

    def step(a, b, actor, lv, tl):
        return {"op": "path", "from": list(a), "to": list(b), "actor": actor, "level": lv, "to_level": tl}

    def line(cid, note, things, steps):
        arena = {"size": 14, "walls": [], "blocks": [], "doors": [], "windows": [], "things": things, **WINDOW_BLOCK_A}
        return {"format": "pzr-sim-scenario/1", "id": cid, "area": "navigation", "rule": "N29", "tier": "exact", "note": note, "setup": {"arena": arena}, "steps": steps, "settle": 100}
    cases = [line("nav.flight.dummy", "dummy first case", row(["stairsTW", "stairsMW", "stairsBW"], 6, 6) + floors(range(1, 6), range(5, 8)), [step((10, 6), (3, 6), "zombie", 0, 1)])]
    for n in (2, 3, 4, 5, 6):
        kinds = ["stairsTW"] + ["stairsMW"] * (n - 2) + ["stairsBW"]
        cases.append(line(f"nav.flight.W.n{n}", f"west flight of {n} tiles", row(kinds, 4, 6) + floors(range(0, 4), range(5, 8)),
                          [step((n + 5, 6), (1, 6), "zombie", 0, 1), step((n + 5, 6), (1, 6), "player", 0, 1), step((1, 6), (n + 5, 6), "zombie", 1, 0)]))
    cases.append(line("nav.flight.east_reversed", "bottom at the west end, top at the east end", row(["stairsBW", "stairsMW", "stairsTW"], 6, 6) + floors(range(9, 14), range(5, 8)),
                      [step((4, 6), (11, 6), "zombie", 0, 1), step((4, 6), (11, 6), "player", 0, 1)]))
    cases.append(line("nav.flight.south_reversed", "bottom at the north end, top at the south end", row(["stairsBN", "stairsMN", "stairsTN"], 6, 6, True) + floors(range(5, 8), range(9, 14)),
                      [step((6, 4), (6, 11), "zombie", 0, 1), step((6, 4), (6, 11), "player", 0, 1)]))
    cases.append(line("nav.flight.only_middle", "three middle tiles", row(["stairsMW"] * 3, 6, 6) + floors(range(1, 6), range(5, 8)), [step((10, 6), (3, 6), "zombie", 0, 1)]))
    cases.append(line("nav.flight.no_bottom", "top and middle tile", row(["stairsTW", "stairsMW"], 6, 6) + floors(range(1, 6), range(5, 8)), [step((9, 6), (3, 6), "zombie", 0, 1)]))
    return cases


def map_case(cid, rule, note, mods, paths, things=(), tier="exact", **extra):
    steps = [{"op": "path", "from": list(a), "to": list(b), "actor": actor, **({"level": lv, "to_level": tl} if lv is not None else {})} for a, b, actor, lv, tl in paths]
    c = {"format": "pzr-sim-scenario/1", "id": cid, "area": "navigation", "rule": rule, "tier": tier, "note": note,
         "setup": {"map": {"mods": mods, "things": list(things)}}, "steps": steps}
    c.update(extra)
    return c


def map_opening_cases():
    """Routes from outside to inside through the openings of real buildings, with the opening's state changed first."""
    cases = []
    for cls, x, y, edge, out, inn in MAP_OPENINGS:
        states = ("orig", "open", "smash") if cls == "IsoWindow" else ("orig", "open", "lock")
        for st in states:
            mods = [] if st == "orig" else [{"x": x, "y": y, "cls": cls, "north": edge == "N", "op": st}]
            cases.append(map_case(f"nav.map.{cls}.{x}_{y}{edge}.{st}", "N12", f"{cls} at {x},{y} {edge}, state {st}", mods,
                                  [(out, inn, "zombie", None, None), (out, inn, "player", None, None)]))
    return cases


def map_level_cases():
    """Routes between the ground and the upper floor of the pinned map's buildings (a stairs on the west side at 10835..10837, 9799 and at 10909..10912, 9750)."""
    up = lambda a, b, actor, lv, tl: (a, b, actor, lv, tl)
    return [
        map_case("nav.map.stairs.A", "N13", "ground to upper floor and back by the stairs at x 10835..10837", [],
                 [up((10840, 9799), (10834, 9799), "zombie", 0, 1), up((10840, 9799), (10834, 9799), "player", 0, 1), up((10834, 9799), (10840, 9799), "zombie", 1, 0), up((10834, 9799), (10840, 9799), "player", 1, 0)]),
        map_case("nav.map.stairs.B", "N13", "ground to upper floor and back by the stairs at x 10910..10912", [],
                 [up((10915, 9750), (10908, 9750), "zombie", 0, 1), up((10915, 9750), (10908, 9750), "player", 0, 1), up((10908, 9751), (10915, 9751), "zombie", 1, 0)]),
        map_case("nav.map.stairs.A.blocked_entry", "N13", "a solid container on the square before the stairs", [],
                 [up((10840, 9799), (10834, 9799), "zombie", 0, 1), up((10840, 9799), (10834, 9799), "player", 0, 1)], things=[{"kind": "solid", "x": 10838, "y": 9799}]),
    ]


def map_distance_cases():
    """Long routes over open ground of the pinned map (a clear line of 88 squares at y 10050 from x 10856) and far beyond the loaded area."""
    cases = []
    for d in (5, 10, 20, 40, 60, 80, 90, 120, 200, 500, 1000, 5000, 30000):
        cases.append(map_case(f"nav.map.distance.{d}", "N15", f"{d} squares east of (10856, 10050)", [], [((10856, 10050), (10856 + d, 10050), "zombie", None, None), ((10856, 10050), (10856 + d, 10050), "player", None, None)], ticks=600))
    cases.append(map_case("nav.map.distance.far", "N15", "one hundred thousand squares away", [], [((10856, 10050), (100000, 100000), "zombie", None, None)], ticks=900))
    return cases


def vehicle_cases():
    """Routes past a parked vehicle of four kinds and two facings: seven straight ways along x and seven along y at distances from the vehicle's square."""
    cases = []
    for script in ("Base.CarNormal", "Base.SmallCar", "Base.PickUpVan", "Base.VanSpiffo"):
        for facing in ("N", "E"):
            paths = [((1, y), (12, y), "zombie") for y in (3, 4, 5, 6, 7, 8, 9)] + [((x, 1), (x, 12), "zombie") for x in (3, 4, 5, 6, 7, 8, 9)]
            c = case(f"nav.vehicle.{script.split('.')[1]}.{facing}", "N12", f"{script} on the square (6, 6) facing {facing}",
                     {"things": [{"kind": "vehicle", "x": 6, "y": 6, "script": script, "facing": facing}]}, paths)
            c["settle"] = 30
            cases.append(c)
    return cases


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write("arena_vehicles.jsonl", vehicle_cases())
    write("map_openings.jsonl", map_opening_cases())
    write("map_levels.jsonl", map_level_cases())
    write("map_distance.jsonl", map_distance_cases())
    write("arena_corner_solid.jsonl", corner_solid_cases())
    write("arena_lines.jsonl", object_line_cases())
    write("arena_openings.jsonl", opening_cases())
    write("arena_loops.jsonl", loop_cost_cases())
    write("arena_hairpin.jsonl", hairpin_cases())
    write("arena_farroom.jsonl", far_room_cases())
    write("arena_failures.jsonl", failure_cases())
    write("arena_characters.jsonl", character_cases())
    write("arena_spiral.jsonl", spiral_cases())
    write("arena_cost_series.jsonl", series_cost_cases() + series_square_cases())
    write("arena_ties.jsonl", tie_cases())
    write("arena_diag_pieces.jsonl", diag_piece_cases())
    write("arena_vehicle_hulls.jsonl", vehicle_hull_cases())
    write("arena_animals.jsonl", animal_cases() + animal_cost_cases())
    write("arena_stairs.jsonl", stairs_cases())
    write("arena_stairs_flights.jsonl", stairs_flight_cases())
    write("arena_tie_hook.jsonl", tie_hook_cases())
    write("arena_chunk_scan.jsonl", chunk_scan_cases())
    write("arena_window_hook.jsonl", window_hook_cases())
    write("arena_window_pocket.jsonl", window_pocket_cases())
    write("arena_los_tight.jsonl", tight_cases())
    main_original()


if __name__ == "__main__":
    main()
