"""Models of spec/sim/movement-combat.md combat rules C1 (configuration), C3 (critical chance) and F1 (jam chance).
Each run_* returns the reads a case should produce, or for the statistical jam rule the expected probability."""
import math

CRIT_TWO_HAND_DIVISOR = 3.0
CRIT_UNCHARGED_DIVISOR = 5.0
CRIT_PER_SKILL = 3.0
CRIT_PER_ENDURANCE_LEVEL = 5.0
CRIT_PER_HEAVY_LEVEL = 5.0
CRIT_PER_PANIC_LEVEL = 1.3
CRIT_MIN, CRIT_MAX = 10.0, 90.0
TOUGHNESS_TOUGH, TOUGHNESS_WEAK = 1, 3        # sandbox values of ZombieLore.Toughness that move the chance by -6 and +6
TOUGHNESS_STEP = 6.0
SKILL_OF = {"Base.BaseballBat": "Blunt", "Base.Axe": "Axe", "Base.Machete": "LongBlade", "Base.KitchenKnife": "SmallBlade",
            "Base.Sledgehammer": "Blunt", "Base.Crowbar": "Blunt", "Base.SpearCrafted": "Spear", "Base.HuntingKnife": "SmallBlade"}


def crit_reads(case, oracle):
    d = case["desc"]
    script_chance = oracle["reads"][0]
    e_level, h_level, p_level = oracle["reads"][3], oracle["reads"][4], oracle["reads"][5]
    if oracle["reads"][7]:
        return [script_chance, 100, oracle["reads"][2], e_level, h_level, p_level]
    value = script_chance
    if oracle["reads"][6] and not d["both_hands"]:
        value -= value / CRIT_TWO_HAND_DIVISOR
    value -= value / CRIT_UNCHARGED_DIVISOR
    value += CRIT_PER_SKILL * d["skill"]
    value -= CRIT_PER_ENDURANCE_LEVEL * e_level + CRIT_PER_HEAVY_LEVEL * h_level + CRIT_PER_PANIC_LEVEL * p_level
    if d["toughness"] == TOUGHNESS_TOUGH:
        value -= TOUGHNESS_STEP
    if d["toughness"] == TOUGHNESS_WEAK:
        value += TOUGHNESS_STEP
    chance = int(max(CRIT_MIN, min(CRIT_MAX, value)))
    return [script_chance, chance, oracle["reads"][2], e_level, h_level, p_level]


JAM_LIMP_BONUS = 0.5
JAM_CONDITION_DIVISOR = 8.0
JAM_PERCENT = 0.01


def jam_probability(case, oracle):
    d = case["desc"]
    base = oracle["reads"][0] * (d["multiplier"] if d["multiplier"] is not None else 1.0)
    if base == 0:
        return 0.0
    cond_max, cond = oracle["reads"][1], oracle["reads"][2]
    limp = (not d["racking"]) and ((d["aiming"] < 3 and d["strength"] < 5) or (d["aiming"] < 5 and d["strength"] < 3))
    modifier = JAM_CONDITION_DIVISOR * cond / cond_max
    chance = (base + (JAM_LIMP_BONUS if limp else 0.0) + (cond_max - cond) / modifier) * JAM_PERCENT
    return max(0.0, min(1.0, chance))
