#!/usr/bin/env python3
"""Writes the scenes of the weather drawing research of 2026-11-15 (spec/render/weather-draw.md).

    python3 tools/oracle/screen_scenes/make_weather_scenes.py
    python3 tools/oracle/screens.py --accept-tos --run-id wx-1 --sandbox DayLength=27 --scene r_wx_pre --scene r_wx_mask --scene r_wx_snow --scene r_wx_pud

Every phase sets all the weather channels it uses (a value stays in force until a phase sets it again), the clock is held at noon and the lighting is off, so a
picture differs from the `base` phase of its scene only by the weather. Groups:
  r_wx_pre  outdoors at the east side of house_a: rain, snow flakes, wind and wind angle, zoom, fog, one value at a time;
  r_wx_mask the same house, the player inside (10697, 9383) and outside: where the precipitation and the fog are drawn;
  r_wx_snow the snow cover of the ground (the target 0 to 100);
  r_wx_pud  the wet ground and the puddles on a paved square and on grass.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = {"zoom": 1.0, "hour": 12.0, "weather": "natural", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420,
        "look_around": 70, "phase_settle": 360, "facing": "W", "ox": 0.5, "oy": 0.5,
        "phase_square_moves_player": True, "debug_options": {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False},
        "vis": {"radius": 9, "zmin": 0, "zmax": 0}}
F = {"p": "FLOAT_PRECIPITATION_INTENSITY", "w": "FLOAT_WIND_INTENSITY", "a": "FLOAT_WIND_ANGLE_INTENSITY", "f": "FLOAT_FOG_INTENSITY", "c": "FLOAT_CLOUD_INTENSITY"}


def scene(name, description, **extra):
    s = dict(BASE, description=description)
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def phase(name, p=0.0, w=0.0, a=0.0, f=0.0, c=0.0, snow=False, **extra):
    """A phase with every weather channel named (precipitation p, wind w, wind angle a, fog f, cloud c) and whether the precipitation is snow."""
    d = {"name": name, "climate": {F["p"]: p, F["w"]: w, F["a"]: a, F["f"]: f, F["c"]: c}, "bool": {"BOOL_IS_SNOW": snow}}
    d.update(extra)
    return d


def precipitation_scene():
    ph = [phase("base")]
    for v in (0.25, 0.5, 0.75, 1.0):
        ph.append(phase(f"rain{int(v * 100):03d}", p=v))
    for v in (0.25, 0.5, 1.0):
        ph.append(phase(f"snow{int(v * 100):03d}", p=v, snow=True))
    ph += [phase("rain080_w0", p=0.8), phase("rain080_w100", p=0.8, w=1.0), phase("rain080_w50", p=0.8, w=0.5),
           phase("rain080_ap", p=0.8, w=0.6, a=1.0), phase("rain080_an", p=0.8, w=0.6, a=-1.0), phase("rain080_ap50", p=0.8, w=0.6, a=0.5),
           phase("snow080_w0", p=0.8, snow=True), phase("snow080_w100", p=0.8, w=1.0, snow=True), phase("snow080_ap", p=0.8, w=0.6, a=1.0, snow=True)]
    ph += [phase("rain080_z2", p=0.8, zoom=2.0), phase("rain080_z05", p=0.8, zoom=0.5), phase("snow080_z2", p=0.8, snow=True, zoom=2.0)]
    for v in (0.25, 0.5, 0.75, 1.0):
        ph.append(phase(f"fog{int(v * 100):03d}", f=v))
    ph += [phase("fog050_z2", f=0.5, zoom=2.0), phase("fog050_w100", f=0.5, w=1.0), phase("cloud100", c=1.0), phase("cloud050_w100", c=0.5, w=1.0)]
    scene("r_wx_pre", "Precipitation, wind, fog and cloud at the east side of house_a, one value at a time; clock held at noon, lighting off.", x=10704, y=9383, z=0,
          phases=ph)


def zoom_scene():
    """Rain and snow (and fog at 0.5 and 2) at the zooms 0.5, 1.5, 2 and 2.5 with a clear picture of the same zoom next to each (the zoom changes the picture itself)."""
    ph = []
    for z in (0.5, 1.5, 2.0, 2.5):
        tag = f"z{int(z * 10):02d}"
        ph += [phase(f"base_{tag}", zoom=z), phase(f"rain080_{tag}", p=0.8, zoom=z), phase(f"snow080_{tag}", p=0.8, snow=True, zoom=z)]
        if z in (0.5, 2.0):
            ph.append(phase(f"fog050_{tag}", f=0.5, zoom=z))
    scene("r_wx_zoom", "Rain and snow at the zooms 0.5, 1.5, 2.0 and 2.5, each with its clear picture. Clock held at noon, lighting off.", x=10704, y=9383, z=0, phases=ph)


def mask_scene():
    inside, outside = {"px": 10697, "py": 9383}, {"px": 10704, "py": 9383}
    ph = [phase("in_base", **inside), phase("in_rain100", p=1.0, **inside), phase("in_snow100", p=1.0, snow=True, **inside), phase("in_fog075", f=0.75, **inside),
          phase("in_cloud100", c=1.0, **inside),
          phase("out_base", **outside), phase("out_rain100", p=1.0, **outside), phase("out_snow100", p=1.0, snow=True, **outside), phase("out_fog075", f=0.75, **outside),
          phase("out_cloud100", c=1.0, **outside),
          phase("in_rain100_again", p=1.0, **inside)]
    scene("r_wx_mask", "House_a seen from inside (10697, 9383) and from outside (10704, 9383): where rain, snow, fog and cloud are drawn. Lighting off.", x=10697, y=9383, z=0, phases=ph,
          vis={"radius": 14, "zmin": 0, "zmax": 0})


def snow_scene():
    ph = [dict(phase(f"snow{v:03d}"), snow=v) for v in (0, 15, 30, 50, 70, 85, 100)]
    ph.append(dict(phase("snow_off"), snow=-1))
    scene("r_wx_snow", "The snow cover of the ground at the target 0 to 100 (the winter ground forced), no precipitation; the east side of house_a. Lighting off.", x=10704, y=9383, z=0,
          zoom=1.0, phases=ph, vis={"radius": 14, "zmin": 0, "zmax": 0})


def puddle_scene():
    def pud(name, wet, size, mud, **extra):
        d = phase(name, **extra)
        d["puddles"] = {"FLOAT_WETGROUND": wet, "FLOAT_PUDDLESSIZE": size, "FLOAT_MUDDYPUDDLES": mud}
        return d
    ph = [pud("dry", 0.0, 0.0, 0.0), pud("wet050", 0.5, 0.0, 0.0), pud("wet100", 1.0, 0.0, 0.0), pud("wet100_p035", 1.0, 0.35, 0.0), pud("wet100_p070", 1.0, 0.7, 0.0),
          pud("wet100_p100", 1.0, 1.0, 0.0), pud("wet100_p070_m100", 1.0, 0.7, 1.0), pud("wet000_p070", 0.0, 0.7, 0.0), pud("wet100_p070_z2", 1.0, 0.7, 0.0, zoom=2.0)]
    ph.append({"name": "off", "puddles": {"FLOAT_WETGROUND": "off", "FLOAT_PUDDLESSIZE": "off", "FLOAT_MUDDYPUDDLES": "off"}})
    scene("r_wx_pud", "Wet ground and puddles: the paved square and grass north-east of house_a at wet 0 to 1, puddle size 0 to 1, muddy 0 and 1. Lighting off.", x=10690, y=9377, z=0,
          phases=ph, vis={"radius": 14, "zmin": 0, "zmax": 0})


if __name__ == "__main__":
    precipitation_scene()
    zoom_scene()
    mask_scene()
    snow_scene()
    puddle_scene()
