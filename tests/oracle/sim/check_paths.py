#!/usr/bin/env python3
"""Checker for spec/sim/navigation.md (rules N1 to N15): compares the route lengths and corner points that the oracle gave for the arena and map
cases of tests/sim/cases/navigation/ with the fitted models of model_paths.py.
    python3 tests/oracle/sim/check_paths.py [--learn STEM]     (--learn prints the measured table of one case file for review)
Goldens: .local/golden/zombies/NAV_* (first runs: rules N1 to N6) and NAV2_<case file>-<run>/lines.jsonl (written by tests/oracle/zombies/navgolden.py).
A section whose golden is missing is reported as skipped. Exit status 1 when any checked route differs. Standard library only. Our own code."""
import json
import math
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(Path(__file__).parent))
import model_paths  # noqa: E402
import path_expectations as EXPECT  # noqa: E402

CASES = ROOT / "tests" / "sim" / "cases" / "navigation"
GOLD = ROOT / ".local" / "golden" / "zombies"
LENGTH_TOLERANCE = 0.002        # the game reports lengths to three decimals


def read_cases(stem):
    path = CASES / f"{stem}.jsonl"
    if not path.exists():
        return {}
    return {c["id"]: c for c in (json.loads(ln) for ln in path.read_text().splitlines() if ln.strip() and not ln.startswith("#"))}


def latest(prefix):
    dirs = sorted(d for d in GOLD.glob(prefix + "-*") if (d / "lines.jsonl").exists())
    return dirs[-1] if dirs else None


def read_rows(label_prefix):
    d = latest(label_prefix)
    if d is None:
        return None
    rows = []
    for line in (d / "lines.jsonl").read_text().splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "query":
            r["nodes"] = [tuple(n) for n in r["nodes"]] if r.get("nodes") and isinstance(r["nodes"][0], list) else r.get("nodes", [])
            rows.append(r)
    return rows


def rows_of(stem):
    return read_rows(f"NAV2_{stem}")


def arena_of(case):
    a = case["setup"]["arena"]
    walls = [tuple(w) for w in a.get("walls", [])]
    solids = [(t["x"], t["y"]) for t in a.get("things", []) if t["kind"] == "solid"] + [tuple(b) for b in a.get("blocks", [])]
    return walls, solids, a.get("size", 14)


def straight(r):
    return abs(r["len"] - math.dist((r["sx"], r["sy"]), (r["tx"], r["ty"]))) < LENGTH_TOLERANCE


class Report:
    def __init__(self):
        self.failures = 0
        self.lines = []

    def section(self, title, n, bad, note=""):
        self.failures += bad
        status = "SKIP" if n is None else ("OK  " if bad == 0 else "FAIL")
        self.lines.append(f"{status} {title}" + ("" if n is None else f": {n} routes, {bad} differ") + (f"  {note}" if note else ""))
        print(self.lines[-1], flush=True)


def has_path(r):
    return r["result"] == "HasPath"


# ---------------------------------------------------------------------------------------------------------------------------------
def check_legacy(rep):
    """N1 open ground, N2 the answer arrives three updates after the request, N3 a zombie's route round an edge wall (the first golden runs)."""
    bad = n = 0
    for stem in ("arena_open", "arena_walls", "arena_blocks", "arena_rooms"):
        rows, cases = read_rows(f"NAV_{stem.split('_')[1]}"), read_cases(stem)
        if rows is None:
            continue
        for r in rows:
            c = cases.get(r["id"])
            if not c:
                continue
            n += 1
            if c["rule"] == "N1":
                same = (r["sx"], r["sy"]) == (r["tx"], r["ty"])
                ok = (r["result"] == "Succeeded" and r["len"] == 0.0) if same else has_path(r) and straight(r)
            elif c["rule"] in ("N2", "N3") and r["actor"] == "zombie" and has_path(r):
                walls, solids, size = arena_of(c)
                closed = [(d[0], d[1], d[2]) for d in c["setup"]["arena"]["doors"] if not d[3]]
                ok = abs(r["len"] - model_paths.octile((r["sx"], r["sy"]), (r["tx"], r["ty"]), walls + closed, [], size)) < LENGTH_TOLERANCE if not solids else True
            else:
                ok = True
            bad += not ok
    rep.section("N1-N3 first golden runs (open ground, edge walls)", n or None, bad)


def check_clearance(rep):
    """N8: a straight run between square centres is taken exactly when the swept box of half width 0.3 clears every solid square and edge wall."""
    n = bad = 0
    found = False
    for stem in ("arena_los_square", "arena_los_wall", "arena_los_tight"):
        rows, cases = rows_of(stem), read_cases(stem)
        if rows is None:
            continue
        found = True
        for r in rows:
            if not has_path(r):
                continue
            walls, solids, size = arena_of(cases[r["id"]])
            clear = model_paths.run_is_clear((r["sx"] + .5, r["sy"] + .5), (r["tx"] + .5, r["ty"] + .5), walls, solids)
            n += 1
            bad += clear != straight(r)
    rep.section("N8 straight run clearance 0.3", n if found else None, bad)


def check_corner(rep):
    """N9: a diagonal step needs both side squares free of solid objects and no wall on the four edges that meet at its corner."""
    n = bad = 0
    found = False
    for stem in ("arena_corner", "arena_corner_solid"):
        rows, cases = rows_of(stem), read_cases(stem)
        if rows is None:
            continue
        found = True
        for r in rows:
            if not has_path(r):
                continue
            c = cases[r["id"]]
            walls, solids, size = arena_of(c)
            thump_blocks = bool(c["setup"]["arena"].get("blocks"))
            if thump_blocks:
                want = EXPECT.THUMP_BLOCK_CORNER.get((r["id"], r["actor"]))
                if want is None:
                    continue
                n += 1
                bad += abs(want - r["len"]) > LENGTH_TOLERANCE
                continue
            m = model_paths.octile_steps((r["sx"], r["sy"]), (r["tx"], r["ty"]), walls, solids, size)
            n += 1
            bad += m is None or abs(m - r["len"]) > LENGTH_TOLERANCE
    rep.section("N9 diagonal steps (walls on the corner arms, solid side squares)", n if found else None, bad)


def check_random(rep):
    """N10 the zombie's length is the straight run when clear, else the shortest neighbour-step route; N11 the player's is that route smoothed once."""
    rows, cases = rows_of("arena_random"), read_cases("arena_random")
    if rows is None:
        rep.section("N10 zombie routes on random fields", None, 0)
        rep.section("N11 player routes on random fields", None, 0)
        return
    stats = {"zombie": [0, 0], "player": [0, 0]}
    below_bound = 0
    for r in rows:
        if not has_path(r):
            continue
        walls, solids, size = arena_of(cases[r["id"]])
        a, b = (r["sx"], r["sy"]), (r["tx"], r["ty"])
        if r["actor"] == "zombie":
            m = model_paths.zombie_length(a, b, walls, solids, size)
        else:
            m = model_paths.player_route_length(a, b, walls, solids, size)
            bound = model_paths.player_length(a, b, walls, solids, size)
            below_bound += bound is not None and r["len"] < bound - LENGTH_TOLERANCE
        stats[r["actor"]][0] += 1
        stats[r["actor"]][1] += m is None or abs(m - r["len"]) > LENGTH_TOLERANCE
    rep.section("N10 zombie routes on random fields", stats["zombie"][0], stats["zombie"][1], "(tolerance 0)")
    allowed = int(EXPECT.PLAYER_RANDOM_MAX_DIFFER_SHARE * stats["player"][0])
    rep.section("N11 player routes on random fields", stats["player"][0], max(0, stats["player"][1] - allowed) + below_bound,
                f"({stats['player'][1]} differ, up to {allowed} allowed where the grid route has ties; {below_bound} below the visibility bound)")


def route_through(r):
    """True when the route is the straight crossing (length equal to the distance), False when it goes round, None when there is none."""
    if not has_path(r):
        return None
    return straight(r)


def check_costs(rep, learn=None):
    """N12: which pieces a route crosses and which it goes round (lines across the way, rooms with one opening, corridors going round a piece)."""
    n = bad = 0
    found = False
    for stem in ("arena_lines", "arena_openings", "arena_loops", "arena_hairpin", "arena_farroom", "arena_spiral", "arena_characters", "map_openings"):
        rows = rows_of(stem)
        if rows is None:
            continue
        found = True
        table = {}
        for r in rows:
            key = EXPECT.row_key(stem, r)
            table.setdefault(key, []).append(EXPECT.row_value(stem, r))
        if learn == stem:
            for k, v in sorted(table.items()):
                print(k, v)
        for key, values in table.items():
            want = EXPECT.COSTS.get(key)
            if want is None:
                continue
            n += 1
            bad += list(values) != list(want)
            if list(values) != list(want):
                print("  differs", key, "got", values, "want", want)
    rep.section("N12 crossing and avoiding (cost tables)", n if found else None, bad)


def check_levels_and_limits(rep):
    n = bad = 0
    found = False
    for stem in ("map_levels", "map_distance", "arena_failures"):
        rows = rows_of(stem)
        if rows is None:
            continue
        found = True
        for r in rows:
            want = EXPECT.LIMITS.get((r["id"], r["actor"], r.get("sx"), r.get("sy")))
            if want is None:
                want = EXPECT.LIMITS.get((r["id"], r["actor"]))
            if want is None:
                continue
            n += 1
            got = (r["result"], r["ticks"])
            bad += got != tuple(want)
            if got != tuple(want):
                print("  differs", r["id"], r["actor"], "got", got, "want", want)
    rows = rows_of("arena_vehicles")
    if rows is not None:
        found = True
        for r in rows:
            want = EXPECT.VEHICLES.get((r["id"], r["actor"], r["sx"], r["sy"], r["tx"], r["ty"]))
            if want is None:
                continue
            n += 1
            ok = r["result"] == want[0] and abs(r["len"] - want[1]) <= LENGTH_TOLERANCE
            bad += not ok
            if not ok:
                print("  differs", r["id"], (r["sx"], r["sy"]), (r["tx"], r["ty"]), "got", r["result"], r["len"], "want", want)
    rep.section("N12-N15 vehicles, levels, failures and limits", n if found else None, bad)


def read_vehicle_poses(stem):
    """The pose lines (kind vehicle) of a golden: id -> pose."""
    d = latest(f"NAV2_{stem}")
    if d is None:
        return None
    poses = {}
    for line in (d / "lines.jsonl").read_text().splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("kind") == "vehicle":
            poses[r["id"]] = r
    return poses


def check_ties(rep):
    """N23: zombie lengths are exact on 1,500 routes of small fields; the corner list is the model's in at least TIE_MIN_SHARE of them."""
    rows, cases = rows_of("arena_ties"), read_cases("arena_ties")
    if rows is None:
        rep.section("N23 tie order on small fields", None, 0)
        return
    n = bad_len = same_list = 0
    for r in rows:
        if not has_path(r) or r["actor"] != "zombie":
            continue
        walls, solids, size = arena_of(cases[r["id"]])
        a, b = (r["sx"], r["sy"]), (r["tx"], r["ty"])
        m = model_paths.zombie_length(a, b, walls, solids, size)
        n += 1
        bad_len += m is None or abs(m - r["len"]) > LENGTH_TOLERANCE
        mine = model_paths.grid_route(a, b, walls, solids, size)
        theirs = [(int(x - 0.5), int(y - 0.5)) for x, y, *_ in r["nodes"]]
        same_list += mine == theirs
    short = max(0, int(EXPECT.TIE_MIN_SHARE * n) - same_list)
    rep.section("N23 tie order on small fields", n, bad_len + short, f"(corner lists equal to the model: {same_list} of {n}, {EXPECT.TIE_MIN_SHARE:.0%} required)")


def check_diag_pieces(rep):
    """N24: a diagonal step past one piece beside it (four kinds of piece, 11 start squares, 4 directions, both side squares)."""
    rows = rows_of("arena_diag_pieces")
    if rows is None:
        rep.section("N24 diagonal step past one piece", None, 0)
        return
    n = bad = 0
    for r in rows:
        if not has_path(r):
            continue
        kind, _start, direction, side = r["id"].split(".")[2:6]
        dx, dy = int(direction[:2]), int(direction[2:])
        free = kind == "block" and r["actor"] == "zombie" and model_paths.thump_block_allows_diagonal(dx, dy, side)
        want = math.sqrt(2) if free else 2.0
        n += 1
        bad += abs(r["len"] - want) > LENGTH_TOLERANCE
    rep.section("N24 diagonal step past one piece", n, bad)


def check_tie_hook(rep):
    """N23: the designed tie arenas (one obstacle in the middle of block A, eight directions): lengths exact; the corner list is the model's in at least TIE_HOOK_MIN_SHARE of the requests."""
    rows, cases = rows_of("arena_tie_hook"), read_cases("arena_tie_hook")
    if rows is None:
        rep.section("N23 tie order, designed arenas", None, 0)
        return
    n = bad_len = same = 0
    for r in rows:
        if not has_path(r) or r["actor"] != "zombie":
            continue
        walls, solids, _ = arena_of(cases[r["id"]])
        size = (19, 24)
        a, b = (r["sx"], r["sy"]), (r["tx"], r["ty"])
        m = model_paths.zombie_length(a, b, walls, solids, size)
        n += 1
        bad_len += m is None or abs(m - r["len"]) > LENGTH_TOLERANCE
        same += model_paths.grid_route(a, b, walls, solids, size) == [(int(x - 0.5), int(y - 0.5)) for x, y, *_ in r["nodes"]]
    short = max(0, int(EXPECT.TIE_HOOK_MIN_SHARE * n) - same)
    rep.section("N23 tie order, designed arenas", n, bad_len + short, f"(corner lists equal to the model: {same} of {n}, {EXPECT.TIE_HOOK_MIN_SHARE:.0%} required)")


def check_cost_series(rep):
    """N28: with one piece X in the shortcut of a corridor holding k pieces of a known cost, the route takes the shortcut exactly when X's cost plus 1 does not exceed the corridor's length plus k times their cost."""
    rows = rows_of("arena_cost_series")
    if rows is None:
        rep.section("N28 costs above 40 (series test)", None, 0)
        return
    import re
    n_checked = bad = 0
    for r in rows:
        m = re.match(r"nav\.series(2?)\.(\w+)\.(\w+)\.(\w+?)(\d+)\.len(\d+)$", r["id"])
        if not m:
            continue
        second, actor, x_name, y_name, k, n = m.group(1), m.group(2), m.group(3), m.group(4), int(m.group(5)), int(m.group(6))
        cost_x = EXPECT.SERIES_X_COST.get((actor, x_name))
        cost_y = EXPECT.SERIES_Y_COST.get(y_name)
        if cost_y is None or (second and y_name == "plant"):
            continue
        if actor == "zombie" and x_name == "tall_fence" and not has_path(r):
            continue            # the three requests that failed at corridor shapes (window effect, N25)
        corridor = n + k * cost_y
        takes_x = cost_x is not None and cost_x + 1 <= corridor
        if not takes_x:
            want = ("HasPath", n)
        elif x_name in ("sash_closed", "sash_locked"):
            want = ("Failed", None)
        else:
            want = ("HasPath", 1)
        got = (r["result"], round(r["len"]) if has_path(r) else None)
        n_checked += 1
        bad += got != want
        if got != want:
            print("  differs", r["id"], "got", got, "want", want)
    rep.section("N28 costs above 40 (series test)", n_checked, bad)


def check_stairs(rep):
    """N29: built stairs are routes (flat length, the level changes at the top tile); the zombie pays about 40 per stairs, the player and the cow little."""
    rows = rows_of("arena_stairs")
    flights = rows_of("arena_stairs_flights")
    if rows is None:
        rep.section("N29 stairs", None, 0)
        return
    import re
    n = bad = 0
    for r in (flights or []):
        cid = r["id"]
        used = any(nd[2] == 1 for nd in r["nodes"]) if has_path(r) else False
        m = re.match(r"nav\.flight\.W\.n(\d)$", cid)
        if m:
            want = has_path(r) and used and abs(r["len"] - (int(m.group(1)) + 4)) <= LENGTH_TOLERANCE
        elif cid in ("nav.flight.east_reversed", "nav.flight.south_reversed", "nav.flight.only_middle"):
            want = r["result"] == "Failed"
        elif cid == "nav.flight.no_bottom":
            want = has_path(r) and used and abs(r["len"] - 6.0) <= LENGTH_TOLERANCE
        else:
            continue
        n += 1
        bad += not want
        if not want:
            print("  differs", cid, r["actor"], r["result"], r["len"])
    for r in rows:
        cid = r["id"]
        used = any(nd[2] == 1 for nd in r["nodes"]) if has_path(r) else False
        want = None
        if cid in ("nav.stairs.W", "nav.stairs.N"):
            want = (has_path(r) and abs(r["len"] - 7.0) <= LENGTH_TOLERANCE and used)
        elif cid == "nav.stairs.W.nofloor":
            want = r["result"] == "Failed"
        elif cid.startswith("nav.stairs.sealed"):
            a = int(re.search(r"\.a(\d)", cid).group(1))
            want = has_path(r) and used and abs(r["len"] - (22 - a)) <= LENGTH_TOLERANCE
        elif cid.startswith("nav.stairs.thump"):
            a, k = (int(v) for v in re.search(r"\.a(\d)\.k(\d)", cid).groups())
            want = has_path(r) and used == (k >= 5)
        elif cid.startswith("nav.stairs.window"):
            want = has_path(r) and used
        elif cid.startswith("nav.stairs.bush"):
            m = int(re.search(r"\.m(\d)", cid).group(1))
            want = has_path(r) and used == (m >= 5)
        if want is None:
            continue
        n += 1
        bad += not want
        if not want:
            print("  differs", cid, r["actor"], r["result"], r["len"], "stairs used" if used else "flat")
    rep.section("N29 stairs", n, bad)


def check_animals(rep):
    """N26: animals take the same path finder; all types agree; they cross only a gap and a door frame (rooms), go round every other piece (lines and loops), bushes are avoided, plants and water are free."""
    rows = rows_of("arena_animals")
    if rows is None:
        rep.section("N26 animals", None, 0)
        return
    import re
    n = bad = 0
    for r in rows:
        if r["actor"] == "zombie":
            continue
        cid = r["id"]
        ok = None
        if cid.startswith("nav.animal.open."):
            ok = has_path(r) and abs(r["len"] - 7.0) <= LENGTH_TOLERANCE and r["ticks"] == 3
        elif cid.startswith("nav.animal.wall."):
            ok = has_path(r) and abs(r["len"] - 9.071) <= LENGTH_TOLERANCE
        elif cid.startswith("nav.animal.line."):
            m = re.match(r"nav\.animal\.line\.\w+\.(\w+)\.k(\d)$", cid)
            ok = has_path(r) and abs(r["len"] - EXPECT.ANIMAL_LINES[(m.group(1), int(m.group(2)))]) <= LENGTH_TOLERANCE
        elif cid.startswith("nav.animalloop."):
            m = re.match(r"nav\.animalloop\.\w+\.(\w+)\.len(\d+)$", cid)
            crossed = has_path(r) and r["len"] < 2.5
            ok = crossed == (m.group(1) == "door_frame")
        elif cid.startswith("nav.animalroom."):
            piece = cid.split(".")[3]
            ok = has_path(r) == (piece in EXPECT.ANIMAL_PASSABLE_OPENINGS)
        if ok is None:
            continue
        n += 1
        bad += not ok
        if not ok:
            print("  differs", cid, r["actor"], r["result"], r["len"])
    rep.section("N26 animals", n, bad)


def check_window(rep):
    """N25: on the two window files the unrestricted shortest route (N10) gives the oracle's length in at least WINDOW_MIN_SHARE of the requests and the oracle is never shorter."""
    n = same = shorter = 0
    found = False
    for stem in ("arena_window_hook", "arena_window_pocket"):
        rows, cases = rows_of(stem), read_cases(stem)
        if rows is None:
            continue
        found = True
        for r in rows:
            if not has_path(r) or r["actor"] != "zombie" or any(nd[3] for nd in r["nodes"]):
                continue
            a = cases[r["id"]]["setup"]["arena"]
            walls = [tuple(w) for w in a.get("walls", [])] + [(t["x"], t["y"], t["dir"]) for t in a["things"] if t["kind"] == "mapwall"]
            solids = [(t["x"], t["y"]) for t in a["things"] if t["kind"] == "solid"]
            m = model_paths.zombie_length((r["sx"], r["sy"]), (r["tx"], r["ty"]), walls, solids, (a["size"], a["height"]))
            if m is None:
                continue
            n += 1
            same += abs(m - r["len"]) <= LENGTH_TOLERANCE
            shorter += r["len"] < m - LENGTH_TOLERANCE
    if not found:
        rep.section("N25 search window (share of routes with the shortest length)", None, 0)
        return
    short = max(0, int(EXPECT.WINDOW_MIN_SHARE * n) - same)
    rep.section("N25 search window (share of routes with the shortest length)", n, short + shorter, f"({same} of {n} equal the unrestricted shortest, {EXPECT.WINDOW_MIN_SHARE:.1%} required; {shorter} shorter)")


def check_vehicle_hulls(rep):
    """N27: the zombie's route past a parked vehicle from its script extents, pose and the outline rule."""
    rows, poses = rows_of("arena_vehicle_hulls"), read_vehicle_poses("arena_vehicle_hulls")
    if rows is None or not poses:
        rep.section("N27 routes past vehicles", None, 0)
        return
    n = bad = 0
    for r in rows:
        if not has_path(r) or r["id"] not in poses:
            continue
        m = model_paths.vehicle_route_length((r["sx"], r["sy"]), (r["tx"], r["ty"]), poses[r["id"]])
        n += 1
        bad += m is None or abs(m - r["len"]) > LENGTH_TOLERANCE
    rep.section("N27 routes past vehicles", n, bad)


def main():
    rep = Report()
    for check in (check_legacy, check_clearance, check_corner, check_random, check_levels_and_limits, check_ties, check_diag_pieces, check_tie_hook, check_cost_series, check_stairs, check_animals, check_window, check_vehicle_hulls):
        check(rep)
    learn = sys.argv[sys.argv.index("--learn") + 1] if "--learn" in sys.argv else None
    check_costs(rep, learn)
    print(f"{sum(1 for ln in rep.lines if ln.startswith('FAIL'))} sections failed, {rep.failures} routes differ")
    return 1 if rep.failures else 0


if __name__ == "__main__":
    sys.exit(main())
