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
    write("arena_los_tight.jsonl", tight_cases())
    main_original()


if __name__ == "__main__":
    main()
