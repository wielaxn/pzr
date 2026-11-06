#!/usr/bin/env python3
"""Writes tests/sim/cases/items/*.jsonl (containers, weights, room) for spec/sim/items-containers.md.
Run: python3 tests/sim/gen_items.py. Deterministic; the output is committed."""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parent / "cases" / "items"
FMT = "pzr-sim-scenario/1"
PLAIN = "Base.Nails"          # a plain non-food, non-drainable item (a ComboItem), its weight set by the case
BAG = "Base.Bag_Schoolbag"      # script: Capacity 15, Weight 1, WeightReduction 70


def call(on, fn, args=None, as_=None, read=False):
    s = {"op": "call", "on": on, "fn": fn}
    if args is not None:
        s["args"] = args
    if as_:
        s["as"] = as_
    if read:
        s["read"] = True
    return s


def ref(name):
    return {"ref": name}


def n(x):
    """A number as it appears in a case id: 2.5 -> 2p5, -1 -> m1."""
    return str(x).replace(".", "p").replace("-", "m")


def case(cid, rule, steps, tier="exact", note=""):
    return {"format": FMT, "id": cid, "area": "items", "rule": rule, "tier": tier, "note": note, "steps": steps}


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def plain(name, weight):
    return [call("@", "instanceItem", [PLAIN], as_=name), call(name, "setActualWeight", [weight])]


def new_bag(name="bag", capacity=None, reduction=None, weight=None):
    steps = [call("@", "instanceItem", [BAG], as_=name)]
    if capacity is not None:
        steps.append(call(name, "setCapacity", [capacity]))
    if reduction is not None:
        steps.append(call(name, "setWeightReduction", [reduction]))
    if weight is not None:
        steps.append(call(name, "setActualWeight", [weight]))
    return steps


def capacity_cases():
    out = []
    for cap in (-5, 0, 1, 10, 49, 50, 51, 99, 100, 101, 150):
        out.append(case(f"items.capacity.free.{cap}", "C1", [
            call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [cap]), call("box", "getCapacity", read=True),
            call("box", "getEffectiveCapacity", [ref("player")], read=True)]))
    for cap in (0, 1, 14, 15, 28, 49, 50, 51, 100):
        for weight in (0, 1, 2.5, 10, 49, 50, 60):
            out.append(case(f"items.capacity.bag.c{n(cap)}.w{n(weight)}", "C2", new_bag(capacity=cap, weight=weight) + [
                call("bag", "getCapacity", read=True), call("bag", "getInventory", as_="inner"), call("inner", "getCapacity", read=True),
                call("bag", "getEffectiveCapacity", [ref("player")], read=True), call("inner", "getEffectiveCapacity", [ref("player")], read=True)]))
    for trait in ("none", "ORGANIZED", "DISORGANIZED"):
        for cap in (1, 2, 3, 5, 10, 15, 28, 50, 100):
            adds = [] if trait == "none" else [call("player", "getCharacterTraits", as_="traits"),
                                                call("traits", "add", [{"enum": f"CharacterTrait.{trait}"}])]
            out.append(case(f"items.capacity.trait.{trait}.free{cap}", "C3", adds + [
                call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [cap]),
                call("box", "getEffectiveCapacity", [ref("player")], read=True), call("inventory", "getEffectiveCapacity", [ref("player")], read=True)]))
            out.append(case(f"items.capacity.trait.{trait}.bag{cap}", "C3", adds + new_bag(capacity=cap, weight=1) + [
                call("bag", "getEffectiveCapacity", [ref("player")], read=True), call("bag", "getInventory", as_="inner"),
                call("inner", "getEffectiveCapacity", [ref("player")], read=True)]))
    for red in (-10, 0, 1, 50, 99, 100, 101, 150):
        out.append(case(f"items.capacity.reduction.free{red}", "C4", [
            call("@ItemContainer", "new", as_="box"), call("box", "setWeightReduction", [red]), call("box", "getWeightReduction", read=True)]))
        out.append(case(f"items.capacity.reduction.bag{red}", "C4", new_bag(reduction=red) + [
            call("bag", "getWeightReduction", read=True), call("bag", "getInventory", as_="inner"), call("inner", "getWeightReduction", read=True)]))
    out.append(case("items.capacity.player.inventory", "C5", [
        call("inventory", "getCapacity", read=True), call("inventory", "getMaxWeight", read=True), call("player", "getMaxWeight", read=True),
        call("inventory", "getEffectiveCapacity", [ref("player")], read=True), call("inventory", "getCapacityWeight", read=True)]))
    return write("capacity.jsonl", out)


def weight_cases():
    out = []
    for w in (-1, 0, 0.01, 0.1, 0.5, 1, 2.5, 7, 49.99):
        out.append(case(f"items.weight.plain.{n(w)}", "W1", plain("a", w) + [
            call("a", "getActualWeight", read=True), call("a", "getWeight", read=True), call("a", "getUnequippedWeight", read=True),
            call("a", "getEquippedWeight", read=True), call("a", "getContentsWeight", read=True), call("a", "getHotbarEquippedWeight", read=True)]))
    for red in (0, 30, 50, 70, 85, 100):
        for count, w in ((0, 0), (1, 1), (3, 2.5), (10, 0.1), (2, 20)):
            steps = new_bag(reduction=red, weight=1.0) + [call("bag", "getInventory", as_="inner")]
            for i in range(count):
                steps += plain(f"i{i}", w) + [call("inner", "AddItem", [ref(f"i{i}")])]
            steps += [call("bag", "getContentsWeight", read=True), call("bag", "getUnequippedWeight", read=True), call("bag", "getEquippedWeight", read=True),
                      call("bag", "getInventoryWeight", read=True), call("inner", "getContentsWeight", read=True), call("inner", "getCapacityWeight", read=True)]
            out.append(case(f"items.weight.bag.r{red}.n{count}.w{n(w)}", "W2", steps))
    # what the character carries: loose, in a worn bag, in a held bag, held item, bag in a bag
    layouts = {
        "loose": lambda: plain("a", 3) + [call("inventory", "AddItem", [ref("a")])],
        "held_primary": lambda: plain("a", 3) + [call("inventory", "AddItem", [ref("a")]), call("player", "setPrimaryHandItem", [ref("a")])],
        "held_both": lambda: plain("a", 3) + plain("b", 2) + [call("inventory", "AddItem", [ref("a")]), call("inventory", "AddItem", [ref("b")]),
                                                               call("player", "setPrimaryHandItem", [ref("a")]), call("player", "setSecondaryHandItem", [ref("b")])],
        "worn_bag_with_item": lambda: new_bag(weight=1.0) + plain("a", 3) + [call("inventory", "AddItem", [ref("bag")]), call("bag", "getInventory", as_="inner"),
                                                                                call("inner", "AddItem", [ref("a")]), call("player", "setClothingItem_Back", [ref("bag")])],
        "carried_bag_with_item": lambda: new_bag(weight=1.0) + plain("a", 3) + [call("inventory", "AddItem", [ref("bag")]), call("bag", "getInventory", as_="inner"),
                                                                                  call("inner", "AddItem", [ref("a")])],
        "held_bag_with_item": lambda: new_bag(weight=1.0) + plain("a", 3) + [call("inventory", "AddItem", [ref("bag")]), call("bag", "getInventory", as_="inner"),
                                                                                call("inner", "AddItem", [ref("a")]), call("player", "setPrimaryHandItem", [ref("bag")])],
        "worn_bag_loose_item": lambda: new_bag(weight=1.0) + plain("a", 3) + [call("inventory", "AddItem", [ref("bag")]), call("inventory", "AddItem", [ref("a")]),
                                                                                call("player", "setClothingItem_Back", [ref("bag")])],
    }
    for name, build in layouts.items():
        out.append(case(f"items.weight.character.{name}", "W3", build() + [
            call("inventory", "getCapacityWeight", read=True), call("player", "getInventoryWeight", read=True), call("inventory", "getContentsWeight", read=True),
            call("player", "isOverEncumbered", read=True), call("inventory", "getFreeCapacity", [ref("player")], read=True)]))
    return write("weights.jsonl", out)


def room_cases():
    out = []
    # a free container of capacity 10 holding items of total weight T; candidate weight X; room?
    totals = (0, 5, 9, 9.5, 9.99, 9.995, 10, 10.004, 10.005, 10.01)
    candidates = (0, 0.005, 0.01, 0.5, 1, 10, 10.01)
    for t in totals:
        for x in candidates:
            steps = [call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [10])]
            if t:
                steps += plain("held", t) + [call("box", "AddItem", [ref("held")])]
            steps += plain("cand", x) + [call("box", "getCapacityWeight", read=True), call("box", "hasRoomFor", [ref("player"), ref("cand")], read=True),
                                       call("box", "hasRoomFor", [ref("player"), x], read=True), call("box", "getFreeCapacity", [ref("player")], read=True),
                                       call("box", "isFull", [ref("player")], read=True)]
            out.append(case(f"items.room.free.t{n(t)}.x{n(x)}", "R1", steps))
    # sums of small weights that are not exact in 32 bits
    for count, w, cap in ((3, 0.1, 1), (10, 0.1, 1), (7, 0.15, 1), (100, 0.01, 1), (30, 0.1, 3), (11, 0.1, 1)):
        steps = [call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [cap])]
        for i in range(count):
            steps += plain(f"i{i}", w) + [call("box", "AddItem", [ref(f"i{i}")])]
        steps += plain("cand", w) + [call("box", "getCapacityWeight", read=True), call("box", "hasRoomFor", [ref("player"), ref("cand")], read=True),
                                    call("box", "getFreeCapacity", [ref("player")], read=True), call("box", "isFull", [ref("player")], read=True)]
        out.append(case(f"items.room.sum.n{count}.w{n(w)}.c{cap}", "R2", steps))
    # traits change the room of containers that are not carried by a character
    for trait in ("none", "ORGANIZED", "DISORGANIZED"):
        for t in (0, 6, 7, 9):
            adds = [] if trait == "none" else [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [{"enum": f"CharacterTrait.{trait}"}])]
            steps = adds + [call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [10])]
            if t:
                steps += plain("held", t) + [call("box", "AddItem", [ref("held")])]
            steps += plain("cand", 4) + [call("box", "hasRoomFor", [ref("player"), ref("cand")], read=True), call("box", "getFreeCapacity", [ref("player")], read=True)]
            out.append(case(f"items.room.trait.{trait}.t{t}", "R3", steps))
    # bag inside the player's inventory: bag capacity, and the maximum item size
    for cap, t, x in ((15, 0, 15), (15, 0, 15.01), (15, 14, 1), (15, 14.99, 0.01), (15, 14.995, 0.01), (28, 27, 1), (28, 27, 1.01)):
        steps = new_bag(weight=1.0, capacity=cap) + [call("bag", "getInventory", as_="inner"), call("inventory", "AddItem", [ref("bag")])]
        if t:
            steps += plain("held", t) + [call("inner", "AddItem", [ref("held")])]
        steps += plain("cand", x) + [call("inner", "hasRoomFor", [ref("player"), ref("cand")], read=True), call("inner", "getFreeCapacity", [ref("player")], read=True)]
        out.append(case(f"items.room.bag.c{cap}.t{n(t)}.x{n(x)}", "R4", steps))
    return write("room.jsonl", out)


def transfer_cases():
    """Rules R5 to R8: the carrier's own limit for a held bag, adding past capacity, maximum item size, accept functions."""
    out = []
    for how, equip in (("heldbag", "setPrimaryHandItem"), ("wornbag", "setClothingItem_Back")):
        for loose in (0, 40, 48, 48.5, 49, 49.5, 50):
            for cand in (0.5, 1):
                steps = new_bag(weight=1.0, capacity=50) + [call("bag", "getInventory", as_="inner"), call("inventory", "AddItem", [ref("bag")])]
                if loose:
                    steps += plain("load", loose) + [call("inventory", "AddItem", [ref("load")])]
                steps += [call("player", equip, [ref("bag")])] + plain("cand", cand) + [
                    call("inventory", "getCapacityWeight", read=True), call("inner", "hasRoomFor", [ref("player"), ref("cand")], read=True),
                    call("inner", "hasRoomFor", [ref("player"), cand], read=True)]
                out.append(case(f"items.transfer.{how}.loose{n(loose)}.x{n(cand)}", "R5", steps))
    for cap, count, w in ((5, 3, 4), (5, 2, 2.5), (10, 11, 1), (1, 1, 2)):
        steps = [call("@ItemContainer", "new", as_="box"), call("box", "setCapacity", [cap])]
        for i in range(count):
            steps += plain(f"i{i}", w) + [call("box", "AddItem", [ref(f"i{i}")])]
        steps += [call("box", "getCapacityWeight", read=True), call("box", "getFreeCapacity", [ref("player")], read=True),
                  call("box", "isFull", [ref("player")], read=True), call("box", "getItems", as_="list"), call("list", "size", read=True),
                  call("box", "hasRoomFor", [ref("player"), 0.01], read=True)]
        out.append(case(f"items.transfer.addpast.cap{cap}.n{count}.w{n(w)}", "R6", steps))
    for item_type in ("Base.Tote", "Base.Toolbox"):
        for w in (0, 1, 1.99, 2, 2.01, 3):
            steps = [call("@", "instanceItem", [item_type], as_="tote"), call("tote", "getInventory", as_="inner")] + plain("cand", w) + [
                call("inner", "hasRoomFor", [ref("player"), ref("cand")], read=True), call("inner", "hasRoomFor", [ref("player"), w], read=True),
                call("tote", "getMaxItemSize", read=True)]
            out.append(case(f"items.transfer.maxsize.{item_type[5:].lower()}.w{n(w)}", "R7", steps))
    for key in ("Base.Key1", "Base.Nails", "Base.Apple"):
        out.append(case(f"items.transfer.accept.keyring.{key[5:].lower()}", "R8", [
            call("@", "instanceItem", ["Base.KeyRing"], as_="ring"), call("ring", "getInventory", as_="inner"),
            call("@", "instanceItem", [key], as_="thing"), call("inner", "isItemAllowed", [ref("thing")], read=True),
            call("inner", "hasRoomFor", [ref("player"), ref("thing")], read=True), call("thing", "getCategory", read=True)]))
    return write("transfer.jsonl", out)


if __name__ == "__main__":
    print("capacity", capacity_cases(), "weights", weight_cases(), "room", room_cases(), "transfer", transfer_cases())
