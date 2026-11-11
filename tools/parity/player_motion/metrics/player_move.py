"""Metrics of the player's movement and animation, per scenario, from the records of logs.py.

All "error" metrics compare one run with a reference run (the stock's); the metrics that describe one run alone (reversal time, minimum
speed, stop distance...) are measured on each run and the two values compared. Units: squares (tiles), squares a second, radians, updates."""
import math

import logs

KIND = "player"
NEEDS = ("su", "x", "y", "speed", "body", "facing", "gait", "node", "turn_nodes", "tracks")
TOLERANCE = "per metric: max(FLOORS[metric], NOISE_FACTOR x the spread of the stock's repeated runs of the scenario)"
STEADY_SHARE = 0.9          # a reversal is timed from +90 percent to -90 percent of the steady speed along the axis
STOP_SPEED = 0.05           # squares a second below which the player counts as standing
STANDING_UPDATES = 6        # the player stands still when it stays under STOP_SPEED this many updates running (a stop clip's pause between
                            # a turn clip and the stop travel dips under it for one update: not a stop)
START_WINDOW = 20           # updates after a start or a turn in which the displacement is taken
HEADING_MIN_SPEED = 0.8     # squares a second both runs must move at for the direction of their travel to count
FLOORS = {
    "pos_err_max": 0.02, "pos_err_rms": 0.01, "speed_err_rms": 0.05, "speed_err_max": 0.15,
    "body_err_max": 0.03, "body_err_rms": 0.02, "track_err_rms": 0.02, "track_err_max": 0.05, "root_err_rms": 0.003, "root_err_max": 0.01,
    "heading_err_rms": 0.05, "heading_err_max": 0.17,
    "end_distance": 0.02, "reversal_time": 1.0, "reversal_min_speed": 0.1, "reversal_overshoot": 0.05,
    "steady_speed": 0.05, "stop_distance": 0.02, "stop_updates": 1.0, "start_disp20": 0.03, "node_switch_err": 1.0,
    "node_sequence_diff": 0.0, "turn_node_updates": 2.0, "hold_speed": 0.05, "start_offset": 0.1, "hold_facing_err": 0.05,
}


def series(records, field):
    return [r[field] for r in records]


def error_series(mine, ref, value):
    """Per-update errors between two runs of a scenario over their common updates."""
    return [value(a, b) for a, b in zip(mine, ref)]


def rms(values):
    return math.sqrt(sum(v * v for v in values) / len(values)) if values else None


def pair_metrics(mine, ref):
    """Errors of `mine` against `ref` (both lists of records)."""
    # places are compared as the displacement from the place at update 0: the stock's placement is a few hundredths of a tile off between runs
    # (the start_offset metric shows it)
    ox, oy = (mine[0]["x"] - ref[0]["x"], mine[0]["y"] - ref[0]["y"]) if mine and ref else (0.0, 0.0)
    pos = error_series(mine, ref, lambda a, b: math.hypot(a["x"] - ox - b["x"], a["y"] - oy - b["y"]))
    speed = error_series(mine, ref, lambda a, b: a["speed"] - b["speed"])
    body = error_series(mine, ref, lambda a, b: logs.angle_difference(a["body"], b["body"]) if a["body"] is not None and b["body"] is not None else 0.0)
    track = error_series(mine, ref, track_distance)
    root = error_series(mine, ref, root_difference)
    heading = heading_errors(mine, ref)
    return {
        "pos_err_max": max(pos, default=None), "pos_err_rms": rms(pos),
        "speed_err_rms": rms(speed), "speed_err_max": max((abs(v) for v in speed), default=None),
        "body_err_max": max(body, default=None), "body_err_rms": rms(body),
        "track_err_rms": rms(track), "track_err_max": max(track, default=None),
        "end_distance": pos[-1] if pos else None, "start_offset": math.hypot(ox, oy),
        "root_err_rms": rms(root), "root_err_max": max(root, default=None),
        "heading_err_rms": rms(heading), "heading_err_max": max(heading, default=None),
    }


def travel_directions(records):
    """Per update: (direction of the step in radians, speed) from the places, None for the first update."""
    out, previous = [None], None
    for r in records:
        if previous is not None:
            dx, dy = r["x"] - previous["x"], r["y"] - previous["y"]
            out.append((math.atan2(dy, dx), math.hypot(dx, dy) * logs.UPDATES_PER_SECOND))
        previous = r
    return out[:len(records)]


def heading_errors(mine, ref):
    """The angle between the two runs' directions of travel, in radians, over the updates in which both move faster than
    HEADING_MIN_SPEED: it shows a path that goes along another line than the stock's (a snap of the path at the end of a turn-around)
    where the places only show the sum."""
    errors = []
    for a, b in zip(travel_directions(mine), travel_directions(ref)):
        if a and b and a[1] >= HEADING_MIN_SPEED and b[1] >= HEADING_MIN_SPEED:
            errors.append(logs.angle_difference(a[0], b[0]))
    return errors


def root_length(record):
    """Tiles the clips moved the player in this update (the length of the root motion; both sides log it as (side, forward, ...))."""
    root = record.get("root")
    return math.hypot(root[0], root[1]) if root and len(root) >= 2 else 0.0


def root_difference(a, b):
    return abs(root_length(a) - root_length(b))


def track_distance(a, b):
    clips = set(a["tracks"]) | set(b["tracks"])
    return sum(abs(a["tracks"].get(c, 0.0) - b["tracks"].get(c, 0.0)) for c in clips)


def axis_of(script_lines):
    """The unit vector (east, south) of the first movement key set of the script, with its key letters."""
    directions = {"W": (-1, -1), "S": (1, 1), "A": (-1, 1), "D": (1, -1)}
    for line in script_lines[1:]:
        letters = [k for k in line.get("keys", "") if k in directions]
        if letters:
            x = sum(directions[k][0] for k in letters)
            y = sum(directions[k][1] for k in letters)
            length = math.hypot(x, y)
            return (x / length, y / length)
    return None


def axis_speeds(records, axis):
    out, previous = [], None
    for r in records:
        if previous is not None and axis:
            out.append(((r["x"] - previous["x"]) * axis[0] + (r["y"] - previous["y"]) * axis[1]) * logs.UPDATES_PER_SECOND)
        else:
            out.append(0.0)
        previous = r
    return out


def reversal_metrics(records, script_lines):
    """For scenarios that reverse along one axis: the time from +90 percent to -90 percent of the steady speed (mean over the reversals),
    the lowest |speed| between, the overshoot beyond the steady speed after it, and the steady speed."""
    axis = axis_of(script_lines)
    flips = [l["u"] for l in script_lines[1:] if "keys" in l and l["keys"]][1:]
    if not axis or len(flips) < 1:
        return {}
    speeds = axis_speeds(records, axis)
    steady = max(speeds[: flips[0]], default=0.0)
    if steady <= STOP_SPEED:
        return {}
    times, minima, overs = [], [], []
    for index, flip in enumerate(flips):
        end = flips[index + 1] if index + 1 < len(flips) else len(speeds)
        old = 1.0 if index % 2 == 0 else -1.0                     # the first segment goes along the axis, the next against it...
        before = [s * old for s in speeds[:flip]]                 # speeds measured along the old direction
        after = [s * -old for s in speeds[flip:end]]              # along the new direction
        t_start = max((i for i, s in enumerate(before) if s >= STEADY_SHARE * steady), default=None)
        t_end = next((i for i, s in enumerate(after) if s >= STEADY_SHARE * steady), None)
        if t_start is None or t_end is None:
            continue
        times.append((len(before) - t_start) + t_end)
        window = before[t_start:] + after[: t_end + 1]
        minima.append(min(abs(s) for s in window))
        overs.append(max(after, default=steady) / steady - 1.0)
    if not times:
        return {}
    mean = lambda v: sum(v) / len(v)
    return {"reversal_time": mean(times), "reversal_min_speed": mean(minima), "reversal_overshoot": mean(overs), "steady_speed": steady}


def stop_metrics(records, script_lines):
    """Distance covered and updates taken from the last key release to standing still."""
    releases = [l["u"] for l in script_lines[1:] if "keys" in l and not l["keys"]]
    if not releases:
        return {}
    release = releases[-1]
    if release >= len(records):
        return {}
    at = records[release]
    for i in range(release, len(records)):
        if all(r["speed"] < STOP_SPEED for r in records[i:i + STANDING_UPDATES]) and i + STANDING_UPDATES <= len(records):
            return {"stop_distance": math.hypot(records[i]["x"] - at["x"], records[i]["y"] - at["y"]), "stop_updates": float(i - release)}
    return {"stop_distance": None, "stop_updates": None}


def start_metrics(records, script_lines):
    """Displacement in the first START_WINDOW updates after the first key change from rest."""
    first = next((l["u"] for l in script_lines[1:] if l.get("keys")), None)
    if first is None or first + START_WINDOW >= len(records):
        return {}
    a, b = records[first - 1] if first > 0 else records[first], records[first + START_WINDOW]
    return {"start_disp20": math.hypot(b["x"] - a["x"], b["y"] - a["y"])}


def node_changes(records):
    """(update, live base-layer nodes) at each update where the set of live nodes changed (a fading node is live until it is gone)."""
    out = []
    for r in records:
        live = "+".join(sorted(r["nodes"]))
        if not out or out[-1][1] != live:
            out.append((r["su"], live))
    return out


def turn_node_updates(records):
    return float(sum(1 for r in records if r["turn_nodes"]))


HOLD_SKIP = 40        # updates of a steady hold left out at its start


def hold_metrics(records, script_lines):
    """Mean speed over a steady hold of one key set (from HOLD_SKIP updates after it began to its release): the number the aim grid is about."""
    key_lines = [l for l in script_lines[1:] if "keys" in l]
    if len(key_lines) < 2 or not key_lines[0]["keys"]:
        return {}
    start, end = key_lines[0]["u"] + HOLD_SKIP, key_lines[1]["u"]
    window = [r for r in records if start <= r["su"] < end]
    if len(window) < 10:
        return {}
    return {"hold_speed": sum(r["speed"] for r in window) / len(window)}


def measure(records, script_lines):
    """Metrics of one run on its own."""
    out = {}
    if len([l for l in script_lines[1:] if l.get("keys")]) == 1:
        out.update(hold_metrics(records, script_lines))
    out.update(reversal_metrics(records, script_lines))
    out.update(stop_metrics(records, script_lines))
    out.update(start_metrics(records, script_lines))
    out["turn_node_updates"] = turn_node_updates(records)
    return out


def sequence_metrics(mine, ref):
    """The sequence of base-layer nodes of the two runs: whether the names agree in order, and how far apart their switches are."""
    a, b = node_changes(mine), node_changes(ref)
    names_a, names_b = [n for _, n in a], [n for _, n in b]
    out = {"node_sequence_diff": 0.0 if names_a == names_b else float(abs(len(names_a) - len(names_b)) or 1)}
    if names_a == names_b and a:
        out["node_switch_err"] = float(max(abs(x[0] - y[0]) for x, y in zip(a, b)))
    return out
