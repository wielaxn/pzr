"""Model of the rules of spec/sim/animals-farming.md (animals). Pure functions of measured inputs; no game code.
Inputs come from the definition tables the engine loads (hunger and thirst multipliers, health loss multiplier, ages) and from each animal's genes."""
import math

# Sandbox speed options (AnimalStatsModifier and the other animal speed options) 1..6 -> factor on the rate (measured, rule N4)
SPEED_FACTOR = {1: 4.0, 2: 2.0, 3: 1.5, 4: 1.0, 5: 0.7, 6: 0.2}
SITTING_FACTOR = 0.5                 # N2: a sitting animal uses its needs at half speed
HEALTH_LOSS_LEVEL = 0.8              # N3: health is lost in an hour step after which hunger or thirst is at or above this level (measured: starts at 0.795 with a rise of 0.0053 lose, 0.79 do not)


def need_step(multiplier, resistance, option=4, sitting=False):
    """Rise of hunger (or thirst) in one game hour: multiplier x (2 - resistance gene) x speed factor, halved while sitting."""
    step = multiplier * (2.0 - resistance) * SPEED_FACTOR[option]
    return step * (SITTING_FACTOR if sitting else 1.0)


def health_loss(loss_multiplier, resistance):
    """Loss of health in one game hour while hunger or thirst is above the level (not additive, not scaled by the level)."""
    return loss_multiplier * (1.5 - resistance) / 3.0


def growth_days(stage_age, age_gene):
    """Days over which an animal grows from its minimum to its maximum weight and size: the stage age plus a quarter of the stage age
    scaled by (1 - age gene), cut to whole days."""
    return stage_age + int(stage_age * (1.0 - age_gene) / 4.0)


def daily_growth(minimum, maximum, days):
    return (maximum - minimum) / days


def used_allele(genes, name):
    """The value of the allele flagged as used in a gene read from the object (genes: {name: [allele, allele]})."""
    for allele in genes[name]:
        if allele["used"]:
            return allele["v"]
    raise KeyError(name)


# ---- stretched ages, geriatric age, bounds (rules N5 to N8)
def stretch(base, gene):
    """base + whole part of base x (1 - gene) / 4: the growth days (stage age, ageToGrow gene), the old-age limit (life gene) and the first-litter age (ageToGrow gene)."""
    return base + int(base * (1.0 - gene) / 4.0)


GERIATRIC_FROM = 0.7                 # fraction of the old-age limit where the geriatric percentage starts (N7)
GERIATRIC_SPAN = 0.3


def geriatric_percentage(age, limit):
    if limit <= 0:
        return 1.0
    return min(1.0, max(0.0, (age / limit - GERIATRIC_FROM) / GERIATRIC_SPAN))


def bound(definition_value, gene):
    """Minimum and maximum weight and size of an animal: the definition value times the maxWeight gene (weights) or the maxSize gene (sizes)."""
    return definition_value * gene


def litter_range(baby_nbr):
    """Litter size: a uniform whole number in the 'low,high' of the definition; one baby when the definition has none."""
    if not baby_nbr:
        return 1, 1
    lo, hi = (int(x) for x in str(baby_nbr).split(","))
    return lo, hi


# ---- products and pregnancy options (rules P1, P2, N4b)
PRODUCT_FACTOR = {1: 30.0, 2: 5.0, 3: 2.5, 4: 1.0, 5: 0.7, 6: 0.2}      # milk and wool increase per hour against the middle option
PREGNANCY_FACTOR = {1: 0.0, 2: 0.2, 3: 0.7, 4: 1.0, 5: 2.0, 6: 3.0}      # pregnancy period and time before the next pregnancy
MIN_PREGNANCY_DAYS = 8


def wool_per_hour(max_wool, gene, option=4):
    return max_wool * gene / 2400.0 * PRODUCT_FACTOR[option]


def milk_per_hour(actual_max_milk, gene, option=4):
    return actual_max_milk * gene / 20.0 * PRODUCT_FACTOR[option]


def pregnancy_days(definition_days, option=4):
    return max(MIN_PREGNANCY_DAYS, int(definition_days * PREGNANCY_FACTOR[option]))
