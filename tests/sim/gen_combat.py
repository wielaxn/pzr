#!/usr/bin/env python3
"""Writes tests/sim/cases/combat/config.jsonl for spec/sim/movement-combat.md (the combat configuration: 69 named values with a default,
a minimum and a maximum, read and set through the Lua global getCombatConfig()). The key names are the Lua-visible interface
(CombatConfigKey members); the numbers come back from the oracle. Run: python3 tests/sim/gen_combat.py."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

OUT = Path(__file__).resolve().parent / "cases" / "combat"
KEYS = Path(__file__).with_name("combat_keys.txt")
HUGE = 1.0e6


def key(name):
    return {"enum": f"CombatConfigKey.{name}"}


def config_case(name, category):
    steps = [call("@", "getCombatConfig", as_="cfg"),
             call("cfg", "get", [key(name)], as_="v0", read=True),          # 0: the value in force (the default)
             call("cfg", "set", [key(name), HUGE]), call("cfg", "get", [key(name)], read=True),   # 1: clamped to the maximum
             call("cfg", "set", [key(name), -HUGE]), call("cfg", "get", [key(name)], read=True),  # 2: clamped to the minimum
             call("cfg", "set", [key(name), ref("v0")]), call("cfg", "get", [key(name)], read=True)]    # 3: put back: equals read 0
    return {"format": FMT, "id": f"combat.config.{name}", "area": "combat", "rule": "C1", "tier": "exact", "note": category,
            "setup": {"multiplier": 4.5}, "steps": steps}


# ---------------------------------------------------------------- critical hit chance of a melee swing (rule C3)
WEAPONS = {"Base.BaseballBat": "Blunt", "Base.Axe": "Axe", "Base.Machete": "LongBlade", "Base.KitchenKnife": "SmallBlade",
           "Base.Sledgehammer": "Blunt", "Base.Crowbar": "Blunt", "Base.SpearCrafted": "Spear", "Base.HuntingKnife": "SmallBlade"}
STAT_TOLERANCE = 0.0


def crit_case(cid, weapon, skill=0, both_hands=False, endurance=1.0, load=0.0, panic=0.0, toughness=None, updates=2):
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("player", "setPrimaryHandItem", [ref("w")])]
    if both_hands:
        steps.append(call("player", "setSecondaryHandItem", [ref("w")]))
    steps.append(call("player", "setPerkLevelDebug", [{"enum": f"Perks.{WEAPONS[weapon]}"}, skill]))
    if load:
        steps += [call("@", "instanceItem", ["Base.Nails"], as_="ballast"), call("ballast", "setActualWeight", [load]),
                  call("inventory", "AddItem", [ref("ballast")])]
    steps.append(call("stats", "set", [{"enum": "CharacterStat.ENDURANCE"}, endurance]))
    if panic:
        steps.append(call("stats", "set", [{"enum": "CharacterStat.PANIC"}, panic]))
    steps.append({"op": "repeat", "n": updates, "steps": [call("player", "update")]})
    steps += [call("player", "getX", as_="px"), call("player", "getY", as_="py"),
              call("@", "getCell", as_="cell"), call("@IsoZombie", "new", [ref("cell")], as_="z"),
              call("w", "getCriticalChance", read=True),
              call("player", "calculateCritChance", [ref("z")], read=True),
              call("player", "getWeaponLevel", read=True),
              call("player", "getMoodles", as_="moodles"),
              call("moodles", "getMoodleLevel", [{"enum": "MoodleType.ENDURANCE"}], read=True),
              call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HEAVY_LOAD"}], read=True),
              call("moodles", "getMoodleLevel", [{"enum": "MoodleType.PANIC"}], read=True),
              call("w", "isTwoHandWeapon", read=True), call("w", "isAlwaysKnockdown", read=True)]
    setup = {"multiplier": 4.5, "place": "indoors"}
    if toughness is not None:
        setup["sandbox"] = {"ZombieLore.Toughness": toughness}
    return {"format": FMT, "id": cid, "area": "combat", "rule": "C3", "tier": "exact", "note": "", "setup": setup,
            "desc": {"weapon": weapon, "skill": skill, "both_hands": both_hands, "endurance": endurance, "load": load, "panic": panic,
                     "toughness": toughness}, "steps": steps}


def live_config_case(cid, key_name, low_value):
    """A ranged critical chance read at distance 0 before and after a configuration key is set: the rules read the object when they run."""
    steps = [call("@", "instanceItem", ["Base.Pistol"], as_="w"), call("player", "setPrimaryHandItem", [ref("w")]),
             call("player", "getX", as_="px"), call("player", "getY", as_="py"),
             {"op": "repeat", "n": 2, "steps": [call("player", "update")]},
             call("@", "getCell", as_="cell"), call("@IsoZombie", "new", [ref("cell")], as_="z"), call("z", "setX", [ref("px")]), call("z", "setY", [ref("py")]), call("z", "setZ", [0]),
             call("@", "getCombatConfig", as_="cfg"), call("cfg", "get", [key(key_name)], as_="v0", read=True),
             call("player", "calculateCritChance", [ref("z")], read=True),
             call("cfg", "set", [key(key_name), low_value]),
             call("player", "calculateCritChance", [ref("z")], read=True),
             call("cfg", "set", [key(key_name), ref("v0")]),
             call("player", "calculateCritChance", [ref("z")], read=True)]
    return {"format": FMT, "id": cid, "area": "combat", "rule": "C1", "tier": "exact", "note": "live read of the configuration",
            "setup": {"multiplier": 4.5, "place": "indoors"}, "steps": steps}


def crit_cases():
    out = []
    for w in WEAPONS:
        for skill in (0, 1, 3, 5, 8, 10):
            out.append(crit_case(f"combat.crit.{w.split('.')[1]}.skill{skill}", w, skill=skill))
    for w in ("Base.Sledgehammer", "Base.Axe"):
        for both in (False, True):
            out.append(crit_case(f"combat.crit.{w.split('.')[1]}.both{int(both)}", w, skill=4, both_hands=both))
    for e in (1.0, 0.7, 0.4, 0.2, 0.05):
        out.append(crit_case(f"combat.crit.bat.endurance{n(e)}", "Base.BaseballBat", skill=2, endurance=e))
    for load in (7.0, 9.0, 11.0):
        out.append(crit_case(f"combat.crit.bat.load{n(load)}", "Base.BaseballBat", skill=2, load=load))
    for panic in (10.0, 40.0, 70.0, 90.0):
        out.append(crit_case(f"combat.crit.bat.panic{n(panic)}", "Base.BaseballBat", skill=2, panic=panic))
    for t in (1, 2, 3, 4):
        out.append(crit_case(f"combat.crit.axe.toughness{t}", "Base.Axe", skill=5, toughness=t))
    return out


def live_cases():
    return [live_config_case("combat.config.live.point_blank_bonus", "POINT_BLANK_TO_HIT_MAXIMUM_BONUS", 10.0),
            live_config_case("combat.config.live.point_blank_bonus_zero", "POINT_BLANK_TO_HIT_MAXIMUM_BONUS", 0.0)]


# ---------------------------------------------------------------- jam chance of a firearm (rule F1), statistical
JAM_DRAWS = 4000


def jam_case(cid, weapon, condition, aiming, strength, racking, multiplier=None):
    steps = [call("@", "instanceItem", [weapon], as_="w"), call("w", "setCondition", [condition]),
             call("player", "setPerkLevelDebug", [{"enum": "Perks.Aiming"}, aiming]),
             call("player", "setPerkLevelDebug", [{"enum": "Perks.Strength"}, strength]),
             call("w", "getJamGunChance", read=True), call("w", "getConditionMax", read=True), call("w", "getCondition", read=True),
             {"op": "repeat", "n": JAM_DRAWS, "steps": [call("w", "setJammed", [False]), call("w", "checkJam", [ref("player"), racking], read=True)]}]
    setup = {"multiplier": 4.5, "place": "indoors"}
    if multiplier is not None:
        setup["sandbox"] = {"FirearmJamMultiplier": multiplier}
    return {"format": FMT, "id": cid, "area": "combat", "rule": "F1", "tier": "statistical", "note": "", "setup": setup,
            "desc": {"weapon": weapon, "condition": condition, "aiming": aiming, "strength": strength, "racking": racking, "multiplier": multiplier,
                     "draws": JAM_DRAWS}, "steps": steps}


def jam_cases():
    out = []
    for cond in (10, 7, 4, 1):
        for aiming, strength in ((0, 0), (4, 5), (5, 3), (3, 5), (10, 10)):
            for racking in (False, True):
                out.append(jam_case(f"combat.jam.pistol.c{cond}.a{aiming}s{strength}.r{int(racking)}", "Base.Pistol", cond, aiming, strength, racking))
    for mult in (1, 2, 3, 4, 5):
        out.append(jam_case(f"combat.jam.pistol.mult{mult}", "Base.Pistol", 6, 4, 5, True, mult))
    for w in ("Base.Revolver", "Base.Shotgun", "Base.HuntingRifle", "Base.AssaultRifle"):
        out.append(jam_case(f"combat.jam.{w.split('.')[1]}.c3", w, 3, 0, 0, False))
    return out


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rows = [line.split() for line in KEYS.read_text().splitlines() if line.strip()]
    cases = [config_case(k, c) for k, c in rows]
    (OUT / "config.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    print("config", len(cases))
    crit = crit_cases() + live_cases()
    (OUT / "crit.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in crit))
    print("crit", len(crit))
    jam = jam_cases()
    (OUT / "jam.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in jam))
    print("jam", len(jam))


if __name__ == "__main__":
    main()
