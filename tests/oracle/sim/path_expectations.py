"""Measured tables that tests/oracle/sim/check_paths.py compares the goldens with (spec writer, our own code): which pieces a route crosses and which
it goes round, for the cases of tests/sim/cases/navigation/. Each entry is one row of the oracle's answers, kept as a letter per case: T crosses
(length equal to the straight distance), a goes round, F no route. `learn` regenerates the tables in path_tables.json from a golden when a table has to be refreshed
after a deliberate change of a case file:   python3 tests/oracle/sim/path_expectations.py learn"""
import json
import math
import re
import sys
from pathlib import Path

PLAYER_RANDOM_MAX_DIFFER_SHARE = 0.03      # random fields: up to 3 percent of the player's routes differ (ties of the grid route); measured 5 of 360
SEQUENCE_STEMS = ("arena_lines", "arena_loops", "arena_hairpin", "arena_farroom", "arena_spiral", "arena_characters")


def letter(r):
    if r["result"] != "HasPath":
        return "F"
    direct = math.dist((r["sx"], r["sy"]), (r["tx"], r["ty"]))
    return "T" if r["len"] <= direct + 0.01 else "a"


def row_key(stem, r):
    parts = r["id"].split(".")
    if stem in SEQUENCE_STEMS:
        return (stem, parts[2], r["actor"])
    return (stem, ".".join(parts[2:]), r["actor"], (r["sx"], r["sy"]))


def row_value(stem, r):
    return letter(r)


TABLES = Path(__file__).with_name("path_tables.json")


def _key(text):
    return tuple(tuple(x) if isinstance(x, list) else x for x in json.loads(text))


def _load():
    if not TABLES.exists():
        return {}, {}, {}, {}
    raw = json.loads(TABLES.read_text())
    costs = {_key(k): v for k, v in raw["costs"].items()}
    thump = {_key(k): v for k, v in raw["thump_block_corner"].items()}
    limits = {_key(k): v for k, v in raw["limits"].items()}
    vehicles = {_key(k): v for k, v in raw.get("vehicles", {}).items()}
    return costs, thump, limits, vehicles


COSTS, THUMP_BLOCK_CORNER, LIMITS, VEHICLES = _load()


def learn():
    """Rebuilds path_tables.json from the latest goldens (use after a deliberate change of a case file, and review the diff against the spec)."""
    sys.path.insert(0, str(Path(__file__).parent))
    import check_paths as C  # noqa: E402
    costs, thump, limits = {}, {}, {}
    for stem in ("arena_lines", "arena_openings", "arena_loops", "arena_hairpin", "arena_farroom", "arena_spiral", "arena_characters", "map_openings"):
        for r in C.rows_of(stem) or []:
            costs.setdefault(json.dumps(list(row_key(stem, r))), []).append(row_value(stem, r))
    cases = C.read_cases("arena_corner")
    for r in C.rows_of("arena_corner") or []:
        if cases[r["id"]]["setup"]["arena"].get("blocks") and r["result"] == "HasPath":
            thump[json.dumps([r["id"], r["actor"]])] = r["len"]
    for stem in ("map_levels", "map_distance", "arena_failures"):
        for r in C.rows_of(stem) or []:
            limits[json.dumps([r["id"], r["actor"], r["sx"], r["sy"]])] = [r["result"], r["ticks"]]
    vehicles = {}
    for r in C.rows_of("arena_vehicles") or []:
        vehicles[json.dumps([r["id"], r["actor"], r["sx"], r["sy"], r["tx"], r["ty"]])] = [r["result"], round(r["len"], 3)]
    TABLES.write_text(json.dumps({"costs": costs, "thump_block_corner": thump, "limits": limits, "vehicles": vehicles}, indent=0, sort_keys=True) + "\n")
    print("wrote", TABLES, len(costs), len(thump), len(limits), len(vehicles))


if __name__ == "__main__":
    if sys.argv[1:] == ["learn"]:
        learn()
