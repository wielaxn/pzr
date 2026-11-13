"""Turns the stock replay mod's output lines (kind pmh / pm / pme) into position-log files of the same family as `pz-client pzr --position-log`
(`pzr-position-log/1`: a header line, one `update` line per update, an `end` line), one file per scenario run.

The shared fields (n, su, keys, pos, facing, body, speed, gait, sneak, anim) have the meaning of our log. The stock adds what only it can
read, under `anim`: layer nodes, tracks (layer, index, clip, time, weight), variables, root motion. Python 3.11+, standard library only."""
import json
import math
import re
from pathlib import Path

UPDATES_PER_SECOND = 60.0
CLEAN_TF = 0.03          # a step whose time multiplier is further than this from 0.5 (60 updates a second) is a hitch of the real frame time
FORMAT = "pzr-position-log/1"


def read_mod_rows(path):
    rows = []
    for text in Path(path).read_text(errors="replace").splitlines():
        try:
            rows.append(json.loads(text))
        except json.JSONDecodeError:
            continue
    return rows


def parse_debug(text):
    """The animator's debug text -> (layers, variables). layers: [{"state", "nodes": [names], "tracks": [[clip, weight]]}] in the order of the
    text (layer 0, then the sub layers); variables: {lower-case name: text}."""
    layers, variables, current, in_vars = [], {}, None, False
    for raw in (text or "").splitlines():
        line = raw.rstrip()
        stripped = line.strip()
        if stripped == "Variables:":
            in_vars = True
            continue
        if in_vars:
            if " : " in stripped and raw.startswith("  "):
                name, value = stripped.split(" : ", 1)
                variables[name.strip()] = value.strip()
            continue
        if stripped.startswith("State:"):
            current = {"state": stripped[6:].strip(), "nodes": [], "tracks": []}
            layers.append(current)
        elif current is not None and stripped.startswith("Node:"):
            current["nodes"].append(stripped[5:].strip())
        elif current is not None and stripped.startswith("Anim:") and "Weight:" in stripped:
            clip, weight = stripped[5:].rsplit("Weight:", 1)
            current["tracks"].append([clip.strip(), float(weight)])
    return layers, variables


# The animation variables kept in the log (the animator lists about 150; these are the ones movement reads or that name a turn).
KEPT_VARIABLES = ("ismoving", "isrunning", "issprinting", "sneaking", "isturning", "isturning90", "isturningaround", "aim", "walkspeed",
                  "runspeed", "sprintspeed", "walkinjury", "momentumscalar", "targettwist", "animangle", "anglestepdelta", "angletwistdelta",
                  "angle", "beenmovingfor", "beensprintingfor", "pressedmovement", "pressedrunbutton", "deltax", "deltay", "turndelta",
                  "isstrafing", "bfalling", "intrees", "nearwallcrouching", "slowingmovement")


def truthy(variables, name):
    return variables.get(name, "false").lower() == "true"


def gait_of_variables(variables):
    if truthy(variables, "issprinting"):
        return "sprint"
    if truthy(variables, "isrunning"):
        return "run"
    if truthy(variables, "ismoving"):
        return "walk"
    return None


def update_line(row, previous, keys):
    flags = row.get("fl") or {}
    layers, debug_vars = parse_debug(row.get("dbg"))
    speed = None
    if previous is not None:
        speed = round(math.hypot(row["x"] - previous["x"], row["y"] - previous["y"]) * UPDATES_PER_SECOND, 4)
    fx, fy = row.get("fx"), row.get("fy")
    facing = math.atan2(fy, fx) if fx is not None and fy is not None else None
    tracks = [{"layer": t[0], "index": t[1], "clip": t[2], "time": t[3], "weight": t[4]} for t in row.get("tr", [])]
    dm = row.get("dm")
    return {
        "kind": "update", "side": "stock", "n": row["n"], "su": row["su"], "ms": row["ms"], "keys": keys,
        "gait": gait_of_variables(debug_vars), "sneak": bool(flags.get("isSneaking")), "pos": [row["x"], row["y"], row["z"]],
        "facing": facing, "body": math.radians(row["aa"]) if row.get("aa") is not None else None, "speed": speed,
        "hit": {"by": "collided"} if flags.get("isCollided") else None,
        "anim": {"state": row.get("act"), "node": row.get("an"), "layers": layers, "tracks": tracks, "debug_vars": {k: v for k, v in debug_vars.items() if k in KEPT_VARIABLES},
                 "root_motion": dm, "vars": {**(row.get("vs") or {}), **(row.get("vf") or {})}, "anim_angle": row.get("aa"),
                 "turn_delta": row.get("td"), "step_delta": row.get("asd"), "twist": row.get("tw"), "flags": flags,
                 "movement_state": row.get("st"), "frame_multiplier": row.get("tf")},
        **({"cam": row["cam"]} if row.get("cam") else {}),
    }


def split_scenarios(rows):
    """{scenario name: (header row, [pm rows])} in the order the stock ran them (a repeated name keeps its runs apart as name@2...)."""
    out, current, counts = {}, None, {}
    for row in rows:
        if row.get("kind") == "pme" and current is not None:
            current[0]["hitches"] = row.get("hitches")
        kind = row.get("kind")
        if kind == "pmh":
            name = row["scn"]
            counts[name] = counts.get(name, 0) + 1
            key = name if counts[name] == 1 else f"{name}@{counts[name]}"
            current = out[key] = (row, [])
        elif kind == "pm" and current is not None:
            current[1].append(row)
    return out


def write_logs(rows, scripts, out_dir, run_id):
    """Writes <out_dir>/<scenario>.jsonl for each scenario the rows hold. scripts: {name: JSONL lines of the script}."""
    from scripts import keys_at          # same folder
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    written = []
    for key, (head, pm) in split_scenarios(rows).items():
        name = key.split("@")[0]
        if name not in scripts:
            continue
        script = scripts[name]
        lines = [{"kind": "header", "format": FORMAT, "side": "stock", "scenario": key, "run": run_id, "updates_per_second": UPDATES_PER_SECOND,
                  "start_place": script[0]["start"], "settle": script[0]["settle"], "updates": script[0]["updates"], "zoom": head.get("zoom"),
                  "actor": "player", "pointer": head.get("pointer"), "player_screen": head.get("screen")}]
        previous = {"x": head.get("x0", pm[0]["x"]), "y": head.get("y0", pm[0]["y"])} if pm else None
        for row in pm:
            lines.append(update_line(row, previous, keys_at(script, row["su"])))
            previous = row
        hitches = head.get("hitches")
        if hitches is None:             # an older capture: count the steps that were not a 60th of a second
            hitches = sum(1 for r in pm if r.get("tf") is not None and abs(r["tf"] - 0.5) > CLEAN_TF)
        lines.append({"kind": "end", "updates": len(pm), "complete": len(pm) == script[0]["updates"], "hitches": hitches})
        path = out_dir / f"{key}.jsonl"
        path.write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines))
        written.append(path)
    return written
