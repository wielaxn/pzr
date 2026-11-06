"""Model of the temperature rules T1 to T9 of spec/sim/calendar-climate.md: air temperature at a character, clothing insulation,
the thermoregulator (core temperature, skin temperatures, heat flows) and the hypothermia and hyperthermia moodles.
Written from the spec's rules. Arithmetic is 32-bit float in the order the rules are written (numpy.float32)."""
import math
import numpy as np
import model_body
from simcheck import f32

F = np.float32
model_body.RANGE.setdefault("TEMPERATURE", (20.0, 40.0))
model_body.RANGE.setdefault("FITNESS", (0.0, 1.0))
ROOM_TEMPERATURE = F(22.0)
HEAT_PER_KPH_INTENSITY = 120.0      # wind speed in km/h = 120 * wind intensity (measured, T4)
# nodes (T6): name, distance to core, skin surface, and the multiplier of the interface (unused here)
NODE_TABLE = [("Left Hand", 0.8, 0.01), ("Right Hand", 0.8, 0.01), ("Left Forearm", 0.6, 0.035), ("Right Forearm", 0.6, 0.035),
              ("Left Upper Arm", 0.3, 0.045), ("Right Upper Arm", 0.3, 0.045), ("Upper Torso", 0.0, 0.18), ("Lower Torso", 0.05, 0.12),
              ("Head", 0.05, 0.08), ("Neck", 0.02, 0.02), ("Groin", 0.3, 0.06), ("Left Thigh", 0.45, 0.09), ("Right Thigh", 0.45, 0.09),
              ("Left Shin", 0.75, 0.07), ("Right Shin", 0.75, 0.07), ("Left Foot", 1.0, 0.02), ("Right Foot", 1.0, 0.02)]
CORE_NODE = 6
# which nodes each worn item covers (measured, T7); item -> (insulation, wind resistance, nodes)
COVERAGE = {"Base.Jacket_Padded": (0.95, 0.95, range(2, 10)), "Base.Tshirt_DefaultTEXTURE": (0.2, 0.05, range(4, 8)), "Base.Hat_Beany": (0.6, 0.3, [8]),
            "Base.Gloves_LeatherGloves": (0.75, 0.75, [0, 1]), "Base.Trousers_Denim": (0.7, 0.55, range(10, 15)), "Base.Shoes_Black": (0.25, 0.25, [15, 16])}
CONFLICTS = {frozenset(("Base.Jacket_Padded", "Base.Hat_Beany"))}      # worn together they cannot be: the one put on last stays (measured, T7)
MET_DEFAULT, MET_MAX, MET_DEFAULT_EXERCISE = F(1.5), F(10.3), F(3.0)
CARRY_LIMIT_START = F(8.0)       # the maximum carried weight until the first character update has set it (measured)
# carried-weight limit by Strength level 0 to 10 (body-skills S1): int(8 x factor); the moodle reductions (hunger, thirst at level 2 and above) are not modelled
STRENGTH_FACTOR = (0.8, 0.9, 1.07, 1.24, 1.41, 1.58, 1.75, 1.92, 2.09, 2.26, 2.5)
# the share of the heat generation that remains when the Temperature statistic is below the limit (measured: steps 0, 0.33, 0.66 below 25, 30, 35; one above)
COLD_HEAT_GENERATION = ((25.0, 0.0), (30.0, 0.33), (35.0, 0.66))


def true_insulation(x): x = F(x); return F(x * F(2.0) + F(0.5) * x * x * x)
def true_windresist(x): x = F(x); return F(x * F(1.0) + F(0.5) * x * x)
def clamp(v, lo, hi): return F(lo) if v < lo else (F(hi) if v > hi else F(v))
def clamp01(v): return clamp(v, 0.0, 1.0)
def lerp(a, b, t): return F(a + (b - a) * t)
def c_lerp(a, b, t):
    t2 = F(F(1.0 - math.cos(float(F(t * F(math.pi)))))) / F(2.0)
    return F(a * (F(1.0) - t2) + b * t2)


def windchill(t, v):
    t, v = F(t), F(v)
    p = F(math.pow(float(v), float(F(0.16))))
    w = F(F(13.12) + F(0.6215) * t - F(11.37) * p + F(0.3965) * t * p)
    return w if w < t else t


class Item:
    def __init__(self, full, condition=100.0, wetness=0.0):
        self.full, self.condition, self.wetness = full, condition, wetness
        self.units = False
        self.ins, self.wind, self.nodes = COVERAGE.get(full, (0.0, 0.0, ()))[0], COVERAGE.get(full, (0.0, 0.0, ()))[1], list(COVERAGE.get(full, (0.0, 0.0, ()))[2])


class Node:
    def __init__(self, i):
        self.name, self.dist, self.surface = NODE_TABLE[i][0], F(NODE_TABLE[i][1]), F(NODE_TABLE[i][2])
        self.skin, self.celcius = F(33.0), F(37.0)
        self.primary = self.secondary = self.heat_delta = self.insulation = self.windresist = F(0.0)
        self.body_wetness = self.clothing_wetness = F(0.0)
        self.clothing = []

    def calculate_insulation(self):
        self.insulation = self.windresist = self.clothing_wetness = F(0.0)
        self.body_wetness = F(0.0)
        layers = len(self.clothing)
        if layers:
            for item in self.clothing:
                wet = clamp(F(item.wetness) * F(0.01), 0.0, 1.0)
                self.clothing_wetness = F(self.clothing_wetness + wet)
                ins = true_insulation(item.ins)
                wr = true_windresist(item.wind)
                cond = clamp(F(F(item.condition) / F(10.0) * F(100.0)) * F(0.01), 0.0, 1.0) if item.units else clamp(F(item.condition) * F(0.01), 0.0, 1.0)
                cond = F(F(0.5) + F(0.5) * cond)
                ins = F(F(cond * F(F(1.0) - wet * F(0.75))) * ins)      # condition share first, then wetness, then the item (measured: last-bit order, 12 of 12 jacket cases)
                wr = F(F(cond * F(F(1.0) - wet * F(0.45))) * wr)
                self.insulation = F(self.insulation + ins)
                self.windresist = F(self.windresist + wr)
            self.clothing_wetness = F(self.clothing_wetness / F(layers))
            self.insulation = F(self.insulation + F(layers) * F(0.05))
            self.windresist = F(self.windresist + F(layers) * F(0.05))


class Thermoregulator:
    def __init__(self, player):
        self.p = player
        self.m = F(player.body.m)
        self.nodes = [Node(i) for i in range(len(NODE_TABLE))]
        self.core = self.nodes[CORE_NODE]
        self.first = True
        self.activity = F(0.0)
        self.external_air = F(0.0)
        self.set_point = F(37.0)
        self.rate = MET_DEFAULT
        self.rate_real = MET_DEFAULT
        self.core_heat_delta = self.body_heat_delta = F(0.0)
        self.total_heat = self.total_heat_raw = self.prim_total = self.sec_total = F(0.0)
        self.fatigue_multiplier = 1.0
        self.fluids_multiplier = 1.0
        self.energy_multiplier = 1.0

    def energy(self):
        s = self.p.stats
        h = F(1.0) - F(F(0.4) * F(s.get("HUNGER")) + F(0.6) * F(s.get("HUNGER")) * F(s.get("HUNGER")))
        f = F(1.0) - F(F(0.4) * F(s.get("FATIGUE")) + F(0.6) * F(s.get("FATIGUE")) * F(s.get("FATIGUE")))
        return F(F(0.6) * h + F(0.4) * f)

    def fluids(self): return F(F(1.0) - F(self.p.stats.get("THIRST")))

    def cold_heat_generation(self):
        t = float(self.p.stats.get("TEMPERATURE"))
        for limit, share in COLD_HEAT_GENERATION:
            if t < limit: return share
        return 1.0

    def update(self):
        p = self.p
        if self.first:
            air = air_wind = F(p.climate.temperature)
        else:
            air = F(p.air_temperature(False))
            air_wind = F(p.air_temperature(True))
        self.first = False
        self.external_air = air
        self.set_point = F(37.0)
        # metabolic rate: target is the default rate raised by the carried weight; the rate does not move while the target equals it
        weight = clamp01(F(p.carried_weight) / p.carry_limit)
        ratio = F(F(1.0) + weight * weight * F(0.35))
        target = F(MET_DEFAULT * ratio)
        excercise = F(clamp01(F(1.0) - F(p.stats.get("ENDURANCE"))) * MET_DEFAULT_EXERCISE)
        e = F(excercise * self.energy())
        if self.activity > e: e = self.activity      # an activity named by a script holds for this update only and is not scaled by the energy (measured)
        self.activity = F(0.0)
        if e > MET_DEFAULT: target = F(e * ratio) if F(e * ratio) > target else target
        if target > MET_MAX: target = MET_MAX
        if abs(float(self.rate) - float(target)) > 1e-5 * 0 and self.rate != target:
            rate = F(target - self.rate)
            self.rate = F(self.rate + rate * (F(0.001) * self.m if target > self.rate else F(0.0004) * self.m))
        self.rate_real = F(self.rate * F(F(0.2) + F(0.8) * self.energy() * F(self.cold_heat_generation())))
        # clothing
        for nd in self.nodes: nd.clothing = []
        for item in p.worn:
            for i in item.nodes: self.nodes[i].clothing.append(item)
        # heat per node
        weight_delta = float(p.nutrition_weight) / 75.0 - 0.5
        weight_delta = float(clamp01(F(weight_delta * float(F(0.666)))))
        weight_delta = F(F(weight_delta - 0.5) * F(2.0))
        fitness = F(p.stats.get("FITNESS"))
        prim_heat_mod = F(1.0)
        if air_wind > self.set_point - F(2.0):
            if air < self.set_point + F(2.0):
                prim_heat_mod = F(F(1.0) - F(air - (self.set_point - F(2.0))) / F(4.0))
            else:
                prim_heat_mod = F(0.0)
        humidity_mod = F(1.0)
        if p.humidity > F(0.5):
            humidity_mod = F(humidity_mod - F(p.humidity - F(0.5)) * F(2.0))
        total = F(0.0)
        for nd in self.nodes:
            nd.calculate_insulation()
            external = air
            if air_wind < air:
                external = F(external - F(air - air_wind) / F(F(1.0) + nd.windresist))
            d = F(external - nd.skin)
            if d <= 0: d = F(d * F(F(1.0) + F(0.75) * nd.body_wetness))
            else: d = F(d / F(F(1.0) + F(3.0) * nd.body_wetness))
            d = F(d * F(0.3))
            d = F(d / F(F(1.0) + nd.insulation))
            nd.heat_delta = F(d * nd.surface)
            if nd.primary > 0:
                fluids = F(F(0.2) + F(0.8) * self.fluids())
                c = F(MET_DEFAULT * nd.primary * nd.surface / F(F(1.0) + nd.insulation))
                c = F(c * F(fluids * F(F(0.1) + F(0.9) * prim_heat_mod)))      # the two factors are multiplied together first (measured: last-bit rounding of 8 of 8,415 hot node steps)
                c = F(c * humidity_mod)
                c = F(c * F(F(1.0) - F(0.2) * weight_delta))
                c = F(c * F(F(1.0) + F(0.2) * fitness))
                nd.heat_delta = F(nd.heat_delta - c)
            else:
                en = F(F(0.2) + F(0.8) * self.energy())
                c = F(MET_DEFAULT * abs(nd.primary) * nd.surface)
                c = F(c * en)
                c = F(c * F(F(1.0) + F(0.2) * weight_delta))
                c = F(c * F(F(1.0) + F(0.2) * fitness))
                nd.heat_delta = F(nd.heat_delta + c)
            if nd.secondary > 0:
                fluids = F(F(0.1) + F(0.9) * self.fluids())
                c = F(MET_MAX * F(0.75) * nd.secondary * nd.surface / F(F(1.0) + nd.insulation))
                c = F(c * fluids)
                c = F(c * F(F(0.85) + F(0.15) * humidity_mod))
                c = F(c * F(F(1.0) - F(0.2) * weight_delta))
                c = F(c * F(F(1.0) + F(0.2) * fitness))
                nd.heat_delta = F(nd.heat_delta - c)
            else:
                en = F(F(0.1) + F(0.9) * self.energy())
                c = F(MET_DEFAULT * abs(nd.secondary) * nd.surface)
                c = F(c * en)
                c = F(c * F(F(1.0) + F(0.2) * weight_delta))
                c = F(c * F(F(1.0) + F(0.2) * fitness))
                nd.heat_delta = F(nd.heat_delta + c)
            total = F(total + nd.heat_delta)
        self.total_heat_raw = total
        self.total_heat = F(total + self.rate_real)
        # core
        self.core_heat_delta = F(self.total_heat * F(F(2.5e-4) * self.m))
        if self.core_heat_delta < 0:
            if self.core.celcius > self.set_point:
                self.core_heat_delta = F(self.core_heat_delta * F(F(1.0) + F(self.core.celcius - self.set_point) / F(2.0)))
        elif self.core.celcius < self.set_point:
            self.core_heat_delta = F(self.core_heat_delta * F(F(1.0) + F(self.set_point - self.core.celcius) / F(4.0)))
        self.core.celcius = F(self.core.celcius + self.core_heat_delta)
        self.core.celcius = clamp(self.core.celcius, 20.0, 42.0)
        current = F(p.stats.get("TEMPERATURE"))
        if abs(current - self.core.celcius) > F(0.001):
            self.core.celcius = lerp(self.core.celcius, current, F(0.5))
        p.stats.set("TEMPERATURE", self.core.celcius)
        self.body_heat_delta = F(0.0)
        if self.core.celcius > self.set_point or self.core.celcius < self.set_point:
            self.body_heat_delta = F(self.core.celcius - self.set_point)
        if self.body_heat_delta < 0:
            bhd = abs(self.body_heat_delta)
            if bhd <= 1.0: self.body_heat_delta = F(self.body_heat_delta * F(0.8))
            else:
                bhd = F(clamp(bhd, 1.0, 11.0) - F(1.0)) / F(10.0)
                self.body_heat_delta = F(F(-0.8) + F(-0.2) * bhd)
        self.body_heat_delta = clamp(self.body_heat_delta, -1.0, 1.0)
        # nodes
        prim = sec = F(0.0)
        for nd in self.nodes:
            insulation = F(F(1.0) + nd.insulation)
            if self.body_heat_delta < 0:
                nd.primary = F(self.body_heat_delta * F(F(1.0) + nd.dist))
            else:
                nd.primary = F(self.body_heat_delta * F(F(1.0) + F(F(1.0) - nd.dist)))
            nd.primary = clamp(nd.primary, -1.0, 1.0)
            nd.secondary = F(nd.primary * abs(nd.primary) * abs(nd.primary))
            prim = F(prim + nd.primary * nd.surface)
            sec = F(sec + nd.secondary * nd.surface)
            skin_min = F(self.core.celcius - F(20.0))
            skin_max = self.core.celcius
            if skin_min < air:
                if air < 33.0:
                    skin_min = air
                else:
                    dist_core = F(F(0.4) + F(0.6) * F(F(1.0) - nd.dist))
                    skinmod = F(F(air - F(33.0)) / F(6.0))
                    skin_min = F(33.0)
                    skin_min = F(skin_min + F(4.0) * skinmod * dist_core)
                    skin_min = clamp(skin_min, 33.0, air)
                    if skin_min > skin_max: skin_min = F(skin_max - F(0.25))
            skin_target = F(self.core.celcius - F(4.0))
            if nd.primary < 0:
                dist_core = F(F(0.4) + F(0.6) * nd.dist)
                target = F(skin_target - F(12.0) * dist_core / insulation)
                skin_target = c_lerp(skin_target, target, abs(nd.primary))
            else:
                dist_core = F(F(0.4) + F(0.6) * F(F(1.0) - nd.dist))
                target = skin_target
                add = F(F(4.0) * dist_core)
                add = F(add * max(F(insulation * F(0.5) * dist_core), F(1.0)))
                target = min(F(target + add), skin_max)
                skin_target = c_lerp(skin_target, target, nd.primary)
            skin_target = clamp(skin_target, skin_min, skin_max)
            skin_delta = F(skin_target - nd.skin)
            mult = F(F(0.0025) * self.m)
            if skin_delta < 0 and nd.skin > 33.0: mult = F(mult * F(3.0))
            elif skin_delta > 0 and nd.skin < 33.0: mult = F(mult * F(3.0))
            if mult > 1.0: mult = F(1.0)
            nd.skin = F(nd.skin + skin_delta * mult)
            if nd is not self.core:
                nd.celcius = self.core.celcius if nd.skin >= self.core.celcius else lerp(nd.skin, self.core.celcius, F(0.5))
        self.prim_total, self.sec_total = prim, sec
        # multipliers
        self.energy_multiplier = self.fluids_multiplier = self.fatigue_multiplier = 1.0
        mod = abs(self.prim_total); mod = F(mod * mod)
        if self.prim_total < 0:
            self.energy_multiplier += float(F(0.05) * mod); self.fatigue_multiplier += float(F(0.25) * mod)
        elif self.prim_total > 0:
            self.fluids_multiplier += float(F(0.25) * mod); self.fatigue_multiplier += float(F(0.25) * mod)
        mod = abs(self.sec_total); mod = F(mod * mod)
        if self.sec_total < 0:
            self.energy_multiplier += float(F(0.1) * mod); self.fatigue_multiplier += float(F(0.75) * mod)
        elif self.sec_total > 0:
            self.fluids_multiplier += float(F(3.75) * mod); self.fatigue_multiplier += float(F(1.75) * mod)


class Node_:
    def __init__(self, nd): self.n = nd
    def getSkinCelcius(self): return float(self.n.skin)
    def getPrimaryDelta(self): return float(self.n.primary)
    def getHeatDelta(self): return float(self.n.heat_delta)
    def getCelcius(self): return float(self.n.celcius)
    def getSecondaryDelta(self): return float(self.n.secondary)
    def getInsulation(self): return float(self.n.insulation)
    def getWindresist(self): return float(self.n.windresist)
    def getClothingWetness(self): return float(self.n.clothing_wetness)
    def getName(self): return self.n.name
    def getDistToCore(self): return float(self.n.dist)
    def getSkinSurface(self): return float(self.n.surface)
    def isCore(self): return self.n.name == 'Upper Torso'


class Thermo_:
    def __init__(self, player): self.p = player
    def getNodeSize(self): return len(NODE_TABLE)
    def getNode(self, i): return Node_(self.p.th.nodes[i])
    def getCoreTemperature(self): return float(self.p.th.core.celcius)
    def getMetabolicRate(self): return float(self.p.th.rate)
    def getMetabolicRateReal(self): return float(self.p.th.rate_real)
    def getBodyHeatDelta(self): return float(self.p.th.body_heat_delta)
    def getCoreHeatDelta(self): return float(self.p.th.core_heat_delta)
    def getDbg_totalHeat(self): return float(self.p.th.total_heat)
    def getDbg_totalHeatRaw(self): return float(self.p.th.total_heat_raw)
    def getDbg_primTotal(self): return float(self.p.th.prim_total)
    def getDbg_secTotal(self): return float(self.p.th.sec_total)
    def getEnergyMultiplier(self): return self.p.th.energy_multiplier
    def getFluidsMultiplier(self): return self.p.th.fluids_multiplier
    def getFatigueMultiplier(self): return self.p.th.fatigue_multiplier
    def getTemperatureAir(self): return float(self.p.air_temperature(False))
    def getTemperatureAirAndWind(self): return float(self.p.air_temperature(True))
    def getExternalAirTemperature(self): return float(self.p.th.external_air)
    def getSetPoint(self): return float(self.p.th.set_point)
    def getEnergy(self): return float(self.p.th.energy())
    def getBodyFluids(self): return float(self.p.th.fluids())
    def getHeatGeneration(self): return float(self.p.th.rate_real)
    def setMetabolicTarget(self, met): self.p.th.activity = F(met.getMet())


class BodyDamage_:
    def __init__(self, player): self.p = player
    def getThermoregulator(self): return Thermo_(self.p)


class Climate_:
    def __init__(self, setup, indoors):
        c = setup.get("climate", {})
        self.temperature, self.wind = F(c.get("TEMPERATURE", 20.0)), F(c.get("WIND_INTENSITY", 0.0))
        self.humidity = F(c.get("HUMIDITY", 0.0))
        self.indoors = indoors
    def update(self): pass
    def getWindIntensity(self): return float(self.wind)
    def getWindPower(self): return float(self.wind)
    def getWindspeedKph(self): return float(F(self.wind * F(HEAT_PER_KPH_INTENSITY)))
    def air(self, wind_chill):
        if self.indoors: return ROOM_TEMPERATURE
        t = self.temperature
        return windchill(t, F(self.getWindspeedKph())) if wind_chill else t
    def getAirTemperatureForCharacter(self, player, wind_chill=False): return float(self.air(wind_chill))


class Moodles_:
    def __init__(self, p): self.p = p
    def getMoodleLevel(self, moodle):
        t = float(self.p.stats.get("TEMPERATURE"))
        if moodle == "HYPOTHERMIA":
            return 4 if t < 25.0 else 3 if t < 30.0 else 2 if t < 35.0 else 1 if t < 36.5 else 0
        return 4 if t > 41.0 else 3 if t > 40.0 else 2 if t > 39.0 else 1 if t > 37.5 else 0


def max_carry_weight(strength_level):
    return F(int(8 * STRENGTH_FACTOR[strength_level]))


class Nutrition_:
    def __init__(self, p): self.p = p
    def getWeight(self): return float(self.p.nutrition_weight)
    def setWeight(self, w): self.p.nutrition_weight = float(F(w))


class Inventory_:
    def __init__(self, p): self.p = p
    def getCapacityWeight(self): return self.p.carried_weight
    def AddItem(self, item):
        if item.item not in self.p.worn and item not in self.p.carried: self.p.carried.append(item)
        self.p.carried_weight = float(F(sum(i.weight for i in self.p.carried)))


class Player:
    WEIGHTS = {"Base.Jacket_Padded": 2.0, "Base.Tshirt_DefaultTEXTURE": 0.2, "Base.Hat_Beany": 0.1, "Base.Gloves_LeatherGloves": 0.2, "Base.Trousers_Denim": 0.5, "Base.Shoes_Black": 1.0}
    def __init__(self, setup, actual_m):
        self.setup = setup
        self.body = model_body.Player(setup, actual_m)
        self.stats = self.body.stats
        self.stats.v.update({"TEMPERATURE": f32(37.0), "FITNESS": f32(0.0)})
        self.stats.v["ENDURANCE"] = f32(self.stats.v.get("ENDURANCE", 1.0))
        self.indoors = setup.get("place", "indoors") == "indoors"
        self.climate = Climate_(setup, self.indoors)
        self.humidity = self.climate.humidity
        self.worn = []
        self.nutrition_weight = 80.0
        self.carried_weight = 0.0
        self.carried = []
        self.carry_limit = CARRY_LIMIT_START
        self.perk_levels = {"Fitness": 0, "Strength": 0}
        self.th = Thermoregulator(self)
    def air_temperature(self, wind_chill): return self.climate.air(wind_chill)
    def getBodyDamage(self): return BodyDamage_(self)
    def getMoodles(self): return Moodles_(self)
    def getStats(self): return self.stats
    def publish_multipliers(self):
        model_body.FATIGUE_MULTIPLIER = self.th.fatigue_multiplier
        model_body.THIRST_MULTIPLIER = self.th.fluids_multiplier
        model_body.HUNGER_MULTIPLIER = 1.0
    def update(self):
        self.th.update()                  # the regulator first (measured), then the body statistics with its multipliers
        self.publish_multipliers()
        self.body.update()
        self.stats.v["FITNESS"] = f32(F(self.perk_levels["Fitness"]) / F(5.0) - F(1.0))      # body-skills K2, set after the update
        self.carry_limit = max_carry_weight(self.perk_levels["Strength"])
    def setPerkLevelDebug(self, perk, level): self.perk_levels[perk] = level
    def getNutrition(self): return Nutrition_(self)
    def setWornItem(self, loc, item):
        item = item.item if isinstance(item, InstItem) else item
        self.worn = [w for w in self.worn if frozenset((w.full, item.full)) not in CONFLICTS]      # a later item takes the place of one it conflicts with
        self.worn.append(item)
        # worn clothing is not part of the carried weight (measured: the inventory's weight reads 0 with the jacket, or all six items, worn)
    def getInventory(self): return Inventory_(self)


class InstItem:
    def __init__(self, full):
        self.item = Item(full)
        self.full = full
        self.weight = 0.0
    def getInsulation(self): return float(F(self.item.ins))
    def getWindresistance(self): return float(F(self.item.wind))
    def getBodyLocation(self): return self.item
    def setCondition(self, c): self.item.condition = float(min(c, 10)); self.item.units = True      # the jacket's condition maximum is 10
    def setWetness(self, w): self.item.wetness = w
    def setActualWeight(self, w): self.weight = float(F(w))
    def getCondition(self): return self.item.condition
    def getWetness(self): return self.item.wetness
    def getCurrentCondition(self): return float(F(F(self.item.condition) / F(10.0) * F(100.0)))


# the metabolic rates of the activities a script can name (measured with getMet on each value)
METABOLICS = {"Default": 1.5, "DefaultExercise": 3.0, "SeatedResting": 1.0, "Sleeping": 0.8, "StandingAtRest": 1.1, "SedentaryActivity": 1.2, "LightDomestic": 1.6,
              "LightWork": 3.2, "Walking2kmh": 1.9, "Walking5kmh": 3.1, "UsingTools": 2.5, "MediumWork": 3.9, "HeavyWork": 6.0, "HeavyDomestic": 2.0, "DrivingCar": 1.4,
              "DiggingSpade": 5.5, "ForestryAxe": 8.0, "JumpFence": 4.0, "ClimbRope": 8.0, "Fitness": 6.0, "FitnessHeavy": 9.0, "Running10kmh": 6.9, "Running15kmh": 9.5, "MAX": 10.3}


class Metabolic_:
    def __init__(self, name): self.name = name
    def getMet(self): return float(F(METABOLICS[self.name]))


class Static_:
    def getTrueInsulationValue(self, x): return float(true_insulation(x))
    def getTrueWindresistanceValue(self, x): return float(true_windresist(x))
    def WindchillCelsiusKph(self, t, v): return float(windchill(t, v))
    def getFractionForRealTimeRatePerMin(self, rate, dl):
        minutes = model_body_day_length(dl)
        mod = F(minutes) / F(90)
        if mod < 1: mod = F(0.5) + F(0.5) * mod
        elif mod > 1: mod = F(1.0) + mod / F(16.0)
        return float(F(rate) / F(F(1440.0) / F(minutes)) * mod)


def model_body_day_length(option):
    return {1: 15, 2: 30, 3: 60, 4: 90}.get(option, (option - 3) * 60)


def run_model(case, result=None):
    setup = case.get("setup", {})
    player = Player(setup, (result or {}).get("m"))
    named = {"player": player, "stats": player.stats, "climate": player.climate, "inventory": Inventory_(player)}
    reads = []

    def arg(a):
        if isinstance(a, dict) and "enum" in a: return a["enum"].split(".")[1]
        if isinstance(a, dict) and "ref" in a: return named[a["ref"]]
        return a

    def call(s):
        args = [arg(a) for a in s.get("args", [])]
        if s["on"] == "@Temperature":
            if s["fn"] == "getFractionForRealTimeRatePerMin":
                return Static_().getFractionForRealTimeRatePerMin(args[0], setup["sandbox"]["DayLength"])
            return getattr(Static_(), s["fn"])(*args)
        if s["on"] == "@Metabolics":
            return Metabolic_(args[0])
        if s["on"] == "@" and s["fn"] == "getGameTime":
            return None
        if s["on"] == "@":
            return InstItem(args[0])
        return getattr(named[s["on"]], s["fn"])(*args)

    def run(steps):
        for s in steps:
            if s["op"] == "repeat":
                for _ in range(s["n"]): run(s["steps"])
                continue
            res = call(s)
            if s.get("as"): named[s["as"]] = res
            if s.get("read"): reads.append(res)
    run(case["steps"])
    return reads
