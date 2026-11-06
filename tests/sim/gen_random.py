#!/usr/bin/env python3
"""Random scenario generator (prototype of spec/sim/scenario-generator.md). Seeded and deterministic: the same seed and count give the same
file. Output goes to .local/sim/random/<area>-<seed>.jsonl (not committed); minimised failures are copied by hand into tests/sim/cases/.
  python3 tests/sim/gen_random.py --area items --seed 1 --count 300
  python3 tools/oracle/sim.py --cases .local/sim/random/items-1.jsonl --id random_items_1 --bot
  python3 tests/oracle/sim/check_random.py --area items --seed 1
"""
import argparse, json, random
from pathlib import Path
from gen_items import call, ref, FMT
from gen_body import SERVER_SLEEP, STATS, add_traits, perk, set_stats, stat, updates, xp_add, xp_reads, read_stats
from gen_food import FOODS, time_for_age, START_AGE
from gen_fluids import FLUIDS, get_fluid, box, state as fluid_state

OUT = Path(__file__).resolve().parents[2] / ".local" / "sim" / "random"
BAGS = ["Base.Bag_Schoolbag", "Base.Tote", "Base.Toolbox"]
DRAINS = ["Base.Candle", "Base.Matches", "Base.Lighter", "Base.AlcoholWipes"]
FOOD_NAMES = [f for f in FOODS if f != "Base.TinnedBeans"] + ["Base.TinnedBeans"]


def r2(rng, lo, hi): return round(rng.uniform(lo, hi), 2)


def case(cid, area, steps, setup=None, rtol=None):
    c = {"format": FMT, "id": cid, "area": area, "rule": "random", "tier": "exact", "setup": setup or {}, "steps": steps}
    if rtol: c["rtol"] = rtol
    return c


def item_case(rng, i):
    steps, reads_from = [], []
    for k in range(rng.randint(0, 2)):               # bags
        name = f"bag{k}"
        steps += [call("@", "instanceItem", [rng.choice(BAGS)], as_=name)]
        if rng.random() < 0.5: steps.append(call(name, "setCapacity", [rng.randint(0, 60)]))
        if rng.random() < 0.5: steps.append(call(name, "setWeightReduction", [rng.randint(-5, 105)]))
        if rng.random() < 0.3: steps.append(call(name, "setActualWeight", [r2(rng, 0, 60)]))
        steps += [call(name, "getInventory", as_=name + "_in"), call("inventory", "AddItem", [ref(name)])]
        reads_from.append(name)
    for k in range(rng.randint(0, 8)):                # loose and packed items
        w = r2(rng, 0, 12)
        steps += [call("@", "instanceItem", ["Base.Nails"], as_=f"n{k}"), call(f"n{k}", "setActualWeight", [w])]
        where = rng.choice(["inventory"] + [b + "_in" for b in reads_from])
        steps.append(call(where, "AddItem", [ref(f"n{k}")]))
    if reads_from and rng.random() < 0.6:
        steps.append(call("player", rng.choice(["setClothingItem_Back", "setPrimaryHandItem", "setSecondaryHandItem"]), [ref(rng.choice(reads_from))]))
    if rng.random() < 0.3:
        steps += add_traits([rng.choice(["ORGANIZED", "DISORGANIZED"])])
    steps += [call("inventory", fn, read=True) for fn in ("getCapacityWeight", "getContentsWeight")]
    steps += [call("player", "getInventoryWeight", read=True), call("player", "isOverEncumbered", read=True)]
    steps.append(call("inventory", "getFreeCapacity", [ref("player")], read=True))
    for b in reads_from:
        steps += [call(b, fn, read=True) for fn in ("getCapacity", "getUnequippedWeight", "getEquippedWeight")]
        steps += [call(b, "getEffectiveCapacity", [ref("player")], read=True), call(b + "_in", "getFreeCapacity", [ref("player")], read=True)]
        steps += [call(b + "_in", "hasRoomFor", [ref("player"), r2(rng, 0, 15)], read=True)]
    return case(f"random.items.{i}", "items", steps)


def food_case(rng, i):
    full = rng.choice(FOOD_NAMES)
    fresh, rotten = FOODS[full]
    hours = rng.choice([0, 1, 5, 24, 80, 200, 700])
    steps = [call("@ItemContainer", "new", as_="box"), call("box", "setType", [rng.choice(["none", "fridge", "freezer", "crate"])]),
             call("@", "instanceItem", [full], as_="food"), call("box", "AddItem", [ref("food")])]
    if rng.random() < 0.5: steps.append(call("food", "setAge", [r2(rng, 0, min(rotten * 1.5, 400))]))
    if rng.random() < 0.4: steps.append(call("food", "setCooked", [True]))
    if rng.random() < 0.2: steps.append(call("food", "setBurnt", [True]))
    if rng.random() < 0.3: steps.append(call("food", "setHungChange", [-r2(rng, 0, 0.6)]))
    steps += [{"op": "set_clock", "time": time_for_age(START_AGE + hours)}, call("food", "updateAge")]
    for fn in ("getAge", "isFresh", "isRotten", "getHungerChange", "getThirstChange", "getStressChange", "getBoredomChange", "getUnhappyChange",
               "getEnduranceChange", "getActualWeight"):
        steps.append(call("food", fn, read=True))
    setup = {"time": {"nights": 2, "hour": 10}, "sandbox": {"FoodRotSpeed": rng.randint(1, 5), "FridgeFactor": rng.randint(1, 6), "ElecShutModifier": rng.choice([-1, 1, 5, 14, 30])}}
    return case(f"random.items.food.{i}", "items", steps, setup)


def fluid_case(rng, i):
    names = rng.sample(FLUIDS, 4)
    steps = box(round(rng.uniform(0.05, 5), 2), "a") + box(round(rng.uniform(0.05, 5), 2), "b") + [get_fluid(f) for f in names]
    for _ in range(rng.randint(2, 8)):
        op = rng.choice(["add", "add", "remove", "transfer", "transfer_back", "shrink"])
        which = rng.choice("ab")
        if op == "add": steps.append(call(which, "addFluid", [ref("f_" + rng.choice(names)), r2(rng, -0.2, 2)]))
        elif op == "remove": steps.append(call(which, "removeFluid", [r2(rng, -0.2, 2)]))
        elif op == "transfer": steps.append(call("@FluidContainer", "Transfer", [ref("a"), ref("b"), r2(rng, 0, 3)]))
        elif op == "transfer_back": steps.append(call("@FluidContainer", "Transfer", [ref("b"), ref("a"), r2(rng, 0, 3)]))
        else: steps.append(call(which, "setCapacity", [r2(rng, 0, 4)]))
        if rng.random() < 0.4: steps.append(call(which, "getAmount"))
    for c in "ab":
        steps += fluid_state(c) + [call(c, "isMixture", read=True), call(c, "getPrimaryFluid", read=True), call(c, "getPrimaryFluidAmount", read=True)]
        steps += [call(c, "getSpecificFluidAmount", [ref("f_" + f)], read=True) for f in names]
    return case(f"random.items.fluid.{i}", "items", steps)


def drain_case(rng, i):
    full = rng.choice(DRAINS)
    steps = [call("@ItemContainer", "new", as_="box"), call("@", "instanceItem", [full], as_="d"), call("box", "AddItem", [ref("d")])]
    for _ in range(rng.randint(1, 6)):
        k = rng.choice(["use", "use", "float", "uses"])
        if k == "use":
            for _ in range(rng.randint(1, 40)): steps.append(call("d", "Use"))
        elif k == "float": steps.append(call("d", "setCurrentUsesFloat", [r2(rng, -0.5, 1.5)]))
        else: steps.append(call("d", "setCurrentUses", [rng.randint(0, 40)]))
    steps += [call("d", fn, read=True) for fn in ("getCurrentUses", "getCurrentUsesFloat", "getActualWeight")]
    steps += [call("box", "getItems", as_="list"), call("list", "size", read=True)]
    return case(f"random.items.drain.{i}", "items", steps)


def body_case(rng, i):
    traits = rng.sample(["HEARTY_APPETITE", "LIGHT_EATER", "HIGH_THIRST", "LOW_THIRST", "NEEDS_LESS_SLEEP", "NEEDS_MORE_SLEEP"], rng.randint(0, 3))
    start = {"HUNGER": round(rng.random(), 3), "THIRST": round(rng.random(), 3), "FATIGUE": round(rng.random(), 3), "STRESS": round(rng.random(), 3),
             "IDLENESS": round(rng.random(), 3), "BOREDOM": round(rng.uniform(0, 100), 2), "ENDURANCE": round(rng.random(), 3)}
    setup = {"multiplier": round(rng.uniform(0.5, 15), 2), "minutes_per_day": rng.choice([30, 60, 90, 180, 360]), "sandbox": {"StatsDecrease": rng.randint(1, 5)},
             "server": SERVER_SLEEP, "place": rng.choice(["indoors", "outdoors"])}
    steps = (add_traits(traits) if traits else []) + set_stats(start) + updates(rng.choice([1, 2, 5, 20, 60])) + read_stats()
    return case(f"random.body.{i}", "body", steps, setup, rtol={"2": 1e-2})


def xp_case(rng, i):
    skills = ["Cooking", "Axe", "Strength", "Fitness", "Lightfoot", "Sprinting", "Aiming", "Butchering", "Maintenance"]
    steps = [{"op": "profession", "id": rng.choice(["base:unemployed", "base:burglar", "base:chef", "base:fitnessinstructor"])}]
    tr = rng.sample(["FAST_LEARNER", "SLOW_LEARNER", "PACIFIST", "CRAFTY"], rng.randint(0, 3))
    if tr: steps += add_traits(tr)
    for _ in range(rng.randint(1, 6)):
        name = rng.choice(skills)
        steps.append(xp_add(name, round(rng.choice([rng.uniform(-3000, 8000), rng.uniform(0, 300), 1e6, -1e6]), 1), rng.random() < 0.6))
    for name in skills: steps += xp_reads(name)
    setup = {"sandbox": {"MultiplierConfig.GlobalToggle": rng.random() < 0.5, "MultiplierConfig.Global": rng.choice([0.5, 1, 2, 3]), "MultiplierConfig.Cooking": rng.choice([0.5, 1, 2])}}
    return case(f"random.skills.{i}", "skills", steps, setup)


KINDS = {"items": [item_case, item_case, food_case, fluid_case, drain_case], "body": [body_case], "skills": [xp_case]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--area", choices=sorted(KINDS), required=True)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--count", type=int, default=300)
    args = ap.parse_args()
    rng = random.Random(args.seed)
    cases = [rng.choice(KINDS[args.area])(rng, i) for i in range(args.count)]
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{args.area}-{args.seed}.jsonl"
    path.write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    print(path, len(cases))


if __name__ == "__main__":
    main()
