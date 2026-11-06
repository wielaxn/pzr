#!/usr/bin/env python3
"""Writes tests/sim/cases/temperature/*.jsonl for spec/sim/calendar-climate.md part 3 (air temperature at a character, the thermoregulator,
clothing insulation, the hypothermia and hyperthermia moodles). Run: python3 tests/sim/gen_temperature.py. Deterministic."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parent / "cases" / "temperature"
STAT_T = {"enum": "CharacterStat.TEMPERATURE"}
NODES = 17
CLOTHES = ["Base.Jacket_Padded", "Base.Tshirt_DefaultTEXTURE", "Base.Hat_Beany", "Base.Gloves_LeatherGloves", "Base.Trousers_Denim", "Base.Shoes_Black"]


def case(cid, rule, setup, steps, tier="exact", **extra):
    c = {"format": FMT, "id": cid, "area": "temperature", "rule": rule, "tier": tier, "setup": setup, "steps": steps}
    c.update(extra)
    return c


def write(name, cases):
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def thermo():
    return [call("player", "getBodyDamage", as_="bd"), call("bd", "getThermoregulator", as_="th")]


def updates(k):
    return [{"op": "repeat", "n": k, "steps": [call("player", "update")]}]


def static_cases():
    out = []
    xs = [0, 0.05, 0.1, 0.25, 0.5, 0.75, 0.95, 1.0, 1.5]
    out.append(case("temp.static.insulation", "T1", {}, [call("@Temperature", "getTrueInsulationValue", [x], read=True) for x in xs]))
    out.append(case("temp.static.windresist", "T1", {}, [call("@Temperature", "getTrueWindresistanceValue", [x], read=True) for x in xs]))
    for t in (-30, -10, 0, 5, 10, 15, 20, 30):
        steps = [call("@Temperature", "WindchillCelsiusKph", [t, v], read=True) for v in (0, 1, 3, 6, 12, 24, 48, 80, 120)]
        out.append(case(f"temp.static.windchill.{n(t)}", "T2", {}, steps))
    for dl in (1, 2, 3, 4, 5, 8, 12, 27):
        steps = [call("@Temperature", "getFractionForRealTimeRatePerMin", [r], read=True) for r in (0.1, 1.0, 5.0)]
        out.append(case(f"temp.static.fraction.daylength{dl}", "T3", {"sandbox": {"DayLength": dl}}, steps))
    steps = [call("climate", "update")]
    return out


def wind_cases():
    out = []
    for w in (0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.65, 0.8, 1.0):
        out.append(case(f"temp.wind.kph.{n(w)}", "T4", {"climate": {"TEMPERATURE": 0, "WIND_INTENSITY": w}, "place": "outdoors"},
                        [call("climate", "update")] + [call("climate", f, read=True) for f in ("getWindIntensity", "getWindspeedKph", "getWindPower")]))
    return out


def air_cases():
    """Rule T5: the air temperature at a character: outdoors the temperature channel (with wind chill when asked), indoors on a powered grid 22."""
    out = []
    for place in ("outdoors", "indoors"):
        for t in range(-30, 51, 5):
            for w in (0, 0.3, 0.8):
                steps = [call("climate", "update")] + thermo() + [call("player", "update")] + [
                    call("climate", "getAirTemperatureForCharacter", [ref("player")], read=True),
                    call("climate", "getAirTemperatureForCharacter", [ref("player"), True], read=True),
                    call("th", "getTemperatureAir", read=True), call("th", "getTemperatureAirAndWind", read=True)]
                out.append(case(f"temp.air.{place}.{n(t)}.w{n(w)}", "T5", {"place": place, "climate": {"TEMPERATURE": t, "WIND_INTENSITY": w}}, steps))
    return out


def node_reads(fields):
    steps = []
    for i in range(NODES):
        steps.append(call("th", "getNode", [i], as_=f"nd{i}"))
        steps += [call(f"nd{i}", f, read=True) for f in fields]
    return steps


def node_table_case():
    return case("temp.nodes.table", "T6", {"place": "outdoors"}, thermo() + [call("th", "getNodeSize", read=True)] +
                node_reads(("getName", "getDistToCore", "getSkinSurface", "isCore")))


def clothing_cases():
    """Rule T7: the insulation and wind resistance of a node from the clothing worn on it; the coverage of each item."""
    out = []
    setup = {"multiplier": 4.5, "place": "outdoors", "climate": {"TEMPERATURE": 5, "WIND_INTENSITY": 0}}
    for full in CLOTHES:
        steps = thermo() + [call("@", "instanceItem", [full], as_="it"), call("it", "getInsulation", read=True), call("it", "getWindresistance", read=True),
                            call("it", "getBodyLocation", as_="loc"), call("player", "setWornItem", [ref("loc"), ref("it")]), call("climate", "update"), call("player", "update")]
        steps += node_reads(("getInsulation", "getWindresist"))
        out.append(case(f"temp.clothing.single.{full[5:]}", "T7", dict(setup), steps))
    combos = [("Base.Jacket_Padded", "Base.Tshirt_DefaultTEXTURE"), ("Base.Jacket_Padded", "Base.Tshirt_DefaultTEXTURE", "Base.Trousers_Denim", "Base.Hat_Beany",
              "Base.Gloves_LeatherGloves", "Base.Shoes_Black"), ("Base.Trousers_Denim", "Base.Shoes_Black")]
    for k, items in enumerate(combos):
        steps = thermo()
        for j, full in enumerate(items):
            steps += [call("@", "instanceItem", [full], as_=f"it{j}"), call(f"it{j}", "getBodyLocation", as_=f"loc{j}"), call("player", "setWornItem", [ref(f"loc{j}"), ref(f"it{j}")])]
        steps += [call("climate", "update"), call("player", "update")] + node_reads(("getInsulation", "getWindresist"))
        out.append(case(f"temp.clothing.combo{k}", "T7", dict(setup), steps))
    for a in CLOTHES:
        for b in CLOTHES:
            if a != b:
                steps = thermo()
                for j, full in enumerate((a, b)):
                    steps += [call("@", "instanceItem", [full], as_=f"it{j}"), call(f"it{j}", "getBodyLocation", as_=f"loc{j}"), call("player", "setWornItem", [ref(f"loc{j}"), ref(f"it{j}")])]
                steps += [call("climate", "update"), call("player", "update")] + node_reads(("getInsulation",))
                out.append(case(f"temp.clothing.pair.{a[5:]}.{b[5:]}", "T7", dict(setup), steps))
    for cond in (10, 6, 2, 0):
        for wet in (0, 30, 100):
            steps = thermo() + [call("@", "instanceItem", ["Base.Jacket_Padded"], as_="it"), call("it", "setCondition", [cond]), call("it", "setWetness", [wet]),
                                call("it", "getBodyLocation", as_="loc"), call("player", "setWornItem", [ref("loc"), ref("it")]),
                                call("it", "getCondition", read=True), call("it", "getWetness", read=True), call("it", "getCurrentCondition", read=True),
                                call("climate", "update"), call("player", "update")]
            steps += [call("th", "getNode", [6], as_="nd6"), call("nd6", "getInsulation", read=True), call("nd6", "getWindresist", read=True), call("nd6", "getClothingWetness", read=True)]
            out.append(case(f"temp.clothing.jacket.c{cond}.w{wet}", "T7", dict(setup), steps))
    return out


CORE_READS = ("getCoreTemperature", "getMetabolicRate", "getMetabolicRateReal", "getBodyHeatDelta", "getCoreHeatDelta", "getDbg_totalHeat", "getDbg_totalHeatRaw",
              "getDbg_primTotal", "getDbg_secTotal", "getEnergyMultiplier", "getFluidsMultiplier", "getFatigueMultiplier")


def core_reads():
    out = [call("th", f, read=True) for f in CORE_READS] + [call("stats", "get", [STAT_T], read=True)]
    for i in (0, 6, 8, 13):
        out += [call("th", "getNode", [i], as_=f"nd{i}"), call(f"nd{i}", "getSkinCelcius", read=True), call(f"nd{i}", "getPrimaryDelta", read=True), call(f"nd{i}", "getHeatDelta", read=True)]
    return out


def core_cases():
    """Rule T8: the thermoregulator over updates, naked or dressed, at fixed air temperature, wind and humidity."""
    out = []
    for place in ("outdoors", "indoors"):
        for t in (-20, -5, 5, 15, 22, 28, 34, 40, 48):
            for w, h in ((0, 0.3), (0.5, 0.8)):
                if place == "indoors" and (w, h) != (0, 0.3):
                    continue
                for k in (1, 10, 100):
                    steps = thermo() + [call("climate", "update")] + updates(k) + core_reads()
                    out.append(case(f"temp.core.naked.{place}.{n(t)}.w{n(w)}.h{n(h)}.u{k}", "T8", {"multiplier": 4.5, "place": place,
                                    "climate": {"TEMPERATURE": t, "WIND_INTENSITY": w, "HUMIDITY": h}}, steps))
    return out


def dressed_cases():
    out = []
    sets = {"jacket": ["Base.Jacket_Padded"], "full": ["Base.Jacket_Padded", "Base.Tshirt_DefaultTEXTURE", "Base.Trousers_Denim", "Base.Hat_Beany", "Base.Gloves_LeatherGloves", "Base.Shoes_Black"]}
    for name, items in sets.items():
        for t in (-20, 0, 15, 35):
            for w in (0, 0.6):
                for k in (10, 100):
                    steps = thermo()
                    for j, full in enumerate(items):
                        steps += [call("@", "instanceItem", [full], as_=f"it{j}"), call(f"it{j}", "getBodyLocation", as_=f"loc{j}"), call("player", "setWornItem", [ref(f"loc{j}"), ref(f"it{j}")])]
                    steps += [call("climate", "update")] + updates(k) + [call("inventory", "getCapacityWeight", read=True)] + core_reads()
                    out.append(case(f"temp.core.{name}.{n(t)}.w{n(w)}.u{k}", "T8", {"multiplier": 4.5, "place": "outdoors",
                                    "climate": {"TEMPERATURE": t, "WIND_INTENSITY": w, "HUMIDITY": 0.3}}, steps))
    return out


def mixed_cases(count=60, seed=20261106):
    """Held-out check of T8: random mixes of every effect above (place, air, wind, humidity, clothing, a load, body weight, Fitness and Strength levels, endurance,
    hunger and thirst below the first moodle, a held activity, a forced body temperature), read at the same updates. Deterministic (fixed seed)."""
    import random
    rng = random.Random(seed)
    out = []
    activities = ("Sleeping", "LightDomestic", "Walking5kmh", "UsingTools", "HeavyWork", "Running10kmh", "MAX")
    for i in range(count):
        place = rng.choice(("outdoors", "outdoors", "outdoors", "indoors"))
        air = rng.choice(range(-30, 51, 2))
        wind = rng.choice((0.0, 0.2, 0.6, 1.0)) if place == "outdoors" else 0.0
        humidity = rng.choice((0.0, 0.3, 0.6, 1.0))
        worn = [c for c in CLOTHES if rng.random() < 0.4]
        before = []
        if rng.random() < 0.4:
            before += carry(rng.randint(1, 14))
        before += [call("nut", "setWeight", [rng.randint(75, 120)])]
        before += [call("player", "setPerkLevelDebug", [{"enum": "Perks.Fitness"}, rng.randint(0, 10)]), call("player", "setPerkLevelDebug", [{"enum": "Perks.Strength"}, rng.randint(0, 10)])]
        before += [call("stats", "set", [{"enum": "CharacterStat.ENDURANCE"}, rng.choice((1.0, 0.8, 0.5, 0.2, 0.0))]),
                   call("stats", "set", [{"enum": "CharacterStat.HUNGER"}, round(rng.random() * 0.14, 3)]),
                   call("stats", "set", [{"enum": "CharacterStat.THIRST"}, round(rng.random() * 0.11, 3)])]
        each = hold_activity(rng.choice(activities), rng.randint(5, 40)) if rng.random() < 0.4 else None
        stat_t = round(rng.uniform(28.0, 39.9), 1) if rng.random() < 0.25 else None
        if worn and stat_t is not None and stat_t > 37.0:
            stat_t = None      # a strongly sweating body in clothes wets the character: not modelled yet (spec T8, open), so the mix avoids it
        if worn and air > 36:
            air = 36
        c = trace_case(f"temp.mixed.{i:03d}", "mixed", place, air, wind=wind, humidity=humidity, before=[call("player", "getNutrition", as_="nut")] + before, each_update=each, worn=worn, stat_temperature=stat_t)
        c["note"] = f"place {place}, air {air}, wind {wind}, humidity {humidity}, worn {len(worn)}, stat {stat_t}"
        out.append(c)
    return out


def moodle_cases():
    """Rule T9: the hypothermia and hyperthermia moodle levels from the core temperature statistic."""
    out = []
    thresholds_low = [36.5, 35.0, 30.0, 25.0]
    thresholds_high = [37.5, 39.0, 40.0, 41.0]
    values = {x for t in thresholds_low + thresholds_high for x in (t - 0.1, t + 0.1)} | {37.0, 20.0, 42.0}
    for v in sorted(values):
        steps = thermo() + [call("climate", "update"), {"op": "repeat", "n": 30, "steps": [call("stats", "set", [STAT_T, v]), call("player", "update")]},
                            call("stats", "get", [STAT_T], read=True), call("th", "getCoreTemperature", read=True),
                            call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HYPOTHERMIA"}], read=True), call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HYPERTHERMIA"}], read=True)]
        steps.insert(2, call("player", "getMoodles", as_="moodles"))
        out.append(case(f"temp.moodle.core.{n(round(v, 2))}", "T9", {"multiplier": 4.5, "place": "indoors", "climate": {"TEMPERATURE": 22}}, steps))
    return out


# ---------------------------------------------------------------- traces: the thermoregulator update by update (rule T8)
TRACE_AT = (1, 2, 3, 4, 5, 10, 20, 50, 100)      # the updates after which the state is read
TRACE_CORE = ("getCoreTemperature", "getBodyHeatDelta", "getCoreHeatDelta", "getDbg_totalHeat", "getDbg_totalHeatRaw", "getDbg_primTotal", "getDbg_secTotal",
              "getMetabolicRate", "getMetabolicRateReal", "getEnergyMultiplier", "getFluidsMultiplier", "getFatigueMultiplier",
              "getTemperatureAir", "getTemperatureAirAndWind", "getExternalAirTemperature", "getSetPoint", "getEnergy", "getBodyFluids")
TRACE_STATS = ("TEMPERATURE", "THIRST", "HUNGER", "FATIGUE", "ENDURANCE", "FITNESS")
TRACE_NODE = ("getSkinCelcius", "getCelcius", "getPrimaryDelta", "getSecondaryDelta", "getHeatDelta")
TRACE_NODE_DRESSED = TRACE_NODE + ("getInsulation", "getWindresist")


def trace_reads(dressed=False):
    """The state read after a trace update: the regulator's figures, six statistics, and five (seven when dressed) figures of each of the 17 nodes."""
    steps = [call("th", f, read=True) for f in TRACE_CORE] + [call("stats", "get", [{"enum": "CharacterStat." + n_}], read=True) for n_ in TRACE_STATS]
    return steps + node_reads(TRACE_NODE_DRESSED if dressed else TRACE_NODE)


def trace_case(cid, effect, place, air, wind=0.0, humidity=0.3, before=(), each_update=None, worn=(), stat_temperature=None, last=100):
    """One trace: the setup, the steps `before` the first update, then updates 1 to `last`; `each_update(u)` gives the steps run before update u
    (an activity held by a script, a statistic set again); the state is read after each update in TRACE_AT. `effect` names the effect isolated."""
    steps = thermo()
    for j, full in enumerate(worn):
        steps += [call("@", "instanceItem", [full], as_=f"it{j}"), call(f"it{j}", "getBodyLocation", as_=f"loc{j}"), call("player", "setWornItem", [ref(f"loc{j}"), ref(f"it{j}")])]
    steps += list(before)
    if stat_temperature is not None:
        steps.append(call("stats", "set", [STAT_T, stat_temperature]))
    steps.append(call("climate", "update"))
    for u in range(1, last + 1):
        if each_update is not None:
            steps += each_update(u)
        steps.append(call("player", "update"))
        if u in TRACE_AT:
            steps += trace_reads(bool(worn))
    setup = {"multiplier": 4.5, "place": place, "climate": {"TEMPERATURE": air, "WIND_INTENSITY": wind, "HUMIDITY": humidity}}
    # the three multipliers are 64-bit sums: compared to 1e-13 relative (the last bit of a 64-bit sum differs in a few samples), everything else exactly
    per_sample = sum(1 for st in trace_reads(bool(worn)) if st.get("read"))
    at = [TRACE_CORE.index(f) for f in ("getEnergyMultiplier", "getFluidsMultiplier", "getFatigueMultiplier")]
    rtol = {str(k * per_sample + i): 1e-13 for k in range(len(TRACE_AT)) for i in at}
    return case(cid, "T8", setup, steps, effect=effect, rtol=rtol)


def hold_activity(name, until):
    """Before every update up to `until`, a script names the activity (what an action does while it runs)."""
    return lambda u: [call("@Metabolics", "valueOf", [name], as_="activity"), call("th", "setMetabolicTarget", [ref("activity")])] if u <= until else []


def carry(weight):
    return [call("@", "instanceItem", ["Base.Nails"], as_="load"), call("load", "setActualWeight", [weight]), call("inventory", "AddItem", [ref("load")])]


def trace_cases():
    """T8 isolated one effect at a time, every case read after updates 1, 2, 3, 4, 5, 10, 20, 50 and 100: the air alone, the wind, the humidity (it matters when the
    body sweats), the first update (indoors the raw climate is used once), the activity (a held activity, a load, tiredness), a forced body temperature."""
    out = []
    for t in (-30, -20, -10, 0, 5, 10, 15, 20, 22, 25, 28, 30, 33, 34, 36, 40, 45, 50):
        out.append(trace_case(f"temp.trace.air.outdoors.{n(t)}", "air", "outdoors", t))
    for t in (-20, 15, 22, 40):
        out.append(trace_case(f"temp.trace.air.indoors.{n(t)}", "air", "indoors", t))
    for t in (-20, 0, 15, 30):
        for w in (0.1, 0.5, 1.0):
            out.append(trace_case(f"temp.trace.wind.{n(t)}.w{n(w)}", "wind", "outdoors", t, wind=w))
    for t in (34, 40, 48):
        for h in (0.0, 0.5, 0.8, 1.0):
            out.append(trace_case(f"temp.trace.humidity.{n(t)}.h{n(h)}", "humidity", "outdoors", t, humidity=h))
    for name in ("Sleeping", "LightDomestic", "Walking5kmh", "HeavyWork", "Running15kmh", "MAX"):
        out.append(trace_case(f"temp.trace.activity.hold20.{name}", "activity", "indoors", 22, each_update=hold_activity(name, 20)))
    for name in ("Walking5kmh", "MAX"):
        out.append(trace_case(f"temp.trace.activity.hold100.{name}.hot", "activity", "outdoors", 34, each_update=hold_activity(name, 100)))
    for w in (1, 4, 8, 12):
        out.append(trace_case(f"temp.trace.activity.load{w}", "activity", "indoors", 22, before=carry(w)))
    for e in (0.9, 0.5, 0.2, 0.0):
        out.append(trace_case(f"temp.trace.activity.endurance.{n(e)}", "activity", "indoors", 22, before=[call("stats", "set", [{"enum": "CharacterStat.ENDURANCE"}, e])]))
    out.append(trace_case("temp.trace.activity.load8.walk", "activity", "indoors", 22, before=carry(8), each_update=hold_activity("Walking5kmh", 20)))
    out.append(trace_case("temp.trace.activity.load8.sleep", "activity", "indoors", 22, before=carry(8), each_update=hold_activity("Sleeping", 20)))
    out.append(trace_case("temp.trace.activity.tired.walk", "activity", "indoors", 22, before=[call("stats", "set", [{"enum": "CharacterStat.ENDURANCE"}, 0.3])], each_update=hold_activity("Walking5kmh", 20)))
    for v in (20.0, 25.0, 30.0, 35.0, 36.3, 37.5, 38.5, 40.0):
        out.append(trace_case(f"temp.trace.body.indoors.{n(v)}", "body", "indoors", 22, stat_temperature=v))
    for v in (30.0, 36.0, 38.0):
        out.append(trace_case(f"temp.trace.body.held.{n(v)}", "body", "indoors", 22, each_update=lambda u, v=v: [call("stats", "set", [STAT_T, v])]))
    return out


def main():
    total = 0
    for name, cases in (("static", static_cases() + wind_cases()), ("air", air_cases()), ("nodes", [node_table_case()] + clothing_cases()), ("core", core_cases() + dressed_cases()), ("trace", trace_cases()), ("mixed", mixed_cases()), ("moodle", moodle_cases())):
        k = write(name, cases)
        print(name, k)
        total += k
    print("total", total)


if __name__ == "__main__":
    main()
