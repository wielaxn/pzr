#!/usr/bin/env python3
"""Writes tests/sim/cases/motion/*.jsonl: the case list (inputs, tag, tolerance) for the gait and aim rules. Expected values are not stored here: the
checker compares the model with the golden summary. Usage: make_cases.py"""
import json
from pathlib import Path
out = Path(__file__).resolve().parents[2] / "sim" / "cases" / "motion"
out.mkdir(parents=True, exist_ok=True)
DIRS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
SKIP = {("run", "E"), ("sprint", "E"), ("run", "W"), ("sprint", "W")}      # arms with an object in the way in the clean run: no steady stretch, not cases
gait = []
for g in ("walk", "run", "sprint"):
    for d in DIRS:
        if (g, d) in SKIP:
            continue
        gait.append({"format": "pzr-motion-case/1", "id": f"motion.gait.{g}.{d}", "rule": "G1-G3", "tier": "exact", "model": "gait", "golden": "gait",
                     "tag": f"rose_{g}_{d}", "rtol": 0.02, "variables": "read", "input": {"gait": g, "dir": d, "walk_var": 0.8, "run_var": 0.65}})
(out / "gait.jsonl").write_text("".join(json.dumps(c) + "\n" for c in gait))
aim = []
for fname in ("right", "up"):
    for run in ("walk", "run"):
        for mv in ("forward", "back", "left", "rightward"):
            aim.append({"format": "pzr-motion-case/1", "id": f"motion.aim.{fname}.{run}.{mv}", "rule": "A1", "tier": "exact", "model": "aim", "golden": "gait",
                        "tag": f"aim_{fname}_{run}_{mv}", "rtol": 0.004, "input": {"facing": fname, "move": mv, "gait": run}})
(out / "aim.jsonl").write_text("".join(json.dumps(c) + "\n" for c in aim))
print(len(gait), len(aim))

# speed against the variables (vars.lua): the variable values are what the run read at that stretch (summary.json vars), the gait is the animation the game played
VARS = [
    ("base", "walk", 0.8), ("base", "run", 0.65), ("base", "sprint", 0.65),
    ("end0.60", "walk", 0.65), ("end0.60", "run", 0.5), ("end0.60", "sprint", 0.5), ("end0.40", "walk", 0.5), ("end0.40", "run", 0.35),
    ("end0.20", "walk", 0.35), ("end0.05", "walk", 0.2),
    ("sprintskill5", "run", 0.9), ("sprintskill5", "sprint", 0.9), ("sprintskill10", "run", 1.0), ("sprintskill10", "sprint", 1.0),
    ("noshoes", "walk", 0.629), ("noshoes", "run", 0.5015), ("noshoes", "sprint", 0.5015),
    ("load1.10", "walk", 0.511063), ("load1.10", "run", 0.383563), ("load1.30", "walk", 0.393125), ("load1.30", "run", 0.265625),
    ("load1.55", "walk", 0.15725), ("load1.55", "run", 0.02975), ("load1.80", "walk", 0.039312),
]
cases = []
for label, g, v in VARS:
    inp = {"gait": g, "dir": "N", "walk_var": v if g == "walk" else 0.8, "run_var": v if g != "walk" else 0.65}
    cases.append({"format": "pzr-motion-case/1", "id": f"motion.vars.{label}.{g}", "rule": "G2", "tier": "exact", "model": "gait", "golden": "vars",
                  "tag": f"var_{label}_{g}", "rtol": 0.03, "input": inp})
(out / "vars.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cases))
# the gait a moodle allows: endurance statistic or load against the gait key pressed -> the animation played (movement = walking)
LIMITS = [("end0.60", "sprint", 0.6, 0.0, "sprint"), ("end0.40", "sprint", 0.4, 0.0, "run"), ("end0.40", "run", 0.4, 0.0, "run"), ("end0.20", "run", 0.2, 0.0, "movement"),
          ("end0.20", "sprint", 0.2, 0.0, "movement"), ("end0.05", "run", 0.05, 0.0, "movement"), ("load1.10", "sprint", 1.0, 1.1, "run"), ("load1.30", "sprint", 1.0, 1.3, "run"),
          ("load1.55", "sprint", 1.0, 1.55, "run"), ("load1.55", "run", 1.0, 1.55, "run"), ("base", "sprint", 1.0, 0.0, "sprint")]
lim = []
for label, key, endurance, load, anim in LIMITS:
    lim.append({"format": "pzr-motion-case/1", "id": f"motion.limit.{label}.{key}", "rule": "G9", "tier": "exact", "model": "allowed_animation", "golden": "vars",
                "tag": f"var_{label}_{key}", "input": {"key": key, "endurance": endurance, "load_ratio": load}, "anim": anim})
(out / "limits.jsonl").write_text("".join(json.dumps(c) + "\n" for c in lim))
print(len(cases), len(lim))

# turn time (turn.lua): the mode is in the tag; the angle is what the oracle measured for the turn (a standing character starts from its resting facing)
TURNS = ["turn_stand_E_S", "turn_stand_E_SW", "turn_stand_E_W", "turn_stand_N_NE", "turn_stand_N_E", "turn_stand_N_SE", "turn_stand_N_S", "turn_stand_NE_SW",
         "turn_stand_SE_NW", "turn_walk_E_SE", "turn_walk_E_S", "turn_walk_E_SW", "turn_walk_E_W", "turn_walk_N_NE", "turn_walk_N_E", "turn_walk_N_SE",
         "turn_walk_N_S", "turn_walk_NE_SW", "turn_walk_SE_NW", "turn_run_E_W", "turn_run_N_S", "turn_run_E_S"]
turn_cases = [{"format": "pzr-motion-case/1", "id": "motion." + t.replace("turn_", "turn."), "rule": "T1", "tier": "exact", "model": "turn_time", "golden": "gait",
               "tag": t, "rtol": 0.25, "atol": 0.07, "angle": "read", "input": {"mode": t.split("_")[1]}} for t in TURNS]
(out / "turn.jsonl").write_text("".join(json.dumps(c) + "\n" for c in turn_cases))
print(len(turn_cases))


# sight (senses3.lua in the fresh client of the memory run): the share of zombies that notice the standing player by facing offset; the golden is the pooled cells
SIGHT = [("front", [0], [3, 6, 10], 20), ("side", [70, 90, 110], [6], 20), ("rear", [120], [3, 6, 10], 20)]
sight_cases = [{"format": "pzr-motion-case/1", "id": f"motion.sight.stand.{name}", "rule": "S1", "tier": "statistical", "model": "sight_share", "golden": "sight",
                "sight": 2, "stance": "stand", "offsets": offs, "distances": ds, "min_zombies": mn, "input": {"sight": 2, "stance": "stand", "offset": max(offs), "distance": max(ds)}}
               for name, offs, ds, mn in SIGHT]
(out / "sight.jsonl").write_text("".join(json.dumps(c) + "\n" for c in sight_cases))
print(len(sight_cases))


# terrain (terrain2.lua): where a walking player stops, how long the hops, climbs and the fall last, the speed on stairs. Expected values are in the model only.
STOPS = [("wall_east", "x", 10725), ("wall_west", "x", 10725), ("wall_north", "y", 10268), ("wall_south", "y", 10275), ("furniture_north", "y", 10271),
         ("furniture_north2", "y", 10270), ("tall_fence_east", "x", 10728)]
terrain = [{"format": "pzr-motion-case/1", "id": f"motion.stop.{n}", "rule": "O1", "tier": "exact", "model": "stop_distance", "golden": "terrain", "tag": f"{n}_walk",
            "axis": ax, "edge": edge, "atol": 0.02, "input": {"axis": ax}} for n, ax, edge in STOPS]
CLIMBS = [("fence_in_run_10275", "ClimbOverFenceState", "fence_run"), ("fence_in_run_10276", "ClimbOverFenceState", "fence_run"),
          ("fence_out_run_10275", "ClimbOverFenceState", "fence_run"), ("fence_out_run_10276", "ClimbOverFenceState", "fence_run"),
          ("fence_in_sprint_10275", "ClimbOverFenceState", "fence_sprint"), ("fence_in_sprint_10276", "ClimbOverFenceState", "fence_sprint"),
          ("fence_in_walk_hold_e_10275", "ClimbOverFenceState", "fence_walk_e"), ("fence_in_walk_hold_e_10276", "ClimbOverFenceState", "fence_walk_e"),
          ("window_10266_open_walk_hold_e", "ClimbThroughWindowState", "window_in"), ("window_10272_open_walk_hold_e", "ClimbThroughWindowState", "window_in"),
          ("window_10266_open_out_run_hold_e", "ClimbThroughWindowState", "window_out_run"), ("window_10272_open_out_walk_hold_e", "OpenWindowState", "open_window"),
          ("window_10266_closed_walk_hold_e", "OpenWindowState", "open_window"), ("wall_east_sprint", "CollideWithWallState", "wall_fall"),
          ("wall_north_sprint", "CollideWithWallState", "wall_fall")]
for tag, state, kind in CLIMBS:
    terrain.append({"format": "pzr-motion-case/1", "id": f"motion.state.{tag}", "rule": "O1-O3", "tier": "exact", "model": "climb_updates", "golden": "terrain", "tag": tag,
                    "state": state, "atol": 3.0 if kind == "open_window" else 1.5, "input": {"kind": kind}})
for tag, gait in [("stairs_up_walk_1", "walk"), ("stairs_down_walk_1", "walk"), ("stairs_up_run_1", "run"), ("stairs_down_run_1", "run"), ("stairs_down_sprint_1", "sprint_down"),
                  ("stairs_up_sneak_1", "sneak"), ("stairs_down_sneak_1", "sneak")]:
    terrain.append({"format": "pzr-motion-case/1", "id": f"motion.stairs.{tag}", "rule": "O3", "tier": "exact", "model": "stairs_speed", "golden": "terrain", "tag": tag,
                    "rtol": 0.03, "input": {"gait": gait}})
(out / "terrain.jsonl").write_text("".join(json.dumps(c) + "\n" for c in terrain))
print(len(terrain))


# sight options and stances (clean-sight-injury, golden sight2): [name, sight, stance, offsets, distances]
SIGHT2 = [("poor_near", 3, "stand", [0, 60], [3, 6]), ("poor_far", 3, "stand", [0, 60], [10, 15]), ("eagle_10", 1, "stand", [0, 60], [10]), ("eagle_15", 1, "stand", [0, 60], [15]),
          ("eagle_22_30", 1, "stand", [0, 60], [22, 30]), ("sneak_near", 2, "sneak", [0], [3, 6, 10]), ("walk_near", 2, "walk", [0], [6, 10]),
          ("walk_behind", 2, "walk", [120], [6, 10]), ("sneak_behind", 2, "sneak", [120], [3, 6, 10])]
sight2 = [{"format": "pzr-motion-case/1", "id": f"motion.sight.{n}", "rule": "S8", "tier": "statistical", "model": "sight_share", "golden": "sight2", "sight": sg, "stance": st,
           "offsets": offs, "distances": ds, "min_zombies": 20 if len(offs) * len(ds) > 1 else 10,
           "input": {"sight": sg, "stance": st, "offset": max(offs), "distance": max(ds)}} for n, sg, st, offs, ds in SIGHT2]
(out / "sight2.jsonl").write_text("".join(json.dumps(c) + "\n" for c in sight2))
print(len(sight2))


# injured speeds (terrain2.lua bush section): the model reads the leg-injury variable the oracle reported at that stretch
inj = []
for tag in ("free_walk", "free_run", "hurt1_walk", "hurt1_run", "hurt2_walk", "hurt2_run", "hurt4_walk", "hurt4_run", "hurt6_walk", "hurt6_run", "hurt8_walk", "hurt8_run",
            "later_walk", "later_run"):
    gait = tag.split("_")[1]
    inj.append({"format": "pzr-motion-case/1", "id": f"motion.injury.{tag}", "rule": "I2", "tier": "exact", "model": "injured_speed", "golden": "injury", "tag": tag, "rtol": 0.02,
                "injury": "read", "input": {"gait": gait, "injury": 0.0}})
(out / "injury.jsonl").write_text("".join(json.dumps(c) + "\n" for c in inj))
print(len(inj))
