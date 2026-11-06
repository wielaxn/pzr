#!/usr/bin/env python3
"""Writes tests/sim/cases/items/floor_room.jsonl: the floor of a square as an item container (answers sim.containers.floor.001): which weights it accepts, with items already on it,
for a character with and without the Organized and Disorganized traits."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_items import call, ref, case, n, write

WEIGHTS = [0, 0.5, 1, 10, 49, 49.99, 50, 50.01, 51, 60, 100]
HOLD = [0, 30, 49, 60]


def floor_cases():
    out = []
    for kind in ("floor", "counter"):
        for held in HOLD:
            for w in WEIGHTS:
                steps = [call("@ItemContainer", "new", [kind, ref("square"), {"null": True}], as_="box"),
                         call("@", "instanceItem", ["Base.Nails"], as_="held"), call("held", "setActualWeight", [held]), call("box", "AddItem", [ref("held")]),
                         call("@", "instanceItem", ["Base.Nails"], as_="item"), call("item", "setActualWeight", [w]),
                         call("box", "hasRoomFor", [ref("player"), ref("item")], read=True), call("box", "hasRoomFor", [ref("player"), w], read=True),
                         call("box", "getCapacity", read=True), call("box", "getEffectiveCapacity", [ref("player")], read=True), call("box", "getFreeCapacity", [ref("player")], read=True),
                         call("box", "isFull", [ref("player")], read=True), call("box", "isItemAllowed", [ref("item")], read=True), call("box", "getMaxWeight", read=True)]
                out.append(case(f"items.floor.{kind}.held{n(held)}.w{n(w)}", "R7", steps))
    # many items on the floor of a real square: the engine takes any number
    for count in (1, 10, 100, 300):
        steps = [{"op": "repeat", "n": count, "steps": [call("@", "instanceItem", ["Base.Plank"], as_="plank"), call("square", "AddWorldInventoryItem", [ref("plank"), 0.5, 0.5, 0])]}]
        steps += [call("square", "getWorldObjects", as_="objs"), call("objs", "size", read=True)]
        out.append(case(f"items.floor.world.n{count}", "R7", steps))
    return write("floor_room.jsonl", out)


if __name__ == "__main__":
    print("floor", floor_cases())
