#!/usr/bin/env python3
"""Writes tests/sim/cases/skills/{perkmods,traitmods,climbpen,traitcap,traitstate,exercise,levels,perkboost,mult}.jsonl for spec/sim/skills-traits.md.
Style of gen_crafting.py / gen_body.py. Run: python3 tests/sim/gen_skills.py
Every case is a list of calls of the game's Lua API on the scenario player (spec/sim/scenario-format.md)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_items import call, n, FMT          # noqa: E402
from gen_body import perk, trait, case, write, set_stats, updates, SERVER_SLEEP   # noqa: E402

# ---------------------------------------------------------------- perk level effects (rule K1)
# Each skill's engine-read figures, the zero-argument player getters that changed with the level in the differential battery (probe s6).
PERK_GETTERS = {
    "Maintenance": ["getMaintenanceMod"],
    "Aiming": ["getAimingMod", "getAimingRangeMod", "getHitChancesMod", "getInvAimingMod", "getInvAimingRangeMod"],
    "Reloading": ["getReloadingMod"],
    "Woodwork": ["getBarricadeStrengthMod", "getBarricadeTimeMod", "getHammerSoundMod", "getMetalBarricadeStrengthMod"],
    "MetalWelding": ["getMetalBarricadeStrengthMod", "getWeldingSoundMod"],
    "Fitness": ["getClimbingFailChanceInt", "getClimbingFailChanceFloat", "getFatigueMod", "getPacingMod", "getRecoveryMod"],
    "Strength": ["getBaseForceOpenChance", "getClimbingFailChanceInt", "getClimbingFailChanceFloat", "getHittingMod", "getShovingMod", "getWeightMod"],
    "Lightfoot": ["getLightfootMod"],
    "Nimble": ["getNimbleMod", "getClimbingFailChanceInt", "getClimbingFailChanceFloat"],
    "Sprinting": ["getSprintMod"],
    "Sneak": ["getSneakSpotMod"],
}


def perkmod_cases():
    out = []
    for name, getters in PERK_GETTERS.items():
        for level in range(0, 11):
            steps = [call("player", "setPerkLevelDebug", [perk(name), level])]
            steps += [call("player", g, read=True) for g in getters]
            out.append(case(f"skills.perkmod.{name.lower()}.l{level}", "skills", "K1", steps, {}))
    # the climbing figure follows the sum of three skill levels: every combination of Fitness, Strength and Nimble levels (1,331 cases)
    for fit in range(11):
        for stre in range(11):
            for nim in range(11):
                steps = [call("player", "setPerkLevelDebug", [perk("Fitness"), fit]), call("player", "setPerkLevelDebug", [perk("Strength"), stre]),
                         call("player", "setPerkLevelDebug", [perk("Nimble"), nim]),
                         call("player", "getClimbingFailChanceInt", read=True), call("player", "getClimbingFailChanceFloat", read=True)]
                out.append(case(f"skills.perkmod.climb.f{fit}s{stre}n{nim}", "skills", "K1", steps, {}))
    for wood in range(11):               # the metal barricade figure with both Carpentry and Metal Welding raised
        for weld in range(11):
            steps = [call("player", "setPerkLevelDebug", [perk("Woodwork"), wood]), call("player", "setPerkLevelDebug", [perk("MetalWelding"), weld]),
                     call("player", "getMetalBarricadeStrengthMod", read=True)]
            out.append(case(f"skills.perkmod.metalbarricade.w{wood}m{weld}", "skills", "K1", steps, {}))
    for tr in ("GYMNAST", "DEXTROUS", "BURGLAR"):
        for fit in (0, 3, 10):
            for stre in (0, 6):
                for nim in (0, 4, 10):
                    steps = [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [trait(tr)]),
                             call("player", "setPerkLevelDebug", [perk("Fitness"), fit]), call("player", "setPerkLevelDebug", [perk("Strength"), stre]),
                             call("player", "setPerkLevelDebug", [perk("Nimble"), nim]),
                             call("player", "getClimbingFailChanceInt", read=True), call("player", "getClimbingFailChanceFloat", read=True)]
                    out.append(case(f"skills.perkmod.climbtrait.{tr.lower()}.f{fit}s{stre}n{nim}", "skills", "K1", steps, {}))
    # the fitness level also sets a statistic after an update; recovery modifier with a weight trait
    for level in range(0, 11):
        steps = [call("player", "setPerkLevelDebug", [perk("Fitness"), level])] + updates(1) + [call("stats", "get", [{"enum": "CharacterStat.FITNESS"}], read=True)]
        out.append(case(f"skills.perkmod.fitnessstat.l{level}", "skills", "K2", steps, {"multiplier": 1, "server": SERVER_SLEEP}))
    return write("skills", "perkmods", out)


# ---------------------------------------------------------------- trait effects on engine-read figures (rule K3)
TRAIT_GETTERS = [("player", "getClimbingFailChanceInt"), ("player", "isInventive"), ("traits", "getTraitWeatherPenaltyModifier"),
                 ("player", "getRecoveryMod"), ("traits", "getTraitDamageDealtReductionModifier"), ("player", "getChopTreeSpeed"),
                 ("player", "getDetectionRange"), ("player", "getHearDistanceModifier"), ("traits", "getTraitEnduranceLossModifier"),
                 ("player", "hasAwkwardHands"), ("nutrition", "isIncWeight"), ("player", "getMaintenanceMod")]


EFFECT_TRAITS = ["ALL_THUMBS", "ASTHMATIC", "AXEMAN", "BURGLAR", "DEAF", "DEXTROUS", "EMACIATED", "GYMNAST", "HARD_OF_HEARING", "INVENTIVE",
                 "INVENTIVE_PROF", "KEEN_HEARING", "OBESE", "OUTDOORSMAN", "OVERWEIGHT", "UNDERWEIGHT", "VERY_UNDERWEIGHT"]   # the 17 with a measured effect (probe s3)


def trait_steps(traits):
    steps = [call("player", "getCharacterTraits", as_="traits"), call("player", "getNutrition", as_="nutrition")]
    steps += [call("traits", "add", [trait(t)]) for t in traits]
    steps += [call(on, fn, read=True) for on, fn in TRAIT_GETTERS]
    return steps


def traitmod_cases(trait_enum_names):
    out = []
    for t in [None] + trait_enum_names:
        out.append(case(f"skills.traitmod.{(t or 'none').lower()}", "skills", "K3", trait_steps([t] if t else []), {}))
    # two traits at once (136 pairs of the 17): how effects combine
    for i, a_ in enumerate(EFFECT_TRAITS):
        for b_ in EFFECT_TRAITS[i + 1:]:
            out.append(case(f"skills.traitpair.{a_.lower()}.{b_.lower()}", "skills", "K3", trait_steps([a_, b_]), {}))
    # the weight traits against the Fitness level (recovery and damage figures)
    for t in ("OBESE", "OVERWEIGHT", "UNDERWEIGHT", "VERY_UNDERWEIGHT", "EMACIATED"):
        for level in (0, 3, 5, 10):
            steps = trait_steps([t])[:3] + [call("player", "setPerkLevelDebug", [perk("Fitness"), level])] + trait_steps([])[2:]
            out.append(case(f"skills.traitfit.{t.lower()}.f{level}", "skills", "K3", steps, {}))
    return write("skills", "traitmods", out)


def climbpen_cases():
    """The climbing figure for characters with a weight trait or clumsy hands, over many skill sums (probe: traitpair/traitfit differences)."""
    out = []
    sets = [(), ("OBESE",), ("OVERWEIGHT",), ("ALL_THUMBS",), ("UNDERWEIGHT",), ("VERY_UNDERWEIGHT",), ("EMACIATED",), ("GYMNAST", "OBESE"),
            ("GYMNAST", "OVERWEIGHT"), ("GYMNAST", "ALL_THUMBS"), ("GYMNAST",), ("OBESE", "OVERWEIGHT"), ("OBESE", "ALL_THUMBS"), ("OVERWEIGHT", "ALL_THUMBS")]
    for tr in sets:
        for fit in (0, 2, 5, 8, 10):
            for stre in (0, 5, 10):
                for nim in (0, 3, 6, 10):
                    steps = [call("player", "getCharacterTraits", as_="traits")] + [call("traits", "add", [trait(t)]) for t in tr]
                    steps += [call("player", "setPerkLevelDebug", [perk("Fitness"), fit]), call("player", "setPerkLevelDebug", [perk("Strength"), stre]),
                              call("player", "setPerkLevelDebug", [perk("Nimble"), nim]), call("player", "getClimbingFailChanceInt", read=True)]
                    out.append(case(f"skills.climbpen.{'_'.join(t.lower() for t in tr) or 'none'}.f{fit}s{stre}n{nim}", "skills", "K1", steps, {}))
    return write("skills", "climbpen", out)


def traitstate_cases():
    """Traits that move a statistic by themselves: panic and boredom of the phobias indoors and outdoors; weight of the weight-gain trait."""
    out = []
    for tr in (None, "CLAUSTROPHOBIC", "AGORAPHOBIC"):
        for place in ("indoors", "outdoors"):
            for count in (1, 2, 5, 20, 100):
                steps = [call("player", "getCharacterTraits", as_="traits")]
                if tr:
                    steps.append(call("traits", "add", [trait(tr)]))
                steps += updates(count) + [call("stats", "get", [{"enum": f"CharacterStat.{k}"}], read=True) for k in ("PANIC", "BOREDOM", "STRESS", "UNHAPPINESS", "IDLENESS")]
                out.append(case(f"skills.traitstate.{(tr or 'none').lower()}.{place}.u{count}", "skills", "K5", steps,
                                {"multiplier": 4.5, "place": place, "minutes_per_day": 90, "server": SERVER_SLEEP}))
    for tr in (None, "WEIGHT_GAIN", "WEIGHT_LOSS", "SMOKER"):
        for count in (1, 20, 200):
            steps = [call("player", "getCharacterTraits", as_="traits"), call("player", "getNutrition", as_="nutrition")]
            if tr:
                steps.append(call("traits", "add", [trait(tr)]))
            steps += updates(count) + [call("nutrition", "getWeight", read=True), call("nutrition", "isIncWeight", read=True), call("nutrition", "isDecWeight", read=True)]
            out.append(case(f"skills.traitstate.weight.{(tr or 'none').lower()}.u{count}", "skills", "K5", steps, {"multiplier": 4.5, "minutes_per_day": 90, "server": SERVER_SLEEP}))
    return write("skills", "traitstate", out)


EXERCISES = ["squats", "pushups", "situp", "burpees", "barbellcurl", "dumbbellpress", "bicepscurl"]


def exercise_cases():
    """Repetitions of an exercise driven on the character's exercise object: endurance cost and the regularity figure (probe s12)."""
    out = []
    endurance = {"enum": "CharacterStat.ENDURANCE"}
    for name in EXERCISES:
        for level in (0, 5, 10):
            for reps in (1, 3, 10):
                steps = [call("player", "getFitness", as_="fit"), call("fit", "init"), call("fit", "setCurrentExercise", [name]),
                         call("player", "setPerkLevelDebug", [perk("Fitness"), level]), call("stats", "set", [endurance, 1.0]),
                         {"op": "repeat", "n": reps, "steps": [call("fit", "exerciseRepeat")]},
                         call("stats", "get", [endurance], read=True), call("fit", "getRegularity", [name], read=True)]
                out.append(case(f"skills.exercise.{name}.f{level}.r{reps}", "skills", "E3", steps, {}))
    for name in ("squats", "burpees"):          # the regularity step against every Fitness level
        for level in range(11):
            steps = [call("player", "getFitness", as_="fit"), call("fit", "init"), call("fit", "setCurrentExercise", [name]),
                     call("player", "setPerkLevelDebug", [perk("Fitness"), level]), call("stats", "set", [endurance, 1.0]),
                     call("fit", "exerciseRepeat"), call("stats", "get", [endurance], read=True), call("fit", "getRegularity", [name], read=True)]
            out.append(case(f"skills.exercise.levels.{name}.f{level}", "skills", "E3", steps, {}))
    for tr in ("ASTHMATIC", "ATHLETIC", "OBESE", "STRONG"):
        for start in (1.0, 0.5):
            steps = [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [trait(tr)]), call("player", "getFitness", as_="fit"),
                     call("fit", "init"), call("fit", "setCurrentExercise", ["squats"]), call("stats", "set", [endurance, start]),
                     call("fit", "exerciseRepeat"), call("stats", "get", [endurance], read=True), call("fit", "getRegularity", ["squats"], read=True)]
            out.append(case(f"skills.exercise.trait.{tr.lower()}.e{n(start)}", "skills", "E3", steps, {}))
    for c in out:
        c["tol"] = 1e-5          # the cost per repetition carries a term below 1e-6 that depends on the Fitness level (unexplained)
    return write("skills", "exercise", out)


def capacity_cases():
    """Effective capacity of a free container for a character with Organized or Disorganized (probe s9)."""
    out = []
    for t in (None, "ORGANIZED", "DISORGANIZED", "FAST_LEARNER"):
        for cap in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 25, 30, 35, 40, 50, 75, 100):
            steps = [call("player", "getCharacterTraits", as_="traits")]
            if t:
                steps.append(call("traits", "add", [trait(t)]))
            steps += [{"op": "call", "on": "@ItemContainer", "fn": "new", "as": "box"}, call("box", "setCapacity", [cap]),
                      call("box", "getEffectiveCapacity", [{"ref": "player"}], read=True), call("box", "getCapacity", read=True),
                      call("inventory", "getEffectiveCapacity", [{"ref": "player"}], read=True)]
            out.append(case(f"skills.traitcap.{(t or 'none').lower()}.c{cap}", "skills", "K4", steps, {}))
    return write("skills", "traitcap", out)


# ---------------------------------------------------------------- experience object (rules X5 to X8)
C = "Cooking"


def xp(a, amount, boost=False, call_lua=False):
    return call("xp", "AddXP", [perk(a), amount, call_lua, boost, False])


def reads(a="Cooking"):
    return [call("xp", "getXP", [perk(a)], read=True), call("player", "getPerkLevel", [perk(a)], read=True)]


def level_cases():
    out = []
    # level and experience are separate counters
    for setter, label in (("LevelPerk", "levelperk"), ("setPerkLevelDebug", "debug")):
        for start in (0, 1, 3, 5, 9, 10):
            for amount in (10, 80, 300, 700, 3000, 6000, -1, -10, -300, -6000):
                steps = ([call("player", "LevelPerk", [perk(C)]) for _ in range(start)] if setter == "LevelPerk"
                         else [call("player", "setPerkLevelDebug", [perk(C), start])])
                steps += [xp(C, 400)] + reads() + [xp(C, amount)] + reads()
                out.append(case(f"skills.level.{label}{start}.a400.then{n(amount)}", "skills", "X5", steps, {}))
    for lvl in (0, 4, 10):
        steps = [call("player", "setPerkLevelDebug", [perk(C), lvl]), call("player", "LoseLevel", [perk(C)])] + reads()
        out.append(case(f"skills.level.lose{lvl}", "skills", "X5", steps, {}))
        steps = [call("player", "setPerkLevelDebug", [perk(C), lvl]), call("player", "LevelPerk", [perk(C)])] + reads()
        out.append(case(f"skills.level.gain{lvl}", "skills", "X5", steps, {}))
    for value in (-1, 11, 15):
        out.append(case(f"skills.level.debug{n(value)}", "skills", "X5", [call("player", "setPerkLevelDebug", [perk(C), value])] + reads(), {}))
    # experience placed by setXPToLevel leaves the level behind: later additions and subtractions show which totals count
    for start in (0, 2, 4, 6):
        for amount in (10, 300, 3000, 20000, -10, -500, -3000):
            steps = [call("xp", "setXPToLevel", [perk(C), start])] + reads() + [xp(C, amount)] + reads()
            out.append(case(f"skills.level.placed{start}.then{n(amount)}", "skills", "X5", steps, {}))
            steps = [call("player", "setPerkLevelDebug", [perk(C), start // 2]), call("xp", "setXPToLevel", [perk(C), start])] + reads() + [xp(C, amount)] + reads()
            out.append(case(f"skills.level.placedlow{start}.then{n(amount)}", "skills", "X5", steps, {}))
    for lvl in range(0, 11):
        out.append(case(f"skills.level.setxptolevel{lvl}", "skills", "X5", [call("xp", "setXPToLevel", [perk(C), lvl])] + reads(), {}))
    return write("skills", "levels", out)


def perkboost_cases():
    out = []
    for name in ("Cooking", "Sprinting", "Fitness", "Strength", "Aiming", "Woodwork", "Lightfoot"):
        for boost in (-2, -1, 0, 1, 2, 3, 4, 5, 10):
            for tr in ((), ("FAST_LEARNER",), ("SLOW_LEARNER",), ("PACIFIST",), ("CRAFTY",)):
                steps = [call("xp", "setPerkBoost", [perk(name), boost])]
                if tr:
                    steps = [call("player", "getCharacterTraits", as_="traits")] + [call("traits", "add", [trait(t)]) for t in tr] + steps
                steps += [xp(name, 100, True)] + reads(name) + [call("xp", "getPerkBoost", [perk(name)], read=True)]
                out.append(case(f"skills.perkboost.{name.lower()}.b{n(boost)}.{'_'.join(t.lower() for t in tr) or 'none'}", "skills", "X6", steps, {}))
    return write("skills", "perkboost", out)


def mult_cases():
    out = []
    levels_by_xp = [0, 75, 225, 525, 1275, 2775]
    # an entry (value, minimum level, maximum level) on a skill; boosted additions apply it when the value is above 1
    for value in (0, 0.5, 1, 1.5, 2, 3, -1):
        for lo, hi in ((0, 10), (0, 2), (3, 7), (5, 3)):
            steps = [call("xp", "setPerkBoost", [perk(C), 1]), call("xp", "addXpMultiplier", [perk(C), value, lo, hi]),
                     call("xp", "getMultiplier", [perk(C)], read=True), xp(C, 100, True), call("xp", "getXP", [perk(C)], read=True),
                     xp(C, 100, False), call("xp", "getXP", [perk(C)], read=True)]
            out.append(case(f"skills.mult.v{n(value)}.min{lo}.max{hi}", "skills", "X7", steps, {}))
    # the default boost (no entry in the boost map) with an entry
    for value in (2, 3):
        steps = [call("xp", "addXpMultiplier", [perk(C), value, 0, 10]), xp(C, 100, True), call("xp", "getXP", [perk(C)], read=True)]
        out.append(case(f"skills.mult.defaultboost.v{n(value)}", "skills", "X7", steps, {}))
    # a second entry replaces the first; an entry on another skill is not used
    steps = [call("xp", "setPerkBoost", [perk(C), 1]), call("xp", "addXpMultiplier", [perk(C), 2, 0, 10]), call("xp", "addXpMultiplier", [perk(C), 3, 0, 10]),
             call("xp", "getMultiplier", [perk(C)], read=True), xp(C, 100, True), call("xp", "getXP", [perk(C)], read=True)]
    out.append(case("skills.mult.second.replaces", "skills", "X7", steps, {}))
    steps = [call("xp", "setPerkBoost", [perk("Woodwork"), 1]), call("xp", "addXpMultiplier", [perk(C), 2, 0, 10]), xp("Woodwork", 100, True),
             call("xp", "getXP", [perk("Woodwork")], read=True), call("xp", "getMultiplier", [perk("Woodwork")], read=True)]
    out.append(case("skills.mult.otherperk", "skills", "X7", steps, {}))
    # the entry disappears when the level reaches its maximum by experience (see probe s4b)
    for hi in (0, 1, 2, 3):
        steps = [call("xp", "setPerkBoost", [perk(C), 1]), call("xp", "addXpMultiplier", [perk(C), 2, 0, hi])]
        for target in (74, 75, 224, 225, 524, 525, 1275):
            steps += [call("xp", "setXPToLevel", [perk(C), 0]), xp(C, target - 0), call("player", "getPerkLevel", [perk(C)], read=True),
                      call("xp", "getMultiplier", [perk(C)], read=True)]
        out.append(case(f"skills.mult.expiry.max{hi}", "skills", "X7", steps, {}))
    # jumps over the maximum level, and levels set directly first
    for hi in (0, 1, 2, 3):
        for amount in (74, 75, 300, 700, 6000):
            for start in (None, 1, 2, 3):
                steps = [call("xp", "setPerkBoost", [perk(C), 1]), call("xp", "addXpMultiplier", [perk(C), 2, 0, hi])]
                if start is not None:
                    steps.append(call("player", "setPerkLevelDebug", [perk(C), start]))
                steps += [xp(C, amount), call("player", "getPerkLevel", [perk(C)], read=True), call("xp", "getMultiplier", [perk(C)], read=True)]
                out.append(case(f"skills.mult.jump.max{hi}.a{amount}.start{start}", "skills", "X7", steps, {}))
    # an entry together with traits, a profession boost and the sandbox multiplier
    for value in (1.5, 2, 3):
        for tr in ((), ("FAST_LEARNER",), ("SLOW_LEARNER",), ("CRAFTY",)):
            for glob_ in (1, 2):
                setup = {"sandbox": {"MultiplierConfig.GlobalToggle": True, "MultiplierConfig.Global": glob_}}
                steps = [call("player", "getCharacterTraits", as_="traits")] + [call("traits", "add", [trait(t)]) for t in tr]
                steps += [{"op": "profession", "id": "base:chef"}, call("xp", "addXpMultiplier", [perk(C), value, 0, 10]), xp(C, 100, True), call("xp", "getXP", [perk(C)], read=True)]
                out.append(case(f"skills.mult.combo.v{n(value)}.{'_'.join(t.lower() for t in tr) or 'none'}.g{glob_}", "skills", "X7", steps, setup))
    return write("skills", "mult", out)


if __name__ == "__main__":
    names_file = Path(__file__).parent / "cases" / "skills" / "trait_names.json"      # trait type -> enum member name (class B, api dump and trait dump)
    names = sorted(json.loads(names_file.read_text()).values()) if names_file.exists() else None
    total = perkmod_cases()
    if names:
        total += traitmod_cases(names)
    total += exercise_cases() + traitstate_cases() + climbpen_cases() + capacity_cases() + level_cases() + perkboost_cases() + mult_cases()
    print("cases written:", total)
