"""A small model of a character's body for the injury cases: the same calls as the case steps, with the effects the spec states (model_injury.py holds the numbers).
run_case(case) returns the case's reads."""
import model_injury as M

KINDS = ("scratch", "cut", "deep", "bite", "burn", "fracture")


class Part:
    def __init__(self, name):
        self.name = name
        self.health = 100.0
        self.times = {k: 0.0 for k in KINDS}
        self.bleeding_time = 0.0
        self.bleeding = False
        self.added_pain = 0.0
        self.bandaged = False
        self.bandage_life = 0.0
        self.bandage_dirty = True
        self.bandage_alcohol = False
        self.wounded_before = False
        self.stitched = False
        self.splint = False
        self.glass_in_wound = False
        self.infected = False
        self.infection = 0.0
        self.alcohol = 0.0
        self.garlic = 0.0
        self.counted = False         # the part carried a wound that was losing health at the end of the previous update

    # --- the calls of the cases
    def SetHealth(self, h): self.health = float(h)
    def getHealth(self): return self.health
    def setBleeding(self, v): self.bleeding = bool(v)
    def setBleedingTime(self, t): self.bleeding_time = float(t)
    def getBleedingTime(self): return self.bleeding_time
    def setAdditionalPain(self, p): self.added_pain = float(p)
    def _start(self, kind):
        if self.times[kind] <= 0.0:
            self.times[kind] = M.DEFAULT_TIME[kind]       # the engine draws the time; a case that cares sets it afterwards

    def setScratched(self, flag, _x):
        if flag:
            self._start("scratch")
        else:
            self.times["scratch"] = 0.0
    def setScratchTime(self, t): self.times["scratch"] = float(t)
    def setCut(self, flag):
        self.bleeding = self.bleeding or bool(flag)
        if flag:
            self._start("cut")
    def setCutTime(self, t): self.times["cut"] = float(t)
    def generateDeepWound(self):
        self.bleeding = True
        self._start("deep")
    def generateDeepShardWound(self):
        self.generateDeepWound()
        self.glass_in_wound = True
    def setDeepWoundTime(self, t): self.times["deep"] = float(t)
    def SetBitten(self, flag):
        self.bleeding = self.bleeding or bool(flag)
        if flag:
            self._start("bite")
    def setBiteTime(self, t): self.times["bite"] = float(t)
    def setBurned(self): self._start("burn")
    def setBurnTime(self, t): self.times["burn"] = float(t)
    def generateFracture(self, t): self.times["fracture"] = float(t)
    def setHaveGlass(self, v): pass
    def getScratchTime(self): return self.times["scratch"]
    def getCutTime(self): return self.times["cut"]
    def getDeepWoundTime(self): return self.times["deep"]
    def getBiteTime(self): return self.times["bite"]
    def getBurnTime(self): return self.times["burn"]
    def getFractureTime(self): return self.times["fracture"]
    def setStitched(self, v):
        self.stitched = bool(v)
        if v:
            self.bleeding_time = 0.0
            self.bleeding = False
    def setSplint(self, flag, _factor): self.splint = bool(flag)
    # wound infection
    def setInfectedWound(self, v): self.infected = bool(v)
    def isInfectedWound(self): return self.infected
    def setWoundInfectionLevel(self, v): self.infection = float(v)
    def getWoundInfectionLevel(self): return self.infection
    def setAlcoholLevel(self, v): self.alcohol = float(v)
    def getAlcoholLevel(self): return self.alcohol
    def setGarlicFactor(self, v): self.garlic = float(v)
    def getGarlicFactor(self): return self.garlic

    def setBandaged(self, flag, life, alcohol, _kind):
        self.bandaged, self.bandage_life, self.bandage_dirty = bool(flag), float(life), float(life) <= 0.0
        self.bandage_alcohol = bool(alcohol)

    def bandaged_flag(self): return self.bandaged
    def getBandageLife(self): return self.bandage_life
    def isBandageDirty(self): return self.bandage_dirty

    # --- state
    def wounds(self):
        return [k for k, t in self.times.items() if t > 0.0]

    def losing_health(self):
        """The part carries a wound that takes its health: not under a bandage (a deep wound still does), not a splinted fracture alone."""
        w = self.wounds()
        if self.bandaged:
            return "deep" in w
        if w == ["fracture"] and self.splint:
            return False
        return bool(w)

    def bleeds(self):
        return self.bleeding_time > 0.0 and not self.bandaged

    def pain(self):
        p = self.added_pain
        for kind, t in self.times.items():
            if t > 0.0:
                p += t * M.PAIN_PER_TIME[kind]
        return p

    def getPain(self):
        return self.pain() * (M.BANDAGE_PAIN_FACTOR if self.bandaged else 1.0)


class Stats:
    def __init__(self):
        self.values = {}

    def set(self, name, v): self.values[name] = float(v)
    def get(self, name): return self.values.get(name, 0.0)


class Moodles:
    def __init__(self, player): self.player = player

    def getMoodleLevel(self, name):
        return self.player.levels.get(name, 0)


class Body:
    def __init__(self, player):
        self.player = player
        self.parts = {n: Part(n) for n in M.NAMES}

    def getBodyPart(self, name): return self.parts[name]
    def healths(self): return {n: p.health for n, p in self.parts.items()}
    def calculateOverallHealth(self):
        self.player.overall = M.overall_health(self.healths())
        if M.is_dead(self.player.overall):
            self.player.dead = True
    def getOverallBodyHealth(self): return self.player.overall
    def getHealth(self): return self.player.overall
    def getNumPartsBleeding(self): return sum(1 for p in self.parts.values() if p.bleeding)

    def ReduceGeneralHealth(self, x):
        for n, h in M.reduce_general(self.healths(), x).items():
            self.parts[n].health = h


class Player:
    def __init__(self, setup):
        self.m = float(setup.get("multiplier", 4.5))
        self.minutes_per_day = float(setup.get("minutes_per_day", 90))
        self.body = Body(self)
        self.stats = Stats()
        self.overall = 100.0
        self.levels = {}
        self.dead = False
        self.updates = 0
        self.pain_stat = 0.0
        self.stats.values["PAIN"] = 0.0
        self.reduce_infection = 0.0
        self.wounded_count = 0       # parts that lost health from a wound in the previous update
        self.was_bleeding = False    # a part with a bleeding time and no bandage was there at the end of the previous update

    def getBodyDamage(self): return self.body
    def getStats(self): return self.stats
    def getMoodles(self): return Moodles(self)
    def isDead(self): return self.dead
    def setReduceInfectionPower(self, v): self.reduce_infection = float(v)
    def getReduceInfectionPower(self): return self.reduce_infection

    def update(self):
        """One update: levels from the stored statistics, part changes, the Pain statistic, overall health and death."""
        sv = self.stats.values
        hungry = M.stat_level(sv.get("HUNGER", 0.0), M.HUNGRY_THRESHOLDS)
        thirst = M.stat_level(sv.get("THIRST", 0.0), M.THIRST_THRESHOLDS)
        sick = M.stat_level(sv.get("SICKNESS", 0.0), M.SICK_THRESHOLDS)
        regen = M.regen_step(self.m, hungry, thirst, sick)
        levels = dict(self.levels)
        levels["BLEEDING"] = M.bleeding_level(self.body.getNumPartsBleeding())
        levels["INJURED"] = M.injured_level(self.overall)
        pool = self._bleeding_pool()
        power_active = self.reduce_infection > 0.0
        counted = 0
        for part in self.body.parts.values():
            self._update_part(part, regen, pool, power_active)
            if part.losing_health():
                counted += 1
        self.wounded_count = counted
        self.was_bleeding = any(p.bleeds() for p in self.body.parts.values())
        if power_active:
            self.reduce_infection = max(0.0, self.reduce_infection - M.POWER_FALL * self.m)
        self.updates += 1
        if self.updates % M.PAIN_REFRESH_UPDATES == 0:
            levels["PAIN"] = M.pain_level(self.pain_stat)       # the statistic as the update finds it, before this update moves it
        self._update_pain_stat()
        self.levels = levels
        self.body.calculateOverallHealth()
        if M.is_dead(self.overall):
            self.dead = True

    def _update_pain_stat(self):
        target = M.PAIN_TARGET_FACTOR * sum(M.PAIN_WEIGHT[n] * p.getPain() for n, p in self.body.parts.items())
        self.pain_stat = max(0.0, min(100.0, self.pain_stat + M.PAIN_APPROACH * (target - self.pain_stat)))
        self.stats.values["PAIN"] = self.pain_stat

    def _bleeding_pool(self):
        """D6: the bleeding times of the parts that bleed, summed; a bleeding Neck counts as five times its time plus a constant."""
        total = 0.0
        for part in self.body.parts.values():
            if part.bleeds():
                total += (5.0 * part.bleeding_time + M.NECK_BLEED_POOL) if part.name == "Neck" else part.bleeding_time
        return total

    def _wounded_extra(self, part, regen):
        """H3: what a part with a wound loses besides its steady amount: the regeneration step in its first update; later what the wounds elsewhere cost it."""
        if not part.wounded_before:
            return regen
        if self.was_bleeding:
            return regen - M.BLEED_REGEN * self.m
        if self.wounded_count > 0:
            return regen * (1.0 - 1.0 / self.wounded_count)
        return 0.0

    def _update_part(self, part, regen, pool, power_active):
        m = self.m
        share = M.SHARE[part.name]
        wounds = part.wounds()
        bandage = part.bandaged
        shared = M.bleeding_share(pool, m, share)
        if not wounds:
            gain = M.BLEED_REGEN * m if self.was_bleeding else regen / (1.0 + self.wounded_count)
            part.health = max(0.0, min(100.0, part.health + gain) - shared)
            part.wounded_before = False
        elif bandage:
            if "deep" in wounds:
                part.health = max(0.0, part.health - M.BANDAGED_DEEP_LOSS * m)
        elif part.losing_health():
            neck = part.name == "Neck"
            steady = sum(M.HEALTH_LOSS[k] for k in wounds) * (M.NECK_LOSS_FACTOR if neck else 1.0) + (M.NECK_EXTRA if neck else 0.0)
            part.health = max(0.0, part.health - steady * m - shared - self._wounded_extra(part, regen))
        if wounds:
            part.wounded_before = True
        self._update_times(part, wounds, bandage)
        self._update_infection(part, wounds, power_active)
        self._update_bandage(part, wounds)

    def _update_times(self, part, wounds, bandage):
        m = self.m
        for kind in wounds:
            factor = M.BANDAGE_DECAY_FACTOR[kind] if bandage else 1.0
            floor = M.DEEP_TIME_FLOOR if kind == "deep" else 0.0
            part.times[kind] = max(floor, part.times[kind] - M.DECAY[kind] * m * factor)
        bleed_factor = M.BANDAGE_BLEED_DECAY_FACTOR if bandage else 1.0
        if part.bleeding_time > 0.0:
            part.bleeding_time = max(0.0, part.bleeding_time - M.BLEED_DECAY * m * bleed_factor)
        part.added_pain = max(0.0, part.added_pain - M.ADDED_PAIN_DECAY * m)

    def _update_infection(self, part, wounds, power_active):
        """I5, I6: the wound infection level of a wounded part grows, or falls while a source is active; with no wound it resets. A bitten part is infected from the start."""
        m = self.m
        sources = int(part.alcohol > 0.0) + int(power_active) + int(part.garlic > 0.0)
        if not wounds:
            part.infected, part.infection = False, 0.0
        else:
            if "bite" in wounds:
                part.infected = True
            elif part.infection > 0.0:
                part.infected = True
            else:
                part.infected = False
            if part.infected:
                self._move_infection(part, wounds, sources)
        part.alcohol = max(0.0, part.alcohol - M.ALCOHOL_FALL * m) if part.alcohol > 0.0 else 0.0
        part.garlic = max(0.0, part.garlic - M.GARLIC_FALL * m) if part.garlic > 0.0 else 0.0

    def _move_infection(self, part, wounds, sources):
        m = self.m
        if part.bandaged and part.bandage_alcohol and not part.bandage_dirty:
            part.infection -= M.ALCOHOL_BANDAGE_NET * m
        elif sources:
            part.infection -= sources * M.SOURCE_REDUCTION * m
        else:
            rate = M.INFECTION_GROWTH["bite"] if "bite" in wounds else M.INFECTION_GROWTH["glass"] if (part.glass_in_wound and "deep" in wounds) else M.INFECTION_GROWTH["base"]
            part.infection += rate * m
        part.infection = min(M.INFECTION_CAP, part.infection)
        if part.infection <= 0.0:
            part.infected = False

    def _update_bandage(self, part, wounds):
        if not part.bandaged:
            return
        rate = sum(M.BANDLIFE_BASE[k] for k in wounds)
        if part.bleeding_time > 0.0:
            rate += M.BANDLIFE_BLEED["deep"] if "deep" in wounds else M.BANDLIFE_BLEED["other"]
        if part.infected:
            rate += M.BANDLIFE_INFECTED
        if wounds or rate:
            part.bandage_life = max(0.0, part.bandage_life - rate * self.m)
            part.bandage_dirty = part.bandage_life <= 0.0


def run_case(case):
    player = Player(case.get("setup", {}))
    named = {"player": player}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a:
            return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a:
            return named[a["ref"]]
        return a

    def call(obj, fn, args):
        if fn == "bleeding" and isinstance(obj, Part):
            return obj.bleeding
        if fn == "bandaged" and isinstance(obj, Part):
            return obj.bandaged_flag()
        return getattr(obj, fn)(*args)

    def run(steps):
        for s in steps:
            if s["op"] == "repeat":
                for _ in range(s["n"]):
                    run(s["steps"])
                continue
            res = call(named[s["on"]], s["fn"], [arg(a) for a in s.get("args", [])])
            if s.get("as"):
                named[s["as"]] = res
            if s.get("read"):
                reads.append(res)

    run(case["steps"])
    return reads
