#!/usr/bin/env python3
"""Writes tests/sim/cases/fire_power_fluids/*.jsonl for spec/sim/fire-power-fluids.md (grid shut-off day, drinking, fluid readings).
Run: python3 tests/sim/gen_fire_power_fluids.py. Deterministic; the output is committed."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parent / "cases" / "fire_power_fluids"
AREA = "fire_power_fluids"
HOURS_PER_DAY = 24
DAY_STARTS_AT = 7.0           # the day counter steps at 07:00 (oracle-capabilities O9)


def stat(name):
    return {"enum": f"CharacterStat.{name}"}


def case(cid, rule, steps, setup=None, tier="exact", note=""):
    c = {"format": FMT, "id": cid, "area": AREA, "rule": rule, "tier": tier, "note": note, "steps": steps}
    if rule.startswith("F"):
        c["tol"] = 1e-3
    if setup:
        c["setup"] = setup
    return c


def write(name, cases):
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def clock_for_age(age_hours):
    """World age in hours -> the nights counter and hour of day that give it (hours before 07:00 stay in the same counter value)."""
    nights = int(age_hours // HOURS_PER_DAY)
    hour = age_hours - HOURS_PER_DAY * nights + DAY_STARTS_AT
    if hour >= HOURS_PER_DAY:
        hour -= HOURS_PER_DAY
    return {"nights": nights, "hour": hour}


def grid_cases():
    out = []
    ages = lambda m: sorted({0.0, 1.0, 5.5, m * 24 - 24, m * 24 - 1, m * 24 - 0.5, m * 24 - 0.02, m * 24, m * 24 + 0.02, m * 24 + 0.5, m * 24 + 1, m * 24 + 24, 2000.0})
    for m in (-1, 0, 1, 2, 3, 5, 14, 30, 100):
        for age in ages(m):
            if age < 0:
                continue
            setup = {"time": clock_for_age(age), "sandbox": {"ElecShutModifier": m}, "place": "outdoors"}
            steps = [call("square", "hasGridPower", read=True), call("square", "haveElectricity", read=True)]
            out.append(case(f"fpf.grid.m{n(m)}.age{n(round(age, 3))}", "E1", steps, setup, note=f"modifier {m}, world age {age} h"))
    return out


DRINK_FLUIDS = ["Water", "TaintedWater", "CarbonatedWater", "Beer", "Whiskey", "Wine", "Mead", "Rum", "Vodka", "Cola", "SodaPop", "CowMilk", "SheepMilk", "MilkChocolate", "Coffee", "Tea",
                "Honey", "JuiceOrange", "JuiceTomato", "SpiffoJuice", "SimpleSyrup", "RubbingAlcohol", "Bleach", "Cologne", "Perfume", "Dye", "HairDye", "Blood", "AnimalBlood",
                "Petrol", "Acid", "PoisonPotent", "CleaningLiquid", "SecretFlavoring"]
DRINK_START = {"THIRST": 0.8, "HUNGER": 0.8, "FATIGUE": 0.5, "STRESS": 0.5, "UNHAPPINESS": 50, "BOREDOM": 50, "ENDURANCE": 0.5}
DRINK_READS = ["THIRST", "HUNGER", "FATIGUE", "STRESS", "UNHAPPINESS", "BOREDOM", "ENDURANCE", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN"]
NUTRITION_READS = ["getCalories", "getLipids", "getCarbohydrates", "getProteins"]
BOTTLE = "Base.DebugFluid"       # a container with no fluid restriction and a capacity of 100


def trait(name):
    return {"enum": f"CharacterTrait.{name}"}


def drink_steps(fluids, share, start=None, traits=()):
    """fluids: list of (name, amount). The player drinks `share` of the bottle's content; reads the stats, the nutrition and what is left."""
    steps = [call("player", "getCharacterTraits", as_="traits")] + [call("traits", "add", [trait(t)]) for t in traits]
    steps += [call("stats", "set", [stat(k), v]) for k, v in (start or DRINK_START).items()]
    steps += [call("@", "instanceItem", [BOTTLE], as_="bottle"), call("bottle", "getFluidContainer", as_="fc"), call("fc", "Empty")]
    for name, amount in fluids:
        steps += [call("@Fluid", "Get", [name], as_="f_" + name), call("fc", "addFluid", [ref("f_" + name), amount])]
    steps += [call("player", "getNutrition", as_="nut")] + [call("nut", g, read=True) for g in NUTRITION_READS]
    steps += [call("fc", "getAmount", read=True)]
    steps += [call("stats", "get", [stat(k)], read=True) for k in DRINK_READS]
    steps += [call("player", "DrinkFluid", [ref("bottle"), share])]
    steps += [call("nut", g, read=True) for g in NUTRITION_READS]
    steps += [call("fc", "getAmount", read=True)]
    steps += [call("stats", "get", [stat(k)], read=True) for k in DRINK_READS]
    return steps


def drink_cases():
    out = []
    for fluid in DRINK_FLUIDS:
        for amount in (0.1, 0.5, 1.0):
            out.append(case(f"fpf.drink.{fluid.lower()}.a{n(amount)}.s1", "F2", drink_steps([(fluid, amount)], 1.0)))
        out.append(case(f"fpf.drink.{fluid.lower()}.a1.s0p25", "F2", drink_steps([(fluid, 1.0)], 0.25)))
    for share in (-1, 0, 0.1, 0.5, 1, 1.5, 7):
        out.append(case(f"fpf.drink.share.water.s{n(share)}", "F1", drink_steps([("Water", 0.5)], share)))
    for t in (0, 0.05, 0.2, 0.9, 1.0):
        out.append(case(f"fpf.drink.clamp.thirst{n(t)}", "F2", drink_steps([("Water", 0.5)], 1.0, {"THIRST": t})))
    for e in (0.0, 0.95, 1.0):
        out.append(case(f"fpf.drink.clamp.endurance{n(e)}", "F2", drink_steps([("Water", 0.5)], 1.0, {"ENDURANCE": e})))
    for i in (0, 10, 90, 100):
        out.append(case(f"fpf.drink.clamp.intox{n(i)}", "F4", drink_steps([("Beer", 1.0)], 1.0, {"THIRST": 0.8, "INTOXICATION": i})))
    for other in ("Bleach", "TaintedWater", "Beer", "Whiskey", "Cologne", "Coffee", "Cola", "CowMilk"):
        for share in (0.5, 0.1, 0.02):
            out.append(case(f"fpf.drink.mix.water_{other.lower()}.r{n(share)}", "F2", drink_steps([("Water", 1 - share), (other, share)], 1.0)))
    for h in (0.0, 0.3, 0.5, 0.59, 0.6, 0.61, 0.7, 0.75, 0.79, 0.8, 0.81, 0.9, 1.0):
        for fluid, amount in (("Beer", 0.5), ("Wine", 1.0)):
            out.append(case(f"fpf.drink.hunger.{fluid.lower()}.h{n(h)}", "F4", drink_steps([(fluid, amount)], 1.0, {"THIRST": 0.8, "HUNGER": h})))
    for tr in ("IRON_GUT", "WEAK_STOMACH"):
        for fluids, tag in (([("TaintedWater", 1.0)], "tainted"), ([("Water", 0.8), ("TaintedWater", 0.2)], "mixtainted"), ([("Bleach", 0.05)], "bleach"), ([("Cologne", 0.5)], "cologne"),
                            ([("Water", 0.9), ("Bleach", 0.1)], "mixbleach")):
            out.append(case(f"fpf.drink.trait.{tr.lower()}.{tag}", "F5", drink_steps(fluids, 1.0, traits=(tr,))))
    return out


READ_FLUIDS = ["Water", "TaintedWater", "Bleach", "PoisonPotent", "Petrol", "Beer", "Blood", "RubbingAlcohol", "CleaningLiquid", "Acid", "Cologne", "Perfume", "Dye", "CarbonatedWater", "Honey", "CowMilk"]
READ_CALLS = ["isPoisonous", "getPoisonRatio", "getPoisonEffect", "isTainted", "isTaintedStatusKnown", "isWaterSource", "isWaterOnlySource", "isMixture", "getAmount", "isFilledWithCleanWater"]


def reading_cases():
    out = []
    for fluid in READ_FLUIDS:
        for ratio in (1.0, 0.5, 0.1, 0.01):
            steps = [call("@FluidContainer", "CreateContainer", as_="c"), call("c", "setCapacity", [10])]
            if ratio < 1:
                steps += [call("@Fluid", "Get", ["Water"], as_="fw"), call("c", "addFluid", [ref("fw"), round(1 - ratio, 4)])]
            steps += [call("@Fluid", "Get", [fluid], as_="fx"), call("c", "addFluid", [ref("fx"), ratio])]
            steps += [call("c", g, read=True) for g in READ_CALLS]
            out.append(case(f"fpf.read.{fluid.lower()}.r{n(ratio)}", "F7", steps))
    for amount in (0.5, 1, 5, 10):
        steps = [call("@FluidContainer", "CreateContainer", as_="c"), call("c", "setCapacity", [10]), call("@Fluid", "Get", ["Water"], as_="fw"), call("c", "addFluid", [ref("fw"), amount])]
        steps += [call("c", g, read=True) for g in READ_CALLS]
        out.append(case(f"fpf.read.water.a{n(amount)}", "F7", steps))
    return out


def main():
    total = {"grid": write("grid", grid_cases()), "drink": write("drink", drink_cases()), "reading": write("reading", reading_cases())}
    (ROOT / "all.jsonl").write_text("".join((ROOT / f"{k}.jsonl").read_text() for k in total))      # one server session runs all of them
    print(total)


if __name__ == "__main__":
    main()
