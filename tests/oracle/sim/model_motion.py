"""Model of the client's movement rates, written from spec/sim/client-rates.md only (rules G1 to G6, A1, A2).
Each function returns tiles per second; a case's `input` object is the argument. Reference direction: world north (keys W and D), the player facing it."""

# G2: tiles per second = intercept + slope * variable, healthy character on free ground, moving north: least-squares lines through the measured points
# (walk: variable 0.2 to 0.8, 5 points; run: 0.35 to 1.0, 5 points; sprint: 0.5 to 1.0, 4 points). The speed is NOT proportional to the variable.
# The position is a 32-bit float near x = 10,000, so one step is a whole number of 1/1024 tile: the readings carry about 1.4 percent at 60 updates per second.
GAIT_LINE = {"walk": (1.4609, 0.8985), "run": (2.3576, 2.8585), "sprint": (3.2858, 3.0487)}
# G3: speed relative to the north value per direction of the eight keyboard directions, by gait (measured ratios; the largest departure is 1.3 percent)
DIRECTION_FACTOR = {
    "walk": {"N": 1.0, "S": 1.0, "E": 1.00037, "W": 1.00037, "NE": 1.01306, "SW": 1.01306, "SE": 0.99377, "NW": 0.99377},
    "run": {"N": 1.0, "S": 1.0, "E": 1.0, "W": 1.0, "NE": 1.00164, "SW": 1.00164, "SE": 1.00164, "NW": 1.00164},
    "sprint": {"N": 1.0, "S": 1.0, "E": 1.0, "W": 1.00025, "NE": 1.00567, "SW": 1.00567, "SE": 1.00567, "NW": 1.00567},
}
# A1: aiming (the aim key held, the character faces the mouse): walking toward or away from the facing and across it, whatever the gait keys
AIM_ALONG = {"right": 0.9153, "up": 0.9944}       # facing screen-right (north-east) and screen-up (north-west) at walk variable 0.8
AIM_ACROSS = 0.7458
SNEAK_WALK = 0.9375                               # G5 (to be confirmed with sneak.lua)


def gait_speed(inp):
    gait, d = inp["gait"], inp.get("dir", "N")
    intercept, slope = GAIT_LINE[gait]
    var = inp["walk_var"] if gait == "walk" else inp["run_var"]
    return (intercept + slope * var) * DIRECTION_FACTOR[gait][d]


def aim_speed(inp):
    return AIM_ALONG[inp["facing"]] if inp["move"] in ("forward", "back") else AIM_ACROSS


def step_per_update(speed, frame_multiplier):
    """G1: the displacement of one update is the speed times the update's frame time, which is the frame multiplier over 30 seconds."""
    return speed * frame_multiplier / 30.0


ENDURANCE_LEVEL_AT = (0.75, 0.5, 0.25, 0.1)       # level = number of these the statistic is at or below (movement-combat V1)


def allowed_animation(inp):
    """G9: the animation the game plays for the gait key pressed. Endurance level 2 or more (or any load above the limit) turns a sprint into a run;
    level 3 or more turns a run into a walk (`movement` is the walking animation)."""
    level = sum(1 for t in ENDURANCE_LEVEL_AT if inp["endurance"] <= t)
    key = inp["key"]
    if key == "sprint" and (level >= 2 or inp["load_ratio"] > 1.0):
        key = "run"
    if key == "run" and level >= 3:
        key = "walk"
    return {"walk": "movement", "run": "run", "sprint": "sprint"}[key]


# T1: seconds from the first change of the facing to within 5 degrees of the new facing, by how the character moves while the keys change and the
# size of the turn (nominal 45, 90, 135, 180 degrees; a standing character starts from its resting facing, so a pair of keys 180 degrees apart can be a
# 135 degree turn). 23 turns of the clean run (`turn.lua`): up to 90 degrees the facing moves at 206 degrees per second with no ease; bigger turns ease in
# and out and are not slower per degree. Walking adds a short start (the first updates after the key are the walking state's own turn); running is slower.
TURN_SECONDS = {"stand": {45: 0.19, 90: 0.41, 135: 0.33, 180: 0.40},
                "walk": {45: 0.25, 90: 0.40, 135: 0.49, 180: 0.55},
                "run": {45: 0.35, 90: 0.57, 135: 0.60, 180: 0.63}}
TURN_BUCKETS = (45, 90, 135, 180)


def turn_time(inp):
    """T1: how long the facing takes to reach a new direction. `angle` is the turn in degrees; it is rounded to the nearest of 45, 90, 135, 180."""
    bucket = min(TURN_BUCKETS, key=lambda b: abs(b - inp["angle"]))
    return TURN_SECONDS[inp["mode"]][bucket]


# S1 to S3: a standing or moving player is noticed at once by a zombie facing it within the cone and within the sight range; the cone's half angle lies between 110
# and 120 degrees (every zombie at 70, 90 and 110 degrees and almost none at 120 degrees, 6 tiles); outside it about a tenth to a fifth of zombies notice within 5 s.
# Returned: the interval of the share of zombies that notice, with the width of a binomial sample of 10 to 30 zombies allowed.
CONE_HALF_ANGLE_LOW, CONE_HALF_ANGLE_HIGH = 110, 120
SIGHT_RANGE_SURE = 10                             # normal sight: every zombie in the cone within this many tiles notices


def sight_share(inp):
    """The interval the share of noticing zombies must fall in (cells of 10 to 40 zombies). `sight` is the option (1 eagle, 2 normal, 3 poor), `offset` the angle
    between the zombie's facing and the player, `distance` the largest distance of the cells, `stance` stand, sneak or walk."""
    inside = inp["offset"] <= CONE_HALF_ANGLE_LOW
    far = inp["distance"]
    if inp["stance"] == "walk" and not inside:
        return (0.5, 1.0) if far <= 10 else (0.0, 0.8)          # a walking player is heard from behind
    if not inside:
        return 0.0, 0.35
    if inp["sight"] == 3:
        return (0.85, 1.0) if far <= 6 else (0.0, 0.2)
    if inp["sight"] == 1:
        return (0.8, 1.0) if far <= 10 else ((0.45, 0.85) if far <= 15 else (0.0, 0.4))
    return (0.85, 1.0) if far <= SIGHT_RANGE_SURE else (0.0, 0.5)


# O1: how far short of an obstacle's edge a walking player's centre stops, by the axis the obstacle blocks (clean run: x 0.444 to 0.453, y 0.485 to 0.499 over
# 4 walls, 2 pieces of furniture and a tall fence); a run slides along it and ends 0.14 to 0.35 short.
STOP_SHORT_WALK = {"x": 0.449, "y": 0.49}
# O1 to O3: updates a state lasts (run / sprint hop of a low fence, the walking hop with the interact key, a window climb from inside and from outside, opening a
# window, the fall of a sprint into a wall)
STATE_UPDATES = {"fence_run": 26.5, "fence_sprint": 20, "fence_walk_e": 90, "window_in": 83, "window_back": 87, "window_out_run": 74, "open_window": 71, "wall_fall": 77}
# O5: tiles per second along a stairway of three squares between 0.5 tile into the bottom step and the top step, from a standing start 0.5 tile before it
STAIRS_SPEED = {"walk": 1.52, "run": 2.82, "sprint_down": 4.615, "sneak": 0.93}


def stop_distance(inp):
    return STOP_SHORT_WALK[inp["axis"]]


def state_updates(inp):
    return STATE_UPDATES[inp["kind"]]


def stairs_speed(inp):
    return STAIRS_SPEED[inp["gait"]]


# I2: tiles per second of an injured player (the leg-injury variable's size, |WalkInjury|) on free ground: points measured in the clean run (healthy, then after falls in bushes); walk and
# run both fall to 0.996 tiles per second (the sprint key plays the run clip). The speed is read between the points by a straight line; the run needs an injury 1.5 to reach the floor.
INJURY_POINTS = [(0.0, 2.168, 4.219), (0.191, 2.051, 3.692), (0.679, 1.348, 1.817), (1.576, 0.996, 0.996)]


def injured_speed(inp):
    gait = 1 if inp["gait"] == "walk" else 2
    size = abs(inp["injury"])
    for a, b in zip(INJURY_POINTS, INJURY_POINTS[1:]):
        if size <= b[0]:
            return a[gait] + (b[gait] - a[gait]) * (size - a[0]) / (b[0] - a[0])
    return INJURY_POINTS[-1][gait]


MODELS = {"injured_speed": injured_speed, "stop_distance": stop_distance, "climb_updates": state_updates, "stairs_speed": stairs_speed, "sight_share": sight_share, "turn_time": turn_time, "allowed_animation": allowed_animation, "gait": gait_speed, "aim": aim_speed}
