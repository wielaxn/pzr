"""Model of the swing duration factor (spec/sim/combat-hit.md S1 to S4): a deterministic base times a random factor between 1.1 and 1.2, held between a floor and 1.6.
Written from the oracle measurements of the combat wave (cases combat.speed.* and combat.speedall.*)."""
BASE = 0.8
RANDOM_LOW, RANDOM_HIGH = 1.1, 1.2
FLOOR, CEILING = 0.8, 1.6
HEAVY_SWING_FACTOR = 1.2            # weapons whose swing animation is the heavy one
HAND_FACTOR_ONE_HAND = 0.77         # a two-handed weapon in one hand: applies to the weapon term only
CHOP_FACTOR_AXE = 0.8               # axes: the weapon term; 1.0 for a character with the Axeman trait
PER_WEAPON_LEVEL = 0.03
PER_FITNESS_LEVEL = 0.02
PER_TIRED_LEVEL = 0.07              # endurance moodle level and heavy-load level, each
ARM_PAIN_LIMIT = 20                 # a right-arm part whose pain is above this puts the factor at its floor (20 changes nothing, 22 puts it at the floor)
ARM_PARTS = {"Hand_R": (85, 95, 45, 60), "ForeArm_R": (85, 95, 45, 60), "UpperArm_R": (65, 75, 35, 40)}   # divisors for scratch, cut, burn, deep wound (movement-combat V6)


def weapon_term(rec, base_speed, both, axeman):
    t = BASE * base_speed
    if "base:axe" in rec["categories"]:
        t *= 1.0 if axeman else CHOP_FACTOR_AXE
    if rec["two_handed"] and not both:
        t *= HAND_FACTOR_ONE_HAND
    return t


def base_value(rec, base_speed, weapon_level, fitness, endurance_level, load_level, both, axeman=False, heavy=False, arm_slowing=0.0, clothing=1.0):
    pre = weapon_term(rec, base_speed, both, axeman) + PER_WEAPON_LEVEL * weapon_level + PER_FITNESS_LEVEL * fitness - PER_TIRED_LEVEL * (endurance_level + load_level)
    pre *= 1.0 - arm_slowing
    pre *= clothing
    return pre


def bounds(pre, heavy):
    """The factor is held between the floor and the ceiling and then multiplied by the heavy-swing factor (so a heavy weapon runs from 0.96 to 1.92)."""
    scale = HEAVY_SWING_FACTOR if heavy else 1.0
    clamp = lambda v: scale * min(CEILING, max(FLOOR, v))
    return clamp(pre * RANDOM_LOW), clamp(pre * RANDOM_HIGH)


def part_pain(added=0.0, scratch=0.0, cut=0.0, deep=0.0, burn=0.0, fracture=0.0, bite=0.0, stitch=0.0):
    """Pain of a part (injury-medicine D3): added pain, 1.7 x scratch, 2.5 x cut, 3.7 x deep wound, burn and fracture times, 50 for a bite."""
    return added + 1.7 * scratch + 2.5 * cut + 3.7 * deep + burn + fracture + (50.0 if bite > 0 else 0.0)


def part_slowing(part, scratch=0.0, cut=0.0, burn=0.0, deep=0.0, fracture=0.0):
    """Slowing value of one right-arm part (movement-combat V6): scratch above 2, cut above 5, burn and deep wound above 0 count by their divisors; a fracture is 0.4 up to 10 and 0.7 above."""
    ds, dc, db, dd = ARM_PARTS[part]
    if fracture > 0:
        return 0.4 if fracture <= 10 else 0.7
    total = 0.0
    if scratch > 2: total += scratch / ds
    if cut > 5: total += cut / dc
    if burn > 0: total += burn / db
    if deep > 0: total += deep / dd
    return total


def arm_effect(part, **injury):
    """(slowing, at_floor) for an injury on one right-arm part: the pain rule puts the factor at its floor; a bite or a stitch also does."""
    if part not in ARM_PARTS:
        return 0.0, False
    pain = part_pain(**{k: v for k, v in injury.items() if k != "stitch"})
    if pain > ARM_PAIN_LIMIT or injury.get("bite", 0) > 0 or injury.get("stitch", 0) > 0:
        return 0.0, True
    return part_slowing(part, **{k: v for k, v in injury.items() if k in ("scratch", "cut", "burn", "deep", "fracture")}), False
