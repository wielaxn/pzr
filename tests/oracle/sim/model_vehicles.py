"""Model of spec/sim/vehicles.md, written from the spec's rules only (oracle-first; the decompiled source was read after the measurements for
a few questions listed in spec/PROVENANCE.md and none of its text is used here). It predicts, for the cases of tests/oracle/vehicles/probes,
what the stock server shows for a spawned vehicle, a zombie hit by a vehicle, a vehicle's damage calls, doors and locks, and engine starts.
Quantities that are random in the game come back as bounds or probabilities, never as one draw.
"""
import math

# ---- zombie hit by a vehicle (H1 to H3) ----------------------------------------------------------------------------------------------
ZOMBIE_HIT_FREE_SPEED = 2.0      # km/h; at or below it the hit does nothing
ZOMBIE_HIT_DIVISOR = 32.4        # damage = (speed - free speed) squared over this


def zombie_hit_damage(speed_kmh):
    """Damage in health points that a vehicle hit at this speed does to a zombie (the number the hit call returns)."""
    over = speed_kmh - ZOMBIE_HIT_FREE_SPEED
    return 0.0 if over <= 0 else over * over / ZOMBIE_HIT_DIVISOR


def zombie_health_after(health, speed_kmh):
    """Health left after the hit: the damage is subtracted and health stops at zero (a zombie at zero health is dead)."""
    return max(0.0, health - zombie_hit_damage(speed_kmh))


def speed_that_kills(health):
    """Smallest speed (km/h) at which a zombie with this health dies: damage reaches the health."""
    return ZOMBIE_HIT_FREE_SPEED + math.sqrt(health * ZOMBIE_HIT_DIVISOR)


# ---- mass (S3) ----------------------------------------------------------------------------------------------------------------------
def vehicle_mass(script_mass, installed_item_weights, container_content_weights):
    """Mass after a spawn or after the mass is updated: script mass plus the weight of every installed part's item plus the weight of
    everything in the part containers, rounded to a whole number."""
    return int(math.floor(script_mass + sum(installed_item_weights) + sum(container_content_weights) + 0.5))


# ---- doors and locks (L1 to L6) -----------------------------------------------------------------------------------------------------
GLASS_DOORS = ("DoorFrontLeft", "DoorFrontRight", "DoorRearLeft", "DoorRearRight")   # doors with a window beside them


def lock_rules(door_id, locked, has_own_key, window, installed=True):
    """(can_open, can_lock, can_unlock) for a character standing beside the door. window is 'intact', 'broken' or 'open'.
    A side door can be reached through its window when the window is broken or open; the engine door and the trunk door need the key.
    Whether the door part is installed makes no difference (measured, v25): the argument is kept so a case can say it."""
    reach = has_own_key or (door_id in GLASS_DOORS and window in ("broken", "open"))
    can_open = (not locked) or reach
    can_lock = (not locked) and reach
    can_unlock = locked and reach
    return (can_open, can_lock, can_unlock)


def lock_after_toggle(door_id, locked, has_own_key, window, installed=True):
    """Lock state after asking to flip the lock: it flips only when the matching can-lock or can-unlock answer is yes."""
    _, can_lock, can_unlock = lock_rules(door_id, locked, has_own_key, window, installed)
    if (not locked and can_lock) or (locked and can_unlock):
        return not locked
    return locked


# ---- engine start (E1 to E7) --------------------------------------------------------------------------------------------------------
BATTERY_PER_START = 0.025        # charge used by one attempt that gets as far as the starter
START_UPDATES = 16               # server updates from the call to Running or Failed (15 or 16 seen)
MAX_CHARGE_NEVER_STARTS = 0.125  # a charge at or below this never starts the engine (E3)
MIN_CHARGE_ALWAYS_STARTS = 0.13  # a charge at or above this starts a quality-100 engine every time (E4)
# Start success rate by engine quality (condition 70 or more, charge 0.3 or more), pooled from the sweeps (E9): (low, high, rate).
START_RATE_BRACKETS = [(1, 1, 0.0), (2, 3, 0.27), (5, 10, 0.40), (15, 25, 0.55), (30, 40, 0.62), (50, 60, 0.72), (70, 99, 0.79), (100, 100, 1.0)]


def start_is_certain_failure(engine_condition, battery_charge, tank_empty=False):
    """Cases in which the oracle never starts the engine."""
    return engine_condition <= 0 or battery_charge <= MAX_CHARGE_NEVER_STARTS or tank_empty


def battery_used_by_start(engine_condition, battery_charge):
    """Charge taken by one start attempt: none when the engine is dead or the battery is flat, else the fixed amount."""
    if engine_condition <= 0 or battery_charge <= 0:
        return 0.0
    return BATTERY_PER_START


# ---- vehicle damage calls (D1 to D6) -------------------------------------------------------------------------------------------------
# The measured envelope of the drop in a part's condition (part at 100 before the call), per call and part, as (low, high) for an
# argument x. Anything outside the envelope disagrees. Fitted on tests/oracle/vehicles/probes/v21_dmg.lua and checked on a second car.
def front_hit_bounds(x):
    """Engine door and windshield drop for the 'front hit by a character' call: between x - 10 and x + 2, at least 1, at most 100."""
    return (max(1, x - 10), min(100, x + 2))


def crash_front_headlight_drop(x):
    return int(math.floor(x / 1.3 + 1e-9))


def crash_rear_headlight_drop(x):
    return int(math.floor(0.59 * x + 1e-9))


def crash_front_door_bounds(x):
    """Engine door (and sometimes a side door and its window) drop of a front crash of strength x."""
    return (max(1, int(math.floor(0.76 * x - 6))), min(100, int(math.ceil(0.78 * x + 4))))


def crash_rear_trunk_bounds(x):
    """Trunk bed and trunk door drop of a rear crash of strength x: 0.6 x - 6 up to 0.6 x + 3, at least 1."""
    return (max(1, int(math.floor(0.6 * x - 6 + 1e-9))), min(100, int(math.ceil(0.6 * x + 3 - 1e-9))))


# ---- battery over time (W1, W2) ------------------------------------------------------------------------------------------------------
CHARGE_PER_GAME_HOUR = 0.06      # charge gained by a running engine, per game hour, with nobody in the car (E6)


# ---- type names that spawn another vehicle (S4) --------------------------------------------------------------------------------------------
# asked name -> (most likely vehicle, all vehicles seen in 60 spawns); all in module Base.
ALIAS_TABLE = {
    "CarLightsPolice": ("CarLightsMuldraughPolice", {"CarLightsKST", "CarLightsMuldraughPolice", "ModernCarLightsMeadeSheriff"}),
    "PickUpVanLightsPolice": ("PickUpVanLightsStatePolice", {"PickUpVanLightsStatePolice"}),
    "PickUpVanBuilder": ("VanCoastToCoast", {"VanCoastToCoast", "VanBeckmans", "VanKerrHomes", "PickUpVanMarchRidgeConstruction", "PickUpVanBrickingIt"}),
    "VanBuilder": ("VanCoastToCoast", {"VanCoastToCoast", "VanKerrHomes", "PickUpVanKimbleKonstruction", "VanBeckmans"}),
    "PickUpVanLightsCarpenter": ("PickUpVanLightsKentuckyLumber", {"PickUpVanLightsKentuckyLumber", "VanRosewoodworking", "VanJohnMcCoy", "VanMicheles"}),
    "VanCarpenter": ("PickUpVanLightsKentuckyLumber", {"PickUpVanLightsKentuckyLumber", "VanRosewoodworking"}),
    "PickUpVanMetalworker": ("VanMeltingPointMetal", {"VanMeltingPointMetal", "VanJonesFabrication", "VanRiversideFabrication", "PickUpVanHeltonMetalWorking", "VanSchwabSheetMetal", "PickUpVanWeldingbyCamille"}),
    "VanMetalworker": ("VanMeltingPointMetal", {"VanMeltingPointMetal", "PickUpVanHeltonMetalWorking", "VanSchwabSheetMetal", "VanJonesFabrication", "VanRiversideFabrication"}),
    "StepVan_Mechanic": ("VanMobileMechanics", {"VanMobileMechanics", "VanMooreMechanics", "VanBrewsterHarbin", "VanPlattAuto", "StepVan_CompleteRepairShop", "StepVan_LouisvilleMotorShop", "VanKorshunovs"}),
    "VanMechanic": ("VanMobileMechanics", {"VanMobileMechanics", "StepVan_CompleteRepairShop", "VanMooreMechanics", "StepVan_LouisvilleMotorShop", "VanPlattAuto"}),
    "VanGardener": ("VanLouisvilleLandscaping", {"VanLouisvilleLandscaping", "VanTreyBaines"}),
    "VanSeats_Mural": ("VanSeats", {"VanSeats", "VanSeats_LadyDelighter"}),
    "RaceCarBurnt": ("RaceCarBurnt", {"RaceCarBurnt", "RaceCar12", "RaceCar34", "RaceCar58"}),
}
KEY_IN_IGNITION_RATE = (0.005, 0.04)   # share of fresh spawns that already have a key in the ignition (36 of 1,683 seen)


# ---- hot-wiring (E12) ---------------------------------------------------------------------------------------------------------------------
def hotwire_success(level):
    """Chance that one hot-wire attempt hot-wires the vehicle, for the skill number the caller passes (0 to 10). Fitted, 300 attempts per level."""
    return 0.045 + 0.04 * level


def hotwire_jam(level):
    """Chance that one attempt leaves the hot-wire marked broken (a broken hot-wire still starts the engine, E6). Fitted."""
    return max(0.013, 0.10 - 0.009 * level)
