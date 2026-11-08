#!/usr/bin/env python3
"""Compare step of the nav_paths harness: the Rust path finder (pz-nav) against the stock game's routes.

    python3 tools/parity/nav_paths/compare.py [--engine DIR] [--show]

The engine side is `cargo run -p pz-nav --example nav_probe`, which writes the answers to the navigation case files in the format of
the oracle goldens (`NAV2_<case file>-rust/lines.jsonl`). Two comparisons, both from the research checker `tests/oracle/sim/check_paths.py`
(imported, not copied):

  A. the checker itself, run on the engine's rows instead of the oracle's: every section (N1 to N3, N8 to N15) must have the same
     number of differing routes as the Python model has on the oracle (0 everywhere, the player's random-field ties within the allowed share);
  B. the engine's rows against the oracle's rows one by one (result, updates until the answer, length, corner list): the counts are printed per
     case file and the gates below are held.

Exit status 0: both hold. 1: a gate fails. 3: the oracle goldens or the engine's rows are missing (BLOCKED).
Python 3.11+, standard library only. Our own code.
"""
import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "sim"))
import check_paths as C  # noqa: E402

ENGINE = engine_out(ROOT) / "nav_paths"
LENGTH_TOLERANCE = C.LENGTH_TOLERANCE
# Case files the engine does not build (they need the real map): reported, not compared.
NEEDS_MAP = ("map_levels",)
# Comparison A: sections of the checker whose differing routes are known and named (title prefix: how many, why). Everything else must be 0.
KNOWN_DIFFERENCES = {
    "N12-N15 vehicles": (52, "arena_vehicles: the parked vehicles stood at a tilt that was not recorded for that run (the pose lines exist for arena_vehicle_hulls "
                             "only, where the vehicle outline rule N27 agrees on all 616 routes); the engine is given the pose of the hull run of the same "
                             "script and facing, so 52 of the 112 routes differ by the tilt (0.01 to 0.2)"),
    "N12 crossing and avoiding": (1, "the spiral corridor of 17 squares is crossed early at the place of the golden (spec Q3, sim.nav.spiral.001)"),
}
# Comparison B: rows whose result or updates may differ from the oracle's, per case file (count, reason).
KNOWN_ANSWER_DIFFERENCES = {
    "arena_vehicle_hulls": (1, "SportsCar.S, request 13: the oracle answered after 4 updates, all the others after 3 (a busy path-finder thread; spec N15)"),
}
# Comparison B, the least number of rows per case file whose length agrees with the oracle's (default: all). The misses are the oracle's
# own: the player's route where the grid route has ties (N11, 5 of 360 random routes, 5 of 2,072 wall tests, 1 of 984 square tests), the
# long route that depends on the place (Q2: farroom n6; Q3: spiral d17) and the vehicles of arena_lines and arena_vehicles, whose tilt was not
# recorded in those runs (6 and 52 routes; above). The files whose case needs the real map (map_*) are stand-ins and only their answers are gated.
LENGTH_GATES = {
    "arena_los_square": 983, "arena_los_wall": 2067, "arena_random": 715, "arena_lines": 378, "arena_farroom": 95, "arena_spiral": 29,
    "arena_vehicles": 60, "map_openings": 0, "map_distance": 0, "map_levels": 0,
}


def golden_rows(stem):
    rows = C.read_rows(f"NAV2_{stem}")
    return None if rows is None else {(r["id"], r["qi"]): r for r in rows}


def engine_rows(stem, engine):
    old = C.GOLD
    C.GOLD = engine
    try:
        rows = C.read_rows(f"NAV2_{stem}")
    finally:
        C.GOLD = old
    return None if rows is None else {(r["id"], r["qi"]): r for r in rows}


def same_corners(a, b):
    return len(a) == len(b) and all(
        math.dist(p[:2], q[:2]) <= LENGTH_TOLERANCE and p[2] == q[2] and p[3] == q[3] for p, q in zip(a, b))


def compare_stem(stem, engine, show):
    """(rows compared, result and updates agree, length agrees, corner list agrees) for one case file."""
    gold, ours = golden_rows(stem), engine_rows(stem, engine)
    if gold is None or ours is None:
        return None
    n = answers = lengths = corners = 0
    for key, mine in ours.items():
        theirs = gold.get(key)
        if theirs is None:
            continue
        n += 1
        answers += (mine["result"], mine["ticks"]) == (theirs["result"], theirs["ticks"])
        found = theirs["result"] == "HasPath"
        same_length = (mine["result"] == theirs["result"]) and (not found or abs(mine["len"] - theirs["len"]) <= LENGTH_TOLERANCE)
        lengths += same_length
        corners += same_length and (not found or same_corners(mine["nodes"], theirs["nodes"]))
        if show and not same_length:
            print("   length differs", key, "ours", mine["result"], mine["len"], "oracle", theirs["result"], theirs["len"])
    return n, answers, lengths, corners


class RecordingReport(C.Report):
    """The checker's report, remembering each section's title and number of differing routes."""

    def __init__(self):
        super().__init__()
        self.sections = []

    def section(self, title, n, bad, note=""):
        self.sections.append((title, n, bad))
        super().section(title, n, bad, note)


def unexpected_differences(report):
    """The sections whose differing routes exceed what KNOWN_DIFFERENCES names."""
    problems = []
    for title, n, bad in report.sections:
        allowed = next((count for prefix, (count, _) in KNOWN_DIFFERENCES.items() if title.startswith(prefix)), 0)
        if bad > allowed:
            problems.append(f"{title}: {bad} routes differ, {allowed} are known")
    return problems


def run_checker_on_engine_rows(engine):
    """Comparison A: check_paths.py on the engine's rows."""
    old = C.GOLD
    C.GOLD = engine
    try:
        report = RecordingReport()
        for name, check in list(vars(C).items()):      # every check_* section of the checker, in its order
            if name.startswith("check_") and callable(check):
                check(report)
    finally:
        C.GOLD = old
    return report


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", type=Path, default=ENGINE)
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    engine = args.engine
    if not list(C.GOLD.glob("NAV2_arena_open-*")) or not list(engine.glob("NAV2_arena_open-*")):
        print("result: BLOCKED (oracle goldens .local/golden/zombies/NAV2_* or the engine rows are missing)")
        return 3
    print("A. check_paths.py on the engine's rows (the same sections and counts as on the oracle's)")
    report = run_checker_on_engine_rows(engine)
    print("B. engine against oracle, row by row")
    totals = [0, 0, 0, 0]
    failed_gates = []
    for stem in C_STEMS:
        counts = compare_stem(stem, engine, args.show)
        if counts is None:
            print(f"   {stem}: skipped" + (" (needs the real map)" if stem in NEEDS_MAP else " (no rows)"))
            continue
        n, answers, lengths, corners = counts
        totals = [t + c for t, c in zip(totals, counts)]
        print(f"   {stem}: {n} rows, answers {answers}, lengths {lengths}, corner lists {corners}")
        allowed_answers = KNOWN_ANSWER_DIFFERENCES.get(stem, (0, ""))[0]
        if n - answers > allowed_answers:
            failed_gates.append(f"{stem}: {n - answers} rows differ in result or updates, {allowed_answers} are known")
        gate = LENGTH_GATES.get(stem, n)
        if lengths < gate:
            failed_gates.append(f"{stem}: lengths {lengths} below the gate {gate}")
    print(f"   total: {totals[0]} rows, answers {totals[1]}, lengths {totals[2]}, corner lists {totals[3]}")
    failed_gates += unexpected_differences(report)
    for prefix, (count, why) in KNOWN_DIFFERENCES.items():
        print(f"   known: {prefix}: up to {count} routes: {why}")
    for stem, (count, why) in KNOWN_ANSWER_DIFFERENCES.items():
        print(f"   known: {stem}: up to {count} rows: {why}")
    for gate in failed_gates:
        print("   FAIL", gate)
    ok = not failed_gates
    print(f"result: {'PASS' if ok else 'FAIL'}: {totals[0]} rows, {totals[2]} lengths and {totals[3]} corner lists agree with the oracle; "
          f"{report.failures} routes differ in the checker's sections (all known)" if ok else f"{len(failed_gates)} gates fail")
    return 0 if ok else 1


C_STEMS = [
    "arena_open", "arena_walls", "arena_blocks", "arena_rooms", "arena_los_square", "arena_los_wall", "arena_los_tight", "arena_corner",
    "arena_corner_solid", "arena_random", "arena_lines", "arena_openings", "arena_loops", "arena_hairpin", "arena_farroom",
    "arena_spiral", "arena_characters", "arena_failures", "arena_ties", "arena_diag_pieces", "arena_vehicles", "arena_vehicle_hulls",
    "map_openings", "map_levels", "map_distance",
]

if __name__ == "__main__":
    sys.exit(main())
