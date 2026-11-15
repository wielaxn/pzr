#!/usr/bin/env python3
"""Writes the garage look-in scenes (r_gar_*.json) of the owner report of 2026-11-15 (garage walls cut away when looking in from a tile or more away).

    python3 tools/oracle/screen_scenes/make_garage_scenes.py

Garage A is the attached garage of the house at (10712..10716, 9547..9552) in Muldraugh; its door piece sits on the south edge at (10714, 9553) and is open in the
map. The player stands on the column of the door, d squares south of the door's outer square (d 0 = the square next to the door), facing N. Day scenes have the
lighting off (as the cut-away scenes); night scenes have the lighting on and the climate overrides of `r_light_night2`.
Garages D and F: see main().
Run: python3 tools/oracle/screens.py --accept-tos --run-id gar-1 --scene r_gar_a_d0 ...
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
DOOR_X, DOOR_Y = 10714, 9553
# the darkest night the climate channels give (the held clock and the channel overrides of the lighting scenes: `hour` alone does not darken the stock's picture)
NIGHT = {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0, "FLOAT_DESATURATION": 0.0}


def scene(name, description, x, y, facing, night=False, radius=14, lit=False):
    s = {"x": x, "y": y, "z": 0, "ox": 0.5, "oy": 0.5, "facing": facing, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False,
         "player": "hidden", "objects": [], "probes": [], "settle_frames": 420, "look_around": 70, "description": description,
         "phases": [{"name": "stand"}], "vis": {"radius": radius, "zmin": 0, "zmax": 1, **({"verts": True} if night or lit else {})}}
    if night:
        s["climate"] = dict(NIGHT)
        s["dark"] = True
    # the debug options of an earlier scene of the same run stay set, so every scene says what it wants
    lighting = night or lit
    s["debug_options"] = {"FBORenderChunk.NoLighting": not lighting, "FBORenderChunk.RenderVisionPolygon": lighting}
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def main():
    # Garage D (detached, x 10682..10686, y 9799..9804): the door on the north wall at (10684, 9799), closed in the map; the player stands north of it, facing S.
    # Garage F (detached, x 10759..10765, y 9903..9907): the door on the west wall at (10759, 9905); the player stands west of it, facing E.
    # Both garages are in front of the player (south and east of him: the camera's side).
    for d in (1, 2):
        scene(f"r_gar_d_n{d}_lit", f"Garage D, day with the lighting on, the player {d} squares north of the square next to the door, facing S.", 10684, 9798 - d, "S", lit=True)
    scene("r_gar_f_w1_lit", "Garage F, day with the lighting on, the player 1 square west of the square next to the door, facing E.", 10757, 9905, "E", lit=True)
    for d in (0, 1):
        scene(f"r_gar_a_lit_d{d}", f"Garage A, day with the lighting on, the player {d} squares south of the open door's outer square, facing N.", DOOR_X, DOOR_Y + d, "N", lit=True)
    scene("r_gar_d_n1_night", "Garage D at night (lighting on), the player 1 square north of the square next to the door, facing S.", 10684, 9797, "S", night=True)
    scene("r_gar_f_w1_night", "Garage F at night (lighting on), the player 1 square west of the square next to the door, facing E.", 10757, 9905, "E", night=True)
    for d in range(4):
        scene(f"r_gar_d_n{d}", f"Garage D, day, the player {d} squares north of the square next to the door, facing S.", 10684, 9798 - d, "S")
        scene(f"r_gar_f_w{d}", f"Garage F, day, the player {d} squares west of the square next to the door, facing E.", 10758 - d, 9905, "E")
    for d in range(4):
        scene(f"r_gar_a_d{d}", f"Garage A, day, the player {d} squares south of the open door's outer square, facing N.", DOOR_X, DOOR_Y + d, "N")
    for d in range(3):
        scene(f"r_gar_a_n_d{d}", f"Garage A, night (lighting on), the player {d} squares south of the open door's outer square, facing N.", DOOR_X, DOOR_Y + d, "N", night=True)
    for facing in ("NW", "NE"):
        scene(f"r_gar_a_{facing.lower()}_d1", f"Garage A, day, one square south of the door's outer square, facing {facing}.", DOOR_X, DOOR_Y + 1, facing)


if __name__ == "__main__":
    main()
