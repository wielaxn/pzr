#!/usr/bin/env python3
"""Writes tests/sim/cases/items/food_*.jsonl for the food rules of spec/sim/items-containers.md (F rules).
Script values (days fresh, days rotten) are from the install's item scripts and the golden item dump (class A and B)."""
import json
from pathlib import Path
from gen_items import call, ref, case, n, write

# full type: (days fresh, days totally rotten)
FOODS = {"Base.Apple": (5, 8), "Base.Steak": (2, 4), "Base.CandiedApple": (5, 8), "Base.Acorn": (180, 365),
         "Base.RemouladeFull": (8, 11), "Base.Bread": (3, 6), "Base.TinnedBeans": (1000000000, 1000000000)}
READS = ["getAge", "isFresh", "isRotten", "getHungerChange", "getThirstChange", "getStressChange", "getBoredomChange", "getUnhappyChange",
         "getEnduranceChange", "getActualWeight", "isCooked", "isBurnt"]


def ages_for(fresh, rotten):
    if fresh >= 1000000:
        return [0, 100, 100000]
    return sorted({0, fresh / 2, fresh - 0.01, fresh, (fresh + rotten) / 2, rotten - 0.01, rotten, rotten + 3})


def time_for_age(age_hours):
    """The clock setting whose world age is age_hours: age = 24 nights + (hour - 7) from 07:00, + (hour + 17) before 07:00."""
    nights, rest = divmod(age_hours, 24)
    hour = rest + 7 if rest + 7 < 24 else rest - 17
    return {"nights": int(nights), "hour": hour}


START_AGE = 2 * 24 + 10 - 7      # the clock of the aging cases when the food is made: night 2, 10:00


def state_cases():
    out = []
    for full, (fresh, rotten) in FOODS.items():
        for age in ages_for(fresh, rotten):
            for cooked in (False, True):
                for burnt in (False, True):
                    steps = [call("@", "instanceItem", [full], as_="food"), call("food", "setAge", [age]),
                             call("food", "setCooked", [cooked]), call("food", "setBurnt", [burnt])]
                    steps += [call("food", fn, read=True) for fn in READS]
                    out.append(case(f"items.food.state.{full[5:].lower()}.age{n(round(age, 4))}.c{int(cooked)}b{int(burnt)}", "F2", steps))
    return write("food_state.jsonl", out)


def all_foods():
    """Every food of the item dump with its days fresh and days totally rotten (class A/B data, the local golden dump)."""
    import glob
    root = Path(__file__).resolve().parents[2]
    run = sorted(glob.glob(str(root / ".local" / "golden" / "items_dump" / "2026*")))[-1]
    out = {}
    for line in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "item" and d["props"].get("getItemType") == "o:base:food":
            p = d["props"]
            out[d["full"]] = (float(p["getDaysFresh"][2:]), float(p["getDaysTotallyRotten"][2:]))
    return out


READS_ALL = ["getAge", "isFresh", "isRotten", "getHungerChange", "getThirstChange", "getStressChange", "getBoredomChange", "getUnhappyChange", "getEnduranceChange",
             "isCooked", "isBurnt"]


def state_all_cases():
    """The state rules F1 and F2 over every food of the build (answers sim.items.spoil.001 and the state part of sim.items.cook.001): four ages around the thresholds, three cooking states."""
    out = []
    for full, (fresh, rotten) in sorted(all_foods().items()):
        ages = [0, 100, 100000] if fresh >= 1000000 else sorted({0, fresh, (fresh + rotten) / 2, rotten})
        for age in ages:
            for cooked, burnt in ((False, False), (True, False), (False, True)):
                steps = [call("@", "instanceItem", [full], as_="food"), call("food", "setAge", [age]), call("food", "setCooked", [cooked]), call("food", "setBurnt", [burnt])]
                steps += [call("food", fn, read=True) for fn in READS_ALL]
                out.append(case(f"items.food.stateall.{full[5:].lower()}.age{n(round(age, 4))}.c{int(cooked)}b{int(burnt)}", "F2", steps))
    return write("food_state_all.jsonl", out)


def weight_cases():
    out = []
    for full, base in (("Base.Steak", -0.4), ("Base.Apple", -0.16), ("Base.Bread", -0.3), ("Base.RemouladeFull", -0.1)):
        for frac in (1, 0.75, 0.5, 0.25, 0.1, 0.01, 0):
            steps = [call("@", "instanceItem", [full], as_="food"), call("food", "setHungChange", [base * frac]),
                     call("food", "getActualWeight", read=True), call("food", "getHungChange", read=True), call("food", "getWeight", read=True),
                     call("food", "getUnequippedWeight", read=True), call("food", "getEquippedWeight", read=True)]
            out.append(case(f"items.food.weight.{full[5:].lower()}.f{n(frac)}", "F5", steps))
        steps = [call("@", "instanceItem", [full], as_="food"), call("food", "setHungChange", [-base]), call("food", "getActualWeight", read=True)]
        out.append(case(f"items.food.weight.{full[5:].lower()}.positive", "F5", steps))
    return write("food_weight.jsonl", out)


def aging_cases():
    out = []
    for full in ("Base.Apple", "Base.Steak", "Base.TinnedBeans"):
        for speed in (1, 2, 3, 4, 5):
            for hours in (0, 1, 6, 12, 24, 36, 100, 240, 1000):
                steps = [call("@ItemContainer", "new", as_="box"), call("@", "instanceItem", [full], as_="food"), call("box", "AddItem", [ref("food")]),
                         {"op": "set_clock", "time": time_for_age(START_AGE + hours)},
                         call("food", "updateAge"), call("food", "getAge", read=True), call("food", "isFresh", read=True), call("food", "isRotten", read=True)]
                out.append(case(f"items.food.aging.{full[5:].lower()}.speed{speed}.h{hours}", "F3", steps) | {"setup": {"time": {"nights": 2, "hour": 10},
                               "sandbox": {"FoodRotSpeed": speed}}})
    # two updates add up; the clock going backwards
    for h1, h2 in ((12, 12), (5, 19), (24, 0), (0, 24)):
        steps = [call("@ItemContainer", "new", as_="box"), call("@", "instanceItem", ["Base.Apple"], as_="food"), call("box", "AddItem", [ref("food")]),
                 {"op": "set_clock", "time": time_for_age(START_AGE + h1)}, call("food", "updateAge"), call("food", "getAge", read=True),
                 {"op": "set_clock", "time": time_for_age(START_AGE + h1 + h2)}, call("food", "updateAge"),
                 call("food", "getAge", read=True)]
        out.append(case(f"items.food.aging.twice.h{h1}.h{h2}", "F3", steps) | {"setup": {"time": {"nights": 2, "hour": 10}}})
    for back in (1, 5, 30):
        steps = [call("@ItemContainer", "new", as_="box"), call("@", "instanceItem", ["Base.Apple"], as_="food"), call("box", "AddItem", [ref("food")]),
                 {"op": "set_clock", "time": time_for_age(START_AGE + 20)}, call("food", "updateAge"), call("food", "getAge", read=True),
                 {"op": "set_clock", "time": time_for_age(START_AGE + 20 - back)}, call("food", "updateAge"), call("food", "getAge", read=True)]
        out.append(case(f"items.food.aging.backwards.{back}", "F3", steps) | {"setup": {"time": {"nights": 2, "hour": 10}}})
    return write("food_aging.jsonl", out)


def fridge_cases():
    """Aging in a container whose type is a fridge or freezer without a power source in the world (rule F4)."""
    out = []
    for ctype in ("fridge", "freezer", "crate"):
        for factor in (1, 2, 3, 4, 5, 6):
            for shut in (-1, 1, 14):
                for hours in (24, 100, 400):
                    steps = [call("@ItemContainer", "new", as_="box"), call("box", "setType", [ctype]), call("@", "instanceItem", ["Base.Apple"], as_="food"),
                             call("box", "AddItem", [ref("food")]), {"op": "set_clock", "time": time_for_age(START_AGE + hours)},
                             call("food", "updateAge"), call("food", "getAge", read=True), call("box", "isFridge", read=True), call("box", "isFreezer", read=True)]
                    out.append(case(f"items.food.fridge.{ctype}.factor{factor}.shut{n(shut)}.h{hours}", "F4", steps) | {
                        "setup": {"time": {"nights": 2, "hour": 10}, "sandbox": {"FridgeFactor": factor, "ElecShutModifier": shut}}})
    return write("food_fridge.jsonl", out)


if __name__ == "__main__":
    print("state", state_cases(), "weight", weight_cases(), "aging", aging_cases(), "fridge", fridge_cases(), "state_all", state_all_cases())
