#!/usr/bin/env python3
"""Writes tests/sim/cases/tunables/{start,live}.jsonl for spec/sim/tunable-constants.md.

start.jsonl: one fresh update per constant, reading the Lua table value and the resulting statistic (run once per way of loading a
tuning mod, tools/oracle/sim.py --mod-file ...). live.jsonl: the same update, then the table value is multiplied by 3 in the middle of
the case, then the update again (after resetting the statistic), twice; shows from which update a change takes effect."""
import json
from pathlib import Path
from gen_items import call, ref, FMT, n
from gen_body import set_stats, stat, SERVER_SLEEP

ROOT = Path(__file__).resolve().parent / "cases" / "tunables"
TABLE = "ZomboidGlobals"
M = 4.5
LIVE_FACTOR = 3

# key -> (stat read, start values, place, updates before the read, spec rule)
BODY = {
    "HungerIncrease": ("HUNGER", {"HUNGER": 0.0}, "indoors", 1, "B1"),
    "ThirstIncrease": ("THIRST", {"THIRST": 0.2}, "indoors", 1, "B2"),
    "FatigueIncrease": ("FATIGUE", {"FATIGUE": 0.2}, "indoors", 1, "B3"),
    "StressDecrease": ("STRESS", {"STRESS": 0.5}, "indoors", 1, "B4"),
    "BoredomIncrease": ("BOREDOM", {"IDLENESS": 0.5, "BOREDOM": 10}, "indoors", 1, "B5"),
    "BoredomDecrease": ("BOREDOM", {"BOREDOM": 50}, "outdoors", 1, "B5"),
    "IdleIncrease": ("IDLENESS", {"IDLENESS": 0.0}, "indoors", 1, "B5"),
    # other fields of the same table that the scenario player can show
    "UnhappinessIncrease": ("UNHAPPINESS", {"BOREDOM": 80, "UNHAPPINESS": 10}, "indoors", 2, "-"),
    "AngerDecrease": ("ANGER", {"ANGER": 0.5}, "indoors", 1, "-"),
    "PoisonLevelDecrease": ("POISON", {"POISON": 50}, "indoors", 1, "-"),
    "FoodSicknessDecrease": ("FOOD_SICKNESS", {"FOOD_SICKNESS": 0.5}, "indoors", 1, "-"),
}


def setup(place="indoors"):
    return {"multiplier": M, "minutes_per_day": 90, "sandbox": {"StatsDecrease": 3}, "server": SERVER_SLEEP, "place": place}


def case(cid, rule, steps, place="indoors"):
    c = {"format": FMT, "id": cid, "area": "tunables", "rule": rule, "tier": "exact", "setup": setup(place), "steps": steps}
    c["rtol"] = {}
    return c


def read_key(key):
    return {"op": "read_table", "table": TABLE, "key": key}


def update(count):
    return {"op": "repeat", "n": count, "steps": [call("player", "update")]}


def read_stat(name):
    return call("stats", "get", [stat(name)], read=True)


def one_update(key, stat_name, start, updates):
    """Set the start values, run the updates, read the statistic (after the first update too when there are two)."""
    steps = set_stats(start)
    if updates == 2:
        steps += [update(1), read_stat(stat_name)]
    steps += [update(1), read_stat(stat_name)]
    return steps


def start_cases():
    out = []
    for key, (stat_name, start, place, updates, rule) in BODY.items():
        steps = [read_key(key)] + one_update(key, stat_name, start, updates)
        out.append(case(f"tun.start.{key.lower()}", rule, steps, place))
    out.append(case("tun.start.equippedorwornencumbrancemultiplier", "W4", equipped_weight_steps(), "indoors"))
    return out


def equipped_weight_steps():
    return [read_key("EquippedOrWornEncumbranceMultiplier"), call("@", "instanceItem", ["Base.Nails"], as_="a"),
            call("a", "setActualWeight", [2.0]), call("a", "getEquippedWeight", read=True)]


def live_cases():
    out = []
    for key, (stat_name, start, place, updates, rule) in BODY.items():
        steps = [read_key(key)] + one_update(key, stat_name, start, updates)
        steps += [{"op": "scale_table", "table": TABLE, "key": key, "factor": LIVE_FACTOR}, read_key(key)]
        steps += one_update(key, stat_name, start, updates)
        steps += one_update(key, stat_name, start, updates)
        out.append(case(f"tun.live.{key.lower()}", rule, steps, place))
    key = "EquippedOrWornEncumbranceMultiplier"
    steps = equipped_weight_steps() + [{"op": "scale_table", "table": TABLE, "key": key, "factor": LIVE_FACTOR}, read_key(key),
                                       call("a", "getEquippedWeight", read=True)]
    out.append(case("tun.live.equippedorwornencumbrancemultiplier", "W4", steps))
    out += lua_reader_cases()
    out.append(sandbox_table_case())
    out += accept_function_case()
    return out


def fluid_item(fluid, amount):
    return [call("@", "instanceItem", ["Base.BucketEmpty"], as_="it"), call("it", "getFluidContainer", as_="fc"),
            call("@Fluid", "Get", [fluid], as_="fl"), call("fc", "addFluid", [ref("fl"), amount])]


def lua_reader_cases():
    """Constants that shipped Lua reads from the table at the moment it runs."""
    key = "fireFightingFluidContainerMillilitresPerUse"
    steps = [read_key(key)] + fluid_item("Water", 1.0) + [call("@FireFighting", "getWaterUsesFloat", [ref("it")], read=True),
            {"op": "scale_table", "table": TABLE, "key": key, "factor": 2}, read_key(key),
            call("@FireFighting", "getWaterUsesFloat", [ref("it")], read=True)]
    yield case("tun.live.lua.firefighting_ml_per_use", "-", steps)
    key = "LightFromPetrolAmount"
    steps = [read_key(key)] + fluid_item("Petrol", 0.15) + [call("@ISCampingMenu", "isPetrol", [ref("it")], read=True),
            {"op": "scale_table", "table": TABLE, "key": key, "factor": 2}, read_key(key),
            call("@ISCampingMenu", "isPetrol", [ref("it")], read=True)]
    yield case("tun.live.lua.light_from_petrol", "-", steps)


def sandbox_table_case():
    """Does assigning to the Lua table SandboxVars change the rule that the option object drives (spec oracle-capabilities O10)?"""
    option = lambda: [call("@", "getSandboxOptions", as_="so"), call("so", "getOptionByName", ["StatsDecrease"], as_="opt")]
    hunger = [call("stats", "set", [stat("HUNGER"), 0.0]), update(1), read_stat("HUNGER")]
    steps = option() + [call("opt", "getValue", read=True)] + hunger
    steps += [{"op": "read_table", "table": "SandboxVars", "key": "StatsDecrease"}, {"op": "set_table", "table": "SandboxVars", "key": "StatsDecrease", "value": 1},
              {"op": "read_table", "table": "SandboxVars", "key": "StatsDecrease"}, call("opt", "getValue", read=True)] + hunger
    steps += [call("opt", "setValue", [1])] + hunger + [call("opt", "setValue", [3])]
    return case("tun.live.sandboxvars_table", "O10", steps)


def accept_function_case():
    """The accept function a container script names (spec items-containers R7) is looked up by name in its Lua table. Measured: the first
    question about a container that names the function resolves it, and the engine keeps what it found for the rest of the run."""
    ask = [call("inner", "isItemAllowed", [ref("thing")], read=True), call("inner", "hasRoomFor", [ref("player"), ref("thing")], read=True)]
    replace = lambda name, answer: {"op": "set_table", "table": "AcceptItemFunction", "key": name, "returns": answer}

    def container(item):
        return [call("@", "instanceItem", [item], as_="ring"), call("ring", "getInventory", as_="inner"), call("@", "instanceItem", ["Base.Nails"], as_="thing")]
    # a name nobody has asked about yet: replaced before the first question, then replaced again
    first = container("Base.AmmoStrap_Shells") + [replace("AmmoStrap_Shells", True)] + ask + [replace("AmmoStrap_Shells", False)] + ask
    # a name asked about first (the original answers), then replaced
    used = container("Base.AmmoStrap_Bullets") + ask + [replace("AmmoStrap_Bullets", True)] + ask + container("Base.AmmoStrap_Bullets") + ask
    return [case("tun.live.lua.accept_function_replaced_before_first_use", "R7", first), case("tun.live.lua.accept_function_replaced_after_use", "R7", used)]


def write(name, cases):
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


if __name__ == "__main__":
    print("start", write("start.jsonl", start_cases()), "live", write("live.jsonl", list(live_cases())))
