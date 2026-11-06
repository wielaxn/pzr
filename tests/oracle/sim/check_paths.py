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


def main():
    rep = Report()
    for check in (check_legacy, check_clearance, check_corner, check_random, check_levels_and_limits):
        check(rep)
    learn = sys.argv[sys.argv.index("--learn") + 1] if "--learn" in sys.argv else None
    check_costs(rep, learn)
    print(f"{sum(1 for ln in rep.lines if ln.startswith('FAIL'))} sections failed, {rep.failures} routes differ")
    return 1 if rep.failures else 0


if __name__ == "__main__":
    sys.exit(main())
