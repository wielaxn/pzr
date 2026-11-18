#!/usr/bin/env python3
"""Writes the scenes (r_charlook_*.json) of the stock picture check of the played character's sharpness and colour (queue task CHAR-SHARP-COLOUR).

    python3 tools/oracle/screen_scenes/make_charlook_scenes.py

Every scene is on the gravel road at P = (10690, 9377), noon, clear, the player facing SE (the way our new game's character stands at the start), one description
(`DESCRIPTION`, the one of the worn-change scenes, so the character is the same as in `r_wear_*`). Per zoom a phase with the body hidden (the frame without it: its difference to
the next frame is the body's mask) and a phase with it visible. `_off` scenes have the lighting switched off (the texel is the colour of the body), `_lit` scenes the stock's own
lighting at the hour the scene starts at (the clock runs by itself, `clock: free`).
  r_charlook_bare_off|lit   a bare character, zoom 1, 0.75, 0.5, 0.25
  r_charlook_dress_off|lit  a denim shirt and denim trousers worn, the same zooms
  r_charlook_skin1..4_off   a bare character of skin 1 to 4, zoom 1 and 0.5
  r_charlook_female_off     a bare woman of skin 0, zoom 1 and 0.5
  r_charlook_kitchen_h12|18|22_lit  the dressed character in the kitchen of our new game's start, lit, three hours, zoom 1 and 0.5
  r_charlook_road_h18|22_lit        the dressed character on the road, lit, two hours, zoom 1 and 0.5
  r_charlook_levels_lit             the dressed character in the kitchen, lit, at all ten zoom levels, camera still and at a fraction of a square
  r_charlook_levels_fence_lit       the same on the pavement beside the chain-link fence where the owner's recording was made (10745, 10571), at 2560 by 1440
  r_charlook_desat_lit              the dressed character on the road at noon, lit, the climate's desaturation held at 0, 0.3, 0.6 and 1, zoom 0.5
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10690, 9377
KITCHEN = (10695, 9383)   # the square where our new game's character starts in the pinned seed (the driver's `in_game` note: 10695.5, 9383.5)
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
LOOK_FRAMES = 70
ZOOMS = (1.0, 0.75, 0.5, 0.25)
SHIRT, TROUSERS = "Base.Shirt_Denim", "Base.Trousers_Denim#0.55:0.65:0.95"
DESCRIPTION = {"female": "0", "hair": "Short", "haircolor": "0.6509804,0.6431373,0.6235294", "beard": "", "skin": "0", "bodyhair": "0"}


def phases(zooms):
    out = []
    for zoom in zooms:
        tag = f"z{round(zoom * 100):03d}"
        out.append({"name": f"{tag}_hidden", "zoom": zoom, "player": "hidden"})
        out.append({"name": f"{tag}_visible", "zoom": zoom, "player": "visible"})
    return out


def scene(name, description, lit, zooms, dress=None, worn=(), at=(PX, PY), hour=12.0):
    s = {"x": at[0], "y": at[1], "z": 0, "zoom": zooms[0], "hour": hour, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [],
         "settle_frames": 1800 if lit else 4 * LOOK_FRAMES + 140, "description": description, "facing": "SE", "look_around": LOOK_FRAMES,
         "dress": dress or DESCRIPTION, "worn": list(worn), "ours_keys": "", "phases": phases(zooms)}
    if lit:
        s.update({"clock": "free", "phase_settle": 240, "vis": {"radius": 3, "zmin": 0, "zmax": 0}})
    else:
        s["debug_options"] = FULLBRIGHT
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def desaturation_scene():
    """The character on the road at noon, lit, with the climate's desaturation channel held at 0, 0.3, 0.6 and 1 in turn (hidden and visible at each): does the body follow it?"""
    phases = []
    for tag, value in (("d00", 0.0), ("d03", 0.3), ("d06", 0.6), ("d10", 1.0)):
        phases.append({"name": f"{tag}_hidden", "zoom": 0.5, "player": "hidden", "climate": {"FLOAT_DESATURATION": value}})
        phases.append({"name": f"{tag}_visible", "zoom": 0.5, "player": "visible", "climate": {"FLOAT_DESATURATION": value}})
    s = {"x": PX, "y": PY, "z": 0, "zoom": 0.5, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 1800,
         "description": "A character in a denim shirt and trousers on the gravel road at noon, stock lighting on, free clock, the climate's desaturation held at 0, 0.3, 0.6 and 1.",
         "facing": "SE", "look_around": LOOK_FRAMES, "dress": DESCRIPTION, "worn": [SHIRT, TROUSERS], "ours_keys": "", "clock": "free", "phase_settle": 240,
         "vis": {"radius": 3, "zmin": 0, "zmax": 0}, "phases": phases}
    (HERE / "r_charlook_desat_lit.json").write_text(json.dumps(s, indent=1) + "\n")


LEVELS = (2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25)
MOVING_OFFSET = (0.81, 0.67)     # a camera that is not on the middle of a square: the fractions a walking camera passes through


FENCE = (10745, 10571)   # the square of the owner's recording (2026-11-17): pavement beside a chain-link fence, the standing character in the middle of the window


def levels_scene(name="r_charlook_levels_lit", at=KITCHEN, place="in the kitchen of our new game's start"):
    """The dressed character `place`, lit, at the stock's ten zoom levels, each with the camera still (the player at the square's middle) and with the camera at a
    fraction of a square (the places a moving camera passes through), hidden and visible: the world's and the body's sharpness and the shadow's darkness per level."""
    phases = []
    for zoom in LEVELS:
        tag = f"z{round(zoom * 100):03d}"
        for suffix, (ox, oy) in (("", (0.5, 0.5)), ("m", MOVING_OFFSET)):
            phases.append({"name": f"{tag}{suffix}_hidden", "zoom": zoom, "player": "hidden", "ox": ox, "oy": oy})
            phases.append({"name": f"{tag}{suffix}_visible", "zoom": zoom, "player": "visible", "ox": ox, "oy": oy})
    s = {"x": at[0], "y": at[1], "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 1800,
         "description": f"The dressed character {place}, stock lighting on, free clock, at the ten zoom levels with the camera still and at a fraction of a square.",
         "facing": "SE", "look_around": LOOK_FRAMES, "dress": DESCRIPTION, "worn": [SHIRT, TROUSERS], "ours_keys": "", "clock": "free", "phase_settle": 240,
         "vis": {"radius": 3, "zmin": 0, "zmax": 0}, "phases": phases}
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def main():
    levels_scene()
    levels_scene("r_charlook_levels_fence_lit", FENCE, "on the pavement beside the chain-link fence of the owner's recording")
    desaturation_scene()
    for lit, suffix, word in ((False, "off", "Lighting off."), (True, "lit", "Stock lighting on, free clock.")):
        scene(f"r_charlook_bare_{suffix}", f"A bare character, hidden and visible at four zooms, facing SE. {word}", lit, ZOOMS)
        scene(f"r_charlook_dress_{suffix}", f"A character in a denim shirt and trousers, hidden and visible at four zooms, facing SE. {word}", lit, ZOOMS, worn=[SHIRT, TROUSERS])
    for skin in (1, 2, 3, 4):
        scene(f"r_charlook_skin{skin}_off", f"A bare character of skin {skin}, facing SE. Lighting off.", False, (1.0, 0.5), dress={**DESCRIPTION, "skin": str(skin)})
    for hour in (12.0, 18.0, 22.0):
        scene(f"r_charlook_kitchen_h{round(hour):02d}_lit", f"A character in a denim shirt and trousers in the kitchen of the house where our new game starts, hour {hour}, stock lighting on, free clock.",
              True, (1.0, 0.5), worn=[SHIRT, TROUSERS], at=KITCHEN, hour=hour)
    for hour in (18.0, 22.0):
        scene(f"r_charlook_road_h{round(hour):02d}_lit", f"A character in a denim shirt and trousers on the gravel road, hour {hour}, stock lighting on, free clock.",
              True, (1.0, 0.5), worn=[SHIRT, TROUSERS], hour=hour)
    scene("r_charlook_female_off", "A bare woman of skin 0, facing SE. Lighting off.", False, (1.0, 0.5), dress={**DESCRIPTION, "female": "1"})


if __name__ == "__main__":
    main()
