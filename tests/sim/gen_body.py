#!/usr/bin/env python3
"""Writes tests/sim/cases/body/*.jsonl and tests/sim/cases/skills/*.jsonl for spec/sim/body-skills.md."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parent / "cases"
STATS = ["HUNGER", "THIRST", "FATIGUE", "STRESS", "BOREDOM", "IDLENESS"]
FATIGUE_RTOL = 1e-4
SERVER_SLEEP = {"SleepAllowed": True, "SleepNeeded": True}      # without them a server resets fatigue at every update


def stat(name):
    return {"enum": f"CharacterStat.{name}"}


def trait(name):
    return {"enum": f"CharacterTrait.{name}"}


def case(cid, area, rule, steps, setup, tier="exact"):
    return {"format": FMT, "id": cid, "area": area, "rule": rule, "tier": tier, "setup": setup, "steps": steps}


def write(area, name, cases):
    out = ROOT / area
    out.mkdir(parents=True, exist_ok=True)
    (out / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def set_stats(values):
    return [call("stats", "set", [stat(k), v]) for k, v in values.items()]


def add_traits(names):
    return [call("player", "getCharacterTraits", as_="traits")] + [call("traits", "add", [trait(t)]) for t in names]


def read_stats():
    return [call("stats", "get", [stat(k)], read=True) for k in STATS]


def updates(count):
    return [{"op": "repeat", "n": count, "steps": [call("player", "update")]}]


def rate_case(cid, rule, start, traits=(), m=4.5, mpd=90, sd=3, place="indoors", count=1, server=SERVER_SLEEP):
    setup = {"multiplier": m, "minutes_per_day": mpd, "sandbox": {"StatsDecrease": sd}, "server": server, "place": place}
    steps = add_traits(traits) if traits else []
    steps += set_stats(start) + updates(count) + read_stats()
    c = case(cid, "body", rule, steps, setup)
    c["rtol"] = {"2": FATIGUE_RTOL}       # read 2 is FATIGUE: the thermoregulator's multiplier drifts above 1 (spec B3)
    return c


def rate_cases():
    out = []
    for sd in (1, 2, 3, 4, 5):
        for m in (1, 4.5, 12):
            for h in (0, 0.3, 0.7):
                out.append(rate_case(f"body.rate.hunger.sd{sd}.m{n(m)}.h{n(h)}", "B1", {"HUNGER": h}, m=m, sd=sd))
            out.append(rate_case(f"body.rate.thirst.sd{sd}.m{n(m)}", "B2", {"THIRST": 0.2}, m=m, sd=sd))
    for tr in ((), ("HEARTY_APPETITE",), ("LIGHT_EATER",), ("HEARTY_APPETITE", "LIGHT_EATER")):
        for h in (0, 0.5):
            out.append(rate_case(f"body.rate.hunger.traits.{'_'.join(t.lower() for t in tr) or 'none'}.h{n(h)}", "B1", {"HUNGER": h}, traits=tr))
    for mpd in (30, 60, 90, 180, 360):
        out.append(rate_case(f"body.rate.hunger.day{mpd}", "B1", {"HUNGER": 0.2}, mpd=mpd))
        out.append(rate_case(f"body.rate.thirst.day{mpd}", "B2", {"THIRST": 0.2}, mpd=mpd))
        out.append(rate_case(f"body.rate.fatigue.day{mpd}", "B3", {"FATIGUE": 0.2}, mpd=mpd))
    for tr in ((), ("HIGH_THIRST",), ("LOW_THIRST",), ("HIGH_THIRST", "LOW_THIRST")):
        out.append(rate_case(f"body.rate.thirst.traits.{'_'.join(t.lower() for t in tr) or 'none'}", "B2", {"THIRST": 0.1}, traits=tr))
    for e in (1, 0.7, 0.5, 0.1, 0):
        for f in (0, 0.5, 0.95):
            for m in (1, 4.5):
                out.append(rate_case(f"body.rate.fatigue.e{n(e)}.f{n(f)}.m{n(m)}", "B3", {"ENDURANCE": e, "FATIGUE": f}, m=m))
    for tr in ((), ("NEEDS_LESS_SLEEP",), ("NEEDS_MORE_SLEEP",), ("NEEDS_LESS_SLEEP", "NEEDS_MORE_SLEEP")):
        out.append(rate_case(f"body.rate.fatigue.traits.{'_'.join(t.lower() for t in tr) or 'none'}", "B3", {"FATIGUE": 0.3, "ENDURANCE": 0.5}, traits=tr))
    out.append(rate_case("body.rate.fatigue.server_default", "B3", {"FATIGUE": 0.5}, server={}))
    for s in (0, 0.0001, 0.5, 1):
        for m in (1, 4.5, 12):
            out.append(rate_case(f"body.rate.stress.s{n(s)}.m{n(m)}", "B4", {"STRESS": s}, m=m))
    for place in ("indoors", "outdoors"):
        for idle in (0, 0.2, 0.5, 1):
            for b in (0, 10, 60):
                for m in (1, 4.5):
                    out.append(rate_case(f"body.rate.boredom.{place}.i{n(idle)}.b{n(b)}.m{n(m)}", "B5", {"IDLENESS": idle, "BOREDOM": b}, m=m, place=place))
    for count in (10, 100):
        out.append(rate_case(f"body.rate.accumulate.indoors.x{count}", "B6", {"HUNGER": 0.1, "THIRST": 0.1, "FATIGUE": 0.1, "STRESS": 0.4, "IDLENESS": 0.1, "BOREDOM": 5},
                             count=count))
        out.append(rate_case(f"body.rate.accumulate.outdoors.x{count}", "B6", {"HUNGER": 0.1, "THIRST": 0.1, "FATIGUE": 0.1, "STRESS": 0.4, "IDLENESS": 0.1, "BOREDOM": 5},
                             count=count, place="outdoors"))
    return write("body", "rates", out)


# moodle name -> (stat that drives it, thresholds low/moderate/high/max read from the build's thresholds, step for the cases)
MOODLES = {
    "HUNGRY": ("HUNGER", [0.0, 0.15, 0.25, 0.45, 0.7], 0.002), "THIRST": ("THIRST", [0.0, 0.12, 0.25, 0.7, 0.84], 0.002),
    "TIRED": ("FATIGUE", [0.0, 0.6, 0.7, 0.8, 0.9], 0.002), "BORED": ("BOREDOM", [0.0, 25, 50, 75, 90], 0.2),
    "UNHAPPY": ("UNHAPPINESS", [0.0, 20, 45, 60, 80], 0.2), "STRESS": ("STRESS", [0.0, 0.25, 0.5, 0.75, 0.9], 0.002),
    "PANIC": ("PANIC", [0.0, 6, 30, 65, 80], 0.2), "WET": ("WETNESS", [0.0, 15, 40, 70, 90], 0.2),
    "DRUNK": ("INTOXICATION", [0.0, 10, 30, 50, 70], 0.2), "SICK": ("SICKNESS", [0.0, 0.25, 0.5, 0.75, 0.9], 0.002),
    "ANGRY": ("ANGER", [0.0, 0.1, 0.25, 0.5, 0.75], 0.002),
}


def moodle_cases():
    out = []
    for moodle, (stat_name, thr, eps) in MOODLES.items():
        values = [0.0] + [round(t + d, 6) for t in thr[1:] for d in (-eps, eps)] + [round(thr[-1] * 1.05 + 0.01, 6)]
        for v in values:
            steps = set_stats({stat_name: v}) + updates(1) + [call("player", "getMoodles", as_="moodles"),
                    call("moodles", "getMoodleLevel", [{"enum": f"MoodleType.{moodle}"}], read=True)]
            out.append(case(f"body.moodle.{moodle.lower()}.v{n(v)}", "body", "M1", steps, {"multiplier": 1, "server": SERVER_SLEEP}))
    return write("body", "moodles", out)


def perk(name):
    return {"enum": f"Perks.{name}"}


def xp_add(perk_name, amount, boost):
    return call("xp", "AddXP", [perk(perk_name), amount, False, boost, False])


def xp_reads(perk_name):
    return [call("xp", "getXP", [perk(perk_name)], read=True), call("player", "getPerkLevel", [perk(perk_name)], read=True)]


def xp_cases():
    out = []
    amounts = [-1000000, -5, 0, 1, 74.99, 75, 76, 224.99, 225, 526, 1274, 1275, 2775, 10275, 32774, 32775, 32776, 1000000]
    for name in ("Cooking", "Axe", "Strength", "Fitness"):
        for a in amounts:
            steps = [xp_add(name, a, False)] + xp_reads(name)
            out.append(case(f"skills.xp.plain.{name.lower()}.a{n(a)}", "skills", "X1", steps, {}))
        # a rise then a fall crosses the thresholds both ways; levels follow the experience
        for up, down in ((300, -100), (300, -250), (2800, -2000), (5775, -1), (5775, 0)):
            steps = [xp_add(name, up, False), call("player", "getPerkLevel", [perk(name)], read=True), xp_add(name, down, False)] + xp_reads(name)
            out.append(case(f"skills.xp.plain.{name.lower()}.up{up}.down{n(-down)}", "skills", "X1", steps, {}))
    perks = ["Lightfoot", "Cooking", "Butchering", "Sprinting", "Fitness", "Strength", "Axe", "Aiming", "Maintenance"]
    for prof in ("base:unemployed", "base:burglar", "base:chef", "base:fitnessinstructor"):
        for name in perks:
            for tr in ((), ("FAST_LEARNER",), ("SLOW_LEARNER",), ("PACIFIST",), ("CRAFTY",), ("FAST_LEARNER", "SLOW_LEARNER")):
                steps = [{"op": "profession", "id": prof}] + (add_traits(tr) if tr else []) + [xp_add(name, 100, True)] + xp_reads(name)
                out.append(case(f"skills.xp.boost.{prof[5:]}.{name.lower()}.{'_'.join(t.lower() for t in tr) or 'none'}", "skills", "X2", steps, {}))
    for toggle, glob, cooking in ((True, 0.5, 1), (True, 1, 1), (True, 2, 1), (True, 4, 1), (False, 1, 1), (False, 2, 3), (False, 4, 0.5), (False, 1, 0)):
        for name in ("Cooking", "Axe"):
            setup = {"sandbox": {"MultiplierConfig.GlobalToggle": toggle, "MultiplierConfig.Global": glob, "MultiplierConfig.Cooking": cooking}}
            steps = [{"op": "profession", "id": "base:chef"}, xp_add(name, 100, True)] + xp_reads(name)
            out.append(case(f"skills.xp.sandbox.toggle{int(toggle)}.g{n(glob)}.c{n(cooking)}.{name.lower()}", "skills", "X3", steps, setup))
    return write("skills", "xp", out)


def strength_cases():
    out = []
    for level in range(0, 11):
        for hunger in (0, 0.3, 0.5, 0.8):
            steps = [call("player", "setPerkLevelDebug", [perk("Strength"), level])] + set_stats({"HUNGER": hunger}) + updates(2) + [
                call("player", "getMaxWeight", read=True), call("player", "getPerkLevel", [perk("Strength")], read=True),
                call("player", "getWeightMod", read=True), call("player", "getMoodles", as_="moodles"),
                call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HUNGRY"}], read=True)]
            out.append(case(f"skills.strength.l{level}.h{n(hunger)}", "skills", "S1", steps, {"multiplier": 1, "server": SERVER_SLEEP}))
    for thirst in (0.3, 0.5, 0.8):
        for level in (0, 5):
            steps = [call("player", "setPerkLevelDebug", [perk("Strength"), level])] + set_stats({"THIRST": thirst}) + updates(2) + [
                call("player", "getMaxWeight", read=True)]
            out.append(case(f"skills.strength.thirst{n(thirst)}.l{level}", "skills", "S1", steps, {"multiplier": 1, "server": SERVER_SLEEP}))
    return write("skills", "strength", out)


if __name__ == "__main__":
    print("rates", rate_cases(), "moodles", moodle_cases(), "xp", xp_cases(), "strength", strength_cases())
