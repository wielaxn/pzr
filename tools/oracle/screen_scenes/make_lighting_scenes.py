#!/usr/bin/env python3
"""Writes the scenes of the lighting, night and vision-darkening research of 2026-11-08 (spec/render/lighting-draw.md, vision-darkening.md).

    python3 tools/oracle/screen_scenes/make_lighting_scenes.py

Groups: r_lg_bo (the blacked-out building: the player stands inside house_a, then outside to its north at growing distances; lighting on, by day),
r_lg_bo_s (the same, the house on the player's far side, no collapse).
Run: python3 tools/oracle/screens.py --accept-tos --run-id lg-bo --scene r_lg_bo ...
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = {"zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420,
        "look_around": 70, "phase_settle": 240}


def scene(name, description, **extra):
    s = dict(BASE, description=description)
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def blackout_scenes():
    """house_a spans x 10692..10699, y 9378..9391. Phase 'in': the player inside (the interior squares become seen). Then outside, north-west of the house on the
    diagonal through (10695, 9380): the screen-line rule collapses a building that stands on the diagonal (cutaway.md C6); the closest point of the building to the
    player (10695.5 - d, 9380.5 - d) is (10692, 9378): the distance is 4.3, 8.5, 9.9, 11.3, 13.4, 17.5, 23.6 for d = 6, 9, 10, 11, 12, 15, 20. The stock blacks the
    collapsed building out beyond 10 squares (cutout-audit.md CO-L4)."""
    phases = [{"name": "in", "px": 10697, "py": 9383}]
    for d in (6, 9, 10, 11, 12, 15, 20):
        phases.append({"name": f"nw{d:02d}", "px": 10695 - d, "py": 9380 - d})
    scene("r_lg_bo", "House_a interior seen from inside, then the player outside to the north-west on the diagonal at growing distances (building collapsed). Lighting on.",
          x=10697, y=9383, z=0, ox=0.5, oy=0.5, facing="S", zoom=2.5, phases=phases, vis={"radius": 24, "zmin": 0, "zmax": 0})
    phases = [{"name": "in", "px": 10697, "py": 9383}]
    for d in (7, 8, 9):
        phases.append({"name": f"nw{d:02d}", "px": 10695 - d, "py": 9380 - d})
    scene("r_lg_bo_b", "As r_lg_bo with the distances between the near and the far picture: d = 7, 8, 9 (footprint distance 5.7, 7.1, 8.5).",
          x=10697, y=9383, z=0, ox=0.5, oy=0.5, facing="S", zoom=2.5, phases=phases, vis={"radius": 24, "zmin": 0, "zmax": 0})
    phases = [{"name": "in", "px": 10697, "py": 9383}]
    for dist in (7, 11, 18):
        phases.append({"name": f"s{dist:02d}", "px": 10695, "py": 9391 + dist + 1})
    scene("r_lg_bo_s", "House_a interior seen from inside, then the player outside to the south at distances 7, 11, 18 (building behind: no collapse). Lighting on.",
          x=10697, y=9383, z=0, ox=0.5, oy=0.5, facing="N", phases=phases, vis={"radius": 22, "zmin": 0, "zmax": 0})


def lamp_colour_scene():
    """Plain sources with fractional colours on the empty field at ground 0: the colour a source passes on (quarter and tenth values)."""
    import make_light_scenes as ml
    phases = []
    for name, rgb in (("q", (0.25, 0.1, 0.4)), ("h", (0.5, 0.3, 0.9)), ("t", (0.05, 0.2, 0.0))):
        phases.append({"name": f"c_{name}", "lamps": [ml.lamp(3, 0, rgb, 5)]})
    d = dict(ml.BASE, description="Plain light sources with fractional colours, ground 0.", phases=phases, x=ml.FIELD[0], y=ml.FIELD[1], facing="N", hour=12.0,
             climate=dict(ml.DARK), settle_frames=420, vis={"radius": 8, "zmin": 0, "zmax": 0}, dark=True,
             climate_colours={"COLOR_GLOBAL_LIGHT": {"ext": (0, 0, 0), "int": (0, 0, 0)}})
    d.pop("clock")
    (HERE / "r_lg_lampcol.json").write_text(json.dumps(d, indent=1) + "\n")


def desaturation_scene():
    """The climate colour red at alpha 1 with the desaturation value 0, 0.5 and 1 and the daylight strength 1 or 0.5: does the desaturation reach the ground light?"""
    import make_light_scenes as ml
    phases = []
    for name, desat, day in (("s000", 0.0, 1.0), ("s050", 0.5, 1.0), ("s100", 1.0, 1.0), ("s100d50", 1.0, 0.5), ("s100d00", 1.0, 0.0)):
        phases.append({"name": name, "climate": {"FLOAT_DESATURATION": desat, "FLOAT_DAYLIGHT_STRENGTH": day}})
    climate = dict(ml.REST, FLOAT_AMBIENT=0.2)
    d = dict(ml.BASE, description="Red climate colour at alpha 1, ground at ambient 0.2, desaturation and daylight swept.", phases=phases, x=ml.FIELD[0], y=ml.FIELD[1],
             facing="N", hour=12.0, climate=climate, settle_frames=420, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True,
             climate_colours={"COLOR_GLOBAL_LIGHT": {"ext": (1, 0, 0), "int": (1, 0, 0), "alpha": (1.0, 1.0)}})
    d.pop("clock")
    (HERE / "r_lg_desat.json").write_text(json.dumps(d, indent=1) + "\n")


def vision_polygon_scenes():
    """A visible player in house_a (and in its doorway) with the vision polygon on or off, lighting on or off: does the polygon draw in a normal client?"""
    for poly in (True, False):
        for light in (True, False):
            name = f"r_lg_vp_{'on' if poly else 'off'}_{'lit' if light else 'nl'}"
            phases = [{"name": "room", "px": 10697, "py": 9383, "player": "visible"}, {"name": "door", "px": 10700, "py": 9383, "player": "visible"},
                      {"name": "yard", "px": 10695, "py": 9396, "player": "visible"}]
            scene(name, f"Visible player, vision polygon {poly}, lighting {light}.", x=10697, y=9383, z=0, ox=0.5, oy=0.5, facing="S", phases=phases,
                  debug_options={"FBORenderChunk.RenderVisionPolygon": poly, "FBORenderChunk.NoLighting": not light}, vis={"radius": 9, "zmin": 0, "zmax": 0})


if __name__ == "__main__":
    import sys
    sys.path.insert(0, str(HERE))
    blackout_scenes()
    lamp_colour_scene()
    desaturation_scene()
    vision_polygon_scenes()
