#!/usr/bin/env python3
"""Writes the scenes of the cutout audit of 2026-11-08 (spec/render/cutout-audit.md) into this directory.

    python3 tools/oracle/screen_scenes/make_cutout_audit_scenes.py

They are measurement scenes for the stock client (tools/oracle/screens.py, with --dwell) and for our offscreen renderer; the same file drives both.
Groups: roof_* (a player on the flat roof of the office, level 1: which roof and parapet pieces are cut or faded, cut-away rules for squares over a
building), peek_* (a player in the doorway of house_a facing each way: the doorway and window look-in rule, C8), night_a1 (the windows of a cut room
at night: the dark-multiplier branch of the window target), fade_bed (furniture near the player: the target and the speed of the fade of C14, per frame),
new_* and newout_* (cut-away rules in four buildings and three outside places not measured before).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
BASE = {"zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420,
        "look_around": 70}


def scene(name, description, **extra):
    s = dict(BASE, description=description)
    s.update(extra)
    s.setdefault("phases", [{"name": "stand"}])
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def roof_scenes():
    """The player on the roof patio (level 1) of the office at 10624..10635 by 9375..9386; both levels and level 2 listed to 14 squares."""
    for name, (x, y, text) in {
        "a": (10628, 9385, "at the place of r_roof_z1, listing widened to 14 squares and level 2"),
        "b": (10633, 9383, "5 squares east and 2 north of the place of r_roof_z1, the east parapet 3 squares away"),
        "c": (10628, 9380, "5 squares north of the place of r_roof_z1, near the north edge of the roof"),
    }.items():
        scene(f"r_co_roof_{name}", f"Player on the flat roof of the office on level 1, {text}. Lighting off.", debug_options=FULLBRIGHT,
              x=x, y=y, z=1, ox=0.5, oy=0.5, facing="S", vis={"radius": 14, "zmin": 0, "zmax": 2})


def peek_scenes():
    """The player in the east doorway of house_a (10700, 9383), outside every room, facing each of four ways (C8 and its source: a look in)."""
    for facing in ("W", "N", "E", "S"):
        scene(f"r_co_peek_{facing.lower()}", f"Player on the doorway square of house_a facing {facing}. Lighting off.", debug_options=FULLBRIGHT,
              x=10700, y=9383, z=0, ox=0.5, oy=0.5, facing=facing, vis={"radius": 14, "zmin": 0, "zmax": 1})


def night_scene():
    scene("r_co_night_a1", "House_a north-west room (the place of r_cut_a_1) at 22:00, lighting on: the targets of the windows of the cut walls.",
          hour=22.0, x=10694, y=9380, z=0, facing="S", vis={"radius": 14, "zmin": 0, "zmax": 1}, look_around=0, settle_frames=420)


BED_WATCH = [(10698, 9379, 0), (10698, 9380, 0), (10699, 9379, 0), (10699, 9380, 0), (10699, 9381, 0)]


def fade_bed_scene():
    """The hidden player stands four squares west of the bed of house_a's north-east room, steps next to it (the scene moves the player at once) and back;
    every frame of the later phases lists alpha and target alpha of the bed squares (C14: target 0.66 while the bed covers the player's picture)."""
    watch = [{"x": x, "y": y, "z": z} for x, y, z in BED_WATCH]
    phases = [{"name": "far", "px": 10694, "py": 9380},
              {"name": "near", "px": 10697, "py": 9380, "watch": watch},
              {"name": "far_again", "px": 10694, "py": 9380, "watch": watch}]
    scene("r_co_fade_bed", "Player four squares from a bed, next to it, away again; per-frame alpha of the bed. Lighting off.", phases=phases,
          debug_options=FULLBRIGHT, x=10694, y=9380, z=0, facing="S", vis={"radius": 6, "zmin": 0, "zmax": 0})


NEW_INSIDE = {   # name: (x, y, facing, text): buildings no earlier cut scene used (building rectangles from the world listing)
    "n1": (10626, 9306, "S", "the building at 10609, 9305 (20 by 20), a room near its east side"),
    "n2": (10627, 9362, "S", "the small building at 10626, 9361 (3 by 4)"),
    "n3": (10637, 9343, "E", "the small building at 10636, 9342 (3 by 3), facing east"),
    "n4": (10643, 9363, "W", "the small building at 10642, 9362 (2 by 3), facing west"),
}
NEW_OUTSIDE = {
    "o1": (10627, 9367, "S", "3 squares south of the building at 10626, 9361"),
    "o2": (10632, 9345, "S", "west of the building at 10636, 9342, 4 squares"),
    "o3": (10645, 9360, "S", "north-east of the building at 10642, 9362"),
}


def new_scenes():
    for name, (x, y, facing, text) in NEW_INSIDE.items():
        scene(f"r_co_new_{name}", f"Player inside {text}. Lighting off; run with --dwell.", debug_options=FULLBRIGHT, x=x, y=y, z=0, ox=0.5,
              oy=0.5, facing=facing, vis={"radius": 14, "zmin": 0, "zmax": 1}, wiggle={"dx": -1, "dy": 0})
    for name, (x, y, facing, text) in NEW_OUTSIDE.items():
        scene(f"r_co_newout_{name}", f"Player outside, {text}. Lighting off; run with --dwell.", debug_options=FULLBRIGHT, x=x, y=y, z=0, ox=0.5,
              oy=0.5, facing=facing, vis={"radius": 14, "zmin": 0, "zmax": 1})


if __name__ == "__main__":
    roof_scenes()
    peek_scenes()
    night_scene()
    fade_bed_scene()
    new_scenes()
