#!/usr/bin/env python3
"""Writes the scenes `ca_*` of the cut-away audit of 2026-11-11 (spec/render/cutout-audit.md part K) into this directory.

    python3 tools/oracle/screen_scenes/make_cutaway_levels_scenes.py

They are measurement scenes for the stock client (tools/oracle/screens.py, with --dwell) and for our offscreen renderer; the same file drives both.
Groups: ca_we*, ca_ww*, ca_ws* (outside the east, west and south windows of house_a at one to nine squares, facing each way: the look-in, cutaway.md C8),
ca_wi_* (inside next to a window), ca_door_* (the glass doorway open and shut), ca_back_* (the wooden back door open and shut: no look-in),
ca_up1_* (on the roof of house_a, level 1), ca_far_* (far from a house, zoom 2.5), ca_m1_*, ca_m2_*, ca_m5_* (buildings of two and three storeys, levels
0 to 3), ca_b1_*, ca_m5_zm1 (basements, level -1), ca_L_* (the same places with the lighting on).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
LOWEST_LEVEL, HIGHEST_LEVEL = -1, 3
STANDARD_RADIUS = 14
LIT_NAMES = ["ca_we1_W", "ca_ws3_N", "ca_wi_e_E", "ca_door_open_W", "ca_up1_S", "ca_m1_z1"]

cases = []  # (name, x, y, z, facing, text, extra)


def add(name, x, y, z, facing, text, **extra):
    cases.append((name, x, y, z, facing, text, extra))


def door_act(x, y, state):
    return [{"kind": "door", "x": x, "y": y, "z": 0, "arg": state}]


def windows_of_house_a():
    """House_a at (10692, 9378, 8 by 9): the east window piece at (10700, 9385), the south window (10693, 9387), the west window (10692, 9384)."""
    add("ca_we1_W", 10700, 9385, 0, "W", "outside the east window, adjacent, facing it")
    add("ca_we2_W", 10701, 9385, 0, "W", "2 squares east of the window square")
    add("ca_we3_W", 10703, 9385, 0, "W", "4 squares from the window")
    add("ca_we8_W", 10708, 9385, 0, "W", "9 squares from the window")
    for facing in ("NW", "SW", "N", "S", "E"):
        add(f"ca_we1_{facing}", 10700, 9385, 0, facing, f"outside the east window, adjacent, facing {facing}")
    add("ca_ww1_E", 10691, 9384, 0, "E", "outside the west window, adjacent, facing it")
    add("ca_ww3_E", 10689, 9384, 0, "E", "3 squares west of the west window")
    add("ca_ww8_E", 10684, 9384, 0, "E", "8 squares west of the west window")
    add("ca_ws1_N", 10693, 9387, 0, "N", "outside the south window, adjacent, facing it")
    add("ca_ws3_N", 10693, 9390, 0, "N", "3 squares south of the south window")
    add("ca_wi_e_E", 10699, 9385, 0, "E", "inside next to the east window, facing it")
    add("ca_wi_e_S", 10699, 9385, 0, "S", "inside next to the east window, facing south")
    add("ca_wi_w_W", 10692, 9384, 0, "W", "inside next to the west window, facing it")


def doors_of_house_a():
    """The east doorway (10700, 9383) with its glass door open and shut, and the wooden back door (10694, 9378) in the north wall."""
    for state in ("open", "closed"):
        for facing in ("W", "NW"):
            add(f"ca_door_{state}_{facing}", 10700, 9383, 0, facing, f"east doorway of house_a, door {state}, facing {facing}",
                acts=door_act(10700, 9383, state))
    for state in ("open", "closed"):
        add(f"ca_back_{state}_S", 10694, 9377, 0, "S",
            f"Outside the wooden back door of house_a (north wall, 10694, 9378), door {state}, facing it",
            acts=door_act(10694, 9378, state), levels=(0, 2))


def above_and_far_away():
    add("ca_up1_S", 10695, 9382, 1, "S", "level 1, over the middle of house_a")
    add("ca_up1_edgeE", 10700, 9380, 1, "S", "level 1, on the east edge square of the roof of house_a")
    add("ca_up1_N2", 10696, 9378, 1, "S", "level 1, on the north edge square of the roof of house_a")
    add("ca_up1_W", 10691, 9384, 1, "S", "level 1, on the west porch roof square of house_a")
    far = {"zoom": 2.5}
    add("ca_far_nw12_z0", 10683, 9370, 0, "S", "12 squares north-west of house_a, level 0, zoom 2.5", vis=(22, 0, 2), **far)
    add("ca_far_nw20_z0", 10675, 9362, 0, "S", "20 squares north-west of house_a, level 0, zoom 2.5", vis=(26, 0, 2), **far)
    add("ca_far_se12_z0", 10712, 9392, 0, "N", "12 squares south-east of house_a, level 0, zoom 2.5", vis=(22, 0, 2), **far)
    add("ca_far_ne12_z0", 10710, 9368, 0, "S", "north-east of house_a, level 0, zoom 2.5", vis=(22, 0, 2), **far)
    add("ca_far_off_z1", 10635, 9384, 1, "S",
        "level 1, the east end of the office roof patio, buildings 12 to 20 squares east, zoom 2.5", vis=(24, 0, 2), **far)
    add("ca_far_off_z0", 10635, 9384, 0, "S", "level 0 under the same place, zoom 2.5", vis=(24, 0, 2), **far)


def tall_buildings():
    """The 3-storey warehouse (10609, 9305, 20 by 20: levels 0 to 2, a roof structure at level 3), the 2-storey saloon (10616, 9213, 12 by 22) and the
    2-storey house with a basement (10739, 9449, 8 by 16)."""
    add("ca_m1_z0", 10614, 9307, 0, "S", "3-storey building (10609, 9305, 20 by 20), ground floor")
    add("ca_m1_z1", 10614, 9307, 1, "S", "same building, level 1")
    add("ca_m1_z2", 10614, 9307, 2, "S", "same building, level 2")
    add("ca_m1_z3", 10614, 9307, 3, "S", "same building, one level above its top floor (roof level)")
    add("ca_m1_out_se", 10632, 9327, 0, "NW", "outside the 3-storey building, south-east of it at 6 squares, facing it")
    add("ca_m1_out_nw", 10604, 9300, 0, "SE", "outside the 3-storey building, north-west of it, facing it")
    add("ca_m1_big_in", 10620, 9314, 0, "S", "inside the big hall of the 3-storey building, ground floor")
    add("ca_m2_z0", 10618, 9215, 0, "S", "2-storey building (10616, 9213, 12 by 22), ground floor")
    add("ca_m2_z1", 10618, 9215, 1, "S", "same, level 1")
    add("ca_m2_z2", 10618, 9215, 2, "S", "same, one level above its top floor")
    add("ca_m2_out_se", 10634, 9236, 0, "NW", "outside the 2-storey building, south-east of it, facing it")
    add("ca_m2_stairs_z0", 10619, 9220, 0, "E", "on a stair square (z 0) of the 2-storey building")
    add("ca_m5_z0", 10742, 9460, 0, "S", "ground floor of the 2-storey house at (10739, 9449)")
    add("ca_m5_z1", 10742, 9453, 1, "S", "level 1 of the same")
    add("ca_m5_out", 10752, 9468, 0, "NW", "outside the same house, south-east, facing it")


def basements():
    add("ca_b1_zm1", 10697, 9381, -1, "S", "basement under house_a, level -1")
    add("ca_b1_z0", 10697, 9381, 0, "S", "house_a ground floor above its basement")
    add("ca_b1_z1", 10697, 9381, 1, "S", "above house_a at level 1 (roof)")
    add("ca_m5_zm1", 10742, 9460, -1, "S", "basement of the 2-storey house at (10739, 9449)")


def scene_of(name, x, y, z, facing, text, extra):
    lowest = extra.get("levels", (max(z - 1, LOWEST_LEVEL), min(z + 2, HIGHEST_LEVEL)))
    radius, zmin, zmax = extra.get("vis", (STANDARD_RADIUS, lowest[0], lowest[1]))
    phase = {"name": "stand"}
    if "acts" in extra:
        phase["acts"] = extra["acts"]
    return {
        "x": x, "y": y, "z": z, "ox": 0.5, "oy": 0.5, "facing": facing, "zoom": extra.get("zoom", 1.0), "hour": 12.0, "weather": "clear",
        "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420, "description": text + ". Lighting off.",
        "debug_options": FULLBRIGHT, "vis": {"radius": radius, "zmin": zmin, "zmax": zmax}, "look_around": 70, "phases": [phase],
    }


def write(name, scene):
    (HERE / f"{name}.json").write_text(json.dumps(scene, indent=1) + "\n")


def main():
    windows_of_house_a()
    doors_of_house_a()
    above_and_far_away()
    tall_buildings()
    basements()
    scenes = {name: scene_of(name, x, y, z, facing, text, extra) for name, x, y, z, facing, text, extra in cases}
    for name, scene in scenes.items():
        write(name, scene)
    for name in LIT_NAMES:
        lit = dict(scenes[name], debug_options={}, description=scenes[name]["description"].replace("Lighting off.", "Lighting on."))
        write(name.replace("ca_", "ca_L_"), lit)
    print(len(scenes) + len(LIT_NAMES), "scenes")


if __name__ == "__main__":
    main()
