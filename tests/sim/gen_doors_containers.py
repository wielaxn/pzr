#!/usr/bin/env python3
"""Writes tests/sim/cases/doors_containers/*.jsonl for spec/sim/doors-windows.md and spec/sim/containers-moveables.md.
Run: python3 tests/sim/gen_doors_containers.py [--sprites DIR]. Deterministic. The sprite lists come from the local tile survey
(.local/scratch/dc/*.txt, made by tests/oracle/doors_containers/make_lists.py from the golden tiles_dump); the generated files are committed.
Every case is a pzr-sim-scenario/1 line run by tools/oracle/sim.py (tests/oracle/doors_containers/run_cases.sh)."""
import json, sys
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parent / "cases" / "doors_containers"
AREA = "doors_containers"
LISTS = Path(__file__).resolve().parents[2] / ".local" / "scratch" / "dc"
LEVELS = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10)
LEVELS_SHORT = (0, 1, 2, 5, 8, 10)
PLANK_SEQUENCES = ([10], [1], [5], [3, 7], [10, 10, 10, 10], [1, 5, 10, 10], [10, 1, 10, 1], [2, 4, 6, 8], [10, 10, 10, 10, 10])
DOOR_N, DOOR_W = "fixtures_doors_01_1", "fixtures_doors_01_0"
WIN_N, WIN_W = "fixtures_windows_01_1", "fixtures_windows_01_0"


def case(cid, rule, steps, setup=None, note=""):
    c = {"format": FMT, "id": cid, "area": AREA, "rule": rule, "tier": "exact", "note": note, "steps": steps}
    c["setup"] = setup or {"place": "outdoors"}
    return c


def write(name, cases):
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def lines(name):
    p = LISTS / name
    return [l.split()[0] for l in p.read_text().splitlines() if l.strip()] if p.exists() else []


def perk(name):
    return {"enum": f"Perks.{name}"}


def put_door(north=True, sprite=None):
    """Steps that put a door on the case square (its north or west edge); names: cell, spr, door."""
    return [call("@", "getCell", as_="cell"), call("@", "getSprite", [sprite or (DOOR_N if north else DOOR_W)], as_="spr"),
            call("@IsoDoor", "new", [ref("cell"), ref("square"), ref("spr"), north], as_="door"),
            call("square", "AddSpecialObject", [ref("door")])]


def put_window(north=True):
    return [call("@", "getCell", as_="cell"), call("@", "getSprite", [WIN_N if north else WIN_W], as_="spr"),
            call("@IsoWindow", "new", [ref("cell"), ref("square"), ref("spr"), north], as_="door"),
            call("square", "AddSpecialObject", [ref("door")])]


def add_plank(cond):
    return [call("@", "instanceItem", ["Base.Plank"], as_="pk"), call("pk", "setCondition", [cond]), call("bar", "addPlank", [ref("player"), ref("pk")])]


def cleanup():
    return [call("square", "transmitRemoveItemFromSquare", [ref("bar")]), call("square", "transmitRemoveItemFromSquare", [ref("door")])]


def barricade_reads():
    return [call("bar", "getHealth", read=True), call("bar", "getMaxHealth", read=True), call("bar", "getNumPlanks", read=True), call("bar", "isMetal", read=True),
            call("bar", "isMetalBar", read=True), call("bar", "isBlockVision", read=True), call("bar", "getLightTransmission", read=True), call("bar", "canAddPlank", read=True)]


def barricade_cases():
    out = []
    for lvl in LEVELS:
        for seq in PLANK_SEQUENCES:
            steps = [call("player", "setPerkLevelDebug", [perk("Woodwork"), lvl])] + put_door() + [call("@IsoBarricade", "AddBarricadeToObject", [ref("door"), False], as_="bar")]
            for c in seq:
                steps += add_plank(c)
            steps += barricade_reads() + [call("door", "isBarricaded", read=True)] + cleanup()
            out.append(case(f"dc.bar.plank.l{lvl}.s{'_'.join(map(str, seq))}", "B1", steps, note=f"carpentry {lvl}, plank conditions {seq}"))
    for carp in LEVELS_SHORT:
        for weld in LEVELS_SHORT:
            for kind, adder in (("metal", "addMetal"), ("bars", "addMetalBar")):
                item = "Base.SheetMetal" if kind == "metal" else "Base.MetalBar"
                steps = [call("player", "setPerkLevelDebug", [perk("Woodwork"), carp]), call("player", "setPerkLevelDebug", [perk("MetalWelding"), weld])] + put_door()
                steps += [call("@IsoBarricade", "AddBarricadeToObject", [ref("door"), False], as_="bar"), call("@", "instanceItem", [item], as_="mi"), call("bar", adder, [ref("player"), ref("mi")])]
                steps += barricade_reads() + cleanup()
                out.append(case(f"dc.bar.{kind}.c{carp}.w{weld}", "B2", steps, note=f"carpentry {carp}, welding {weld}"))
    for first, second in (("plank", "metal"), ("metal", "plank"), ("bars", "plank"), ("plank", "bars"), ("metal", "bars"), ("bars", "metal"), ("plank", "plank"), ("metal", "metal"), ("bars", "bars")):
        steps = put_door() + [call("@IsoBarricade", "AddBarricadeToObject", [ref("door"), False], as_="bar")]
        for i, kind in enumerate((first, second)):
            if kind == "plank":
                steps += add_plank(10)
            else:
                steps += [call("@", "instanceItem", ["Base.SheetMetal" if kind == "metal" else "Base.MetalBar"], as_=f"m{i}"),
                          call("bar", "addMetal" if kind == "metal" else "addMetalBar", [ref("player"), ref(f"m{i}")])]
        steps += barricade_reads() + cleanup()
        out.append(case(f"dc.bar.mix.{first}.{second}", "B3", steps))
    for have in (1, 2, 3, 4):
        for removed in range(1, have + 1):
            steps = put_door() + [call("@IsoBarricade", "AddBarricadeToObject", [ref("door"), False], as_="bar")]
            for _ in range(have):
                steps += add_plank(10)
            for _ in range(removed):
                steps += [call("bar", "removePlank", [ref("player")])]
            steps += [call("bar", "getNumPlanks", read=True), call("bar", "getHealth", read=True), call("door", "isBarricaded", read=True), call("bar", "getLightTransmission", read=True)]
            steps += [call("square", "transmitRemoveItemFromSquare", [ref("door")]), call("square", "transmitRemoveItemFromSquare", [ref("bar")])]
            out.append(case(f"dc.bar.remove.h{have}.r{removed}", "B4", steps))
    return out


def object_reads_door():
    return [call("door", fn, read=True) for fn in ("isOpen", "isBarricaded", "isBlocked", "isBarricadeAllowed", "getHealth", "getMaxHealth", "isGarageDoor", "isForceLocked")]


def edge_steps(north):
    """Reads of the edge of the case square that the object stands on: blocked both ways, reach both ways, line of sight both ways (with doors honoured and ignored)."""
    d = "N" if north else "W"
    return [call("square", "getAdjacentSquare", [{"enum": f"IsoDirections.{d}"}], as_="nb"), call("@", "getCell", as_="cell2"),
            call("square", "getX", as_="x0"), call("square", "getY", as_="y0"), call("nb", "getX", as_="x1"), call("nb", "getY", as_="y1"),
            call("square", "isBlockedTo", [ref("nb")], read=True), call("nb", "isBlockedTo", [ref("square")], read=True),
            call("square", "canReachTo", [ref("nb")], read=True), call("nb", "canReachTo", [ref("square")], read=True),
            call("@LosUtil", "lineClear", [ref("cell2"), ref("x0"), ref("y0"), 0, ref("x1"), ref("y1"), 0, False], read=True),
            call("@LosUtil", "lineClear", [ref("cell2"), ref("x1"), ref("y1"), 0, ref("x0"), ref("y0"), 0, False], read=True),
            call("@LosUtil", "lineClear", [ref("cell2"), ref("x0"), ref("y0"), 0, ref("x1"), ref("y1"), 0, True], read=True)]


DOOR_STATES = ("closed", "open", "locked", "lockedbykey", "planks1", "planks2", "planks3", "planks4", "metal", "bars", "open_planks4")
WINDOW_STATES = ("closed", "open", "locked", "permalocked", "smashed", "smashed_glass_removed", "planks1", "planks2", "planks3", "planks4", "metal", "bars", "open_planks1", "empty_barricade")


def state_steps(kind, state):
    """Steps that bring the object named door to a state; the barricade, when there is one, is named bar."""
    s = []
    if state == "open":
        s += [call("door", "ToggleDoorSilent")] if kind == "door" else [call("door", "ToggleWindow", [ref("player")])]
    elif state == "locked":
        s += [call("door", "setLocked", [True])] if kind == "door" else [call("door", "setIsLocked", [True])]
    elif state == "lockedbykey":
        s += [call("door", "setLockedByKey", [True])]
    elif state == "permalocked":
        s += [call("door", "setPermaLocked", [True])]
    elif state in ("smashed", "smashed_glass_removed"):
        s += [call("door", "smashWindow", [False])]
        if state == "smashed_glass_removed":
            s += [call("door", "setGlassRemoved", [True])]
    elif state.startswith("open_planks"):
        s += [call("door", "ToggleDoorSilent")] if kind == "door" else [call("door", "ToggleWindow", [ref("player")])]
    if state.startswith("planks") or state.startswith("open_planks") or state in ("metal", "bars", "empty_barricade"):
        s += [call("@IsoBarricade", "AddBarricadeToObject", [ref("door"), False], as_="bar")]
        if "planks" in state:
            for _ in range(int(state[-1])):
                s += add_plank(10)
        elif state == "metal":
            s += [call("@", "instanceItem", ["Base.SheetMetal"], as_="mi"), call("bar", "addMetal", [ref("player"), ref("mi")])]
        elif state == "bars":
            s += [call("@", "instanceItem", ["Base.MetalBar"], as_="mi"), call("bar", "addMetalBar", [ref("player"), ref("mi")])]
    return s


def edge_cases():
    out = []
    for north in (True, False):
        for kind, states in (("door", DOOR_STATES), ("window", WINDOW_STATES)):
            for state in states:
                steps = (put_door(north) if kind == "door" else put_window(north))
                # a lock set before the state steps: put every fresh object in a known lock state (the constructor draws one at random)
                steps += [call("door", "setLocked", [False]), call("door", "setLockedByKey", [False])] if kind == "door" else [call("door", "setIsLocked", [False]), call("door", "setPermaLocked", [False])]
                steps += state_steps(kind, state) + edge_steps(north)
                steps += [call("door", "isOpen", read=True), call("door", "isBarricaded", read=True)]
                if kind == "window":
                    steps += [call("door", "isSmashed", read=True), call("door", "canClimbThrough", [ref("player")], read=True), call("door", "getHealth", read=True)]
                steps += [call("square", "transmitRemoveItemFromSquare", [ref("door")])]
                if state.startswith("planks") or state.startswith("open_planks") or state in ("metal", "bars", "empty_barricade"):
                    steps += [call("square", "transmitRemoveItemFromSquare", [ref("bar")])]
                out.append(case(f"dc.edge.{kind}.{'n' if north else 'w'}.{state}", "D1" if kind == "door" else "W1", steps))
    return out


def sprite_cases():
    out = []
    for name in lines("doorsprites.txt"):
        north = None
        steps = [call("@", "getCell", as_="cell"), call("@", "getSprite", [name], as_="spr"), call("@IsoDoor", "new", [ref("cell"), ref("square"), ref("spr"), True], as_="door")]
        steps += [call("door", fn, read=True) for fn in ("getHealth", "getMaxHealth", "isGarageDoor", "isBarricadeAllowed", "isForceLocked")]
        out.append(case(f"dc.doorsprite.{name}", "D2", steps))
    for name in lines("windowsprites.txt"):
        steps = [call("@", "getCell", as_="cell"), call("@", "getSprite", [name], as_="spr"), call("@IsoWindow", "new", [ref("cell"), ref("square"), ref("spr"), True], as_="door")]
        steps += [call("door", fn, read=True) for fn in ("getHealth", "isBarricadeAllowed", "isInvincible")]
        out.append(case(f"dc.winsprite.{name}", "W2", steps))
    return out


def container_cases():
    out = []
    for name in lines("containersprites.txt"):
        steps = [call("@IsoObject", "getNew", [ref("square"), name, {"null": True}, False], as_="obj"), call("obj", "createContainersFromSpriteProperties"),
                 call("obj", "getContainer", as_="cont"), call("obj", "getContainerCount", read=True)]
        steps += [call("cont", fn, read=True) for fn in ("getType", "getCapacity", "isFridge", "isFreezer", "getWeightReduction", "getPutSound", "getTakeSound", "getOpenSound", "getCloseSound")]
        out.append(case(f"dc.container.{name}", "C1", steps))
    return out


def main():
    counts = {"barricade": write("barricade", barricade_cases()), "edges": write("edges", edge_cases()), "sprites": write("sprites", sprite_cases()), "containers": write("containers", container_cases())}
    all_lines = "".join((ROOT / f"{k}.jsonl").read_text() for k in ("barricade", "edges", "sprites", "containers"))
    (ROOT / "all.jsonl").write_text(all_lines)
    print(counts)


if __name__ == "__main__":
    main()
