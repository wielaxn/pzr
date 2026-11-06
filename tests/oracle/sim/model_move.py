"""Model of the movement speed variables, written from spec/sim/movement-combat.md rules V1 to V9 only.
run_model(case, oracle_result) returns the reads a case should produce: base speed, walk speed, run speed, walk injury, endurance moodle level,
heavy load moodle level, run speed modifier (the `desc` object of the case is its input)."""
import struct


def f32(x):
    return struct.unpack("f", struct.pack("f", x))[0]


BASE_SPEED = 0.8
ENDURANCE_STEP = 0.15
HEAVY_LOAD_STEP = 0.15
UNSHOD_FACTOR = 0.85
TORSO_INJURY_STEP = 0.1
TORSO_BANDAGE_BONUS = 0.05
LEG_PAIN_FREE = 20.0
LEG_PAIN_DIVISOR = 100.0
RUN_REDUCTION = 0.15
SPRINT_LEVEL_DIVISOR = 20.0
INJURY_MODERATE = 0.1          # walk injury magnitude above which the shoe factor is dropped
ENDURANCE_THRESHOLDS = (0.75, 0.5, 0.25, 0.1)       # level = number of thresholds the stat is at or below
HEAVY_ABOVE = 1.0               # heavy load level 1 when the carried weight is above the limit
HEAVY_FROM = (1.25, 1.5, 1.75)  # levels 2, 3, 4 when the ratio of carried weight to the limit reaches these
DEEP_WOUND_FLOOR = 3.0         # a positive deep-wound time below this is raised to it by the first update
PAIN_DECAY_PER_UPDATE_AT_M = 0.005   # added pain falls by this times the multiplier at every update
TORSO_PARTS = ("Torso_Upper", "Torso_Lower", "Head", "Neck")
# order of the lower-body parts as the speed loop meets them (Groin first); sides alternate starting with the "left" total
LOWER_PARTS = ("Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R")
FEET = ("Foot_L", "Foot_R")
# per body part: divisors for scratch, cut, burn and deep-wound times (spec V6, read from the oracle)
SPEED_DIVISORS = {"Hand_L": (85, 95, 45, 60), "Hand_R": (85, 95, 45, 60), "ForeArm_L": (85, 95, 45, 60), "ForeArm_R": (85, 95, 45, 60),
                  "UpperArm_L": (65, 75, 35, 40), "UpperArm_R": (65, 75, 35, 40), "Torso_Upper": (0, 0, 0, 0), "Torso_Lower": (0, 0, 0, 0),
                  "Head": (0, 0, 0, 0), "Neck": (0, 0, 0, 0), "Groin": (45, 55, 15, 20), "UpperLeg_L": (45, 55, 15, 20),
                  "UpperLeg_R": (45, 55, 15, 20), "LowerLeg_L": (45, 55, 15, 20), "LowerLeg_R": (45, 55, 15, 20), "Foot_L": (35, 45, 10, 15),
                  "Foot_R": (35, 45, 10, 15)}
# bag script data: capacity and run speed modifier (media/scripts, class A)
BAG_DATA = {"Base.Bag_ALICEpack": (28, 0.94), "Base.Bag_DuffelBag": (18, 0.95), "Base.Bag_Schoolbag": (15, 0.97), "Base.Bag_BigHikingBag": (22, 0.95),
            "Base.Bag_FannyPackFront": (1, 0.98), "Base.Bag_Satchel": (12, 0.99), "Base.Bag_ShotgunBag": (18, 0.95), "Base.Bag_MoneyBag": (18, 0.95)}
FRACTURE_STEPS = ((20.0, 1.0), (10.0, 0.7), (0.0, 0.4))   # (time above, base modifier)


def div(time, divisor):
    return time / divisor if divisor else (float("inf") if time > 0 else float("nan"))


def endurance_level(stat):
    return sum(1 for t in ENDURANCE_THRESHOLDS if stat <= t)


def heavy_level(weight, max_weight):
    ratio = weight / max_weight
    if ratio <= HEAVY_ABOVE:
        return 0
    return 1 + sum(1 for t in HEAVY_FROM if ratio >= t)


def injuries_of(desc, part):
    """The injury kinds set on one part: kind -> value (flags have the value True)."""
    out = {}
    for inj in desc["injuries"]:
        if inj[0] == part:
            out[inj[1]] = inj[2] if len(inj) > 2 and inj[2] is not None else True
    return out


def has_injury(kinds):
    return any(kinds.get(k, 0) for k in ("scratch", "cut", "burn", "bite", "fracture")) or "bullet" in kinds or "deepflag" in kinds


def fracture_modifier(kinds):
    time = kinds.get("fracture", 0)
    result = 0.4
    for above, value in FRACTURE_STEPS:
        if time > above:
            result = value
            break
    splint = kinds.get("splint", 0) or (kinds.get("splintflag", 0) if kinds.get("splintflag") is not True else 0)
    if splint:
        result -= 0.2
        result -= min(splint / 10.0, 0.8)
    return max(0.0, result)


def injury_speed(part, kinds, with_pain):
    """Slowing modifier of one lower-body part (rule V6)."""
    s, c, b, d = SPEED_DIVISORS[part]
    modifier = 0.0
    bandaged = "bandage" in kinds
    scratch, cut, burn, deep, bite = (kinds.get(k, 0) for k in ("scratch", "cut", "burn", "deep", "bite"))
    if 0 < deep < DEEP_WOUND_FLOOR:
        deep = DEEP_WOUND_FLOOR
    fracture = kinds.get("fracture", 0)
    splint = "splintflag" in kinds
    if part in FEET and (burn > 5.0 or kinds.get("stitch", 0) > 0 or bite > 0 or "deepflag" in kinds or splint or fracture > 0 or "glass" in kinds):
        modifier = 0.7 if kinds.get("stitch", 0) > 0 else 1.0
        if bandaged:
            modifier *= 0.7
        if fracture > 0:
            modifier = fracture_modifier(kinds_with_splint(kinds))
    if "bullet" in kinds:
        return 1.0
    if scratch > 2.0 or cut > 5.0 or burn > 0 or deep > 0 or splint or fracture > 0 or bite > 0:
        modifier += div(scratch, s) + div(cut, c) + div(burn, b) + div(deep, d)
        modifier += bite / 20.0
        if bandaged:
            modifier /= 2.0
        if fracture > 0:
            modifier = fracture_modifier(kinds_with_splint(kinds))
    return modifier


def kinds_with_splint(kinds):
    k = dict(kinds)
    if "splintflag" in k:
        k["splint"] = k["splintflag"]
    return k


def walk_injury(desc):
    """Sum of lower-body modifiers, alternately into two totals; the larger total decides the sign (rule V6)."""
    totals = [0.0, 0.0]
    for i, part in enumerate(LOWER_PARTS):
        totals[i % 2] += injury_speed(part, injuries_of(desc, part), False)
    return -(totals[0] + totals[1]) if totals[0] > totals[1] else totals[0] + totals[1]


UPDATES_BEFORE_SPEED = 3
MAX_WEIGHT = 6.0      # carrying limit of the scenario player (Strength level of a new character, body-skills S1)


def run_model(case, oracle):
    return model_reads(case, MAX_WEIGHT)


def model_reads(case, max_weight):
    d = case["desc"]
    e_level = endurance_level(d["endurance"])
    h_level = heavy_level(sum(d["weights"]), max_weight)
    shoe_mod = UNSHOD_FACTOR if d["shoes"] in ("none", "ruined") else 1.0
    bag_mod = 0.0
    if d["bag"]:
        capacity, runmod = BAG_DATA[d["bag"]]
        bag_mod = (runmod - 1.0) * (1.0 + d["fill"] * 0.5 / capacity / 2.0)
    full = shoe_mod + bag_mod
    injury = walk_injury(d)
    # the variables are computed in the last update before its pain decay; the base speed read afterwards sees one more decay
    base_read = base_speed(d, e_level, h_level, full, UPDATES_BEFORE_SPEED)
    base = base_speed(d, e_level, h_level, full, UPDATES_BEFORE_SPEED - 1)
    walk = base
    if abs(injury) <= INJURY_MODERATE:
        walk *= shoe_mod
    run = (base - RUN_REDUCTION) * full + d["sprinting"] / SPRINT_LEVEL_DIVISOR - abs(injury / 1.5)
    return [base_read, min(1.0, walk), min(1.0, run), injury, e_level, h_level, shoe_mod]


def base_speed(d, e_level, h_level, full, decays):
    """Rule V1: base speed from the moodle levels, torso and leg state, panic with adrenaline, scaled by the shoe and bag factor."""
    base = BASE_SPEED - ENDURANCE_STEP * e_level - HEAVY_LOAD_STEP * h_level
    panic_level = panic_moodle_level(d["panic"])
    if panic_level >= 3 and d["adrenaline"]:
        base += (panic_level + 1) / 20.0
    for part in TORSO_PARTS:
        kinds = injuries_of(d, part)
        if has_injury(kinds):
            base -= TORSO_INJURY_STEP
        if "bandage" in kinds:
            base += TORSO_BANDAGE_BONUS
    leg_pain = sum(inj[2] for inj in d["injuries"] if inj[0] == "UpperLeg_L" and inj[1] == "pain")
    if leg_pain:
        leg_pain -= PAIN_DECAY_PER_UPDATE_AT_M * 4.5 * decays
    if leg_pain > LEG_PAIN_FREE:
        base -= (leg_pain - LEG_PAIN_FREE) / LEG_PAIN_DIVISOR
    return base * (1.0 - abs(1.0 - full) / 2.0)


def panic_moodle_level(panic):
    return sum(1 for t in (6, 30, 65, 80) if panic > t)
