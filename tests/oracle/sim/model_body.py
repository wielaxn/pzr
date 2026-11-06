"""Model of the body rules (B, M) of spec/sim/body-skills.md: the statistics of an idle awake player per update, and moodle levels.
Constants: media/lua/shared/defines.lua ZomboidGlobals (class A) and the thresholds measured by the moodle cases."""
from simcheck import f32

# ZomboidGlobals (defines.lua): HungerIncrease = 0.0000032 * 3, ThirstIncrease = 0.0000040 * 2, FatigueIncrease = 0.0000345,
# StressDecrease = 0.00003, BoredomIncrease = 0.0010, BoredomDecrease = 0.0385, IdleIncrease = 0.0005
HUNGER_INCREASE, THIRST_INCREASE, FATIGUE_INCREASE = 0.0000032 * 3, 0.0000040 * 2, 0.0000345
STRESS_DECREASE, BOREDOM_INCREASE, BOREDOM_DECREASE, IDLE_INCREASE = 0.00003, 0.0010, 0.0385, 0.0005
STATS_DECREASE = {1: 2.0, 2: 1.6, 3: 1.0, 4: 0.8, 5: 0.65}      # sandbox StatsDecrease option -> multiplier (measured)
RANGE = {"HUNGER": (0.0, 1.0), "THIRST": (0.0, 1.0), "FATIGUE": (0.0, 1.0), "STRESS": (0.0, 1.0), "BOREDOM": (0.0, 100.0),
         "IDLENESS": (0.0, 1.0), "ENDURANCE": (0.0, 1.0), "UNHAPPINESS": (0.0, 100.0), "PANIC": (0.0, 100.0), "WETNESS": (0.0, 100.0),
         "INTOXICATION": (0.0, 100.0), "SICKNESS": (0.0, 1.0), "PAIN": (0.0, 100.0), "ANGER": (0.0, 1.0)}
# the body's fatigue multiplier (thermoregulation): exactly 1 before the first update, then drifts up by about 2e-6 per update (probe b3)
FATIGUE_MULTIPLIER = 1.0
THIRST_MULTIPLIER = 1.0        # the thermoregulator's fluids multiplier of the same update (model_temperature sets it; 1 elsewhere)
HUNGER_MULTIPLIER = 1.0        # the thermoregulator's energy multiplier of the same update
DEFAULT = {"ENDURANCE": 1.0}
MOODLE_THRESHOLDS = {
    "HUNGRY": ("HUNGER", [0.15, 0.25, 0.45, 0.7]), "THIRST": ("THIRST", [0.12, 0.25, 0.7, 0.84]), "TIRED": ("FATIGUE", [0.6, 0.7, 0.8, 0.9]),
    "BORED": ("BOREDOM", [25, 50, 75, 90]), "UNHAPPY": ("UNHAPPINESS", [20, 45, 60, 80]), "STRESS": ("STRESS", [0.25, 0.5, 0.75, 0.9]),
    "PANIC": ("PANIC", [6, 30, 65, 80]), "WET": ("WETNESS", [15, 40, 70, 90]), "DRUNK": ("INTOXICATION", [10, 30, 50, 70]),
    "SICK": ("SICKNESS", [0.25, 0.5, 0.75, 0.9]), "ANGRY": ("ANGER", [0.1, 0.25, 0.5, 0.75])}


class Stats:
    def __init__(self): self.v = {k: f32(DEFAULT.get(k, 0.0)) for k in RANGE}
    def set(self, name, value):
        lo, hi = RANGE[name]
        self.v[name] = f32(min(max(value, lo), hi))
    def get(self, name): return self.v[name]
    def add(self, name, amount): self.set(name, f32(self.v[name] + f32(amount)))
    def remove(self, name, amount): self.set(name, f32(self.v[name] - f32(amount)))


class Moodles:
    def __init__(self, player): self.p = player
    def getMoodleLevel(self, moodle):
        stat, thr = MOODLE_THRESHOLDS[moodle]
        value = self.p.moodle_basis[stat]
        return sum(1 for t in thr if value > f32(t))


class Traits:
    def __init__(self): self.on = set()
    def add(self, t): self.on.add(t)


class Player:
    def __init__(self, setup, actual_m=None):
        self.stats, self.traits = Stats(), Traits()
        self.m = f32(actual_m if actual_m is not None else setup.get("multiplier", 4.5))      # the multiplier in force (result key m)
        self.dmpd = f32(30.0 / setup.get("minutes_per_day", 90))
        self.sd = STATS_DECREASE[setup.get("sandbox", {}).get("StatsDecrease", 3)]
        self.sleep_needed = setup.get("server", {}).get("SleepNeeded", False)
        self.sleep_allowed = setup.get("server", {}).get("SleepAllowed", False)
        self.indoors = setup.get("place", "indoors") == "indoors"
        self.moodle_basis = dict(self.stats.v)
    def getStats(self): return self.stats
    def getCharacterTraits(self): return self.traits
    def getMoodles(self): return Moodles(self)

    def update(self):
        s, t, m, dmpd, sd = self.stats, self.traits.on, float(self.m), float(self.dmpd), self.sd
        self.moodle_basis = dict(s.v)
        # boredom (body damage update, before the statistics): indoors idle it grows with idleness, outdoors it falls
        if self.indoors:
            s.add("BOREDOM", BOREDOM_INCREASE * s.get("IDLENESS") * m)
        else:
            s.remove("BOREDOM", BOREDOM_DECREASE * float(f32(0.1)) * m)
        # thirst
        mod = 1.0
        if "HIGH_THIRST" in t: mod *= 2.0
        if "LOW_THIRST" in t: mod *= 0.5
        s.add("THIRST", THIRST_INCREASE * sd * m * 1.0 * dmpd * mod * THIRST_MULTIPLIER)
        # a server resets fatigue when sleeping is not allowed or not needed
        if not (self.sleep_allowed and self.sleep_needed):
            s.set("FATIGUE", 0.0)
        # stress falls
        s.remove("STRESS", STRESS_DECREASE * m * dmpd)
        # fatigue
        fatigue_mod = max(f32(1.0 - s.get("ENDURANCE")), f32(0.3))
        mul = 1.0
        if "NEEDS_LESS_SLEEP" in t: mul = float(f32(0.7))
        if "NEEDS_MORE_SLEEP" in t: mul = float(f32(1.3))
        s.add("FATIGUE", FATIGUE_INCREASE * sd * float(fatigue_mod) * m * dmpd * mul * FATIGUE_MULTIPLIER / 1.0)
        # hunger
        appetite = f32(1.0 - s.get("HUNGER"))
        if "HEARTY_APPETITE" in t: appetite = f32(appetite * f32(1.5))
        if "LIGHT_EATER" in t: appetite = f32(appetite * f32(0.75))
        s.add("HUNGER", HUNGER_INCREASE * sd * float(appetite) * m * dmpd * HUNGER_MULTIPLIER)
        # idleness: indoors, standing still, it grows; outdoors it does not change
        if self.indoors:
            s.set("IDLENESS", f32(s.get("IDLENESS") + f32(IDLE_INCREASE / 3.0 * m * dmpd)))


def run_model(case, result=None):
    setup = case.get("setup", {})
    player = Player(setup, (result or {}).get("m"))
    named = {"player": player, "stats": player.stats}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a:
            return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a:
            return named[a["ref"]]
        return a

    def run(steps):
        for s in steps:
            if s["op"] == "repeat":
                for _ in range(s["n"]):
                    run(s["steps"])
                continue
            args = [arg(a) for a in s.get("args", [])]
            res = getattr(named[s["on"]], s["fn"])(*args)
            if s.get("as"): named[s["as"]] = res
            if s.get("read"): reads.append(res)
    run(case["steps"])
    return reads
