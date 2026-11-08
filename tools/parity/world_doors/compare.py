#!/usr/bin/env python3
"""Compare step of the world_doors harness: the Rust rules for doors, windows and barricades against the stock game's answers.

    python3 tools/parity/world_doors/compare.py --prepare     writes the scenes for the probe
    python3 tools/parity/world_doors/compare.py [--show]      reads the probe's rows and holds them to the golden and the checker

The scenes come from the ids of the case lines (`tests/sim/cases/doors_containers/all.jsonl`): `dc.edge.<door|window>.<n|w>.<state>`,
`dc.bar.<kind>...` and `dc.doorsprite.<sprite>`. The probe is `crates/plugins/simulation/nav/examples/world_doors_probe`. Three comparisons:

  A. the engine's answer of each case against the golden's (`dc_cases`), field by field;
  B. the research checker's own sections (`check_doors_containers.py`: `case_edges`, `case_barricades`, imported, not copied) run on the engine's
     answers in place of the oracle's, so a section here is the checker's test of the model run on the Rust rules;
  C. the path finder's piece on a door's edge, which the case lines do not ask (spec doors-windows D5, navigation N12): a door is a door in every state.

Exit status 0: every comparison holds. 1: one fails. 3: the golden or the probe's rows are missing (BLOCKED).
Python 3.11+, standard library only. Our own code.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "sim"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "doors_containers"))
import check_doors_containers as C  # noqa: E402
import simcheck  # noqa: E402

D = C.D
ENGINE = engine_out(ROOT) / "world_doors"
SCENARIOS = ENGINE / "scenarios.jsonl"
ROWS = ENGINE / "rows.jsonl"
CASES = ROOT / "tests" / "sim" / "cases" / "doors_containers" / "all.jsonl"
BLOCKED = 3

# What the engine does not keep yet, with the reason; the comparison fills the field from the model's constant and says so in its report.
NOT_MODELLED = {
    "window health (last field of a window edge case)": "a window's health is a sprite property (W2) that only the combat step reads; no state holds it yet",
    "door health and force-locked (first, second and last fields of a door sprite case)": "the same: door health by sprite (D2) is for the combat step",
}

# Spec doors-windows D1b/W1: states by name -> the changes that bring a fresh object to them (carpentry 0, plank condition 10 as in the cases).
PLANK = {"op": "plank", "condition": 10, "carpentry": 0}
METAL = {"op": "metal", "carpentry": 0, "welding": 0}
BARS = {"op": "bars", "carpentry": 0, "welding": 0}
OPEN = {"op": "open"}
DOOR_STATES = {
    "closed": [], "locked": [{"op": "lock"}], "lockedbykey": [{"op": "lock_with_key"}], "open": [OPEN], "bars": [BARS], "metal": [METAL],
    "planks1": [PLANK], "planks2": [PLANK] * 2, "planks3": [PLANK] * 3, "planks4": [PLANK] * 4, "open_planks4": [OPEN] + [PLANK] * 4,
}
WINDOW_STATES = {
    "closed": [], "locked": [{"op": "lock"}], "permalocked": [{"op": "permanent_lock"}], "open": [OPEN], "open_planks1": [OPEN, PLANK],
    "planks1": [PLANK], "planks2": [PLANK] * 2, "planks3": [PLANK] * 3, "planks4": [PLANK] * 4, "metal": [METAL], "bars": [BARS],
    "empty_barricade": [{"op": "start_barricade"}], "smashed": [{"op": "smash"}], "smashed_glass_removed": [{"op": "smash"}, {"op": "remove_glass"}],
}
MIXED = {"plank": PLANK, "metal": METAL, "bars": BARS}


def blocked(message):
    print(f"BLOCKED: {message}")
    sys.exit(BLOCKED)


def case_ids():
    return [json.loads(line)["id"] for line in CASES.read_text().splitlines()]


def edge_scene(cid):
    _, _, kind, side, state = cid.split(".", 4)
    states = DOOR_STATES if kind == "door" else WINDOW_STATES
    return {"id": cid, "kind": "edge", "object": kind, "north": side == "n", "ops": states[state]}


def barricade_ops(cid):
    """The changes that build the barricade of a `dc.bar.*` case: the id's own grammar, as the checker reads it."""
    parts = cid.split(".")
    kind = parts[2]
    if kind == "plank":
        level = int(parts[3][1:])
        return [{**PLANK, "condition": condition, "carpentry": level} for condition in C.parse_seq(parts[4])]
    if kind in ("metal", "bars"):
        base = METAL if kind == "metal" else BARS
        return [{**base, "carpentry": int(parts[3][1:]), "welding": int(parts[4][1:])}]
    if kind == "mix":
        return [MIXED[what] for what in parts[3:5]]
    have, removed = int(parts[3][1:]), int(parts[4][1:])
    return [PLANK] * have + [{"op": "remove_plank"}] * removed


def prepare():
    scenes = []
    for cid in case_ids():
        if cid.startswith("dc.edge."):
            scenes.append(edge_scene(cid))
        elif cid.startswith("dc.bar."):
            scenes.append({"id": cid, "kind": "barricade", "ops": barricade_ops(cid)})
        elif cid.startswith("dc.doorsprite."):
            scenes.append({"id": cid, "kind": "sprite", "sprite": cid[len("dc.doorsprite."):]})
    ENGINE.mkdir(parents=True, exist_ok=True)
    SCENARIOS.write_text("".join(json.dumps(scene) + "\n" for scene in scenes))
    print(f"world_doors: {len(scenes)} scenes written to {SCENARIOS}")


def engine_rows():
    if not ROWS.exists():
        blocked(f"the probe's rows are missing: {ROWS}")
    return {row["id"]: row["engine"] for row in map(json.loads, ROWS.read_text().splitlines())}


# ---- the engine's answers in the shape of the golden's `reads`
def edge_reads(cid, engine):
    ab, ba = engine["blocked_ab"], engine["blocked_ba"]
    reads = [ab, ba, not ab, not ba, engine["sight_ab"], engine["sight_ba"], engine["sight_ab_ignoring_doors"], engine["open"], engine["barricaded"]]
    if ".window." in cid:
        reads += [engine["smashed"], engine["climb"], D.WINDOW_HEALTH]
    return reads


def barricade_reads(cid, engine):
    full = [engine["health"], engine["max_health"], engine["planks"], engine["metal"], engine["bars"], engine["blocks_sight"], engine["light"], engine["can_add_plank"]]
    kind = cid.split(".")[2]
    if kind == "plank":
        return full + [engine["present"]]
    if kind == "remove":
        return [engine["planks"], engine["health"], engine["present"], engine["light"]]
    return full


def engine_results(rows):
    """The engine's answers as a result table like the golden's, for the checker's sections."""
    results = {}
    for cid, engine in rows.items():
        if cid.startswith("dc.edge."):
            reads = edge_reads(cid, engine)
        elif cid.startswith("dc.bar."):
            reads = barricade_reads(cid, engine)
        else:
            continue
        results[cid] = {"id": cid, "ok": True, "reads": reads}
    return results


def same(a, b):
    if isinstance(a, float) or isinstance(b, float):
        return C.close(a, b, 1e-6)
    return a == b


def against_golden(t, golden, results, rows):
    """A: field by field against the golden."""
    for cid, mine in sorted(results.items()):
        want = golden.get(cid)
        rule = "A " + ".".join(cid.split(".")[1:3]) + " answers equal the golden's"
        ok = want is not None and want["ok"] and len(want["reads"]) == len(mine["reads"]) and all(same(a, b) for a, b in zip(want["reads"], mine["reads"]))
        t.check(rule, ok, f"{cid}: engine {mine['reads']} golden {want and want.get('reads')}")
    for cid, engine in sorted(rows.items()):
        if cid.startswith("dc.doorsprite."):
            want = golden.get(cid)
            ok = want is not None and want["ok"] and [engine["garage_door"], engine["barricade_allowed"]] == want["reads"][2:4]
            t.check("A doorsprite garage flag and barricade allowed equal the golden's (D2)", ok, f"{cid}: engine {engine} golden {want and want.get('reads')}")


def door_pieces(t, rows):
    """C: a door is a door to the path finder in every state (D5), on both edges."""
    for cid, engine in sorted(rows.items()):
        if cid.startswith("dc.edge.door."):
            t.check("C the path finder sees a door on the edge in every state (D5, N12)", engine["nav_piece"] == "Door", f"{cid}: {engine['nav_piece']}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--prepare", action="store_true")
    parser.add_argument("--show", type=int, default=5)
    args = parser.parse_args()
    if args.prepare:
        prepare()
        return 0
    try:
        _, golden = simcheck.load_results("dc_cases")
    except SystemExit:
        blocked("the golden run dc_cases is missing (.local/golden/sim/dc_cases)")
    rows = engine_rows()
    results = engine_results(rows)
    t = C.Tally(args.show)
    against_golden(t, golden, results, rows)
    C.case_edges(t, results)
    C.case_barricades(t, results)
    door_pieces(t, rows)
    for what, why in NOT_MODELLED.items():
        print(f"   not modelled: {what}: {why}")
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
