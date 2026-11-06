"""Model of the fire, power and fluid rules of spec/sim/fire-power-fluids.md (written from the spec's rules only; fluid data from the install's
fluid scripts, class A). Used by check_fpf.py against the golden runs of tests/oracle/fire_power_fluids/."""
import re
from simcheck import f32, ROOT
from model_fluids import blocks, INSTALL, Fluid as BlendFluid

# ---- constants measured by the oracle (spec numbers in brackets)
HOURS_PER_DAY = 24                  # E1
GENERATOR_RANGE_SQUARED = 400       # E3: tile range option 20, circle
RAIN_PER_UPDATE = 0.012             # W2: per unit of the item's rain factor and unit of rain intensity
POISON_STEP = 7                     # fluid data: poison value is 7 per effect level
PERCENT_STATS = {"UNHAPPINESS", "BOREDOM", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN"}   # 0..100; the others 0..1
EFFECT_LEVEL = {"None": 0, "Mild": 1, "Medium": 2, "Severe": 3, "Extreme": 4, "Deadly": 100}


def clock_age(nights, hour):
    """World age in hours from the clock (oracle-capabilities O9)."""
    hour = f32(hour)
    return HOURS_PER_DAY * nights + (hour - 7 if hour >= 7 else hour + 17)


def grid_power(age_hours, shut_days):
    """E1: the grid works while the world age is at most shut_days * 24 hours; a negative modifier is off from the start."""
    return age_hours <= shut_days * HOURS_PER_DAY


def generator_powers(dx, dy, dz, tile_range=20, vertical=3):
    """E3: a square is powered when it lies within the circle of the tile range and within the vertical range."""
    return dx * dx + dy * dy <= tile_range * tile_range and abs(dz) <= vertical


def rain_gain(rain_factor, intensity, updates=1):
    """W2: litres added to a container left outdoors."""
    return rain_factor * intensity * RAIN_PER_UPDATE * updates


class Fluid:
    registry = {}

    def __init__(self, name, inner):
        self.name = name
        self.props = {}
        self.categories = set()
        self.effect, self.min_amount, self.dilute = "None", 1.0, 0.0
        for head, body in blocks(inner):
            kind = head[-1].lower() if head else ""
            if kind == "properties":
                for m in re.finditer(r"(\w+)\s*=\s*(-?[\d.]+)", body):
                    self.props[m.group(1).lower()] = float(m.group(2))
            elif kind == "categories":
                self.categories = {w.strip() for w in body.replace("\n", " ").split(",") if w.strip()}
            elif kind == "poison":
                for m in re.finditer(r"(\w+)\s*=\s*(\w+(?:\.\d+)?)", body):
                    key = m.group(1).lower()
                    if key == "maxeffect": self.effect = m.group(2)
                    elif key == "minamount": self.min_amount = float(m.group(2))
                    elif key == "diluteratio": self.dilute = float(m.group(2))
        self.has_props = bool(self.props)

    def value(self, key):
        v = self.props.get(key.lower(), 0.0)
        return f32(v / 100.0) if key.lower() in ("thirstchange", "hungerchange", "stresschange", "fatiguechange") else f32(v)

    @property
    def poison_value(self):
        return POISON_STEP * EFFECT_LEVEL[self.effect] if self.has_props else 0

    @classmethod
    def load(cls):
        if cls.registry:
            return
        for path in sorted(INSTALL.glob("fluids*.txt")):
            for mhead, minner in blocks(path.read_text()):
                for head, inner in (blocks(minner) if mhead and mhead[0] == "module" else [(mhead, minner)]):
                    if len(head) >= 2 and head[-2] == "fluid":
                        cls.registry[head[-1]] = cls(head[-1], inner)


Fluid.load()
BlendFluid.load()


def clamp(stat, v):
    return min(max(v, 0.0), 100.0 if stat in PERCENT_STATS else 1.0)


STAT_ORDER = ("THIRST", "HUNGER", "FATIGUE", "STRESS", "UNHAPPINESS", "BOREDOM", "ENDURANCE", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN")
FRESH_STATS = {"ENDURANCE": 1.0}                 # a fresh player starts with full endurance, everything else at 0
ALCOHOL_PER_UNIT = 400                           # F2: stat points per litre of pure alcohol, before the stomach factor
STOMACH_FACTORS = ((0.8, 1.1), (0.6, 1.25))      # F2: (hunger above, factor); at or below 0.6 the factor is 1
MAX_CALORIES = 3700.0                            # F2: the drinker's calorie counter stops here (one case: coffee liqueur, 800 + 3260 reads 3700)
TAINT_POISON_FACTOR = 0.75                       # F3
IRON_GUT_OTHER_FACTOR, WEAK_STOMACH_TAINT_FACTOR, WEAK_STOMACH_OTHER_FACTOR = 0.5, 1.2, 2.0


def stomach_factor(hunger):
    for above, factor in STOMACH_FACTORS:
        if hunger > above:
            return factor
    return 1.0


def drink(fluids, share, start, traits=()):
    """F1 to F7: stats and nutrition after drinking `share` of a bottle holding fluids [(name, amount)]. Returns the reads of the case generator:
    nutrition before (4), amount, stats before (11), nutrition after (4), amount, stats after (11)."""
    stats = dict(FRESH_STATS)
    stats.update(start)
    nut = {"getCalories": 800.0, "getLipids": 0.0, "getCarbohydrates": 0.0, "getProteins": 0.0}
    amount0 = sum(a for _, a in fluids)
    nut_names = ("getCalories", "getLipids", "getCarbohydrates", "getProteins")
    from_stats = lambda s: [s.get(k, 0.0) for k in STAT_ORDER]
    pre, nut_before = from_stats(stats), [nut[g] for g in nut_names]
    share = min(share, 1.0)
    amount1 = amount0
    if share > 0:
        amount1 = amount0 - amount0 * share
        total = {k: 0.0 for k in ("thirstchange", "hungerchange", "fatiguechange", "stresschange", "enduranceChange", "unhappychange", "alcohol", "poison", "foodsicknesschange",
                                  "calories", "lipids", "carbohydrates", "proteins")}
        for name, amount in fluids:
            f = Fluid.registry[name]
            if not f.has_props:
                continue
            a = amount * share
            for key in total:
                total[key] += (f.poison_value if key == "poison" else f.value(key)) * a
        tainted = any(n == "TaintedWater" and a > 0 for n, a in fluids)
        primary = max(fluids, key=lambda fa: fa[1])[0] if fluids else None
        for k, g in (("calories", "getCalories"), ("lipids", "getLipids"), ("carbohydrates", "getCarbohydrates"), ("proteins", "getProteins")):
            nut[g] += total[k]
        nut["getCalories"] = min(nut["getCalories"], MAX_CALORIES)
        add = lambda k, d: stats.__setitem__(k, clamp(k, stats.get(k, 0.0) + d))
        add("THIRST", total["thirstchange"]); add("HUNGER", total["hungerchange"]); add("ENDURANCE", total["enduranceChange"]); add("STRESS", total["stresschange"])
        add("FATIGUE", total["fatiguechange"]); add("BOREDOM", total["unhappychange"]); add("UNHAPPINESS", total["unhappychange"])
        if total["alcohol"] > 0:
            add("INTOXICATION", ALCOHOL_PER_UNIT * total["alcohol"] * stomach_factor(stats.get("HUNGER", 0.0)))
        poison = total["poison"]
        if tainted:
            poison *= TAINT_POISON_FACTOR
        if "IRON_GUT" in traits:
            poison = 0.0 if tainted else (poison if primary == "Bleach" else poison * IRON_GUT_OTHER_FACTOR)
        if "WEAK_STOMACH" in traits:
            poison *= WEAK_STOMACH_TAINT_FACTOR if tainted else WEAK_STOMACH_OTHER_FACTOR
        add("POISON", poison)
    return nut_before + [amount0] + pre + [nut[g] for g in nut_names] + [amount1] + from_stats(stats)


# ---- readings of a container (F5)
KNOWN_POISONS = {"TaintedWater", "Bleach"}       # the status the player may read off the container (measured: only these two of the stock fluids)


def reading(fluids):
    """F5: [(name, amount)] -> the values the READ_CALLS of the case generator return: isPoisonous, getPoisonRatio, getPoisonEffect, isTainted,
    isTaintedStatusKnown, isWaterSource, isWaterOnlySource, isMixture, getAmount, isFilledWithCleanWater."""
    kept = []
    for name, amount in fluids:             # an addition the blend rule refuses changes nothing (items-containers L4)
        if all(BlendFluid.registry[name].can_blend(BlendFluid.registry[k]) and BlendFluid.registry[k].can_blend(BlendFluid.registry[name]) for k, _ in kept):
            kept.append((name, amount))
    fluids = kept
    total = sum(a for _, a in fluids)
    poisonous = [(n, a) for n, a in fluids if Fluid.registry[n].effect != "None"]
    effect = max((Fluid.registry[n].effect for n, _ in poisonous), key=lambda e: EFFECT_LEVEL[e], default="None")
    ratio = sum(a for _, a in poisonous) / total if total else 0.0
    names = {n for n, _ in fluids}
    water = {n for n in names if "Water" in Fluid.registry[n].categories}
    return [bool(poisonous), ratio, effect, "TaintedWater" in names, bool(names & KNOWN_POISONS), bool(water), bool(names) and names <= water,
            len(names) > 1, total, False]


# ---- generator use (E4)
BASE_USE = 0.02                      # per unit of the fuel consumption option
FRIDGE_USE = 0.13
LIGHT_USE = 0.002


def generator_use(option, consumptions):
    """E4: total power use per game hour = option * (0.02 + sum of the consumptions of the objects in range)."""
    return option * (BASE_USE + sum(consumptions))


# ---- fire (FI1)
ENERGY_FLOOR = 5
TERRAIN_OFFSET = {"blends_natural_01": 35, "blends_street_01": 80}      # indoors (floors_interior_*) and burnt ground: 0 (12 indoor squares; 12 burnt squares); here only the two outdoor kinds


SPREAD_COSTS = (0, 35, 80)      # FI3: the costs seen (what decides which one is open: sim.fire.spread.002)


def spread_child_energy(parent_energy_before, cost):
    """FI3: (parent energy after, child energy) at one spread that costs the spreader `cost`: the child gets the rest minus the cost (at least 5), or the parent's energy when the cost is 0."""
    after = parent_energy_before - cost
    return after, (max(ENERGY_FLOOR, after - cost) if cost else parent_energy_before)


def fire_start(terrain, a1, a2):
    """FI1: (life, energy) of a fire lit with start arguments a1 (energy) and a2 (life); None when a1 is 0 or less (no fire)."""
    if a1 <= 0:
        return None
    return (a2, max(ENERGY_FLOOR, a1 - TERRAIN_OFFSET[terrain]))
