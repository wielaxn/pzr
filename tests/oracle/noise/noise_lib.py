"""Readers shared by the noise reports and the golden summary: one pass over a mod_output.jsonl of a client run (tools/oracle/client_motion.py) of the
scripts in this folder. Standard library only."""
import collections
import json
import math
import statistics as st

IDLE = "ZombieIdleState"
NEAR_PLAYER = 3.0        # a sound this close to the player's position is the player's own
HEARING_MULTIPLIER = {1: 3.0, 2: 1.0, 3: 0.45}


def read(path):
    """Yield every JSON line of the file (rows are large: do not keep them all)."""
    with open(path) as f:
        for line in f:
            if line.strip():
                yield json.loads(line)


def steps(path):
    """Footstep sounds per gait tag: {gait: {reps, secs, tiles, pairs: Counter((radius, volume)), far: int, gaps: [s]}}; gait is the tag without its repetition."""
    ticks, snds = collections.defaultdict(list), collections.defaultdict(list)
    for r in read(path):
        if r.get("kind") == "row" and r["tag"].startswith("steps_"):
            ticks[r["tag"]].append({"n": r["n"], "ms": r["ms"], "st": r["p"]["st"], "x": r["p"]["x"], "y": r["p"]["y"]})
        elif r.get("kind") == "snd" and (r.get("tag") or "").startswith("steps_"):
            snds[r["tag"]].append(r)
    out = collections.defaultdict(lambda: {"reps": 0, "secs": 0.0, "tiles": 0.0, "pairs": collections.Counter(), "far": 0, "gaps": []})
    for tag, rs in ticks.items():
        g = out[tag.rsplit("_", 1)[0]]
        g["reps"] += 1
        moving = [r for r in rs if r["st"] == "PlayerMovementState"]
        if len(moving) > 1:
            g["secs"] += (moving[-1]["ms"] - moving[0]["ms"]) / 1000.0
            g["tiles"] += math.hypot(moving[-1]["x"] - moving[0]["x"], moving[-1]["y"] - moving[0]["y"])
        last = None
        for s in snds.get(tag, []):
            here = min(rs, key=lambda r: abs(r["n"] - s["n"]))
            if math.hypot(s["a"][0] - here["x"], s["a"][1] - here["y"]) <= NEAR_PLAYER:
                g["pairs"][(s["a"][3], s["a"][4])] += 1
                if last is not None:
                    g["gaps"].append((s["ms"] - last) / 1000.0)
                last = s["ms"]
            else:
                g["far"] += 1
    return out


def attract(path):
    """The 'att' events (attract.lua, attract_rooms.lua) with the distance the sound manager uses: from the sound's whole-number position to the zombie's exact one."""
    rows = [r for r in read(path) if r.get("ev") == "att"]
    for r in rows:
        r["d"] = math.hypot(r["zx"] - r["sx"], r["zy"] - r["sy"])
    return rows


def space_class(r):
    """Where the zombie stands relative to the sound: both in the open, same room, another room of one building, another building, inside/outside, or another level."""
    zw, sw = r["zw"], r["sw"]
    if r["zz"] != r["sz"]:
        return "other level"
    if not zw.get("room") and not sw.get("room"):
        return "both outside"
    if zw.get("room") and sw.get("room"):
        if zw.get("rid") == sw.get("rid"):
            return "same room"
        return "other room, same building" if (zw.get("bx"), zw.get("by")) == (sw.get("bx"), sw.get("by")) else "other building"
    return "sound inside, zombie outside" if sw.get("room") else "sound outside, zombie inside"


def space_name(r):
    """The input of the distance factor for a row: 'same' (both outdoors or one room), 'other room' (two rooms) or 'inside outside' (exactly one in a room)."""
    zw, sw = r["zw"], r["sw"]
    if bool(zw.get("room")) != bool(sw.get("room")):
        return "inside outside"
    if zw.get("room") and zw.get("rid") != sw.get("rid"):
        return "other room"
    return "same"


def reaction(path):
    """Per trial tag: the sound event and, per zombie, its distance from the sound when it was made, when it left the idle state, and how far it ended."""
    sounds, trials = {}, collections.defaultdict(list)
    for r in read(path):
        if r.get("kind") == "ev" and r.get("ev") == "sound":
            sounds[r["tag"]] = r
        elif r.get("kind") == "row" and r.get("z"):
            trials[r["tag"]].append({"n": r["n"], "z": r["z"]})
    out = {}
    for tag, rs in trials.items():
        ev = sounds.get(tag)
        if not ev:
            continue
        t_sound = next((r["n"] for r in rs if r["n"] >= ev["n"]), rs[0]["n"])
        sx, sy = ev["sx"], ev["sy"]
        ids = {}
        for r in rs:
            for z in r["z"]:
                ids.setdefault(z["id"], []).append((r["n"], z))
        zs = []
        for zid, seq in ids.items():
            after = [(n, z) for n, z in seq if n >= t_sound]
            if not after:
                continue
            z0 = after[0][1]
            left = next(((n - t_sound) / 60.0 for n, z in after if z["st"] != IDLE), None)
            walk = next(((n - t_sound) / 60.0 for n, z in after if z["st"] == "WalkTowardState"), None)
            turn = [(n - t_sound) / 60.0 for n, z in after if z["st"] == "ZombieTurnAlerted"]
            arrive = None
            walking = False
            for n, z in after:
                if z["st"] in ("WalkTowardState", "PathFindState"):
                    walking = True
                elif walking and z["st"] == IDLE:
                    arrive = {"t": (n - t_sound) / 60.0, "x": z["x"], "y": z["y"]}
                    break
            zs.append({"arrive": arrive, "pathfind": any(z["st"] == "PathFindState" for n, z in after), "d0": math.hypot(z0["x"] - sx, z0["y"] - sy), "x0": z0["x"], "y0": z0["y"], "left": left, "walk": walk, "turn": (min(turn), max(turn)) if turn else None,
                       "d1": math.hypot(after[-1][1]["x"] - sx, after[-1][1]["y"] - sy)})
        out[tag] = {"event": ev, "zombies": zs}
    return out


def median(values):
    return st.median(values) if values else None


def actions(path):
    """Per tag of actions.lua: the sounds announced (radius, volume, source kind, distance to the player at that moment) and the script's own event lines."""
    pos, snds, events = {}, collections.defaultdict(list), collections.defaultdict(list)
    for r in read(path):
        kind = r.get("kind")
        if kind == "row":
            pos[r["n"]] = (r["p"]["x"], r["p"]["y"], r["p"]["z"])
        elif kind == "snd" and r.get("tag"):
            snds[r["tag"]].append(r)
        elif kind == "ev" and r.get("ev") in ("act", "equipped", "gun", "gun_after", "found", "door", "window", "thump_door", "thump_state", "busy_end"):
            events[r.get("tag", r["ev"])].append({k: v for k, v in r.items() if k not in ("kind", "ms")})
    out = {}
    for tag, ss in snds.items():
        rows = []
        for s in ss:
            p = pos.get(s["n"]) or pos.get(s["n"] - 1) or (None, None, None)
            d = None if p[0] is None else round(math.hypot(s["a"][0] - p[0], s["a"][1] - p[1]), 2)
            rows.append({"n": s["n"], "radius": s["a"][3], "volume": s["a"][4], "z": s["a"][2], "src": s.get("src"), "dist_to_player": d})
        out[tag] = rows
    out["events"] = dict(events)
    return out
