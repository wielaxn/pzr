"""Models of the items-wave rules (spec/sim/loot-decay.md parts 1 and 2 as revised, spec/sim/crafting.md fixing and wear, spec/sim/items-containers.md
categories and hotbar weight, spec/sim/eating.md): written from the rules of the specs, checked against golden runs by check_items_wave.py.
Standard library only, 32-bit floats where the game uses them."""
import math
from simcheck import f32
from model_items import fpc

# ------------------------------------------------------------------ repairing with a fixer (spec crafting.md, Fixing)
FIX_BASE_FAIL = 5            # percent, when the character's skills just meet the requirement
FIX_FAIL_PER_LEVEL = 30      # percent per level of shortage
FIX_SURPLUS_FAIL_PER_LEVEL = 5   # percent taken off the failure chance per level of surplus
FIX_FAIL_PER_REPAIR = 2      # percent added per earlier repair of the item
FIX_SHORT_GAIN_PER_LEVEL = 15  # repaired share lost per level of shortage
FIX_SURPLUS_GAIN_PER_LEVEL = 5
FIX_SURPLUS_GAIN_CAP = 25
FIX_BASE_AMOUNT = {0: 50.0, 1: 20.0, 2: 10.0}   # repaired share of a first repair at the requirement, by the fixer's place in the fixing's list (measured for places 0 to 2)


def fix_fail_percent(required, levels, repairs):
    """Chance of failure, percent, for fixer skills required={skill: level} and the character's levels."""
    chance = FIX_BASE_FAIL + FIX_FAIL_PER_REPAIR * repairs
    for s in required:
        d = required[s] - levels.get(s, 0)
        chance += FIX_FAIL_PER_LEVEL * d if d > 0 else FIX_SURPLUS_FAIL_PER_LEVEL * d
    return min(100.0, max(0.0, chance))


def fix_skill_gain(required, levels):
    total = 0.0
    for s in required:
        d = levels.get(s, 0) - required[s]
        total += FIX_SHORT_GAIN_PER_LEVEL * d if d < 0 else min(FIX_SURPLUS_GAIN_CAP, FIX_SURPLUS_GAIN_PER_LEVEL * d)
    return total


def fix_repaired_percent(required, levels, repairs, fixer_place, condition_modifier):
    raw = fix_skill_gain(required, levels) + FIX_BASE_AMOUNT.get(fixer_place, FIX_BASE_AMOUNT[2]) / (repairs + 1)
    return min(100.0, max(0.0, condition_modifier * raw))


def fix_condition_gain(percent, cond, cmax):
    """Condition points a successful repair adds: the share of the missing condition, rounded to nearest (half up), at least 1, not past the maximum."""
    missing = cmax - cond
    pts = max(1, int(math.floor(percent / 100.0 * missing + 0.5)))
    return min(pts, missing) if missing > 0 else 0


# ------------------------------------------------------------------ loot: candidate lists in hash-map order, capacity stop
def java_string_hash(s):
    h = 0
    for ch in s:
        h = (31 * h + ord(ch)) & 0xFFFFFFFF
    return h


def java_map_order(names):
    cap = 16
    entries = []
    for n in names:
        if n in entries:
            continue
        entries.append(n)
        if len(entries) > cap * 3 // 4:
            cap *= 2

    def index(n):
        h = java_string_hash(n)
        return (h ^ (h >> 16)) & (cap - 1)
    return sorted(entries, key=lambda n: (index(n), entries.index(n)))


def pick_probabilities(weights_by_name):
    """Probability of each candidate list: scanned in hash-map order, a draw from 0 to total-1 takes the first whose running weight reaches it (rule L7)."""
    names = list(weights_by_name)
    total = sum(w if w > 0 else 1 for w in weights_by_name.values())
    out, running, prev = {}, 0, -1
    for n in java_map_order(names):
        w = weights_by_name[n]
        running += w if w > 0 else 1
        hi = min(running, total - 1)
        out[n] = max(0, hi - prev) / total
        prev = max(prev, hi)
    return out


def fill_call(entries, rolls, capacity, weights, start=0.0):
    """One call of a plain list with certain entries: (items added in order, container weight after). It ends at the first item that does not fit (rule L4)."""
    capacity = int(capacity)          # a container's capacity is a whole number: 1.5 is stored as 1
    out, cur = [], f32(start)
    for _ in range(rolls):
        for name in entries:
            w = f32(weights[name])
            if f32(fpc(cur) + w) > capacity:
                return out, cur
            out.append(name)
            cur = f32(cur + w)
    return out, cur


def fill_plain(entries, rolls, capacity, weights):
    return fill_call(entries, rolls, capacity, weights)[0]


# ------------------------------------------------------------------ tool wear in crafting
WEAR_FACTOR = {"MayDegradeVeryLight": 6, "MayDegradeLight": 3, "MayDegrade": 2, "MayDegradeHeavy": 1}   # chance of losing one point is 1 in (item's lower chance x factor + Maintenance level)


def wear_chance(flag, one_in, maintenance):
    return 1.0 / (one_in * WEAR_FACTOR[flag] + maintenance)


# ------------------------------------------------------------------ eating (spec/sim/eating.md)
EAT_SMALL_REMAINDER = f32(0.01)      # a remainder of less than this much hunger is eaten with the bite
EAT_DANGEROUS_POISON = 15.0          # poison of a share of a food that is dangerous uncooked (not cooked, not burnt)
EAT_WILD_FOOD_SICKNESS = 50.0        # food sickness of a share of a poisonous wild berry or mushroom
EAT_POISON_PAIN_DIVISOR = 6.0        # pain per share is poison power / 6
EAT_NICOTINE_HUNGER = -0.03          # smoking tobacco lowers hunger by this much whatever the share
EAT_SMOKER_RELIEF = 0.1              # a smoker's stress and unhappiness fall by this much more per share of tobacco food (and no food sickness)
BURNT_NUTRITION = 0.2                # a burnt food gives a fifth of its calories and nutrients
CALORIES_MAX, NUTRIENT_MAX = 3700.0, 1000.0
ROTTEN_POISON_LIGHT, ROTTEN_POISON_HEAVY = 20.0, 50.0     # rotten food: poison per share is |hunger| x 20 or x 50 (a draw)


def eat_share(base_hunger, current_hunger, fraction):
    """Share of what is left of the item that one bite takes. `fraction` is a share of the item's base amount (the script's hunger), so a second bite
    of 0.5 after one of 0.25 takes half of the original, not half of the rest; a remainder below a hundredth of hunger goes with the bite.
    All three numbers are 32-bit floats in the game."""
    fraction, base_hunger, current_hunger = f32(fraction), f32(base_hunger), f32(current_hunger)
    if fraction <= 0:
        return 0.0
    if current_hunger == 0:
        return min(1.0, fraction)
    eaten = f32(fraction * abs(base_hunger))
    left = f32(abs(current_hunger) - eaten)
    if left < EAT_SMALL_REMAINDER:
        return 1.0
    return min(1.0, eaten / abs(current_hunger))


ROTTEN_DAYS_CAP = 5.0


def rotten_heavy_dose_chance(days_past_rotten, days_fresh, days_rotten):
    """Chance that rotten food gives the heavy poison dose: the days past its rotten age (at most 5) over the days between its fresh and rotten ages; exactly at the rotten age, one day's worth."""
    window = days_rotten - days_fresh
    d = 1.0 if days_past_rotten == 0 else min(days_past_rotten, ROTTEN_DAYS_CAP)
    return min(1.0, d / window)


# ------------------------------------------------------------------ state a recipe passes from an input to an output (spec/sim/crafting.md, K11)
def inherited_condition(condition, condition_max_in, condition_max_out):
    """Output condition of an input flagged to pass its condition on: the same share of the output's maximum, rounded down (3 of 5 into a maximum of 7 gives 4)."""
    if condition_max_in == condition_max_out:
        return condition
    return int(math.floor(f32(f32(condition) / f32(condition_max_in)) * condition_max_out))


def inherited_food_age(age, days_fresh_in, days_fresh_out):
    """Age of a food made from another when the flag passes the age on: scaled by the ratio of the two fresh ages (K11)."""
    if days_fresh_in <= 0:
        return age
    return f32(f32(age) * f32(days_fresh_out) / f32(days_fresh_in))


# ------------------------------------------------------------------ evolved recipes and poisonous wild food (spec/sim/crafting.md E0, spec/sim/eating.md E7)
WILD_BERRY_POISON, WILD_BERRY_DETECTION = 5.0, 1
WILD_MUSHROOM_POISON, WILD_MUSHROOM_DETECTION = 10.0, 2


def evolved_accepts(ingredient_poison, dish_is_result_type, ingredient_listed):
    """Whether adding an ingredient to a dish changes it: a harmless ingredient is always taken (the recipe's list only shapes the menu);
    one with poison power above 0 is taken only into a dish that already is the recipe's result item and only if the recipe lists it. The player's foraging level does not matter."""
    if ingredient_poison <= 0:
        return True
    return dish_is_result_type and ingredient_listed


def has_minimum_water(amount, capacity, minimum_share, only_water_fluids, has_fluid_container=True):
    """The evolved-recipe query for the water a base must hold: a fluid container whose fluids are all water kinds (Water, Tainted Water, Carbonated Water) and whose
    total reaches the recipe's minimum share of the container's capacity (an empty container passes when the minimum is 0). The addition itself does not ask this."""
    if not has_fluid_container or not only_water_fluids:
        return False
    return f32(amount) >= f32(f32(minimum_share) * f32(capacity))
