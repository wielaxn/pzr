"""Model of what a hit does to a zombie (spec/sim/combat-hit.md H1 to H4, C2.2), written from the oracle measurements of the combat wave.
Pure functions of a case's `desc` (weapon data from the item scripts, attacker skills, the target's facing, the hit counter)."""
import math

BASE_WEAPON_FACTOR = 0.3          # damage factor at weapon level 0
WEAPON_LEVEL_STEP = 0.1           # added per weapon level
NON_PLAYER_FACTOR = 1.5           # a zombie takes a half more than a player would
UNFACING_FACTOR = 1.5             # and another half more when it does not face the attacker
FACING_HALF_ANGLE_DEG = 67.5      # facing: the zombie's forward vector within this angle of the direction to the attacker
HALF_HAND_FACTOR = 0.5            # a two-handed melee weapon held in one hand
MELEE_HEALTH_PER_DAMAGE = 0.15
RANGED_HEALTH_PER_DAMAGE = 1.0
ESCALATION_FROM_HITS = 3          # a zombie hit three times or more recently takes ever more per hit
ESCALATION_PER_HIT = 1.5
HIT_FORCE_BASE = 1.5
HIT_FORCE_PER_STRENGTH = 0.1
HIT_FORCE_CAP = 2.0
IGNORE_FORCE_DIVISOR = 5.4          # an ignore-damage hit: force = min(1, (1.5 + 0.1 Strength) x D x M / 5.4)
AXE_STAGGER_FROM_LEVEL = 6          # an axe at weapon level 6 or more staggers for twice as long
HITTING_MOD_BASE = 0.75           # strength modifier: 0.75 at Strength 0, plus 0.05 per level
HITTING_MOD_STEP = 0.05
THROWN_DAMAGE = 1.0               # a thrown weapon (explosive, trap) takes this flat number from the zombie
THROWN_STAGGER = 0.75


def weapon_level(rec, skill):
    """Skill of the weapon's category; axes use the level itself, every other category one less (not below 0); ranged and uncategorised weapons read 0."""
    if rec["ranged"] or rec["perk"] is None:
        return 0
    return skill if "base:axe" in rec["categories"] else max(0, skill - 1)


def hitting_mod(strength):
    return HITTING_MOD_BASE + HITTING_MOD_STEP * strength


def f32(x):
    import struct
    return struct.unpack("f", struct.pack("f", x))[0]


def quantised_facing(face_deg):
    """The zombie's forward vector as its nearest compass direction of eight (multiples of 45 degrees)."""
    return (round(face_deg / 45.0) * 45.0) % 360.0


FACING_DOT_THRESHOLD = 0.3          # measured: 72 degrees faces, 73 does not (hit3 cases): cos 72.5 = 0.3


def faces_attacker(face_deg, bearing_deg):
    """The target stands at `bearing` from the attacker; it faces the attacker when the unit vector of its compass direction (eight) and the unit vector to the attacker have a dot product above the threshold."""
    to_attacker = bearing_deg + 180.0
    diff = abs((quantised_facing(face_deg) - to_attacker + 180.0) % 360.0 - 180.0)
    return math.cos(math.radians(diff)) > FACING_DOT_THRESHOLD


def hit(desc):
    """Returns the nine reads of hit_case: damage, health, hit force, stagger mod, hit time, stagger flag, dead, hitting mod, weapon level."""
    rec = desc["rec"]
    ds, md = desc["damage"], desc["delta"]
    ranged = rec["ranged"]
    hit_time = desc["hit_time"] or 0
    wl = weapon_level(rec, desc["skill"])
    hm = hitting_mod(desc["strength"])
    remote, ignore, thrown = desc["remote"], desc["ignore"], rec["thrown"]
    stagger = 0.0 if "base:smallblade" in rec["categories"] else rec["push_back"] * hm
    if "base:axe" in rec["categories"] and wl >= AXE_STAGGER_FROM_LEVEL:
        stagger *= 2.0
    health_per = RANGED_HEALTH_PER_DAMAGE if (ranged or thrown) else MELEE_HEALTH_PER_DAMAGE
    escalation = 1.0
    if thrown:
        damage, force = ds * md, 0.0
    elif remote:
        damage, force = ds, 0.0
    else:
        factor = (BASE_WEAPON_FACTOR + WEAPON_LEVEL_STEP * wl) * NON_PLAYER_FACTOR
        if not faces_attacker(desc["face"], desc["bearing"]):
            factor *= UNFACING_FACTOR
        if rec["two_handed"] and not desc["both"]:
            factor *= HALF_HAND_FACTOR
        if not ranged and hit_time >= ESCALATION_FROM_HITS:
            escalation = ESCALATION_PER_HIT * (hit_time - 1)
        damage = ds * md * factor * escalation
        force = min(HIT_FORCE_CAP, (HIT_FORCE_BASE + HIT_FORCE_PER_STRENGTH * desc["strength"]) * ds * md * escalation)
        if ignore:
            force = min(1.0, (HIT_FORCE_BASE + HIT_FORCE_PER_STRENGTH * desc["strength"]) * ds * md / IGNORE_FORCE_DIVISOR)
    counts = not (ranged or thrown) and not ignore
    new_hit_time = hit_time + 1 if counts else hit_time
    health = desc["health"]
    if not ignore:
        health = max(0.0, f32(health - f32(damage * health_per)))
    stagger_flag = not remote
    return [damage, health, force, stagger, new_hit_time, stagger_flag, health <= 0.0, hm, wl]


# ---------------------------------------------------------------- the damage a melee swing hands over (spec/sim/weapon-melee.md WM6, WM7, WM9)
PERK_DAMAGE_STEPS = ((7, 1.2), (3, 1.1), (0, 1.0))   # weapon-items WI7: the weapon's damage modifier by the perk level
MODIFIER_CATEGORIES = ("base:blunt", "base:axe", "base:spear")   # WI7: only these three perks have modifiers
ARM_PAIN_THRESHOLD, ARM_PAIN_UNIT, ARM_PAIN_MOST = 10.0, 10.0, 30.0   # WM7 (b)
HIT_INDEX_STEP = 0.5                                  # WM7 (c): divided by (i + 1) x 0.5
FEAR_PER_LEVEL, SMALLEST_DAMAGE = 0.1, 0.1            # WM7 (d)
ENDURANCE_MULTIPLIERS = (1.0, 0.5, 0.2, 0.1, 0.05)    # WM7 (f), movement-combat C2 item 5
CRITICAL_LEAST, FLOOR_LEAST = 2.0, 5.0                # WM9


def perk_damage_modifier(rec, perk_level):
    """The modifier of the perk the weapon's category uses; the other categories read no bonus."""
    if not any(c in rec["categories"] for c in MODIFIER_CATEGORIES):
        return 1.0
    return next(factor for level, factor in PERK_DAMAGE_STEPS if perk_level >= level)


def distance_factor(distance, reach):
    """Movement-combat C2 item 4 and WM9: twice the distance over the reach, 1 below 0.3."""
    factor = 2.0 * distance / reach
    return 1.0 if factor < 0.3 else factor


def swing_roll_moments(desc):
    """Mean and variance of the damage number D of one target of a swing: a uniform draw of the weapon's range (WM6, WM7 a), times the perk and Strength
    modifiers, divided by the arm pain term and by (i + 1) x 0.5, less the fear terms, times the endurance and tired multipliers."""
    rec = desc["rec"]
    lo, hi = rec["min_damage"], rec["max_damage"]
    if rec["two_handed"] and not desc["both"] and hi > lo:
        lo, hi = 0.0, hi - lo
    scale = perk_damage_modifier(rec, desc.get("perk_level", 0)) * hitting_mod(desc["strength"]) * desc.get("trait_factor", 1.0)
    pain = desc.get("arm_pain", 0.0)
    if pain > ARM_PAIN_THRESHOLD:
        scale /= min(ARM_PAIN_MOST, max(1.0, pain / ARM_PAIN_UNIT))
    scale /= (desc.get("hit_index", 0) + 1) * HIT_INDEX_STEP
    fear = sum(FEAR_PER_LEVEL * level for level in (desc.get("panic_level", 0), desc.get("stress_level", 0)) if level > 1)
    multiplier = ENDURANCE_MULTIPLIERS[desc.get("endurance_level", 0)] * ENDURANCE_MULTIPLIERS[desc.get("tired_level", 0)]
    mean = (lo + hi) / 2 * scale - fear
    variance = ((hi - lo) * scale) ** 2 / 12
    if mean < SMALLEST_DAMAGE and fear:       # a draw that falls below nothing becomes a tenth: the model holds only the cases that stay above it
        raise ValueError("fear terms bring the number below nothing: not modelled in closed form")
    return mean * multiplier, variance * multiplier ** 2


def swing_applied_moments(desc):
    """Mean and variance of the damage the swing's hit applies to a zombie with no recent hits: D x M x (0.3 + 0.1 x weapon level) x 1.5 x F x H x the
    multiplier of a critical swing or a swing at the floor (WM9: the larger of 2 or 5 and the weapon's own, sharpness 1)."""
    rec = desc["rec"]
    mean, variance = swing_roll_moments(desc)
    wl = weapon_level(rec, desc["skill"])
    factor = distance_factor(desc["distance"], rec["max_range"]) * (BASE_WEAPON_FACTOR + WEAPON_LEVEL_STEP * wl) * NON_PLAYER_FACTOR
    if not desc.get("faces", True):
        factor *= UNFACING_FACTOR
    if rec["two_handed"] and not desc["both"]:
        factor *= HALF_HAND_FACTOR
    if desc.get("critical"):
        factor *= max(CRITICAL_LEAST, rec["crit_multiplier"])
    if desc.get("floor"):
        factor *= max(FLOOR_LEAST, rec["crit_multiplier"])
    return mean * factor, variance * factor ** 2


# ---------------------------------------------------------------- critical chance of a ranged weapon (F3)
POINT_BLANK_DISTANCE = 3.5          # combat configuration keys POINT_BLANK_DISTANCE and POINT_BLANK_TO_HIT_MAXIMUM_BONUS (spec/data/combat-config.tsv)
POINT_BLANK_BONUS = 40.0
SIGHT_BELL_HEIGHT = 15.0
SIGHT_BELL_WIDTH_DIVISOR = 5.0      # sigma = (max - min) / 5
SIGHT_RANGE_PER_AIMING_LEVEL = 1.0 / 30.0
FALLOFF_LINEAR, FALLOFF_QUADRATIC = 4.0, 0.3
MARKSMAN_BONUS = 10
PANIC_PENALTY_PER_LEVEL = 5
CRIT_FLOOR, CRIT_CEILING = 10, 90
PANIC_LEVEL_THRESHOLDS = (6, 30, 65, 80)       # body-skills M1


def panic_level(panic):
    return sum(1 for t in PANIC_LEVEL_THRESHOLDS if panic > t)


def ranged_crit(desc):
    """Critical chance a character reads for a ranged weapon against a zombie at `distance` tiles (integer percent)."""
    rec, aiming, d = desc["rec"], desc["aiming"], desc["distance"]
    lo = rec["min_sight"] * (1.0 - SIGHT_RANGE_PER_AIMING_LEVEL * aiming)
    hi = rec["max_sight"] * (1.0 + SIGHT_RANGE_PER_AIMING_LEVEL * aiming)
    v = rec["crit_chance"] + rec["aim_crit_mod"] * aiming
    point_blank = POINT_BLANK_BONUS * (POINT_BLANK_DISTANCE - d) / POINT_BLANK_DISTANCE if d < POINT_BLANK_DISTANCE else 0.0
    bell = 0.0
    if hi > lo and lo <= d <= hi:
        sigma = (hi - lo) / SIGHT_BELL_WIDTH_DIVISOR
        bell = SIGHT_BELL_HEIGHT * math.exp(-((d - (lo + hi) / 2) ** 2) / (2 * sigma * sigma))
    outside = (d - hi) * (FALLOFF_LINEAR + FALLOFF_QUADRATIC * (d - hi)) if d > hi else 0.0
    v += max(point_blank, bell) - outside
    if desc.get("trait") == "MARKSMAN":
        v += MARKSMAN_BONUS
    if desc.get("panic") is not None:
        v -= PANIC_PENALTY_PER_LEVEL * panic_level(desc["panic"])
    return min(CRIT_CEILING, max(CRIT_FLOOR, int(v)))


# ---------------------------------------------------------------- jam chance of a firearm with the clumsy-shooter term (F1, jam.002)
CLUMSY_JAM_TERM = 0.5               # percent


def clumsy(aiming, strength):
    return (aiming < 3 and strength < 5) or (aiming < 5 and strength < 3)


def jam_probability(desc, jam_chance):
    """At full condition: (JamGunChance + 0.5 for a clumsy shooter who is not racking, unless the weapon's spent rounds are removed by hand) per cent; a weapon with chance 0 never jams."""
    if jam_chance <= 0:
        return 0.0
    limp = CLUMSY_JAM_TERM if (clumsy(desc["aiming"], desc["strength"]) and not desc["racking"] and not desc["rec"]["manual_eject"]) else 0.0
    return (jam_chance + limp) / 100.0
