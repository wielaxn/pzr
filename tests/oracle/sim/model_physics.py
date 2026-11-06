"""Model of the physics-library behaviour that a driven vehicle shows, written from spec/sim/physics.md only (rules A1 to A3, B1 to B2, E1).
Units: speeds km/h, distances tiles (1 tile is 1 metre), accelerations metres per second squared, force in the script's engine force unit
(newtons: the gear-1 acceleration times the mass is 0.89 to 0.99 of it)."""

KMH_PER_MS = 3.6

# A1: gear-1 acceleration with the throttle fully open = K * engine force / vehicle mass; K was 0.951, 0.968, 0.889 and 0.989 for the four
# vehicles measured (CarNormal, SmallCar, SportsCar, StepVan). The model takes the mean and the checker allows 7 percent either way.
GEAR1_FRACTION = 0.95
# A2: the throttle value moves 0.0267 per update (1 over 37.5 updates, 1.6 per second) towards the key state, up and down alike
THROTTLE_STEP_PER_UPDATE = 1.0 / 37.5
# B1: braking (space or S while moving forward) is a constant deceleration after a latency of 2 to 3 updates; measured 12.5 to 15.0 m/s2 by a line through the speed (the interval is a little wider, 15.6 at the top, because the key latency is not all at full speed) over four vehicles
# and speeds 20 and 40 km/h (the same for both keys). The model gives the interval.
BRAKE_DECEL_RANGE = (12.4, 15.6)
BRAKE_LATENCY_UPDATES = (2, 3)
UPDATES_PER_SECOND = 60.0
# E1: with the throttle at 0 the car slows by an engine-braking deceleration of 0.75 to 0.95 times the gear-1 acceleration it would make at full throttle
ENGINE_BRAKE_FRACTION_RANGE = (0.70, 1.00)


def gear1_acceleration(inp):
    """A1: m/s2 for {force, mass}."""
    return GEAR1_FRACTION * inp["force"] / inp["mass"]


def gear1_acceleration_kmh_per_s(inp):
    return gear1_acceleration(inp) * KMH_PER_MS


def throttle_ramp_updates(inp):
    """A2: updates from the first non-zero throttle value to 1."""
    return round(1.0 / THROTTLE_STEP_PER_UPDATE)


def brake_distance_range(inp):
    """B1: (low, high) tiles from the key press to rest, for {v0} km/h."""
    v = inp["v0"] / KMH_PER_MS
    low = v * BRAKE_LATENCY_UPDATES[0] / UPDATES_PER_SECOND + v * v / (2 * BRAKE_DECEL_RANGE[1])
    high = v * BRAKE_LATENCY_UPDATES[1] / UPDATES_PER_SECOND + v * v / (2 * BRAKE_DECEL_RANGE[0])
    return low, high


def engine_brake_range(inp):
    """E1: (low, high) m/s2 for {force, mass}."""
    a = inp["force"] / inp["mass"]
    return ENGINE_BRAKE_FRACTION_RANGE[0] * a, ENGINE_BRAKE_FRACTION_RANGE[1] * a


# I1: one update after contact the mover's speed is the momentum-conserving common speed m1 / (m1 + m2) times the speed before contact, times a factor
# that is 1.05 to 1.08 up to 30 km/h and falls to 0.62 to 0.80 at 42 to 65 km/h; the model gives the band 0.6 to 1.1 of the common speed
IMPACT_FACTOR_RANGE = (0.6, 1.1)


def impact_mover_speed_range(inp):
    """I1: (low, high) km/h for {pre, mass_mover, mass_target}."""
    common = inp["pre"] * inp["mass_mover"] / (inp["mass_mover"] + inp["mass_target"])
    return IMPACT_FACTOR_RANGE[0] * common, IMPACT_FACTOR_RANGE[1] * common


MODELS = {"impact_speed": impact_mover_speed_range, "gear1_accel": gear1_acceleration, "throttle_ramp": throttle_ramp_updates, "brake_distance": brake_distance_range, "engine_brake": engine_brake_range}
