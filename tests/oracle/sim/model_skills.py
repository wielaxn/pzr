"""Model of the experience and strength rules (X, S) of spec/sim/body-skills.md. Perk tables from golden probe x3 (class B),
profession boosts from the golden scripts_dump (class B), sandbox defaults measured."""
import glob, json, math
from simcheck import f32, GOLDEN, ROOT

STANDARD = [0, 75, 225, 525, 1275, 2775, 5775, 10275, 16275, 23775, 32775]
BIG = [0, 1500, 4500, 10500, 19500, 37500, 67500, 127500, 217500, 337500, 487500]       # Strength and Fitness
WEIGHT_MOD = {0: 0.8, 1: 0.9, 2: 1.07, 3: 1.24, 4: 1.41, 5: 1.58, 6: 1.75, 7: 1.92, 8: 2.09, 9: 2.26, 10: 2.5}
COMBAT_PACIFIST = ("SmallBlade", "LongBlade", "SmallBlunt", "Spear", "Blunt", "Axe")
MAX_WEIGHT_BASE = 8
_perk_parent, _boosts = {}, {}


def perk_parents():
    if not _perk_parent:
        d = sorted(glob.glob(str(GOLDEN / "x3" / "2026*")))[-1]
        for line in open(d + "/out.jsonl"):
            r = json.loads(line)
            if "totals" in r:
                _perk_parent[r["id"]] = r["parent"]
    return _perk_parent


def boosts(profession):
    if not _boosts:
        d = sorted(glob.glob(str(ROOT / ".local" / "golden" / "scripts_dump" / "2026*")))[-1]
        for line in open(d + "/snapshots.jsonl"):
            x = json.loads(line)
            if x.get("kind") == "profession":
                _boosts[x["name"]] = {k: int(v) for k, v in (e.split("=") for e in x["extra"].get("xpBoosts", []))}
    return _boosts[profession]


class Xp:
    """Experience, levels, the experience multiplier map and the events (rules X1 to X8 of spec/sim/skills-traits.md and body-skills)."""
    def __init__(self, player):
        self.p, self.xp, self.level, self.mult, self.events = player, {}, {}, {}, []
    def table(self, perk): return BIG if perk in ("Strength", "Fitness") else STANDARD
    def top(self, perk): return f32(self.table(perk)[10])
    def getXP(self, perk): return self.xp.get(perk, 0.0)
    def level_of(self, perk): return self.level.get(perk, 0)
    def setXPToLevel(self, perk, level): self.xp[perk] = f32(self.table(perk)[int(level)])
    def getPerkBoost(self, perk): return self.p.boost_map.get(perk, 0)
    def setPerkBoost(self, perk, level): self.p.boost_map[perk] = max(0, int(level))
    def addXpMultiplier(self, perk, value, lo, hi): self.mult[perk] = (f32(value), lo, hi)
    def getMultiplier(self, perk): return self.mult[perk][0] if perk in self.mult else 0
    def boost_factor(self, perk):
        mod = f32(1.0)
        excluded_reduction = perk in ("Sprinting", "Fitness", "Strength")
        excluded_increase = perk in ("Fitness", "Strength")
        done = False
        for key, value in self.p.boost_map.items():
            if key == perk:
                done = True
                if value <= 0 and not excluded_reduction: mod = f32(mod * f32(0.25))
                elif value == 1 and perk == "Sprinting": mod = f32(mod * f32(1.25))
                elif value == 1: mod = f32(mod * f32(1.0))
                elif value == 2 and not excluded_increase: mod = f32(mod * f32(1.33))
                elif value >= 3 and not excluded_increase: mod = f32(mod * f32(1.66))
        if not done and not excluded_reduction:
            mod = f32(0.25)
        t = self.p.traits
        if "FAST_LEARNER" in t and not excluded_increase: mod = f32(mod * f32(1.3))
        if "SLOW_LEARNER" in t and not excluded_reduction: mod = f32(mod * f32(0.7))
        if "PACIFIST" in t and (perk in COMBAT_PACIFIST or perk == "Aiming"): mod = f32(mod * f32(0.75))
        if "CRAFTY" in t and perk_parents().get(perk) == "Crafting": mod = f32(mod * f32(1.3))
        if perk in self.mult and self.mult[perk][0] > 1: mod = f32(mod * self.mult[perk][0])
        return mod
    def AddXP(self, perk, amount, call_lua, boost, remote):
        amount = f32(amount)
        old, top = self.getXP(perk), self.top(perk)
        if amount >= 0 and old >= top:
            return
        if boost:
            amount = f32(amount * self.boost_factor(perk))
            sb = self.p.sandbox
            if sb.get("MultiplierConfig.GlobalToggle", True):
                amount = f32(amount * f32(sb.get("MultiplierConfig.Global", 1)))
            else:
                amount = f32(amount * f32(sb.get(f"MultiplierConfig.{perk}", 1)))
        new = min(max(f32(old + amount), 0.0), top)
        self.xp[perk] = new
        self.cross(perk, old, new)
        self.events.append(("AddXP", perk, f32(new - old)))
    def cross(self, perk, old, new):
        totals = self.table(perk)
        while self.level_of(perk) < 10 and old < totals[self.level_of(perk) + 1] <= new:   # upward: one level at a time, the next level's total must be crossed
            self.level[perk] = self.level_of(perk) + 1
            self.events.append(("LevelPerk", perk, self.level[perk], True))
        for L in range(1, 11):
            if old < totals[L] <= new and perk in self.mult and self.mult[perk][2] == L:   # an entry ends when its maximum level's total is crossed
                del self.mult[perk]
        while self.level_of(perk) > 0 and old >= totals[self.level_of(perk)] > new:      # downward: one level at a time, from the current level
            lost = self.level_of(perk) - 1
            self.level[perk] = lost
            self.events.append(("LevelPerk", perk, lost, False))


class Traits:
    def __init__(self): self.on = set()
    def add(self, t): self.on.add(t)


class Player:
    def __init__(self, setup):
        self.traits_obj = Traits()
        self.boost_map, self.sandbox, self.perk_override = {}, setup.get("sandbox", {}), {}
        self.xpo = Xp(self)
    @property
    def traits(self): return self.traits_obj.on
    def getXp(self): return self.xpo
    def getCharacterTraits(self): return self.traits_obj
    def getPerkLevel(self, perk): return self.xpo.level_of(perk)
    def setPerkLevelDebug(self, perk, level): self.xpo.level[perk] = int(level)
    def LevelPerk(self, perk):
        self.xpo.level[perk] = min(10, self.xpo.level_of(perk) + 1)
        self.xpo.events.append(("LevelPerk", perk, self.xpo.level[perk], True))
    def LoseLevel(self, perk):
        self.xpo.level[perk] = max(0, self.xpo.level_of(perk) - 1)
        self.xpo.events.append(("LevelPerk", perk, self.xpo.level[perk], False))
    def getWeightMod(self): return f32(WEIGHT_MOD[self.getPerkLevel("Strength")])


import model_body


class StrengthPlayer(model_body.Player):
    """The body model's player plus perk levels and the carrying capacity (rule S1)."""
    REDUCERS = {"HUNGRY": {2: 1, 3: 2, 4: 2}, "THIRST": {2: 1, 3: 2, 4: 2}}
    def __init__(self, setup, actual_m=None):
        super().__init__(setup, actual_m)
        self.perk_override, self.max_weight, self.levels = {}, 8, {"HUNGRY": 0, "THIRST": 0}
    def getPerkLevel(self, perk): return self.perk_override[perk]
    def setPerkLevelDebug(self, perk, level): self.perk_override[perk] = int(level)
    def getWeightMod(self): return f32(WEIGHT_MOD[self.perk_override.get("Strength", 0)])
    def getMaxWeight(self): return self.max_weight
    def update(self):
        reducers = sum(self.REDUCERS[k].get(self.levels[k], 0) for k in self.levels)
        self.max_weight = max(0, int(f32(MAX_WEIGHT_BASE * self.getWeightMod())) - reducers)
        super().update()
        for k in self.levels:
            self.levels[k] = self.getMoodles().getMoodleLevel(k)
        self.moodle_basis = dict(self.stats.v)


def run_strength_model(case, result=None):
    setup = case.get("setup", {})
    player = StrengthPlayer(setup, (result or {}).get("m"))
    named = {"player": player, "stats": player.stats}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a: return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a: return named[a["ref"]]
        return a

    def run(steps):
        for s in steps:
            if s["op"] == "repeat":
                for _ in range(s["n"]): run(s["steps"])
                continue
            res = getattr(named[s["on"]], s["fn"])(*[arg(a) for a in s.get("args", [])])
            if s.get("as"): named[s["as"]] = res
            if s.get("read"): reads.append(res)
    run(case["steps"])
    return reads


def run_model(case, result=None):
    setup = case.get("setup", {})
    player = Player(setup)
    named = {"player": player, "xp": player.xpo}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a: return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a: return named[a["ref"]]
        return a
    for s in case["steps"]:
        if s["op"] == "profession":
            player.boost_map = dict(boosts(s["id"]))
            continue
        args = [arg(a) for a in s.get("args", [])]
        res = getattr(named[s["on"]], s["fn"])(*args)
        if s.get("as"): named[s["as"]] = res
        if s.get("read"): reads.append(res)
    return reads


# ------------------------------------------------------------------ skills, traits and professions (spec/sim/skills-traits.md)
# Tables read from the golden runs skills_perkmods and skills_traitmods (class B); the spec prints them as rules K1 to K4.
LEVELS = range(11)
TABLES = {
    "AimingMod": [1, 1.1, 1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.36, 1.4, 1.5],
    "AimingRangeMod": [1.1, 1.2, 1.28, 1.36, 1.42, 1.5, 1.58, 1.66, 1.72, 1.8, 2],
    "HitChancesMod": [1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5],
    "InvAimingMod": [0.9, 0.9, 0.86, 0.82, 0.74, 0.7, 0.66, 0.62, 0.58, 0.54, 0.5],
    "InvAimingRangeMod": [0.8, 0.8, 0.7, 0.62, 0.56, 0.45, 0.38, 0.31, 0.24, 0.17, 0.1],
    "ReloadingMod": [3.5 - 0.25 * L for L in LEVELS],
    "BarricadeStrengthMod": [1, 1, 1.1, 1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.4, 1.5],
    "BarricadeTimeMod": [0.7, 0.8, 0.7, 0.62, 0.56, 0.5, 0.42, 0.36, 0.3, 0.26, 0.2],
    "HammerSoundMod": [1, 1, 0.8, 0.6, 0.4, 0.4, 0.4, 0.4, 0.4, 0.4, 0.4],
    "WeldingSoundMod": [1, 1, 0.8, 0.6, 0.4, 0.4, 0.4, 0.4, 0.4, 0.4, 0.4],
    "FatigueMod": [1, 0.95, 0.92, 0.89, 0.87, 0.85, 0.83, 0.81, 0.79, 0.77, 0.75],
    "PacingMod": [0.9, 0.8, 0.75, 0.7, 0.65, 0.6, 0.57, 0.53, 0.49, 0.46, 0.43],
    "RecoveryMod": [0.7, 0.8, 0.9, 1, 1.1, 1.2, 1.3, 1.4, 1.5, 1.55, 1.6],
    "BaseForceOpenChance": [1, 1, 4, 4, 6, 6, 10, 10, 20, 20, 20],
    "LightfootMod": [0.99, 0.9, 0.79, 0.71, 0.65, 0.59, 0.52, 0.45, 0.37, 0.3, 0.2],
    "NimbleMod": [1, 1.1, 1.14, 1.18, 1.22, 1.26, 1.3, 1.34, 1.38, 1.42, 1.5],
    "SprintMod": [0.9, 1.1, 1.15, 1.2, 1.25, 1.3, 1.35, 1.4, 1.45, 1.5, 1.6],
    "SneakSpotMod": [1.1399999856948853, 1.0800000429153442, 0.9600000381469725, 0.9000000357627869, 0.8400000333786011, 0.7800000309944155,
                     0.7200000286102295, 0.6600000262260438, 0.6000000238418579, 0.540000021457672, 0.4800000190734863],
}
TABLE_PERK = {"AimingMod": "Aiming", "AimingRangeMod": "Aiming", "HitChancesMod": "Aiming", "InvAimingMod": "Aiming", "InvAimingRangeMod": "Aiming",
              "ReloadingMod": "Reloading", "BarricadeStrengthMod": "Woodwork", "BarricadeTimeMod": "Woodwork", "HammerSoundMod": "Woodwork",
              "WeldingSoundMod": "MetalWelding", "FatigueMod": "Fitness", "PacingMod": "Fitness", "RecoveryMod": "Fitness",
              "BaseForceOpenChance": "Strength", "LightfootMod": "Lightfoot", "NimbleMod": "Nimble", "SprintMod": "Sprinting", "SneakSpotMod": "Sneak"}
CLIMB_TRAITS = ("GYMNAST", "DEXTROUS", "BURGLAR")
RECOVERY_FACTORS = {"OBESE": 0.4, "OVERWEIGHT": 0.7, "VERY_UNDERWEIGHT": 0.7, "EMACIATED": 0.3}
DAMAGE_DEALT_FACTORS = {"UNDERWEIGHT": 0.8, "VERY_UNDERWEIGHT": 0.6, "EMACIATED": 0.4}
PLAYER_INVENTORY_CAPACITY = 50


CLIMB_TRAIT_BONUS, ALL_THUMBS_PENALTY = 2, 2
CLIMB_WEIGHT_PENALTY = {"OBESE": 12.5, "OVERWEIGHT": 7.5}


def climb_figure(points):
    """The largest whole number k with k x k / 2 not above the points (0 when the points are below one half)."""
    k = 0
    while (k + 1) * (k + 1) / 2 <= points:
        k += 1
    return k


class SkillsTraits(Traits):
    def __init__(self, player): super().__init__(); self.p = player
    def getTraitWeatherPenaltyModifier(self): return 1.0 if "OUTDOORSMAN" in self.on else 1.5
    def getTraitEnduranceLossModifier(self): return f32(1.2) if "ASTHMATIC" in self.on else 1.0
    def getTraitDamageDealtReductionModifier(self):
        value = f32(1.0)
        for name, factor in DAMAGE_DEALT_FACTORS.items():
            if name in self.on: value = f32(value * f32(factor))
        return value


class Nutrition:
    def isIncWeight(self): return False


class Box:
    """A free container: effective capacity for a character with Organized or Disorganized (rule K4)."""
    def __init__(self): self.cap = 0
    def setCapacity(self, n): self.cap = int(n)
    def getCapacity(self): return self.cap
    def getEffectiveCapacity(self, player):
        if "ORGANIZED" in player.traits: return max(self.cap + 1, int(f32(self.cap * f32(1.3))))     # at least one more
        if "DISORGANIZED" in player.traits: return max(1, int(f32(self.cap * f32(0.7))))            # at least one
        return self.cap


class Inventory:
    def getEffectiveCapacity(self, player): return PLAYER_INVENTORY_CAPACITY


class Stats:
    def __init__(self, player): self.p, self.endurance = player, f32(1.0)
    def get(self, stat):
        if stat == "ENDURANCE": return self.endurance
        assert stat == "FITNESS"
        return f32(f32(self.p.getPerkLevel("Fitness") / 5) - 1)
    def set(self, stat, value):
        assert stat == "ENDURANCE"
        self.endurance = f32(value)


class SkillsPlayer(Player):
    def __init__(self, setup):
        super().__init__(setup)
        self.traits_obj = SkillsTraits(self)
        self.nutrition, self.stats, self.inventory = Nutrition(), Stats(self), Inventory()
    def getNutrition(self): return self.nutrition
    def getFitness(self):
        if not hasattr(self, "exercise"): self.exercise = Exercise(self)
        return self.exercise
    def getStats(self): return self.stats
    def update(self): pass
    def level(self, perk): return min(max(self.getPerkLevel(perk), 0), 10)
    def table(self, name): return TABLES[name][self.level(TABLE_PERK[name])]
    def getMaintenanceMod(self): return self.getPerkLevel("Maintenance")
    def getClimbingFailChanceInt(self):
        points = sum(self.level(p) for p in ("Fitness", "Strength", "Nimble"))
        if any(t in self.traits for t in CLIMB_TRAITS): points += CLIMB_TRAIT_BONUS
        if "ALL_THUMBS" in self.traits: points -= ALL_THUMBS_PENALTY
        points -= max([CLIMB_WEIGHT_PENALTY[t] for t in CLIMB_WEIGHT_PENALTY if t in self.traits] or [0])
        return climb_figure(points)
    def getClimbingFailChanceFloat(self): return float(self.getClimbingFailChanceInt())
    def getMetalBarricadeStrengthMod(self):          # the welding level decides from level 2; below it the carpentry level does
        deciding = self.level("MetalWelding") if self.level("MetalWelding") >= 2 else self.level("Woodwork")
        return TABLES["BarricadeStrengthMod"][deciding]
    def getHittingMod(self): return f32(0.75 + 0.05 * self.level("Strength"))
    def getShovingMod(self): return self.getHittingMod()
    def getRecoveryMod(self):
        value = f32(self.table("RecoveryMod"))
        for name, factor in RECOVERY_FACTORS.items():
            if name in self.traits: value = f32(value * f32(factor))
        return value
    def isInventive(self): return "INVENTIVE" in self.traits or "INVENTIVE_PROF" in self.traits
    def getChopTreeSpeed(self): return 1.0 if "AXEMAN" in self.traits else f32(0.8)
    def getDetectionRange(self):
        base = 2.0 if "DEAF" in self.traits else 2.5 if "HARD_OF_HEARING" in self.traits else 3.5          # deaf wins over hard of hearing
        return base + (3.0 if "KEEN_HEARING" in self.traits else 0.0)
    def getHearDistanceModifier(self): return f32(4.5) if "HARD_OF_HEARING" in self.traits else 1.0
    def hasAwkwardHands(self): return "ALL_THUMBS" in self.traits
    def getAimingMod(self): return self.table("AimingMod")
    def getAimingRangeMod(self): return self.table("AimingRangeMod")
    def getHitChancesMod(self): return self.table("HitChancesMod")
    def getInvAimingMod(self): return self.table("InvAimingMod")
    def getInvAimingRangeMod(self): return self.table("InvAimingRangeMod")
    def getReloadingMod(self): return self.table("ReloadingMod")
    def getBarricadeStrengthMod(self): return self.table("BarricadeStrengthMod")
    def getBarricadeTimeMod(self): return self.table("BarricadeTimeMod")
    def getHammerSoundMod(self): return self.table("HammerSoundMod")
    def getWeldingSoundMod(self): return self.table("WeldingSoundMod")
    def getFatigueMod(self): return self.table("FatigueMod")
    def getPacingMod(self): return self.table("PacingMod")
    def getBaseForceOpenChance(self): return self.table("BaseForceOpenChance")
    def getLightfootMod(self): return self.table("LightfootMod")
    def getNimbleMod(self): return self.table("NimbleMod")
    def getSprintMod(self): return self.table("SprintMod")
    def getSneakSpotMod(self): return self.table("SneakSpotMod")


def run_skills_model(case, result=None):
    """Runs the steps of a skills case (calls on player, xp, traits, nutrition, stats, inventory and the static container constructor)."""
    setup = case.get("setup", {})
    player = SkillsPlayer(setup)
    named = {"player": player, "xp": player.xpo, "inventory": player.inventory, "stats": player.stats}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a: return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a: return named[a["ref"]]
        return a
    def run(steps):
        for s in steps:
            if s["op"] == "profession":
                player.boost_map = dict(boosts(s["id"]))
                continue
            if s["op"] == "repeat":
                for _ in range(s["n"]): run(s["steps"])
                continue
            args = [arg(a) for a in s.get("args", [])]
            if s["on"] == "@ItemContainer":
                res = Box()
            else:
                res = getattr(named[s["on"]], s["fn"])(*args)
            if s.get("as"): named[s["as"]] = res
            if s.get("read"): reads.append(res)
    run(case["steps"])
    return reads


def format_events(events):
    """Events as probe s4c writes them: level changes as L<level>+ or L<level>-, experience additions as A<amount, 4 digits>."""
    out = []
    for e in events:
        if e[0] == "LevelPerk": out.append(f"L{e[2]}{'+' if e[3] else '-'}")
        else: out.append("A" + ("%.4g" % e[2]))
    return " ".join(out)


def event_table(start, amount):
    """The scenario of probe s4c: `start` single level-ups, 400 experience, then `amount` experience; returns (events after the last step, xp, level)."""
    player = SkillsPlayer({})
    for _ in range(start): player.LevelPerk("Cooking")
    player.xpo.AddXP("Cooking", 400, False, False, False)
    player.xpo.events.clear()
    player.xpo.AddXP("Cooking", amount, False, False, False)
    return format_events(player.xpo.events), player.xpo.getXP("Cooking"), player.getPerkLevel("Cooking")


def event_calls():
    player = SkillsPlayer({})
    out = []
    for step in (lambda: player.LevelPerk("Cooking"), lambda: player.LoseLevel("Cooking"), lambda: player.LoseLevel("Cooking"),
                 lambda: player.setPerkLevelDebug("Cooking", 7), lambda: player.xpo.setXPToLevel("Cooking", 5)):
        step(); out.append(format_events(player.xpo.events)); player.xpo.events.clear()
    player.setPerkLevelDebug("Cooking", 10); player.LevelPerk("Cooking")
    out.append(format_events(player.xpo.events))
    return " | ".join(["LevelPerk:" + out[0], "LoseLevel:" + out[1], "LoseLevel0:" + out[2], "debug:" + out[3], "setXPToLevel:" + out[4], "LevelPerk10:" + out[5]])


def event_boosted():
    player = SkillsPlayer({})
    player.xpo.setPerkBoost("Cooking", 3)
    rows = []
    player.xpo.AddXP("Cooking", 100, False, True, False); rows.append(format_events(player.xpo.events)); player.xpo.events.clear()
    player.xpo.AddXP("Cooking", 100000, False, False, False); rows.append(format_events(player.xpo.events)); player.xpo.events.clear()
    player.xpo.AddXP("Cooking", 50, False, False, False); rows.append(format_events(player.xpo.events))
    return rows


# ------------------------------------------------------------------ character creation on the server (rules C of the spec)
_trait_boosts = {}


def trait_boosts():
    """Experience boosts of the 97 trait definitions, from the golden scripts_dump (class B): type -> {perk: level}."""
    if not _trait_boosts:
        d = sorted(glob.glob(str(ROOT / ".local" / "golden" / "scripts_dump" / "2026*")))[-1]
        for line in open(d + "/snapshots.jsonl"):
            x = json.loads(line)
            if x.get("kind") == "trait":
                _trait_boosts[x["name"]] = {k: int(v) for k, v in (e.split("=") for e in x["extra"].get("xpBoosts", []))}
    return _trait_boosts


START_LEVEL = 5                      # Fitness and Strength of a new character before the trait boosts
BOOST_CAP = 3                        # the boost map keeps min(level, 3) for Fitness and Strength
FITNESS_TRAITS = ("base:athletic", "base:fit", "base:out of shape", "base:unfit")
STRENGTH_TRAITS = ("base:strong", "base:stout", "base:feeble", "base:weak")
FITNESS_BANDS = [(9, "base:athletic"), (6, "base:fit"), (5, None), (2, "base:out of shape"), (0, "base:unfit")]       # smallest level, trait
STRENGTH_BANDS = [(9, "base:strong"), (6, "base:stout"), (5, None), (1, "base:feeble"), (0, "base:weak")]


def band_trait(level, bands):
    for smallest, name in bands:
        if level >= smallest:
            return name
    return bands[-1][1]


def created_character(traits):
    """What the server holds for a character created with `traits` (types such as base:athletic): (final trait list, {skill: level}, boost map)."""
    boosts = trait_boosts()
    levels = {"Fitness": START_LEVEL, "Strength": START_LEVEL}
    for t in traits:
        for perk, value in boosts[t].items():
            levels[perk] = levels.get(perk, 0) + value
    levels = {k: min(max(v, 0), 10) for k, v in levels.items()}
    final = [t for t in traits if t not in FITNESS_TRAITS and t not in STRENGTH_TRAITS]
    for perk, family, bands in (("Fitness", FITNESS_TRAITS, FITNESS_BANDS), ("Strength", STRENGTH_TRAITS, STRENGTH_BANDS)):
        name = band_trait(levels[perk], bands)
        if name: final.append(name)
    boost_map = {k: (min(v, BOOST_CAP) if k in ("Fitness", "Strength") else v) for k, v in levels.items() if v > 0 or k in ("Fitness", "Strength")}
    return final, levels, boost_map


# ------------------------------------------------------------------ exercise repetitions (rule E3)
LIGHT_EXERCISES = ("squats", "pushups", "situp")
HEAVY_EXERCISES = ("burpees", "barbellcurl", "dumbbellpress", "bicepscurl")
REPETITION_COST, HEAVY_COST_FACTOR = 1 / 67, 1.3
REGULARITY_STEP = {0: 0.09287711977958678, 1: 0.08971947431564331, 2: 0.08690242469310762, 3: 0.08437108993530273, 4: 0.0820819362998009, 5: 0.07999999821186066, 6: 0.07809684425592422, 7: 0.07634909451007842, 8: 0.07473736256361008, 9: 0.07324541360139845, 10: 0.07185955345630644}          # Fitness level -> regularity gained per repetition (single-precision values read from the golden)


class Exercise:
    def __init__(self, player): self.p, self.name, self.regularity = player, None, {}
    def init(self): self.regularity = {}
    def setCurrentExercise(self, name): self.name = name if name in LIGHT_EXERCISES + HEAVY_EXERCISES else None
    def getRegularity(self, name): return f32(self.regularity.get(name, 0.0))
    def exerciseRepeat(self):
        if self.name is None: return
        cost = REPETITION_COST * (HEAVY_COST_FACTOR if self.name in HEAVY_EXERCISES else 1.0)
        self.p.stats.endurance = f32(self.p.stats.endurance - f32(cost))
        self.regularity[self.name] = f32(self.regularity.get(self.name, 0.0) + f32(REGULARITY_STEP[self.p.level("Fitness")]))
