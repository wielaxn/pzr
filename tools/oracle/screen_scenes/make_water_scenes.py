#!/usr/bin/env python3
"""Writes the scenes of the water drawing research of 2026-11-17 (spec/render/water.md, queue task WATER-DRAW).

    python3 tools/oracle/screen_scenes/make_water_scenes.py
    python3 tools/oracle/screens.py --accept-tos --run-id wat-1 --scene r_wat_pier --scene r_wat_open --scene r_wat_shore

The places are in the lake west of the map's column 962, row 12519: a plank pier three squares wide (x 952 to 960, y 12518 to 12520, floor over water,
railings on both long sides) that reaches from the shore of dirt and sand at x 961 out over the water; open water around it (x 925 to 950, y 12495 to
12515 is water only); a straight shore running diagonally (water at x <= 963 for y 12528). The clock is held at noon, the lighting is off, so two
pictures differ only by the weather, the zoom or the time the water has run (animation).
  r_wat_pier  the pier end at the shore, player on the dirt at (962, 12519), looking west: zoom 1, later again (animation), 0.5, 2, rain, wind.
  r_wat_open  open water, player on a water square (940, 12511): zoom 1 at three times, 0.5, rain, wind.
  r_wat_shore the straight shore (968, 12529): zoom 1 at two times, 0.5.
  r_wat_time  open water, 24 identical pictures a short settle apart: the time series of the animation (period, wind drift).
  r_wat_river open water of the big river (flow points of speed 0.7 in the map's object file) at (12418, 4700): the same view at three times, 0.5.
  r_wat_dusk, r_wat_night  the pier end with the lighting on at hour 19.5 and 23: the water under the light of the squares and the sky.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = {"zoom": 1.0, "hour": 12.0, "weather": "natural", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420,
        "look_around": 70, "phase_settle": 240, "facing": "W", "ox": 0.5, "oy": 0.5,
        "debug_options": {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}}
F = {"p": "FLOAT_PRECIPITATION_INTENSITY", "w": "FLOAT_WIND_INTENSITY", "a": "FLOAT_WIND_ANGLE_INTENSITY", "f": "FLOAT_FOG_INTENSITY", "c": "FLOAT_CLOUD_INTENSITY"}


def scene(name, description, **extra):
    s = dict(BASE, description=description)
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def phase(name, p=0.0, w=0.0, a=0.0, f=0.0, c=0.0, **extra):
    """A phase with every weather channel named (a value stays in force until a phase sets it again)."""
    d = {"name": name, "climate": {F["p"]: p, F["w"]: w, F["a"]: a, F["f"]: f, F["c"]: c}, "bool": {"BOOL_IS_SNOW": False}}
    d.update(extra)
    return d


def pier():
    ph = [phase("z100"), phase("z100_t2"), phase("z100_t3"), phase("z050", zoom=0.5), phase("z200", zoom=2.0),
          phase("rain080", p=0.8), phase("rain080_wind", p=0.8, w=1.0, a=0.5), phase("wind100", w=1.0, a=0.5), phase("calm")]
    scene("r_wat_pier", "The pier end at the shore (962, 12519), looking west: zoom 1 at three times, 0.5 and 2, rain, wind. Lighting off.", x=962, y=12519, z=0, phases=ph)


def open_water():
    ph = [phase("z100"), phase("z100_t2"), phase("z100_t3"), phase("z050", zoom=0.5), phase("rain080", p=0.8), phase("wind100", w=1.0, a=0.5), phase("calm")]
    scene("r_wat_open", "Open water, the player on a water square (940, 12511): zoom 1 at three times, zoom 0.5, rain, wind. Lighting off.", x=940, y=12511, z=0, phases=ph)


def shore():
    ph = [phase("z100"), phase("z100_t2"), phase("z050", zoom=0.5)]
    scene("r_wat_shore", "A straight shore running diagonally, the player on dirt at (968, 12529): zoom 1 at two times, zoom 0.5. Lighting off.", x=968, y=12529, z=0, phases=ph)


def time_series():
    ph = [phase(f"s{i:02d}") for i in range(24)]
    scene("r_wat_time", "Open water, 24 identical pictures one short settle apart (the animation over about a minute). Lighting off.", x=940, y=12511, z=0, phases=ph, phase_settle=20)


def river():
    ph = [phase("z100"), phase("z100_t2"), phase("z100_t3"), phase("z050", zoom=0.5)]
    scene("r_wat_river", "The big river (flow speed 0.7), the player on a water square (12418, 4700): zoom 1 at three times, zoom 0.5. Lighting off.", x=12418, y=4700, z=0, phases=ph)


def light_scenes():
    """The climate's own numbers are set (the clock alone does not move the light, spec/render/lighting.md), the lighting stays on."""
    dusk = {"FLOAT_NIGHT_STRENGTH": 0.5, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.5}
    night = {"FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0}
    for name, hour, clim in (("r_wat_dusk", 19.0, dusk), ("r_wat_night", 0.0, night)):
        ph = [phase("z100"), phase("z050", zoom=0.5)]
        scene(name, f"The pier end at the shore at hour {hour} with the climate numbers of its light, lighting on: the water under the light of its squares.",
              x=962, y=12519, z=0, hour=hour, phases=ph, debug_options={}, weather="clear", climate=clim, phase_settle=360)


if __name__ == "__main__":
    time_series()
    light_scenes()
    river()
    pier()
    open_water()
    shore()
