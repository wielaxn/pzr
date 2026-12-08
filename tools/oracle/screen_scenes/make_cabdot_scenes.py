#!/usr/bin/env python3
"""Writes the scenes (r_cabdot_*.json) of the stock picture check of the dot on the green upper wall cabinets (queue task BUG-CABINET-DOT).

    python3 tools/oracle/screen_scenes/make_cabdot_scenes.py

Two kitchens of the pinned map, both with the sprite `fixtures_counters_01_155` (upper cabinet, doors on the right face) three squares in a row, the camera on one square of the room (the
player hidden, so no body is drawn), noon, clear (fog 0), nothing selected, no interface:
  `r_cabdot_*`      the kitchen on the squares 10905..10907, 9997..10000 (three cabinets 10905,9998 to 10905,10000; backsplash with red flowers), the camera on 10906,9998
  `r_cabdot_own_*`  the kitchen of the owner's screenshot of 2026-11-21 (three cabinets 10906,10031 to 10906,10033, the sink and the window under the middle one, the fridge at the 10034
                    end, the stove at the 10030 end, backsplash with tan diamonds), the camera on 10907,10032 Stock zoom 1 and 0.5
(0.5 is the picture twice as large: the zoom of the owner's screenshot); each picture is taken three times (`a`, `b`, `c`).
  r_cabdot_lit  the stock's own lighting at noon (the clock runs by itself)
  r_cabdot_off  the lighting switched off, so the texel is the colour of the sprite
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
KITCHEN = (10906, 9998)
OWNER_KITCHEN = (10907, 10032)
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
ZOOMS = (1.0, 0.5)
REPEATS = ("a", "b", "c")


def phases():
    return [{"name": f"z{round(zoom * 100):03d}_{rep}", "zoom": zoom, "player": "hidden", "ox": 0.5, "oy": 0.5} for zoom in ZOOMS for rep in REPEATS]


def scene(name, lit, at=KITCHEN):
    s = {"x": at[0], "y": at[1], "z": 0, "zoom": ZOOMS[0], "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [],
         "settle_frames": 1800 if lit else 420,
         "description": "A kitchen with three green upper wall cabinets in a row, the player hidden, noon, fog 0, nothing selected" + (", stock lighting on, free clock." if lit else ". Lighting off."),
         "facing": "SE", "ours_keys": "", "phases": phases()}
    if lit:
        s.update({"clock": "free", "phase_settle": 240, "vis": {"radius": 3, "zmin": 0, "zmax": 0}})
    else:
        s["debug_options"] = FULLBRIGHT
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


if __name__ == "__main__":
    scene("r_cabdot_lit", True)
    scene("r_cabdot_off", False)
    scene("r_cabdot_own_lit", True, OWNER_KITCHEN)
    scene("r_cabdot_own_off", False, OWNER_KITCHEN)
