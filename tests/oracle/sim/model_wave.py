"""Model of the rules added by the world wave (spec/sim/animals-farming.md part 9, farming.md F8 to F11, fire.md FI8 to FI14, electricity-generators.md E13 to E17,
doors-windows.md, vehicles.md, zombie-population.md). Pure functions of measured inputs; no game code. Checked by check_wave.py against the golden runs ww1, ww2, ...
Every constant carries the run it was measured in."""
import math

# ------------------------------------------------------------------ animals
STARVE_HOURLY_SHARE = 0.00125        # AN-S1 (ww1 S2: 15 animals of 5 kinds, 240 hours each): a starving animal loses this share of its current weight each hour step
STARVE_LEVEL = 0.8                   # either need at or above this level (same line as the health loss, animals-farming N3)


def starve_step(weight):
    """Weight after one hour step of a starving animal (before any day step)."""
    return weight * (1.0 - STARVE_HOURLY_SHARE)


def wool_after_hour(wool, per_hour, maximum):
    """AN-W1 (ww1 S3): wool grows by its per-hour figure every hour, whatever the hunger or thirst, and stops at the maximum."""
    return min(maximum, wool + per_hour)


def in_mating_season(start, end, month0):
    """AN-R1 (ww1 S6, 20 kinds x 12 months x 2 days): the definition's start and end months are 1-based; the season is [start, end) with a wrap over the year.
    A kind without a season is always in season. month0 is the clock's month, 0 = January."""
    if start is None or end is None:
        return True
    m = month0 + 1
    if start <= end:
        return start <= m < end
    return m >= start or m < end


# ------------------------------------------------------------------ farming
SKILL_HEALTH_PER_LEVEL = 1.0         # F8 (ww1 M1, 102 crop-months at skills 0, 5, 10): the sowing health is the plain draw 47..53 plus the sowing skill level
WATER_LOSS_PER_DAY = 5.0             # F9 (ww1 W1): outdoors, sunny, any PlantResilience 1..5
WATER_PER_RAIN_UNIT_HOUR = 180.0     # F10 (ww1 W2): rain adds this many points per hour per unit of intensity (outdoors); indoors rain adds nothing
INDOOR_WATER_LOSS_PER_HOUR = 0.2     # F11 (ww1 W3)
INDOOR_HEALTH_LOSS_PER_HOUR = 1.0    # F11


def sowing_health_range(skill):
    return 47 + skill, 53 + skill


def water_after(hours, start=100.0, rain=0.0):
    """Outdoor water level after `hours` of constant weather; rain in intensity units (0..1)."""
    w = start
    per_hour = WATER_LOSS_PER_DAY / 24.0
    for _ in range(int(hours)):
        w = min(100.0, max(0.0, w - per_hour + WATER_PER_RAIN_UNIT_HOUR * rain))
    return w


# ------------------------------------------------------------------ power (generator use per object, ww1 P1 over the objects of one square mile)
CONSUMPTION = {"LightSwitch": 0.002, "Fridge": 0.13, "Television": 0.03}


# ------------------------------------------------------------------ fire (ww1 w1_fire)
VEGETATION_ENERGY_BONUS = 50         # FI8 (ww1 E part, run fpf_r7): a vegetation-flagged object on the square adds this to the start energy


def start_energy_bonus(has_vegetation_object):
    return VEGETATION_ENERGY_BONUS if has_vegetation_object else 0


SPREAD_DELAY_MAX = 249               # FI9 (ww1 380 fires): the fire's spread delay is a whole number drawn uniformly from 0 to 249 at lighting
SPREAD_OFFSET_UPDATES = 100          # FI9: the first spread attempt comes when the multiplier sum since lighting reaches delay + 100 (ww1 + ww2: 82 + 35 first spreads, never earlier)
MULTIPLIER = 3.0                     # the server's 30 fps multiplier (spec/time/frame-time-multiplier.md)
NO_KID_GRACE_UPDATES = 20            # FI9: a fire that never lit a neighbour is gone by the first attempt plus this (largest seen 17 in 49 fires of ww1 and ww2)
GROUND_OFFSET = {"natural": 35, "street": 80}      # FI1: the ground offset; 0 for burnt, indoor and paved ground


def first_spread_update(delay, multiplier=MULTIPLIER):
    """FI9: update number of the first spread attempt of a fire with the given spread delay."""
    return math.ceil((delay + SPREAD_OFFSET_UPDATES) / multiplier)


NATURAL_GRASS_LAST_INDEX = 63        # FI1/FI10: blends_natural_01 tiles 16..54 measured with offset 35, tiles 64, 69, 70, 71, 86 with offset 0 (the sandy or bare variants); the boundary between 54 and 64 is not measured


def ground_kind(floor_name):
    if floor_name.startswith("blends_natural"):
        return "natural" if int(floor_name.rsplit("_", 1)[1]) <= NATURAL_GRASS_LAST_INDEX else "other"
    if floor_name.startswith("blends_street"):
        return "street"
    return "other"


def spread_costs(parent_energy, kid_floor_name, kid_has_vegetation=False):
    """FI10 (ww1: 76 first spreads): the new fire's ground decides the cost c (35, 80 or 0); the spreader keeps parent - c and the new fire starts with max(5, parent - c - c),
    plus the vegetation bonus of FI8 on its square; with c = 0 both keep the parent's energy. Returns (parent after, new fire)."""
    c = GROUND_OFFSET.get(ground_kind(kid_floor_name), 0)
    after = parent_energy - c
    kid = parent_energy if c == 0 else max(5, after - c)
    return after, kid + (VEGETATION_ENERGY_BONUS if kid_has_vegetation else 0)


def spread_possible(fire_spread_option, rain_intensity):
    """FI11 (ww1 + ww2, 600+ fires): with the sandbox option FireSpread off, or any rain at all (0.01 and up), no fire lit a neighbour."""
    return bool(fire_spread_option) and rain_intensity <= 0


# ------------------------------------------------------------------ vehicles (ww2)
MUFFLER_FACTOR = {"Modern": 0.4, "Normal": 0.5, "Old": 0.6}     # V-L1 (ww2 480 spawns of 12 scripts): the engine loudness at spawn is int(script loudness x factor of the muffler item's kind)
LOUDNESS_RANDOM_MAX = 1.38           # V-L1: in 9.6 percent of spawns (46 of 480) the loudness is higher by a factor from 1.03 to 1.375 (largest seen); never lower
IGNITION_KEY_SHARE = 0.031           # V-K1 (ww2 3,200 spawns of 8 scripts: 100; 500-spawn alias runs: 106 of 6,500 = 1.6 percent): the key is in the ignition at spawn
START_ALWAYS_QUALITY = 100           # E7: quality 100 always starts, quality 1 never; between, the fitted curve
START_PLATEAU = 0.80


def muffler_kind(item_full_type):
    name = item_full_type.split(".")[1]
    for kind in MUFFLER_FACTOR:
        if name.startswith(kind):
            return kind
    return None


def spawn_loudness(script_loudness, muffler_item):
    """V-L1: the engine loudness of a fresh spawn before the random increase; a vehicle without a muffler item has the script's loudness."""
    kind = muffler_kind(muffler_item) if muffler_item and muffler_item != "none" else None
    return int(script_loudness * (MUFFLER_FACTOR[kind] if kind else 1.0))


def start_success(quality):
    """V-E1 (ww2 3,420 attempts at 23 qualities, fresh battery, full engine condition, 20 C): the share of start calls that end in a running engine."""
    if quality >= START_ALWAYS_QUALITY:
        return 1.0
    if quality <= 1:
        return 0.0
    return min(START_PLATEAU, 0.15 + 0.14 * math.log(quality))


# ------------------------------------------------------------------ animals, second part (ww3)
MILK_CAP_STEP = (0.01, 0.03)         # AN-M1 (ww3 B2: 155 steps in 4 schedules): at the hour step after milk was taken out (the quantity fell since the last step) the actual maximum milk rises by a draw
#                                      uniform in this range (mean 0.0205), up to the animal's maximum milk; it never rises otherwise (no milking, or milk set to the cap)


def milk_cap_after_hour(cap, maximum, milk_was_taken, draw):
    """draw in [0, 1) selects the step inside MILK_CAP_STEP."""
    if not milk_was_taken:
        return cap
    return min(maximum, cap + MILK_CAP_STEP[0] + draw * (MILK_CAP_STEP[1] - MILK_CAP_STEP[0]))


# ------------------------------------------------------------------ power, second part (ww3)
BARBECUE_FUEL_PER_MINUTE = 1.0       # P-B1 (ww3 R2: 4 barbecues): a lit barbecue burns one unit of fuel per game minute and goes out when the fuel is 0
VERTICAL_RANGE_AT_ZERO = 3           # P-R2: the vertical option 0 reads as the default 3 levels (1, 2, 5 give 1, 2, 5)


def generator_reach(option_at_creation):
    """P-R1 (ww3 P-range: options 5, 10, 20, 35, new generator each): the farthest powered square on the axis; later changes of the option do not move an existing generator's circle."""
    return option_at_creation


# ------------------------------------------------------------------ vehicles, cold (ww3 v2c)
COLD_LOSS_PER_DEGREE = 0.0025        # V-E2: below 20 C the start success of a quality-50 engine falls by about this per degree (0.575 at -20, 0.53 at -10, 0.61 at 0, 0.66 at 10, 0.625 at 20, 0.725 at 30, 0.69 at 40: 160 each); quality 100 always starts


def start_success_at(quality, celsius):
    base = start_success(quality)
    if quality >= START_ALWAYS_QUALITY or quality <= 1:
        return base
    return max(0.0, base - COLD_LOSS_PER_DEGREE * max(0.0, 20.0 - celsius))
