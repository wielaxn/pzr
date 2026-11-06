"""Model of spec/sim/injury-medicine.md: body parts, wound numbers, per-update changes, regeneration, moodles, first aid.
Written from the spec's rules only; the checker (check_injury.py) compares it with the oracle runs. Every constant carries the rule id it belongs to."""
import math

# ---- P1: the seventeen body parts: name, share of the body (percent of overall health lost when the part is at 0), bleeding-time factor,
# pain weight of the Pain statistic, distance to the core
PARTS = [
    ("Hand_L", 10, 1.0, 1.0, 0.8), ("Hand_R", 10, 1.0, 1.0, 0.8),
    ("ForeArm_L", 20, 1.5, 1.2, 0.6), ("ForeArm_R", 20, 1.5, 1.2, 0.6),
    ("UpperArm_L", 30, 2.0, 1.2, 0.3), ("UpperArm_R", 30, 2.0, 1.2, 0.3),
    ("Torso_Upper", 35, 2.5, 1.4, 0.0), ("Torso_Lower", 40, 4.5, 1.56, 0.05),
    ("Head", 60, 5.0, 1.6, 0.05), ("Neck", 70, 7.5, 1.6, 0.02),
    ("Groin", 40, 2.5, 1.4, 0.3),
    ("UpperLeg_L", 30, 2.0, 1.4, 0.45), ("UpperLeg_R", 30, 2.0, 1.4, 0.45),
    ("LowerLeg_L", 20, 1.5, 1.2, 0.75), ("LowerLeg_R", 20, 1.5, 1.2, 0.75),
    ("Foot_L", 20, 1.0, 1.0, 1.0), ("Foot_R", 20, 1.0, 1.0, 1.0),
]
NAMES = [p[0] for p in PARTS]
SHARE = {p[0]: p[1] for p in PARTS}
BLEED_FACTOR = {p[0]: p[2] for p in PARTS}
PAIN_WEIGHT = {p[0]: p[3] for p in PARTS}
PART_COUNT = len(PARTS)


# ---- P2 to P4: overall health, death, general reduction
def overall_health(healths):
    """healths: {part: health 0..100}; a part not listed is at 100. Overall is 100 minus each part's share of its loss, not below 0."""
    lost = sum(SHARE[n] * (100.0 - min(100.0, max(0.0, healths.get(n, 100.0)))) / 100.0 for n in NAMES)
    return max(0.0, 100.0 - lost)


def reduce_general(healths, x):
    """P4: every part loses an equal 1/17 of x of the whole body's health, so a part with a small share loses more of its own."""
    out = {}
    for n in NAMES:
        out[n] = max(0.0, healths.get(n, 100.0) - x / PART_COUNT * 100.0 / SHARE[n])
    return out


def is_dead(overall):
    return overall <= 0.0


# ---- M2 / M3: moodles of injuries
INJURED_THRESHOLDS = (80.0, 60.0, 40.0, 25.0)


def injured_level(overall):
    """The level is the number of thresholds that overall health is strictly below."""
    return sum(1 for t in INJURED_THRESHOLDS if overall < t)


def bleeding_level(parts_bleeding):
    return min(parts_bleeding, 4)


# ---- D1: part health lost per update by one wound with no bleeding time, per unit of the raw multiplier
HEALTH_LOSS = {"scratch": 0.0033569, "cut": 0.0087145, "deep": 0.0158573, "bite": 0.0104997, "burn": 0.0194287, "fracture": 0.0158573}
FIRST_UPDATE_EXTRA = 0.002      # D1: the first update of a wound loses this much more, per unit of multiplier


BLEED_LOSS_BASE = 0.001883       # D1: extra loss per unit multiplier while the wound part has a bleeding time above 0 (= the standard regeneration step less the bleeding one)
BLEED_LOSS_PER_TIME = 0.000962   # D1: and this much more per unit of bleeding time, divided by the part's share


BLEED_REGEN = 0.000117           # D6: a part with no wound regains this much per unit multiplier while any part bleeds (instead of 0.002)


def wound_step(kinds, m, bleeding_time=0.0, share=None):
    """D1: part health lost in one update by the wounds on a part (a list of kinds), with its own share of its bleeding."""
    loss = sum(HEALTH_LOSS[k] for k in kinds)
    if bleeding_time > 0.0 and kinds:
        loss += BLEED_LOSS_BASE + BLEED_LOSS_PER_TIME * bleeding_time / share
    return -loss * m


def bleeding_share(total_bleeding_time, m, share):
    """D6: the part's portion of what all bleeding takes off the whole body in one update (P4 spread of 0.000165 x time x m points)."""
    return BLEED_LOSS_PER_TIME * total_bleeding_time * m / share


# ---- H1 / H2: regeneration of a part with no wound, per update
REGEN_STANDARD, REGEN_REDUCED, REGEN_SEVERE = 0.002, 0.0013, 0.0008
REGEN_SLEEPING = 0.02
REGEN_PENALTY_L4 = {"hunger": -0.000865, "thirst": -0.001124}


def regen_step(m, hunger_level=0, thirst_level=0, sick_level=0, asleep=False):
    """H2: the worst of the Hungry, Thirst and Sick levels (level 2: reduced, 3 and 4: severe; Sick level 4: none); level 4 of Hungry or Thirst also takes a penalty."""
    if asleep:
        return REGEN_SLEEPING * m
    worst = max(hunger_level, thirst_level, sick_level if sick_level < 4 else 0)
    base = REGEN_STANDARD if worst < 2 else REGEN_REDUCED if worst == 2 else REGEN_SEVERE
    pen = 0.0
    if hunger_level == 4:
        pen += REGEN_PENALTY_L4["hunger"]
    if thirst_level == 4:
        pen += REGEN_PENALTY_L4["thirst"]
    return (base + pen) * m


# ---- W: numbers a new wound starts with. A draw is described by (low, high) uniform bounds
SEVERITY_TIME = {1: 0.5, 2: 1.0, 3: 1.5}
SEVERITY_PAIN = {1: 0.7, 2: 1.0, 3: 1.3}
# healing traits change the range of the wound time; keys: kind -> {trait: (low, high)}
TIME_RANGE = {
    "scratch": {"none": (7, 15), "FAST_HEALER": (4, 10), "SLOW_HEALER": (15, 25)},
    "cut": {"none": (10, 20), "FAST_HEALER": (5, 10), "SLOW_HEALER": (20, 30)},
    "deep": {"none": (15, 20), "FAST_HEALER": (11, 15), "SLOW_HEALER": (20, 32)},
}
INFECT_CHANCE = {"scratch_zombie": 0.07, "cut_zombie": 0.25}


class Draw:
    """The value of a new wound's number: a constant factor times the product of independent uniform draws. Gives bounds, mean and standard deviation."""

    def __init__(self, scale=1.0, *uniforms, offset=0.0):
        self.scale, self.uniforms, self.offset = scale, uniforms, offset

    @property
    def lo(self):
        v = self.scale
        for a, _ in self.uniforms:
            v *= a
        return v + self.offset

    @property
    def hi(self):
        v = self.scale
        for _, b in self.uniforms:
            v *= b
        return v + self.offset

    @property
    def mean(self):
        v = self.scale
        for a, b in self.uniforms:
            v *= (a + b) / 2.0
        return v + self.offset

    @property
    def sd(self):
        second, first = self.scale ** 2, self.scale
        for a, b in self.uniforms:
            m1 = (a + b) / 2.0
            second *= m1 * m1 + (b - a) ** 2 / 12.0
            first *= m1
        return max(0.0, second - first * first) ** 0.5

    @property
    def single_uniform(self):
        return len(self.uniforms) == 1 or (len(self.uniforms) == 0)


def new_wound_spec(maker, part, severity=2, trait="none"):
    """W1 to W4: for each number a new wound of this maker gets, a Draw. Numbers a maker does not set are absent."""
    ts, ps = SEVERITY_TIME[severity], SEVERITY_PAIN[severity]
    f = BLEED_FACTOR[part]
    out = {}
    if maker in ("scratch", "scratch_weapon"):
        lo, hi = TIME_RANGE["scratch"][trait] if maker == "scratch" else (5, 10)
        out["ScratchTime"] = Draw(ts, (lo, hi))
        out["Pain"] = Draw(ts * 1.7 * ps, (lo, hi))
        if maker == "scratch_weapon":
            out["BleedingTime"] = Draw(f * ts, (lo, hi), (0.06, 0.12))
    elif maker == "cut":
        lo, hi = TIME_RANGE["cut"][trait]
        out["CutTime"] = Draw(ts, (lo, hi))
        out["Pain"] = Draw(ts * 2.5 * ps, (lo, hi))
        out["BleedingTime"] = Draw(f * ts * ts, (lo, hi), (0.14, 0.2))
    elif maker in ("deep", "deepshard"):
        lo, hi = TIME_RANGE["deep"][trait]
        out["DeepWoundTime"] = Draw(ts, (lo, hi))
        out["Pain"] = Draw(ts * 3.7 * ps, (lo, hi), offset=10.0 * ps if maker == "deepshard" else 0.0)
        k = 1.5 if maker == "deepshard" else 1.0
        out["BleedingTime"] = Draw(f * ts * ts * k, (lo, hi), (0.14, 0.2))
    elif maker == "bite":
        out["BiteTime"] = Draw(1.0, (50.0, 80.0))
        out["Pain"] = Draw(50.0 * ps)
        out["BleedingTime"] = Draw(f * ts, (1.5, 3.0))
    elif maker == "bullet":
        out["Pain"] = Draw(50.0 * ps)
        out["BleedingTime"] = Draw(f * ts, (1.0, 2.0))
    elif maker == "burn":
        out["BurnTime"] = Draw(ts, (50.0, 100.0))
        out["Pain"] = Draw(ts * ps, (50.0, 100.0))
    return out


# ---- F: first aid by doctor level L (0..10)
def duration(action, level):
    base, per_level = {"bandage": (120, 4), "disinfect": (120, 4), "stitch": (150, 4), "glass": (150, 4), "bullet": (250, 6), "splint": (140, 4)}[action]
    return base - per_level * level


def added_pain(action, level):
    base = {"stitch": 10, "glass": 30, "bullet": 80}[action]
    return base - level


def stitch_time_bounds(level):
    return (1.0 + level, 2.5 + 2.5 * level)


# ---- I: zombie infection
MORTALITY_HOURS = {2: (0.0, 30.0 / 3600.0), 3: (30.0 / 3600.0, 60.0 / 3600.0), 4: (3.0, 12.0), 5: (48.0, 72.0), 6: (168.0, 336.0)}


# ---- constants of the per-update changes (fitted on the decay cases; see the spec, D2 and B1)
PAIN_PER_TIME = {"scratch": 1.7, "cut": 2.5, "deep": 3.7, "bite": 0.0, "burn": 1.0, "fracture": 1.0}
BANDAGE_PAIN_FACTOR = 2.0 / 3.0
DECAY = {"scratch": 1.0e-5, "cut": 1.0e-6, "deep": 2.0e-6, "bite": 5.0e-6, "burn": 5.0e-6, "fracture": 5.0e-6}
DEEP_TIME_FLOOR = 3.0            # D2: a deep-wound time below 3 is raised to 3 and does not fall under it
BLEED_DECAY = 2.0e-5
ADDED_PAIN_DECAY = 0.005
BANDAGE_DECAY_FACTOR = {"cut": 50.0, "scratch": 15.0, "deep": 10.0, "bite": 1.0, "burn": 1.0, "fracture": 1.0}    # fitted; bite, burn and fracture under a bandage were not measured
BANDAGE_BLEED_DECAY_FACTOR = 10.0
BANDAGE_LIFE_DECAY = {"scratch": 3.8e-4, "cut": 3.1e-4, "bite": 6.0e-4, "deep": 5.1e-3}
BANDAGED_DEEP_LOSS = 0.006948

HUNGRY_THRESHOLDS = (0.15, 0.25, 0.45, 0.7)
THIRST_THRESHOLDS = (0.12, 0.25, 0.7, 0.84)
SICK_THRESHOLDS = (0.25, 0.5, 0.75, 0.9)


def stat_level(value, thresholds):
    return sum(1 for t in thresholds if value > t)


def stitch_infected_chance(level):
    return max(0.05, 0.20 - 0.05 * level)


def infection_level(hours, duration):
    return min(100.0, 100.0 * hours / duration)


PAIN_THRESHOLDS = (10.0, 20.0, 50.0, 75.0)


def pain_level(stat):
    return sum(1 for t in PAIN_THRESHOLDS if stat >= t)

PAIN_REFRESH_UPDATES = 120
PAIN_TARGET_FACTOR = 0.5
PAIN_APPROACH = 0.002

NECK_LOSS_FACTOR = 5.0            # D1: the Neck's steady loss is five times as large (its damage scaler is five times the others')
NECK_FIRST_UPDATE_EXTRA = 0.082   # D1: and its first update loses this much more, per unit of multiplier


# ---- second pass (wound infection, bandage life, regeneration beside wounds, bleeding with the Neck)
INFECTION_CAP = 10.0                       # I5: the wound infection level is limited to 10
INFECTION_GROWTH = {"base": 1.0e-5, "glass": 1.0e-4, "bite": 2.0e-4}      # I5: level gained per unit multiplier by an infected wound (glass in the wound, bite: measured once each)
SOURCE_REDUCTION = 2.0e-4                  # I6: each active source (alcohol on the part, the character's reduce-infection power, garlic on the part) takes this much off the level, per unit multiplier, and stops the growth
ALCOHOL_FALL, GARLIC_FALL, POWER_FALL = 2.0e-4, 8.0e-4, 1.2e-3     # I6: how fast each source is used up, per unit multiplier
ALCOHOL_BANDAGE_NET = 5.9e-4               # I6: a clean alcohol bandage lowers the level by this much net per unit multiplier
BANDLIFE_BASE = {"scratch": 8.0e-5, "cut": 1.0e-5, "deep": 1.0e-4, "burn": 1.0e-4, "bite": 1.0e-4, "fracture": 0.0}     # B2: bandage life lost per unit multiplier by each wound kind present
BANDLIFE_BLEED = {"deep": 5.0e-3, "other": 3.0e-4}                                                   # B2: more while the part has a bleeding time (the worst kind counts)
BANDLIFE_INFECTED = 2.0e-4                 # B2: more while the wound is infected
NECK_EXTRA = 0.008                         # D1: the Neck's steady loss is five times the kind's amount plus this
NECK_BLEED_POOL = 100.9                    # D6: a bleeding Neck counts in the pool of bleeding times as 5 b + this

# I4: chance per update that a wound gets infected, by kind, by whether the wound bleeds (a bleeding time above 0 at the start) and by what covers it
# (fitted: pooled counts of the onset runs inj_k3 and inj_k7, 500 samples of 3,000 updates per row; per update, not per unit of multiplier)
ONSET_HAZARD = {
    ("scratch", "dry"): {"bare": 2.67e-4, "clean": 1.37e-4, "dirty": 4.96e-4},
    ("scratch", "wet"): {"bare": 2.76e-4, "clean": 1.50e-4, "dirty": 1.90e-4},
    ("cut", "dry"): {"bare": 5.90e-4, "clean": 2.20e-4, "dirty": 5.81e-4},
    ("cut", "wet"): {"bare": 6.16e-4, "clean": 2.26e-4, "dirty": 2.43e-4},
    ("deep", "dry"): {"bare": 6.58e-4, "clean": 2.90e-4, "dirty": 5.92e-4},
    ("deep", "wet"): {"bare": 5.58e-4, "clean": 3.25e-4, "dirty": 3.10e-4},
    ("glass", "glass"): {"bare": 3.33e-4, "clean": 1.88e-4, "dirty": 3.22e-4},
}
DEFAULT_TIME = {"scratch": 10.0, "cut": 15.0, "deep": 17.5, "bite": 65.0, "burn": 75.0, "fracture": 30.0}      # a wound made without a given time (the real one is drawn from W1)

# W6: the kind of a zombie attack's wound on a bare part (the clothing spec measured the same shares, H1), and the zombie infection chance of each kind by the Transmission option (W1)
ATTACK_SHARE = {"bite": 0.386, "cut": 0.424, "scratch": 0.190}
TRANSMISSION_INFECT = {1: {"bite": 1.0, "cut": 0.25, "scratch": 0.07}, 2: {"bite": 1.0, "cut": 0.0, "scratch": 0.0}, 3: {"bite": 1.0, "cut": 0.25, "scratch": 0.07}, 4: {"bite": 0.0, "cut": 0.0, "scratch": 0.0}}

# W7: a fall of a character made over a column of squares (levels = the whole level the fall starts from); fitted on probes j14 and j16 (runs inj_k16, inj_k17)
FALL_SPEED_PER_ROOT_LEVEL = 3.15         # landing speed = this x sqrt(levels)
FALL_UPDATES_PER_ROOT_LEVEL = 43         # updates to land = this x sqrt(levels)
FALL_SCRATCH_CHANCE = 0.22               # one scratch on a random part, from 2 levels up to 3
FALL_LETHAL_LEVELS = 4                   # from 4 levels the fall kills (all 17 parts to 0, fractures) in about 97 percent of falls
# W8: a vehicle hit on a character, by the sandbox option DamageToPlayerFromHitByACar (1 None, 2 Low, 3 Normal, 4 High, 5 Very High); the damage depends on speed x factor
VEHICLE_FACTOR = {2: 1.0, 3: 1.5, 4: 2.0, 5: 3.0}
VEHICLE_LOW = (2.0, 20.0)                # effective speeds from above 2 to 20: two random parts at 95.5, the body at 96 to 99
VEHICLE_HALF = 60.0                      # at the effective speed 60 the body health is 42 to 53; from 80 every hit kills
