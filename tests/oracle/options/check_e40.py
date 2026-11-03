#!/usr/bin/env python3
"""Check the sandbox file experiments E40a to E40k against spec/data/sandbox-options.md (rules F1 to F12).
usage: check_e40.py --a RUN --b RUN --c RUN --d RUN --e RUN --f RUN --i RUN [--k RUN]  (explore runs of sandbox_dump.lua
with inputs/e40*.lua placed as the server's SandboxVars file)"""
import argparse, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import lib

# E40a: option -> (expected value text as the game prints it, rule)
A = {
    "Zombies": ("2", "plain number"),
    "Distribution": ("1", "above max: rejected, value stays at the default"),
    "ZombieVoronoiNoise": ("true", "number for a boolean: its text 0.0 is not a boolean word, rejected"),
    "ZombieRespawn": ("3", "numeric string accepted"),
    "ZombieMigrate": ("false", "string 0 is a boolean word"),
    "DayLength": ("5", "5.9 read as number then cut to 5"),
    "StartYear": ("1", "0 is below min 1: rejected"),
    "StartMonth": ("7", "text that is not a number: rejected"),
    "StartDay": ("9", "negative below min: rejected"),
    "StartTime": ("2", "boolean true for an enum: text true is not a number, rejected"),
    "DayNightCycle": ("2", "plain number"),
    "ClimateCycle": ("1", "string true for an enum: rejected"),
    "FoodLootNew": ("0.8", "above max 4: rejected"),
    "LiteratureLootNew": ("1.25", "numeric string for a double"),
    "SkillBookLoot": ("0.6", "negative below min: rejected"),
    "RollsMultiplier": ("0.1", "exactly min: accepted"),
    "LootItemRemovalList": ("123.0", "number for a string option: its text form"),
    "WorldItemRemovalList": ("true", "boolean for a string option: its text form"),
    "RemoveStoryLoot": ("true", "string TRUE accepted in any case"),
    "RemoveZombieLoot": ("false", "number 1 for a boolean: text 1.0 rejected"),
    "ErosionDays": ("0", "above max 36500: rejected"),
    "Temperature": ("3", "3.9 cut to 3"),
    "Rain": ("3", "abc rejected"),
    "Farming": ("2", "plain number"),
    "HoursForCorpseRemoval": ("-0.5", "double between min -1 and max"),
    "InjurySeverity": ("3", "plain number"),
    "DamageToPlayerFromHitByACar": ("2", "plain number"),
    "SirenShutoffHours": ("168", "exactly max: accepted"),
    "ZombieLore.Speed": ("1", "nested table entry"),
    "ZombieLore.Sight": ("5", "nested entry above max: rejected"),
    "ZombieLore.SprinterPercentage": ("55", "55.5 cut to 55"),
    "ZombieLore.ZombiesArmorFactor": ("7", "numeric string for a nested double"),
    "MultiplierConfig.Global": ("2.5", "nested double"),
    "MultiplierConfig.Aiming": ("3", "nested double"),
    "ZombieConfig.PopulationMultiplier": ("1.5", "nested double"),
    "ZombieConfig.RallyGroupSize": ("20", "nested above max 1000: rejected"),
    "ZombieConfig.ZombiesCountBeforeDelete": ("12", "nested integer"),
    "Map.AllowMiniMap": ("true", "nested boolean"),
    "Basement.SpawnFrequency": ("2", "nested enum"),
}
OTHERS = {  # file letter -> {option: (expected, rule)}
    "b": {"DayLength": ("14", "VERSION 2: old value 8 becomes 14"), "CarSpawnRate": ("4", "VERSION below 4: values above 1 move up one"),
          "RecentlySurvivorVehicles": ("3", "VERSION below 5: values above 0 move up one"), "WaterShut": ("3", "plain"),
          "Zombies": ("3", "plain")},
    "c": {"DayLength": ("5", "VERSION 4: no day length change reaches the value"), "CarSpawnRate": ("3", "VERSION 4: not upgraded"),
          "RecentlySurvivorVehicles": ("3", "VERSION below 5")},
    "d": {"DayLength": ("5", "no VERSION: treated as version 0, 5 is not an old value"), "CarSpawnRate": ("4", "no VERSION: below 4, moves up one")},
    "e": {"DayLength": ("5", "bad VERSION (text): version 0"), "CarSpawnRate": ("3", "not in file: default")},
    "f": {"Zombies": ("4", "empty table: all defaults"), "DayLength": ("4", "default")},
    "i": {"DayLength": ("5", "VERSION 5: unchanged"), "CarSpawnRate": ("3", "not in file: default"), "Zombies": ("3", "plain")},
    "k": {"DayLength": ("26", "VERSION 1: old value 9 becomes 26")},
}


def check(label, run, expect):
    state = lib.sandbox_state(run)
    bad = 0
    for name, (want, why) in expect.items():
        got = state[name]["value"]
        if got != want:
            bad += 1
            print(f"DIFF {label} {name}: expected {want!r} got {got!r} ({why})")
    return len(expect), bad


def main():
    ap = argparse.ArgumentParser()
    for letter in "abcdefik":
        ap.add_argument("--" + letter)
    a = vars(ap.parse_args())
    total = bad = 0
    for letter in "abcdefik":
        if a[letter]:
            n, b = check("e40" + letter, a[letter], A if letter == "a" else OTHERS[letter])
            total, bad = total + n, bad + b
    # every option must be a number/boolean/string in the Lua table with the type of its option
    state = lib.sandbox_state(a["a"])
    for name, s in state.items():
        want = {"boolean": "boolean", "string": "string"}.get(s["type"], "number")
        if s["lua_type"] != want:
            bad += 1
            print(f"DIFF lua type {name}: {s['lua_type']} expected {want}")
        total += 1
    print(f"{total} expectations, {bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
