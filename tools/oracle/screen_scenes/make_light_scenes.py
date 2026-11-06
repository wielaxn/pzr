#!/usr/bin/env python3
"""Writes the lighting-oracle scene files (r_lt_*.json) of spec/render/lighting.md.

    python3 tools/oracle/screen_scenes/make_light_scenes.py

Scenes stand on the road of r_light_dark (10690, 9377) unless they say otherwise, with the stock lighting on and a free-running clock (`clock: free`:
the hour is set once and the game's own climate follows it), so the per-square light is what a player sees at that hour.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = {"phase_settle": 240, "x": 10690, "y": 9377, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden",
        "objects": [], "probes": [], "settle_frames": 2400, "facing": "S", "look_around": 70, "clock": "free",
        "vis": {"radius": 8, "zmin": 0, "zmax": 0}}


def scene(name, description, **extra):
    s = dict(BASE, description=description, phases=[{"name": "lit"}])
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def hour_name(h):
    return f"{int(h):02d}{int(round((h % 1) * 60)):02d}"


def probe_scenes():
    for h in (0.0, 12.0, 18.0, 22.0):
        scene(f"r_lt_probe_{hour_name(h)}", f"Open road at hour {h} with a free-running clock.", hour=h)
        scene(f"r_lt_sync_{hour_name(h)}", f"Open road at hour {h}, free clock, the server updates its climate every tick.", hour=h, clock="sync")


HELD = {"clock": None, "settle_frames": 420}


def held(name, description, climate, hour=12.0, **extra):
    """A scene with the clock held (the old way) and some climate channels overridden on the client."""
    d = dict(HELD, hour=hour, climate=climate)
    d.update(extra)
    d = {k: v for k, v in d.items() if v is not None}
    if climate.get("FLOAT_AMBIENT", 1.0) < 0.3:
        d["dark"] = True
    s = dict(BASE, description=description, phases=[{"name": "lit"}])
    s.pop("clock")
    s.update(d)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def override_scenes():
    channels = {"amb": ("FLOAT_AMBIENT", (0.0, 0.25, 0.5, 0.75, 1.0)),
                "night": ("FLOAT_NIGHT_STRENGTH", (0.0, 0.5, 1.0)),
                "glob": ("FLOAT_GLOBAL_LIGHT_INTENSITY", (0.0, 0.25, 0.5, 1.0)),
                "day": ("FLOAT_DAYLIGHT_STRENGTH", (0.0, 0.5, 1.0)),
                "desat": ("FLOAT_DESATURATION", (0.0, 0.5, 1.0))}
    for key, (channel, values) in channels.items():
        for v in values:
            held(f"r_lt_ov_{key}_{int(v * 100):03d}", f"Noon, clock held, {channel} overridden to {v} on the client.", {channel: v})


ALL_CHANNELS = ("FLOAT_AMBIENT", "FLOAT_NIGHT_STRENGTH", "FLOAT_DAYLIGHT_STRENGTH", "FLOAT_GLOBAL_LIGHT_INTENSITY", "FLOAT_DESATURATION")
REST = {"FLOAT_AMBIENT": 0.25, "FLOAT_NIGHT_STRENGTH": 0.0, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.5, "FLOAT_DESATURATION": 0.0}


def one_factor_scenes():
    """Every override named in each scene (they stay in force from scene to scene): the rest state with one channel moved."""
    held("r_lt_f_rest", "Rest state of the one-factor series: all five channels named.", dict(REST))
    for channel, values in (("FLOAT_NIGHT_STRENGTH", (1.0,)), ("FLOAT_DAYLIGHT_STRENGTH", (0.0, 1.0)),
                            ("FLOAT_GLOBAL_LIGHT_INTENSITY", (0.0, 1.0)), ("FLOAT_DESATURATION", (1.0,))):
        for v in values:
            climate = dict(REST)
            climate[channel] = v
            held(f"r_lt_f_{channel[6:12].lower()}_{int(v * 100):03d}", f"Rest state with {channel} = {v}.", climate)
    for a in (0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7):
        climate = dict(REST)
        climate["FLOAT_AMBIENT"] = a
        held(f"r_lt_a_{int(round(a * 100)):03d}", f"Rest state with FLOAT_AMBIENT = {a}.", climate)


DAY_BOX = {"x": 10700, "y": 9383, "facing": "W", "vis": {"radius": 9, "zmin": 0, "zmax": 0}}


def day_trace():
    """Two stretches of a game day at DayLength=1 (15 minutes): a trace of the lighting colour of the 19 by 19 squares round the doorway every 150 frames.
    The first 3,000 frames of a stretch are the climate catching up with the clock set at its start (the client's values follow the server's by about a game hour)."""
    for name, hour, frames in (("r_lt_dayA", 19.0, 16000), ("r_lt_dayB", 1.0, 25000)):
        s = dict(BASE, description=f"The doorway of the house east of the road from hour {hour} (run with --sandbox DayLength=1), clock free.",
                 phases=[{"name": "day"}], hour=hour, settle_frames=frames, trace=150, trace_box={"radius": 9, "z": 0})
        s.update(DAY_BOX)
        (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


FIELD = (10652, 9311)           # the empty 29 by 29 field of the vision scenes
DARK = dict(REST, FLOAT_AMBIENT=0.0)


def lamp(dx, dy, rgb, radius, dz=0):
    return {"x": FIELD[0] + dx, "y": FIELD[1] + dy, "z": dz, "r": rgb[0], "g": rgb[1], "b": rgb[2], "radius": radius}


def lamp_scenes():
    """Plain light sources on the empty field: the dark rest state (ambient 0, the game's own colour) and a lit-ground state (ambient 0.25, white colour)."""
    phases = []
    for radius in (1, 2, 3, 4, 5, 6, 8, 10):
        phases.append({"name": f"white_r{radius}", "lamps": [lamp(3, 0, (1, 1, 1), radius)]})
    for name, rgb in (("red", (1, 0, 0)), ("green", (0, 1, 0)), ("blue", (0, 0, 1)), ("half", (0.5, 0.5, 0.5)), ("warm", (1.0, 0.78, 0.63))):
        phases.append({"name": f"{name}_r5", "lamps": [lamp(3, 0, rgb, 5)]})
    phases.append({"name": "two_same", "lamps": [lamp(3, 0, (1, 1, 1), 5), lamp(3, 0, (1, 1, 1), 5)]})
    phases.append({"name": "two_apart", "lamps": [lamp(1, 0, (1, 1, 1), 5), lamp(7, 0, (1, 1, 1), 5)]})
    phases.append({"name": "two_colours", "lamps": [lamp(1, 0, (1, 0, 0), 5), lamp(5, 0, (0, 0, 1), 5)]})
    phases.append({"name": "three_apart", "lamps": [lamp(2, -3, (0.5, 0.5, 0.5), 5), lamp(2, 3, (0.5, 0.5, 0.5), 5), lamp(6, 0, (0.5, 0.5, 0.5), 5)]})
    for name, climate, colours in (("r_lt_lamps", DARK, {"ext": (0, 0, 0), "int": (0, 0, 0)}), ("r_lt_lamps_a25", REST, WHITE["COLOR_GLOBAL_LIGHT"])):
        d = dict(BASE, description=f"Plain light sources on the empty field, climate {climate}.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N",
                 hour=12.0, climate=dict(climate), settle_frames=420, vis={"radius": 12, "zmin": 0, "zmax": 0},
                 climate_colours={"COLOR_GLOBAL_LIGHT": colours})
        d.pop("clock")
        (HERE / f"{name}.json").write_text(json.dumps(d, indent=1) + "\n")


def colour_scenes():
    """The doorway of the house (indoor and outdoor squares in view), noon, clock held, the five float channels named, the global light colour set."""
    colours = {"none": None, "white": ((1, 1, 1), (1, 1, 1)), "grey5": ((0.5, 0.5, 0.5), (0.5, 0.5, 0.5)), "grey2": ((0.2, 0.2, 0.2), (0.2, 0.2, 0.2)),
               "red": ((1, 0, 0), (1, 0, 0)), "green": ((0, 1, 0), (0, 1, 0)), "blue": ((0, 0, 1), (0, 0, 1)),
               "ext5int10": ((0.5, 0.5, 0.5), (1, 1, 1)), "ext10int5": ((1, 1, 1), (0.5, 0.5, 0.5)), "black": ((0, 0, 0), (0, 0, 0))}
    for name, cols in colours.items():
        extra = dict(DAY_BOX)
        if cols:
            extra["climate_colours"] = {"COLOR_GLOBAL_LIGHT": {"ext": cols[0], "int": cols[1]}}
        held(f"r_lt_c_{name}", f"Doorway at noon, ambient 0.25, global light colour {name}.", dict(REST), **extra)


WHITE = {"COLOR_GLOBAL_LIGHT": {"ext": (1, 1, 1), "int": (1, 1, 1)}}
D_BASE = {"FLOAT_AMBIENT": 0.5, "FLOAT_NIGHT_STRENGTH": 0.0, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.5, "FLOAT_DESATURATION": 0.0}


def law_scenes():
    """The doorway at noon with the climate named in full and the global light colour white: ambient by night grid, then one factor at a time."""
    def put(name, description, climate_changes, colours=None):
        climate = dict(D_BASE)
        climate.update(climate_changes)
        extra = dict(DAY_BOX)
        extra["climate_colours"] = colours or WHITE
        held(name, description, climate, **extra)
    for night in (0.0, 1.0):
        for tenth in range(0, 10):
            put(f"r_lt_g_n{int(night * 10):02d}_a{tenth:02d}", f"Ambient {tenth / 10}, night strength {night}, white colour.", {"FLOAT_AMBIENT": tenth / 10, "FLOAT_NIGHT_STRENGTH": night})
    for tenth in (0, 3, 6):
        put(f"r_lt_g_n05_a{tenth:02d}", f"Ambient {tenth / 10}, night strength 0.5, white colour.", {"FLOAT_AMBIENT": tenth / 10, "FLOAT_NIGHT_STRENGTH": 0.5})
    for tag, ch in (("day00", {"FLOAT_DAYLIGHT_STRENGTH": 0.0}), ("day10", {"FLOAT_DAYLIGHT_STRENGTH": 1.0}), ("glob00", {"FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0}),
                    ("glob10", {"FLOAT_GLOBAL_LIGHT_INTENSITY": 1.0}), ("des05", {"FLOAT_DESATURATION": 0.5}), ("des10", {"FLOAT_DESATURATION": 1.0})):
        put(f"r_lt_h_{tag}", f"Ambient 0.5 with {ch}.", ch)
    for tag, cols in (("intblack", ((1, 1, 1), (0, 0, 0))), ("intgrey", ((1, 1, 1), (0.5, 0.5, 0.5))), ("intred", ((1, 1, 1), (1, 0, 0))), ("intgreen", ((1, 1, 1), (0, 1, 0))),
                      ("extgrey", ((0.5, 0.5, 0.5), (1, 1, 1))), ("extred", ((1, 0, 0), (1, 1, 1)))):
        put(f"r_lt_h_{tag}", f"Ambient 0.5, colours {cols}.", {}, {"COLOR_GLOBAL_LIGHT": {"ext": cols[0], "int": cols[1]}})
    put("r_lt_h_base", "The base state of the factor series.", {})


NATURAL = {
    'dawn1': {'hour': 5.0681, 'amb': 0.185, 'night': 0.7855, 'day': 0.185, 'glob': 0.3241, 'desat': 0.0398, 'ext': [0.3687, 0.3757, 0.3788], 'int': [0.1096, 0.1377, 0.359]},
    'dawn2': {'hour': 5.7344, 'amb': 0.5273, 'night': 0.3887, 'day': 0.5273, 'glob': 0.2361, 'desat': 0.0399, 'ext': [0.4686, 0.5034, 0.52], 'int': [0.1144, 0.1898, 0.3147]},
    'dawn3': {'hour': 6.0677, 'amb': 0.6641, 'night': 0.2303, 'day': 0.6641, 'glob': 0.2199, 'desat': 0.0399, 'ext': [0.5042, 0.5574, 0.5831], 'int': [0.1145, 0.2133, 0.3011]},
    'dusk1': {'hour': 22.8676, 'amb': 0.5767, 'night': 0.3278, 'day': 0.5767, 'glob': 0.228, 'desat': 0.0392, 'ext': [0.5823, 0.4511, 0.3817], 'int': [0.1562, 0.1334, 0.2114]},
    'dusk2': {'hour': 23.2674, 'amb': 0.4235, 'night': 0.5065, 'day': 0.4235, 'glob': 0.2548, 'desat': 0.0393, 'ext': [0.5064, 0.4162, 0.3684], 'int': [0.1411, 0.1301, 0.2617]},
    'dusk3': {'hour': 23.6677, 'amb': 0.2496, 'night': 0.7092, 'day': 0.2496, 'glob': 0.3018, 'desat': 0.0393, 'ext': [0.4236, 0.3741, 0.3478], 'int': [0.1254, 0.1243, 0.3154]},
    'night': {'hour': 0.5298, 'amb': 0, 'night': 1, 'day': 0, 'glob': 0.4, 'desat': 0.0394, 'ext': [0.31, 0.31, 0.31], 'int': [0.105, 0.1125, 0.3875]},
}


def replay_scenes():
    """Natural states of the day traces put back by overrides (all five channels and both colours named): does the same light follow?"""
    for tag, v in NATURAL.items():
        climate = {"FLOAT_AMBIENT": v["amb"], "FLOAT_NIGHT_STRENGTH": v["night"], "FLOAT_DAYLIGHT_STRENGTH": v["day"],
                   "FLOAT_GLOBAL_LIGHT_INTENSITY": v["glob"], "FLOAT_DESATURATION": v["desat"]}
        extra = dict(DAY_BOX)
        extra["climate_colours"] = {"COLOR_GLOBAL_LIGHT": {"ext": v["ext"], "int": v["int"]}}
        held(f"r_lt_rp_{tag}", f"Replay of the natural state at hour {v['hour']}.", climate, **extra)


NIGHT_CLIMATE = {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.4, "FLOAT_DESATURATION": 0.0394}
NIGHT_COLOURS = {"COLOR_GLOBAL_LIGHT": {"ext": (0.31, 0.31, 0.31), "int": (0.105, 0.1125, 0.3875)}}
HOUSE_SWITCHES = [(10700, 9382), (10693, 9380), (10694, 9391), (10694, 9382), (10696, 9380), (10699, 9381), (10694, 9378), (10696, 9391), (10697, 9379)]


def source_scenes():
    """Real light sources at night: the house's switches one at a time (doorway scene), a hand torch and a fire on the empty field."""
    phases = [{"name": "asis"}]
    for x, y in HOUSE_SWITCHES:
        phases.append({"name": f"on_{x}_{y}", "acts": [{"kind": "switch", "x": x, "y": y, "arg": "on"}]})
        phases.append({"name": f"off_{x}_{y}", "acts": [{"kind": "switch", "x": x, "y": y, "arg": "off"}]})
    phases.append({"name": "all_on", "acts": [{"kind": "switch", "x": x, "y": y, "arg": "on"} for x, y in HOUSE_SWITCHES]})
    phases.append({"name": "all_off", "acts": [{"kind": "switch", "x": x, "y": y, "arg": "off"} for x, y in HOUSE_SWITCHES]})
    phases.append({"name": "power_off", "acts": [{"kind": "power", "arg": "off"}]})
    extra = dict(DAY_BOX)
    extra.update(climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS, phases=phases, settle_frames=420)
    d = dict(BASE, description="The house at night: each light switch on and off, all on, all off, grid power off.", dark=True)
    d.update(extra)
    d.pop("clock")
    (HERE / "r_lt_switch.json").write_text(json.dumps(d, indent=1) + "\n")
    phases = [{"name": "plain"},
              {"name": "torch", "acts": [{"kind": "torch", "arg": "on"}]},
              {"name": "fire", "acts": [{"kind": "fire", "x": FIELD[0] + 3, "y": FIELD[1], "arg": ""}]},
              {"name": "torch_fire", "acts": [{"kind": "torch", "arg": "on"}, {"kind": "fire", "x": FIELD[0] + 3, "y": FIELD[1], "arg": ""}]}]
    d = dict(BASE, description="A hand torch and a fire at night on the empty field, player visible.", phases=phases, x=FIELD[0], y=FIELD[1], facing="E", player="visible",
             climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS, settle_frames=420, vis={"radius": 12, "zmin": 0, "zmax": 0}, dark=True)
    d.pop("clock")
    (HERE / "r_lt_source.json").write_text(json.dumps(d, indent=1) + "\n")


def hour_scenes():
    """Does the clock hour itself matter? The replays with the clock held at the natural hour, and one fixed climate state at several hours."""
    for tag, v in NATURAL.items():
        climate = {"FLOAT_AMBIENT": v["amb"], "FLOAT_NIGHT_STRENGTH": v["night"], "FLOAT_DAYLIGHT_STRENGTH": v["day"],
                   "FLOAT_GLOBAL_LIGHT_INTENSITY": v["glob"], "FLOAT_DESATURATION": v["desat"]}
        extra = dict(DAY_BOX)
        extra["climate_colours"] = {"COLOR_GLOBAL_LIGHT": {"ext": v["ext"], "int": v["int"]}}
        held(f"r_lt_rq_{tag}", f"Replay of the natural state at hour {v['hour']} with the clock held at that hour.", climate, hour=v["hour"], **extra)
    for h in (0.0, 4.0, 8.0, 12.0, 16.0, 20.0):
        extra = dict(DAY_BOX)
        extra["climate_colours"] = WHITE
        held(f"r_lt_hr_{int(h):02d}", f"Ambient 0.25, white colour, clock held at {h}.", dict(REST), hour=h, **extra)


def weather_float_scenes():
    """Cloud, fog, precipitation and wind moved one at a time over the doorway scene, with the lighting on and with it off (pictures and ground light)."""
    zero = {"FLOAT_CLOUD_INTENSITY": 0.0, "FLOAT_FOG_INTENSITY": 0.0, "FLOAT_PRECIPITATION_INTENSITY": 0.0, "FLOAT_WIND_INTENSITY": 0.0}
    phases = [{"name": "base", "climate": dict(zero)}]
    for channel, tag in (("FLOAT_CLOUD_INTENSITY", "cloud"), ("FLOAT_FOG_INTENSITY", "fog"), ("FLOAT_PRECIPITATION_INTENSITY", "rain"), ("FLOAT_WIND_INTENSITY", "wind")):
        for v in (0.25, 0.5, 0.75, 1.0):
            phases.append({"name": f"{tag}{int(v * 100):03d}", "climate": dict(zero, **{channel: v})})
    for tag, debug in (("on", {"FBORenderChunk.RenderVisionPolygon": False}), ("off", {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False})):
        d = dict(BASE, description=f"Weather floats one at a time, lighting {tag}.", phases=phases, climate=dict(dict(REST, **zero)), climate_colours=WHITE, weather="natural",
                 hour=12.0, debug_options=debug)
        d.update(DAY_BOX)
        d.pop("clock")
        d["settle_frames"] = 420
        (HERE / f"r_lt_wx_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


CURTAINS = [(10692, 9384), (10693, 9386), (10694, 9380), (10696, 9391), (10697, 9391), (10698, 9386), (10699, 9380), (10699, 9385)]
INNER_DOORS = [(10694, 9378), (10694, 9381), (10695, 9381), (10698, 9382)]
HOUSE_LIGHTS = [(10694, 9382), (10696, 9380), (10699, 9381), (10694, 9378), (10696, 9391), (10697, 9379)]


OBJECT_TILES = [(-3, -3, "walls_exterior_house_01_1"), (-1, -3, "walls_exterior_house_01_0"), (1, -3, "walls_exterior_house_01_11"), (1, -3, "door:fixtures_doors_01_1:N:closed"),
                (3, -3, "walls_exterior_house_01_9"), (3, -3, "window:fixtures_windows_01_1:N:closed"), (-3, -6, "furniture_tables_low_01_0"),
                (-1, -6, "furniture_seating_outdoor_01_16"), (1, -6, "furniture_bedding_01_0"), (3, -6, "floors_interior_tilesandwood_01_0")]


def object_scenes():
    """Objects on the empty field at several ground light levels (ambient 0 to 0.4 with the white colour), and the same objects with the lighting off: how a sprite is shaded by the square's light."""
    tiles = [{"x": FIELD[0] + dx, "y": FIELD[1] + dy, "z": 0, "sprite": sprite} for dx, dy, sprite in OBJECT_TILES]
    phases = [{"name": f"a{k}", "climate": {"FLOAT_AMBIENT": k / 10}, "tiles": tiles} for k in range(0, 5)]
    d = dict(BASE, description="Objects on the empty field at ground light levels.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N", hour=12.0, climate=dict(D_BASE, FLOAT_DESATURATION=0.0),
             climate_colours=WHITE, settle_frames=420, vis={"radius": 8, "zmin": 0, "zmax": 0})
    d.pop("clock")
    (HERE / "r_lt_obj_on.json").write_text(json.dumps(d, indent=1) + "\n")
    d = dict(d, description="The same objects with the lighting off.", phases=[{"name": "off", "tiles": tiles}],
             debug_options={"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False})
    (HERE / "r_lt_obj_off.json").write_text(json.dumps(d, indent=1) + "\n")


LOCATIONS = {"field": (10652, 9311, "N"), "road": (10690, 9377, "S"), "door": (10700, 9383, "W"), "house": (10697, 9383, "W"), "yard_e": (10710, 9383, "E"),
             "north": (10657, 9295, "S"), "farE": (10819, 9437, "S"), "far2": (10770, 10271, "S")}


def location_scenes():
    """The same climate state (white colour, ambient 0, night strength 1 and 0) at eight places: does the night lift of the ground light depend on where the player stands?"""
    for tag, (x, y, facing) in LOCATIONS.items():
        phases = [{"name": "n1", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0}}, {"name": "n0", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 0.0}},
                  {"name": "n1a2", "climate": {"FLOAT_AMBIENT": 0.2, "FLOAT_NIGHT_STRENGTH": 1.0}}]
        d = dict(BASE, description=f"Ground light at {tag} ({x}, {y}).", phases=phases, x=x, y=y, facing=facing, hour=12.0, climate=dict(D_BASE), climate_colours=WHITE, settle_frames=420,
                 vis={"radius": 9, "zmin": 0, "zmax": 0}, dark=True)
        d.pop("clock")
        (HERE / f"r_lt_loc_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def generator_scene():
    """The house at night with the grid power off: the room light of the first room switched on without and with a running generator beside the house."""
    sw = [{"kind": "switch", "x": 10694, "y": 9382, "arg": "on"}]
    phases = [{"name": "grid_on", "acts": list(sw)},
              {"name": "grid_off", "acts": [{"kind": "power", "arg": "off"}] + sw},
              {"name": "grid_off_generator", "acts": [{"kind": "power", "arg": "off"}, {"kind": "generator", "x": 10702, "y": 9383, "arg": "on"}] + sw}]
    d = dict(BASE, description="Grid power off, a generator beside the house, the room light on.", phases=phases, climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS,
             settle_frames=420, dark=True, vis={"radius": 9, "zmin": 0, "zmax": 0})
    d.update(DAY_BOX)
    d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
    d.pop("clock")
    (HERE / "r_lt_gen.json").write_text(json.dumps(d, indent=1) + "\n")


def level_scenes():
    """Levels above 0 (spec Li27): the flat-roof patio of r_roof_z1 (level 1 outdoors, rooms below it), the player on level 1, both levels listed. Phases: ground states (ambient 0, 0.2,
    0.4 with the white colour), then a plain white lamp (radius 5) on level 1 and on level 0 at the player's column, and the same lamps with the ground at 0."""
    px, py = 10628, 9385
    phases = []
    for a in (0.0, 0.2, 0.4):
        phases.append({"name": f"ground_a{int(a * 10)}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": 0.0}})
    phases.append({"name": "dark", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 0.0}, "climate_colours": BLACK})
    for z in (1, 0):
        phases.append({"name": f"lamp_z{z}", "lamps": [{"x": px + 2, "y": py, "z": z, "r": 1, "g": 1, "b": 1, "radius": 5}]})
    phases.append({"name": "lamp_z2", "lamps": [{"x": px + 2, "y": py, "z": 2, "r": 1, "g": 1, "b": 1, "radius": 5}]})
    d = dict(BASE, description="Levels 0 and 1 round the roof patio, ground states and lamps on three levels.", phases=phases, x=px, y=py, z=1, facing="S", hour=12.0, climate=dict(D_BASE),
             climate_colours=WHITE, settle_frames=420, dark=True, black_ok=True, vis={"radius": 8, "zmin": 0, "zmax": 2})
    d.pop("clock")
    (HERE / "r_lt_up.json").write_text(json.dumps(d, indent=1) + "\n")


def generator_range_scene():
    """R-generatorlight: grid power off, the room light of the first room switched on, a generator started at growing distances east of the house, then with little fuel
    and with a worn condition."""
    sw = [{"kind": "switch", "x": 10694, "y": 9382, "arg": "on"}, {"kind": "power", "arg": "off"}]
    phases = [{"name": "none", "acts": list(sw)}]
    for dx in (2, 8, 14, 20, 24, 28, 34):
        phases.append({"name": f"gen_e{dx:02d}", "acts": sw + [{"kind": "generator", "x": 10700 + dx, "y": 9383, "arg": "on"}]})
    for dy in (10, 18):
        phases.append({"name": f"gen_n{dy:02d}", "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383 - dy, "arg": "on"}]})
    for fuel, cond in ((0, 100), (5, 100), (100, 0), (100, 30)):
        phases.append({"name": f"gen_f{fuel:03d}_c{cond:03d}", "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383, "arg": f"on;{fuel};{cond}"}]})
    d = dict(BASE, description="Grid power off, the room light on, a generator at growing distances.", phases=phases, climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS,
             settle_frames=420, dark=True, vis={"radius": 9, "zmin": 0, "zmax": 0})
    d.update(DAY_BOX)
    d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
    d.pop("clock")
    (HERE / "r_lt_gen2.json").write_text(json.dumps(d, indent=1) + "\n")


def generator_range_scene2():
    """The edge of a generator's power: the room light of the first room at (10694, 9382) switched on, grid off, a generator at offsets from the light (east 15 to 21, diagonals, north),
    and r_lt_gen3f: fuel and condition at 0 with a long hold."""
    sw = [{"kind": "switch", "x": 10694, "y": 9382, "arg": "on"}, {"kind": "power", "arg": "off"}]
    spots = [("e%02d" % d, 10694 + d, 9382) for d in range(15, 22)] + [("d14", 10708, 9396), ("d16", 10710, 9398), ("d18", 10712, 9400), ("n18", 10694, 9364), ("n20", 10694, 9362),
                                                                    ("w16", 10678, 9382), ("w20", 10674, 9382)]
    phases = [{"name": "none", "acts": list(sw)}] + [{"name": name, "acts": sw + [{"kind": "generator", "x": x, "y": y, "arg": "on"}]} for name, x, y in spots]
    d = dict(BASE, description="Grid power off, the room light on, a generator at distances round the light.", phases=phases, climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS,
             settle_frames=420, dark=True)
    d.update(DAY_BOX)
    d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
    d.pop("clock")
    (HERE / "r_lt_gen3.json").write_text(json.dumps(d, indent=1) + "\n")
    phases = [{"name": "full", "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383, "arg": "on"}]},
              {"name": "fuel0", "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383, "arg": "on;0;100"}]},
              {"name": "cond0", "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383, "arg": "on;100;0"}]}]
    d2 = dict(d, phases=phases, phase_settle=3000, description="Generator with no fuel and with no condition, long hold.")
    (HERE / "r_lt_gen3f.json").write_text(json.dumps(d2, indent=1) + "\n")


def interior_scenes():
    """The base light of room squares: every curtain closed and every room light off (acts in every phase), the doorway scene, the interior colour white or the night one,
    ambient 0 to 0.8 in steps of 0.2 with night strength 0 and 1, the exterior colour white."""
    off = [{"kind": "switch", "x": x, "y": y, "arg": "off"} for x, y in HOUSE_LIGHTS]
    shut = [{"kind": "curtain", "x": x, "y": y, "arg": "closed"} for x, y in CURTAINS]
    phases = []
    for night in (0.0, 1.0):
        for tenth in (0, 2, 4, 6, 8):
            phases.append({"name": f"n{int(night)}_a{tenth}", "climate": {"FLOAT_AMBIENT": tenth / 10, "FLOAT_NIGHT_STRENGTH": night}, "acts": off + shut})
    for tag, intc in (("white", (1.0, 1.0, 1.0)), ("grey", (0.5, 0.5, 0.5)), ("night", (0.105, 0.1125, 0.3875))):
        d = dict(BASE, description=f"Rooms with the curtains shut and the lights off, interior colour {intc}.", phases=phases, climate=dict(D_BASE),
                 climate_colours={"COLOR_GLOBAL_LIGHT": {"ext": (1, 1, 1), "int": intc, "alpha": (1.0, 1.0)}}, settle_frames=420, dark=True,
                 vis={"radius": 9, "zmin": 0, "zmax": 0})
        d.update(DAY_BOX)
        d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
        d.pop("clock")
        (HERE / f"r_lt_in_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def machine_scenes():
    """A vehicle added by the server on the empty field at night (a car script, battery full) and its headlights switched on from the client: with no driver and the engine as the game leaves it."""
    px, py = FIELD
    phases = [{"name": "plain"}, {"name": "headlights", "acts": [{"kind": "vehicle", "x": px + 3, "y": py - 2, "arg": "on"}]}]
    d = dict(BASE, description="A vehicle on the empty field at night, headlights switched on in the second phase.", phases=phases, x=px, y=py, facing="E", player="visible", hour=12.0,
             objects=[{"kind": "vehicle", "x": px + 3, "y": py - 2, "z": 0, "arg": "Base.CarNormal"}],
             climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS, settle_frames=600, vis={"radius": 14, "zmin": 0, "zmax": 0}, dark=True)
    d.pop("clock")
    (HERE / "r_lt_machine.json").write_text(json.dumps(d, indent=1) + "\n")


def alpha_scenes():
    """The climate colour has an alpha as well as red, green and blue (0.8 on the exterior at night). Does it change the ground light? Exterior alpha 0 to 1.5 at the night state
    (colour 0.31 grey) and at a lit-ground state (colour white, ambient 0.25), then the interior alpha."""
    for tag, climate, ext in (("n", NIGHT_CLIMATE, (0.31, 0.31, 0.31)), ("d", REST, (1.0, 1.0, 1.0))):
        for al in (0.0, 0.4, 0.8, 1.0, 1.5):
            extra = dict(DAY_BOX)
            extra["climate_colours"] = {"COLOR_GLOBAL_LIGHT": {"ext": ext, "int": (0.105, 0.1125, 0.3875), "alpha": (al, 0.4)}}
            held(f"r_lt_al_{tag}_{int(al * 10):02d}", f"Exterior alpha {al}, colour {ext}.", dict(climate), **extra)
    for al in (0.0, 0.4, 1.0):
        extra = dict(DAY_BOX)
        extra["climate_colours"] = {"COLOR_GLOBAL_LIGHT": {"ext": (0.31, 0.31, 0.31), "int": (0.105, 0.1125, 0.3875), "alpha": (0.8, al)}}
        held(f"r_lt_ai_{int(al * 10):02d}", f"Interior alpha {al}.", dict(NIGHT_CLIMATE), **extra)


def season_pair_scene():
    """r_doorway (lighting off) with the desaturation value overridden to its July start value, to be run in a January and an October world next to the natural r_doorway:
    the same world, the same vegetation, only the desaturation differs."""
    d = json.loads((HERE / "r_doorway.json").read_text())
    d["description"] = "r_doorway with the desaturation value overridden to 0.038."
    d["climate"] = {"FLOAT_DESATURATION": 0.038}
    (HERE / "r_lt_m_d038.json").write_text(json.dumps(d, indent=1) + "\n")
    for tag, v in (("d360", 0.36), ("d100", 1.0)):
        d2 = dict(d, description=f"r_doorway with the desaturation value overridden to {v}.", climate={"FLOAT_DESATURATION": v})
        (HERE / f"r_lt_m_{tag}.json").write_text(json.dumps(d2, indent=1) + "\n")


def sprite_desat_scenes():
    """r_sprites (26 pack sprites on the empty frame, lighting off) with the desaturation float 0, 0.35 and 1.0: the final pass against the climate."""
    base = json.loads((HERE / "r_sprites.json").read_text())
    for tag, v in (("d00", 0.0), ("d35", 0.35), ("d100", 1.0)):
        d = dict(base, description=f"r_sprites with the desaturation float at {v}.", climate={"FLOAT_DESATURATION": v})
        (HERE / f"r_lt_spr_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def torch_scene():
    """A hand torch on the empty field at night, the ground at four light levels (ambient 0 to 0.3 with the white colour), facing east and north, the view box 22 squares wide."""
    for facing in ("E", "N"):
        phases = [{"name": f"a{k}", "climate": {"FLOAT_AMBIENT": k / 10}, "acts": [{"kind": "torch", "arg": "on"}]} for k in (0, 1, 2, 3)]
        d = dict(BASE, description=f"A hand torch on the empty field, facing {facing}.", phases=phases, x=FIELD[0], y=FIELD[1], facing=facing, player="visible", hour=12.0,
                 climate=dict(D_BASE, FLOAT_NIGHT_STRENGTH=1.0), climate_colours=WHITE, settle_frames=420, vis={"radius": 22, "zmin": 0, "zmax": 0}, dark=True)
        d.pop("clock")
        (HERE / f"r_lt_torch_{facing}.json").write_text(json.dumps(d, indent=1) + "\n")


def weather_natural_scenes():
    """The game's own weather: rain and snow started on the server with the clock free (run with --sandbox DayLength=1: a game hour is 37.5 s, the weather needs about 90 game minutes
    to build up and the client's numbers lag by a packet or two). Two noon scenes (the ground is at its cap then) and two dusk scenes with a trace (the ground falls through the ramp
    while the weather builds)."""
    for tag, spec in (("rain", "rain:0.6"), ("snow", "snow:1.0")):
        d = dict(BASE, description=f"Forced weather {spec} at hour 10, natural climate.", hour=10.0, weather=spec, clock="free", settle_frames=9000, phases=[{"name": "lit"}])
        d.update(DAY_BOX)
        (HERE / f"r_lt_nw_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")
        d = dict(BASE, description=f"Forced weather {spec} from hour 19.5, traced through the dusk.", hour=19.5, weather=spec, clock="free", settle_frames=9500, phases=[{"name": "dusk"}],
                 trace=150, trace_box={"radius": 9, "z": 0}, dark=True)
        d.update(DAY_BOX)
        (HERE / f"r_lt_nd_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")
    d = dict(BASE, description="Natural hour 10, nothing forced, the same position.", hour=10.0, weather="natural", clock="free", settle_frames=3000, phases=[{"name": "lit"}])
    d.update(DAY_BOX)
    (HERE / "r_lt_nw_clear.json").write_text(json.dumps(d, indent=1) + "\n")
    d = dict(BASE, description="Natural dusk from hour 19.5, nothing forced, traced.", hour=19.5, weather="natural", clock="free", settle_frames=9500, phases=[{"name": "dusk"}],
             trace=150, trace_box={"radius": 9, "z": 0}, dark=True)
    d.update(DAY_BOX)
    (HERE / "r_lt_nd_clear.json").write_text(json.dumps(d, indent=1) + "\n")


def smoothing_scene():
    """Does the ground light follow a jump of the climate values at once? Jumps of ambient and night strength, the ground light traced every 6 frames (run with --hold-s 20)."""
    steps = [(0.1, 0.0), (0.1, 1.0), (0.3, 1.0), (0.3, 0.0), (0.0, 0.0), (0.0, 1.0)]
    phases = [{"name": f"s{i}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}} for i, (a, n) in enumerate(steps)]
    d = dict(BASE, description="Jumps of ambient and night strength on the empty field; trace of the ground light.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N", hour=12.0,
             climate=dict(D_BASE), climate_colours=WHITE, settle_frames=420, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True, trace=6,
             trace_squares=[[FIELD[0] + 2, FIELD[1] - 2, 0], [FIELD[0] + 1, FIELD[1] - 3, 0]])
    d.pop("clock")
    (HERE / "r_lt_smooth.json").write_text(json.dumps(d, indent=1) + "\n")


def smoothing2_scene():
    """Does the night lift of the ground light arrive with a change of the ambient value only? Steps with long holds (run with --hold-s 25): night strength alone, a tiny
    ambient change, ambient alone, both."""
    steps = [(0.0, 0.0), (0.0, 1.0), (0.001, 1.0), (0.0, 1.0), (0.0, 0.0), (0.0, 1.0), (0.3, 1.0), (0.3, 0.0), (0.3, 1.0), (0.5, 0.0)]
    phases = [{"name": f"t{i}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}} for i, (a, n) in enumerate(steps)]
    d = dict(BASE, description="Steps of ambient and night strength on the empty field with long holds; trace of the ground light.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N",
             hour=12.0, climate=dict(D_BASE), climate_colours=WHITE, settle_frames=420, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True, trace=12,
             trace_squares=[[FIELD[0] + 2, FIELD[1] - 2, 0]])
    d.pop("clock")
    (HERE / "r_lt_smooth2.json").write_text(json.dumps(d, indent=1) + "\n")


def field_reference_scene():
    """The empty field with the lighting off, for the pictures of the sweep (same camera and facing as r_lt_sweep)."""
    d = dict(BASE, description="The empty field, lighting off (reference for the ground-light sweep).", phases=[{"name": "off"}], x=FIELD[0], y=FIELD[1], facing="N", hour=12.0,
             climate=dict(D_BASE, FLOAT_DESATURATION=0.0), climate_colours=WHITE, settle_frames=420, vis={"radius": 6, "zmin": 0, "zmax": 0},
             debug_options={"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False})
    d.pop("clock")
    (HERE / "r_lt_field_off.json").write_text(json.dumps(d, indent=1) + "\n")


def window_scenes():
    """Daylight in the house of the doorway scene: the room lights off, then curtains closed, inner doors opened, one change at a time, at a lit-ground day (white colour, ambient 0.4)."""
    off = [{"kind": "switch", "x": x, "y": y, "arg": "off"} for x, y in HOUSE_LIGHTS]
    phases = [{"name": "dark_rooms", "acts": list(off)}]
    for x, y in CURTAINS:
        phases.append({"name": f"curtain_closed_{x}_{y}", "acts": off + [{"kind": "curtain", "x": x, "y": y, "arg": "closed"}]})
    phases.append({"name": "curtains_all_closed", "acts": off + [{"kind": "curtain", "x": x, "y": y, "arg": "closed"} for x, y in CURTAINS]})
    for x, y in INNER_DOORS:
        phases.append({"name": f"door_open_{x}_{y}", "acts": off + [{"kind": "door", "x": x, "y": y, "arg": "open"}]})
    phases.append({"name": "front_door_open", "acts": off + [{"kind": "door", "x": 10700, "y": 9383, "arg": "open"}]})
    phases.append({"name": "front_door_closed", "acts": off + [{"kind": "door", "x": 10700, "y": 9383, "arg": "closed"}]})
    phases.append({"name": "lights_on", "acts": [{"kind": "switch", "x": x, "y": y, "arg": "on"} for x, y in HOUSE_LIGHTS]})
    for tag, climate, colours, dark in (("day", dict(D_BASE, FLOAT_AMBIENT=0.4), WHITE, False), ("night", dict(NIGHT_CLIMATE), NIGHT_COLOURS, True)):
        d = dict(BASE, description=f"The house at {tag}: curtains, inner doors, the front door and the room lights.", phases=phases, climate=climate, climate_colours=colours,
                 settle_frames=420, dark=dark, vis={"radius": 9, "zmin": 0, "zmax": 0})
        d.update(DAY_BOX)
        d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
        d.pop("clock")
        (HERE / f"r_lt_win_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def vision_night_scenes():
    """The open-field cone scenes of vision.md at a real night (the clock free at hour 1.0, DayLength 27, no overrides but the clear weather), so the darkness term
    of the cone value has a dark square under the player; with the Night Vision trait and, in another run, the Eagle Eyed trait; and a dusk hour."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(clock="free", dark=True)
    for name, hour, traits, settle in (("base", 1.0, [], 3000), ("nv", 1.0, ["NIGHT_VISION"], 900), ("ee", 1.0, ["EAGLE_EYED"], 3000)):
        d = dict(base, hour=hour, traits=traits, settle_frames=settle, description=f"Open field at hour {hour}, clock free, traits {traits}: the cone read from the can-see flags.")
        (HERE / f"r_lt_vn_{name}.json").write_text(json.dumps(d, indent=1) + "\n")
    for name, hour in (("dusk", 23.0), ("dawn", 5.5)):
        d = dict(base, hour=hour, traits=[], settle_frames=3000, description=f"Open field at hour {hour}, clock free: the cone read from the can-see flags.")
        (HERE / f"r_lt_vn_{name}.json").write_text(json.dumps(d, indent=1) + "\n")


def cone_grid_scenes():
    """The cone value against the ground light: the open-field vision scene (radius 14) with the white colour and 13 states of ambient and night strength, one phase each.
    plain: no trait; ee: Eagle Eyed (run after plain in the same run); nv: Night Vision (a run of its own)."""
    states = [(a / 10, 0.0) for a in range(0, 5)] + [(a / 10, 1.0) for a in range(0, 4)] + [(0.0, 0.5), (0.2, 0.5), (0.0, 0.25), (0.0, 0.75)]
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, climate=dict(D_BASE), climate_colours=WHITE, phase_settle=240, settle_frames=420)
    phases = [{"name": f"a{int(round(a * 100)):03d}_n{int(n * 100):03d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}} for a, n in states]
    for tag, traits in (("plain", []), ("ee", ["EAGLE_EYED"]), ("nv", ["NIGHT_VISION"])):
        d = dict(base, phases=phases, traits=traits, description=f"Cone value against ground light, traits {traits}.")
        (HERE / f"r_lt_vc_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def cone_ground_scenes():
    """The cone value against the ground light over the whole range of ground bytes: the open-field vision scene with the colour a grey of 0.15 to 1.0 (scene level) and four ambient values
    (phases), so the ground reads from about 11 to 255. One bright phase first so every dark phase starts from the same state."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420)
    for grey in (0.15, 0.3, 0.5, 0.7):
        phases = []
        for a in (0.0, 0.1, 0.2, 0.3):
            phases.append({"name": f"bright_{int(a * 10)}", "climate": {"FLOAT_AMBIENT": 0.5, "FLOAT_NIGHT_STRENGTH": 0.0}})
            phases.append({"name": f"a{int(a * 10)}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": 0.0}})
        d = dict(base, phases=phases, climate_colours={"COLOR_GLOBAL_LIGHT": {"ext": (grey, grey, grey), "int": (1, 1, 1)}},
                 description=f"Cone value against ground light, colour grey {grey}.")
        (HERE / f"r_lt_vg_{int(grey * 100):02d}.json").write_text(json.dumps(d, indent=1) + "\n")


BLACK = {"COLOR_GLOBAL_LIGHT": {"ext": (0, 0, 0), "int": (1, 1, 1), "alpha": (1.0, 1.0)}}


def torch_law_scenes():
    """Held light items on the empty field with the ground at 0 (the exterior colour black at alpha 1), the player visible and facing east: the item's own light only.
    r_lt_tl: the item types (full charge), the hands, off, and the charge left; r_lt_tlf: the long-range torch and the penlight (view box 28 wide); r_lt_tdrain: the charge
    over a long hold; r_lt_tlg: the same item over a lit ground (ambient 0.25 white)."""
    items = ["Base.HandTorch", "Base.FlashLight_AngleHead", "Base.PenLight", "Base.Flashlight_Crafted", "Base.Lighter", "Base.LighterDisposable", "Base.CandleLit",
             "Base.Lantern_HurricaneLit", "Base.Lantern_Propane", "Base.Lantern_CraftedElectric"]

    def ph(name, arg):
        return {"name": name, "acts": [{"kind": "light", "arg": arg}]}
    phases = [{"name": "plain"}] + [ph(i.split(".")[1].lower(), f"{i};primary") for i in items]
    phases += [ph("handtorch_off", "Base.HandTorch;primary;;off"), ph("handtorch_secondary", "Base.HandTorch;secondary"), ph("handtorch_both", "Base.HandTorch;both")]
    phases += [ph(f"handtorch_c{int(c * 100):03d}", f"Base.HandTorch;primary;{c}") for c in (1.0, 0.75, 0.5, 0.25, 0.1, 0.05, 0.02, 0.0)]
    base = dict(BASE, x=FIELD[0], y=FIELD[1], facing="E", player="visible", hour=12.0, zoom=2.0, climate=dict(D_BASE), climate_colours=BLACK, settle_frames=420, dark=True, black_ok=True)
    base.pop("clock")
    (HERE / "r_lt_tl.json").write_text(json.dumps(dict(base, phases=phases, vis={"radius": 18, "zmin": 0, "zmax": 0},
                                                       description="Held light items over a black ground, facing east."), indent=1) + "\n")
    far = [ph("torch", "Base.Torch;primary"), ph("handtorch", "Base.HandTorch;primary"), ph("penlight", "Base.PenLight;primary"), ph("torch_c050", "Base.Torch;primary;0.5")]
    (HERE / "r_lt_tlf.json").write_text(json.dumps(dict(base, zoom=2.5, phases=far, vis={"radius": 28, "zmin": 0, "zmax": 0}, description="The long torch, facing east, view box 57 wide."), indent=1) + "\n")
    drain = [ph("handtorch", "Base.HandTorch;primary"), ph("torch", "Base.Torch;primary"), ph("penlight", "Base.PenLight;primary"), ph("lighter", "Base.Lighter;primary")]
    (HERE / "r_lt_tdrain.json").write_text(json.dumps(dict(base, phases=drain, phase_settle=3000, vis={"radius": 4, "zmin": 0, "zmax": 0},
                                                           description="Charge of held light items over 3000 frames."), indent=1) + "\n")
    lit = [{"name": f"a{k}", "climate": {"FLOAT_AMBIENT": k / 10}, "climate_colours": WHITE, "acts": [{"kind": "light", "arg": "Base.HandTorch;primary"}]} for k in (0, 1, 2, 3, 4)]
    (HERE / "r_lt_tlg.json").write_text(json.dumps(dict(base, phases=lit, climate_colours=WHITE, vis={"radius": 18, "zmin": 0, "zmax": 0},
                                                        description="The hand torch over lit ground (white colour, ambient 0 to 0.4)."), indent=1) + "\n")


def cone_darkness_scenes():
    """What the cone's darkness term reads (R-darkness), on the open field of the vision scenes, one phase per state, read from the can-see flags.
    r_lt_cd_g: the colour a grey of 0.3 to 1.0 with the exterior alpha 1 and 0.8, ambient 0 to 0.5 (night strength 0, daylight and global intensity at the base values);
    r_lt_cd_f: white colour, ambient 0 and 0.25, the night strength, daylight strength and global intensity moved over their ranges;
    r_lt_cd_c: coloured light (unequal channels, the interior colour) at ambient 0.2, 0.3 and 0.4."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)

    def phase(name, climate=None, ext=(1, 1, 1), alpha=1.0, inner=(1, 1, 1), ialpha=1.0):
        return {"name": name, "climate": dict(climate or {}), "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": ext, "int": inner, "alpha": (alpha, ialpha)}}}

    def tag(v):
        return f"{int(round(v * 1000)):04d}"
    phases = []
    for alpha in (1.0, 0.8):
        for grey in (0.3, 0.5, 0.7, 0.85, 1.0):
            for amb in (0.0, 0.1, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5):
                phases.append(phase(f"g{tag(grey)}_al{tag(alpha)}_a{tag(amb)}", {"FLOAT_AMBIENT": amb, "FLOAT_NIGHT_STRENGTH": 0.0}, (grey,) * 3, alpha))
    phases.append(phases[0] | {"name": "repeat_first"})
    (HERE / "r_lt_cd_g.json").write_text(json.dumps(dict(base, phases=phases, description="Cone darkness term against grey colour, alpha and ambient."), indent=1) + "\n")
    phases = []
    for amb in (0.0, 0.25):
        for n in (0.0, 0.5, 1.0):
            for d in (0.0, 0.5, 1.0):
                for i in (0.0, 0.4, 0.5, 1.0):
                    phases.append(phase(f"a{tag(amb)}_n{tag(n)}_d{tag(d)}_i{tag(i)}", {"FLOAT_AMBIENT": amb, "FLOAT_NIGHT_STRENGTH": n, "FLOAT_DAYLIGHT_STRENGTH": d,
                                                                                       "FLOAT_GLOBAL_LIGHT_INTENSITY": i}))
    phases.append(phases[0] | {"name": "repeat_first"})
    (HERE / "r_lt_cd_f.json").write_text(json.dumps(dict(base, phases=phases, description="Cone darkness term against night, daylight and global intensity."), indent=1) + "\n")
    phases = []
    cols = {"red": (1, 0, 0), "green": (0, 1, 0), "blue": (0, 0, 1), "r7": (0.7, 0.3, 0.5), "g7": (0.3, 0.7, 0.5), "b7": (0.5, 0.3, 0.7), "white": (1, 1, 1)}
    for amb in (0.2, 0.3, 0.4):
        for name, ext in cols.items():
            phases.append(phase(f"{name}_a{tag(amb)}", {"FLOAT_AMBIENT": amb, "FLOAT_NIGHT_STRENGTH": 0.0}, ext))
        for name, inner in (("intblack", (0, 0, 0)), ("intgrey", (0.5, 0.5, 0.5))):
            phases.append(phase(f"{name}_a{tag(amb)}", {"FLOAT_AMBIENT": amb, "FLOAT_NIGHT_STRENGTH": 0.0}, (1, 1, 1), 1.0, inner))
    (HERE / "r_lt_cd_c.json").write_text(json.dumps(dict(base, phases=phases, description="Cone darkness term against unequal colour channels and the interior colour."), indent=1) + "\n")


def history_scenes():
    """R-history: the night lift of the ground law (ambient 0, night strength 1, white colour: 105) read three times in one run, with a free-clock night scene between them
    (r_lt_hist_a, then r_lt_probe_0000 or r_lt_id_0_none, then r_lt_hist_b, then another free-clock scene, then r_lt_hist_c)."""
    phases = [{"name": "n1", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0}}, {"name": "n0", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 0.0}},
              {"name": "n1b", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0}}]
    for tag in "abc":
        d = dict(BASE, description="Night lift read before and after free-clock scenes.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N", hour=12.0, climate=dict(D_BASE),
                 climate_colours=WHITE, settle_frames=420, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True, black_ok=True)
        d.pop("clock")
        (HERE / f"r_lt_hist_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def cone_darkness_scenes2():
    """The darkness term against the daylight strength (R-darkness, second grid): r_lt_ce_d: white colour, ambient 0, the daylight strength 0 to 1 in steps of 0.1; r_lt_ce_g: grey 0.15 to 0.7
    with alpha 1 and 0.8 at ambient 0 over five daylight strengths (ground 11 to 76); r_lt_ce_a: white colour, ambient 0.1 to 0.5 over five daylight strengths; r_lt_ce_n: the game's own
    night (colour 0.31 grey with alpha 0.8, global intensity 0.4) with the daylight strength moved."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)

    def phase(name, amb, day, grey=1.0, alpha=1.0, night=0.0, glob=0.5):
        return {"name": name, "climate": {"FLOAT_AMBIENT": amb, "FLOAT_NIGHT_STRENGTH": night, "FLOAT_DAYLIGHT_STRENGTH": day, "FLOAT_GLOBAL_LIGHT_INTENSITY": glob},
                "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": (grey,) * 3, "int": (1, 1, 1), "alpha": (alpha, 1.0)}}}

    def tag(v):
        return f"{int(round(v * 1000)):04d}"

    def write(name, phases, text):
        phases.append(dict(phases[0], name="repeat_first"))
        (HERE / f"{name}.json").write_text(json.dumps(dict(base, phases=phases, description=text), indent=1) + "\n")
    write("r_lt_ce_d", [phase(f"d{tag(d / 10)}", 0.0, d / 10) for d in range(0, 11)], "Darkness term against the daylight strength, white colour, ambient 0.")
    write("r_lt_ce_g", [phase(f"g{tag(g)}_al{tag(al)}_d{tag(d)}", 0.0, d, g, al) for g in (0.15, 0.3, 0.5, 0.7) for al in (1.0, 0.8) for d in (0.0, 0.25, 0.5, 0.75, 1.0)],
          "Darkness term against grey colour, alpha and daylight strength at ambient 0.")
    write("r_lt_ce_a", [phase(f"d{tag(d)}_a{tag(a)}", a, d) for d in (0.0, 0.25, 0.5, 0.75, 1.0) for a in (0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5)],
          "Darkness term against ambient and daylight strength, white colour.")
    write("r_lt_ce_n", [phase(f"n_d{tag(d)}", 0.0, d, 0.31, 0.8, 1.0, 0.4) for d in (0.0, 0.25, 0.5)] + [phase("n_glob5", 0.0, 0.0, 0.31, 0.8, 1.0, 0.5)],
          "Darkness term in the game's own night colours with the daylight strength moved.")


def cone_colour_scene():
    """The darkness term against the three channels of the ground light (R-darkness, third grid): ambient 0.4, daylight strength 0.5, the colour with each non-empty subset of channels
    at 0.65, 0.8 and 1.0 and the six orderings of (1.0, 0.7, 0.4); the cone is read from the can-see flags and the ground channels from the player's square."""
    import itertools
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE, FLOAT_AMBIENT=0.4), phase_settle=240, settle_frames=420, climate_colours=WHITE)
    phases = []
    for level in (1.0, 0.8, 0.65):
        for mask in range(1, 8):
            ext = tuple(level if mask >> i & 1 else 0.0 for i in range(3))
            phases.append({"name": f"c{int(level * 100):03d}_m{mask}", "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": ext, "int": (1, 1, 1), "alpha": (1.0, 1.0)}}})
    for k, perm in enumerate(itertools.permutations((1.0, 0.7, 0.4))):
        phases.append({"name": f"perm{k}", "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": perm, "int": (1, 1, 1), "alpha": (1.0, 1.0)}}})
    phases.append(dict(phases[0], name="repeat_first"))
    (HERE / "r_lt_cc.json").write_text(json.dumps(dict(base, phases=phases, description="Darkness term against the ground light's channels."), indent=1) + "\n")


def cone_history_scene():
    """Does the cone's darkness term remember the light it came from? White colour, daylight strength 0.5, night strength 0: bright (ambient 0.5) phases between runs of identical
    dark-ish phases (ambient 0.1, 0, 0.2) and ascending runs, so the term at one state can be read after different histories."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)
    seq = [0.5] + [0.1] * 6 + [0.5] + [0.0] * 3 + [0.1] * 3 + [0.5] + [0.2] * 3 + [0.5, 0.1, 0.15, 0.2, 0.25, 0.3, 0.1, 0.5, 0.1, 0.5, 0.0, 0.5, 0.15]
    phases = [{"name": f"s{i:02d}_a{int(round(a * 1000)):04d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": 0.0}} for i, a in enumerate(seq)]
    (HERE / "r_lt_ch.json").write_text(json.dumps(dict(base, phases=phases, description="Cone darkness term after different histories."), indent=1) + "\n")


def cone_trigger_scene():
    """What makes the cone's darkness term change its reading? After a jump from bright to ambient 0.2 the term sat at 0.172 (steady value 0.358) through identical phases: a tiny change of the
    ambient value, a move of the player by one square, a change of the colour's alpha, and a change of the night strength are tried one at a time from that state."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)
    x, y = base["x"], base["y"]

    def ph(name, a, n=0.0, **extra):
        d = {"name": name, "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}}
        d.update(extra)
        return d
    wh = lambda al: {"COLOR_GLOBAL_LIGHT": {"ext": (1, 1, 1), "int": (1, 1, 1), "alpha": (al, 1.0)}}
    phases = [ph("t00_bright", 0.5), ph("t01_a200", 0.2), ph("t02_a200", 0.2), ph("t03_a2001", 0.2001), ph("t04_a200", 0.2), ph("t05_a202", 0.202), ph("t06_a190", 0.19),
              ph("t07_a200", 0.2), ph("t08_a300", 0.3), ph("t09_a200", 0.2), ph("t10_bright", 0.5), ph("t11_a200", 0.2), ph("t12_bright", 0.5), ph("t13_a200_moved", 0.2, px=x + 1, py=y),
              ph("t14_a200_back", 0.2, px=x, py=y), ph("t15_bright", 0.5), ph("t16_a200", 0.2), ph("t17_a200_alpha9", 0.2, climate_colours=wh(0.9)), ph("t18_a200_alpha10", 0.2, climate_colours=wh(1.0)),
              ph("t19_bright", 0.5), ph("t20_a200", 0.2), ph("t21_a200_n10", 0.2, n=1.0), ph("t22_a200_n0", 0.2, n=0.0), ph("t23_bright", 0.5), ph("t24_a200", 0.2)]
    (HERE / "r_lt_ct.json").write_text(json.dumps(dict(base, phases=phases, description="What changes the cone's darkness reading."), indent=1) + "\n")


def night_darkness_scene():
    """The ground law under the sandbox option 'darkness during night' (1 to 4, default 3; run with --sandbox NightDarkness=K): ambient 0 to 0.5 in steps of 0.05 at night strength 0
    and 1, white colour, the empty field."""
    phases = [{"name": f"n{int(n)}_a{int(round(a * 100)):02d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}} for n in (0.0, 1.0) for a in [i * 0.05 for i in range(0, 11)]]
    d = dict(BASE, description="Ground light law sweep for a sandbox night darkness.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N", hour=12.0,
             climate=dict(D_BASE), climate_colours=WHITE, settle_frames=420, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True, black_ok=True)
    d.pop("clock")
    (HERE / "r_lt_ndw.json").write_text(json.dumps(d, indent=1) + "\n")


def torch_drain_scene():
    """The charge of held light items over a long hold with the clock FREE (the held clock stops the drain): each item for 3000 frames, the charge read at the start and the end of the phase
    (`lightitem` rows). Run it with --sandbox DayLength=27 and again with DayLength=1 to see whether the drain follows game time."""
    def ph(name, arg):
        return {"name": name, "acts": [{"kind": "light", "arg": arg}]}
    items = ["Base.HandTorch", "Base.Torch", "Base.PenLight", "Base.FlashLight_AngleHead", "Base.Lighter", "Base.CandleLit", "Base.Lantern_Propane", "Base.Lantern_HurricaneLit", "Base.Flashlight_Crafted"]
    phases = [ph(i.split(".")[1].lower(), f"{i};primary;1.0") for i in items]
    d = dict(BASE, description="Charge of held light items over 3000 frames with a free clock.", phases=phases, x=FIELD[0], y=FIELD[1], facing="E", player="visible", hour=12.0,
             settle_frames=420, phase_settle=3000, vis={"radius": 4, "zmin": 0, "zmax": 0}, dark=True, black_ok=True)
    (HERE / "r_lt_tdrain2.json").write_text(json.dumps(d, indent=1) + "\n")


def cone_adapt_scene():
    """Does the cone's darkness term adapt with game time? The clock runs (free) here; the held-clock runs left the term at a value fixed by the jump from bright light. A bright phase,
    then twelve identical phases at ambient 0.2 (ground 163), the same at ambient 0, then bright again and ambient 0.2 once."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, clock="free", climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)
    seq = [0.5] + [0.2] * 12 + [0.5] + [0.0] * 8 + [0.5, 0.2]
    phases = [{"name": f"s{i:02d}_a{int(round(a * 1000)):04d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": 0.0}} for i, a in enumerate(seq)]
    (HERE / "r_lt_ad.json").write_text(json.dumps(dict(base, phases=phases, description="Cone darkness term with a free clock."), indent=1) + "\n")


def cone_stale_scenes():
    """Why do the phases `a000_n100`, `a000_n050` and `a000_n025` of r_lt_vc_plain print the previous phase's cone? The same transitions repeated (identical phases after them, the ambient
    change without a night strength change, a long phase), the square in front and the player's square listed every phase."""
    base = json.loads((HERE / "r_lt_vc_plain.json").read_text())
    seq = [(0.4, 0.0), (0.0, 1.0), (0.0, 1.0), (0.0, 1.0), (0.4, 0.0), (0.0, 0.0), (0.0, 0.0), (0.3, 1.0), (0.0, 0.5), (0.0, 0.5), (0.0, 0.5), (0.2, 0.5), (0.0, 0.25), (0.0, 0.25)]
    phases = [{"name": f"p{i:02d}_a{int(round(a * 100)):03d}_n{int(round(n * 100)):03d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": n}} for i, (a, n) in enumerate(seq)]
    for tag, settle in (("", 240), ("long", 900)):
        (HERE / f"r_lt_st{tag}.json").write_text(json.dumps(dict(base, phases=phases, phase_settle=settle, description="Stale cone readings: repeated transitions."), indent=1) + "\n")


def cone_weights_scene():
    """The brightness weights of the cone's darkness term, measured directly (vision.md V16b): the daylight strength 0 (no cap), ambient 0.4 (white ground 249), and a test light
    (a single channel or a grey at levels 1.0, 0.8, 0.6, 0.4) preceded by a bright reset (white: S falls to its rest value) and, in a second pass, by a dark reset (black: S climbs to
    near 1), so the dead band leaves S 0.09 to 0.1 below the target in one pass and above it in the other. The channel of the colour that reaches the listing's red is the colour's blue."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE, FLOAT_AMBIENT=0.4, FLOAT_DAYLIGHT_STRENGTH=0.0), phase_settle=240, settle_frames=420, climate_colours=WHITE)

    def col(name, ext):
        return {"name": name, "climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": ext, "int": (1, 1, 1), "alpha": (1.0, 1.0)}}}
    tests = []
    for level in (1.0, 0.8, 0.6, 0.4):
        lv = int(level * 100)
        # listing red = colour blue, listing green = colour green, listing blue = colour red
        tests += [(f"R{lv}", (0, 0, level)), (f"G{lv}", (0, level, 0)), (f"B{lv}", (level, 0, 0)), (f"W{lv}", (level, level, level))]
    tests += [("RG100", (0, 1, 1)), ("RG60", (0, 0.6, 0.6)), ("GB100", (1, 1, 0)), ("RB100", (1, 0, 1))]
    phases = []
    for name, ext in tests:
        phases += [col(f"rb_{name}_up", (1, 1, 1)), col(f"t_{name}_up", ext)]
    for name, ext in tests:
        phases += [col(f"rd_{name}_down", (0, 0, 0)), col(f"t_{name}_down", ext)]
    (HERE / "r_lt_cw.json").write_text(json.dumps(dict(base, phases=phases, description="Direct measure of the cone darkness brightness weights."), indent=1) + "\n")


def cone_cadence_scene():
    """How fast does the smoothed darkness move (V16c: a tenth of the gap per update)? The listing of the 25 by 25 squares round the player is written every 3 frames (trace), so the
    cone boundary can be read as a time series next to the ground light of the player's square: white light (ambient 0.4) and black light (the exterior colour black), alternating,
    daylight strength 0 (no cap). Run with --hold-s 4."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE, FLOAT_AMBIENT=0.4, FLOAT_DAYLIGHT_STRENGTH=0.0), phase_settle=300, settle_frames=420, climate_colours=WHITE,
                trace=3, trace_box={"radius": 12, "z": 0})
    white = {"COLOR_GLOBAL_LIGHT": {"ext": (1, 1, 1), "int": (1, 1, 1), "alpha": (1.0, 1.0)}}
    black = {"COLOR_GLOBAL_LIGHT": {"ext": (0, 0, 0), "int": (1, 1, 1), "alpha": (1.0, 1.0)}}
    phases = [{"name": f"c{i}_{tag}", "climate_colours": col} for i, (tag, col) in enumerate([("white", white), ("black", black), ("white", white), ("black", black), ("white", white)])]
    (HERE / "r_lt_cad.json").write_text(json.dumps(dict(base, phases=phases, description="The smoothed darkness as a time series."), indent=1) + "\n")


def cone_trait_scenes():
    """What the Night Vision and Eagle Eyed traits add to the cone value (V16d): daylight strength 0, 0.25, 0.5, 0.75, 1 against night strength 0, 0.5, 1 at ambient 0, each test phase after a
    bright reset phase of the same daylight strength (so the smoothed darkness starts from its rest value). r_lt_tn_nv, r_lt_tn_ee and r_lt_tn_p (no trait, the same states)."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, black_ok=True, climate=dict(D_BASE), phase_settle=240, settle_frames=420, climate_colours=WHITE)
    phases = []
    for d in (0.0, 0.25, 0.5, 0.75, 1.0):
        for n in (0.0, 0.5, 1.0):
            tag = f"d{int(d * 100):03d}_n{int(n * 100):03d}"
            phases.append({"name": f"rb_{tag}", "climate": {"FLOAT_AMBIENT": 0.5, "FLOAT_NIGHT_STRENGTH": 0.0, "FLOAT_DAYLIGHT_STRENGTH": d}})
            phases.append({"name": f"t_{tag}", "climate": {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": n, "FLOAT_DAYLIGHT_STRENGTH": d}})
    for tag, traits in (("nv", ["NIGHT_VISION"]), ("ee", ["EAGLE_EYED"]), ("p", [])):
        (HERE / f"r_lt_tn_{tag}.json").write_text(json.dumps(dict(base, phases=phases, traits=traits, description=f"Cone value against daylight and night strength, traits {traits}."), indent=1) + "\n")


def street_scenes():
    """Street lamps (map objects, lit at night with grid power), the fireplace object and a two-storey stair tower. r_lt_street: the player at 10640, 9311 beside the street lamp west of the
    empty field, at night (ground 32): the grid on, the grid off, a generator beside; r_lt_fpl: a fireplace with a lit fire on the empty field (fuel 100, 20, 0); r_lt_up2: the stair tower of
    r_vis_levels (12113, 1445): the player on levels 0 and 1, both listed, ground states and the room lights."""
    phases = [{"name": "grid_on"}, {"name": "grid_off", "acts": [{"kind": "power", "arg": "off"}]},
              {"name": "grid_off_gen", "acts": [{"kind": "power", "arg": "off"}, {"kind": "generator", "x": 10642, "y": 9311, "arg": "on"}]}]
    d = dict(BASE, description="Street lamp at night with the grid on, off and a generator.", phases=phases, x=10640, y=9311, facing="E", climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS,
             settle_frames=420, dark=True, black_ok=True, vis={"radius": 14, "zmin": 0, "zmax": 0})
    d.pop("clock")
    (HERE / "r_lt_street.json").write_text(json.dumps(d, indent=1) + "\n")
    spots = []
    phases = [{"name": f"fuel{f:03d}", "acts": [{"kind": "fireplace", "x": FIELD[0] + 3, "y": FIELD[1], "arg": f"fixtures_fireplaces_01_0;{f};1"}]} for f in (100, 20, 0)]
    d = dict(BASE, description="A fireplace object with a fire on the empty field at night.", phases=phases, x=FIELD[0], y=FIELD[1], facing="E", climate=dict(NIGHT_CLIMATE),
             climate_colours=NIGHT_COLOURS, settle_frames=420, dark=True, black_ok=True, vis={"radius": 10, "zmin": 0, "zmax": 0})
    d.pop("clock")
    (HERE / "r_lt_fpl.json").write_text(json.dumps(d, indent=1) + "\n")
    phases = [{"name": f"a{k}", "climate": {"FLOAT_AMBIENT": k / 10}} for k in (0, 2, 4)]
    for z, (x, y) in ((1, (12118, 1441)), (0, (12113, 1445))):
        d = dict(BASE, description=f"The stair tower, player on level {z}, ground states.", phases=phases, x=x, y=y, z=z, facing="N", climate=dict(D_BASE), climate_colours=WHITE,
                 settle_frames=420, dark=True, black_ok=True, vis={"radius": 14, "zmin": 0, "zmax": 3})
        d.pop("clock")
        (HERE / f"r_lt_up2_{z}.json").write_text(json.dumps(d, indent=1) + "\n")


def generator_fuel_scene():
    """A generator with little fuel, with none and with no condition over a long hold with the clock FREE (the generator burns fuel with game time; run with --sandbox DayLength=1: 3,000 frames
    are about 85 game minutes). The room light of the first room is on, the grid off; the room light's square and the generator's own state are read at the end of every phase."""
    sw = [{"kind": "switch", "x": 10694, "y": 9382, "arg": "on"}, {"kind": "power", "arg": "off"}]
    phases = [{"name": name, "acts": sw + [{"kind": "generator", "x": 10702, "y": 9383, "arg": arg}]} for name, arg in
              (("full", "on;100;100"), ("fuel3", "on;3;100"), ("fuel0", "on;0;100"), ("cond0", "on;100;0"), ("full_again", "on;100;100"))]
    d = dict(BASE, description="Generator fuel and condition over a long hold, free clock.", phases=phases, climate=dict(NIGHT_CLIMATE), climate_colours=NIGHT_COLOURS, settle_frames=420,
             phase_settle=3000, dark=True, vis={"radius": 9, "zmin": 0, "zmax": 0})
    d.update(DAY_BOX)
    d["vis"] = {"radius": 9, "zmin": 0, "zmax": 0}
    (HERE / "r_lt_gen4.json").write_text(json.dumps(d, indent=1) + "\n")


def fireplace_fuel_scene():
    """The fireplace object's light against its fuel (0 to 100): fuel 100, 80, 60, 40, 30, 20, 10, 5, 1, 0."""
    phases = [{"name": f"fuel{f:03d}", "acts": [{"kind": "fireplace", "x": FIELD[0] + 3, "y": FIELD[1], "arg": f"fixtures_fireplaces_01_0;{f};1"}]} for f in (100, 80, 60, 40, 30, 20, 10, 5, 1, 0)]
    d = dict(BASE, description="Fireplace fuel sweep at night on the empty field.", phases=phases, x=FIELD[0], y=FIELD[1], facing="E", climate=dict(NIGHT_CLIMATE),
             climate_colours=NIGHT_COLOURS, settle_frames=420, dark=True, black_ok=True, vis={"radius": 10, "zmin": 0, "zmax": 0})
    d.pop("clock")
    (HERE / "r_lt_fpl2.json").write_text(json.dumps(d, indent=1) + "\n")


def cone_dynamics_scene():
    """How fast the cone follows the darkness: one bright phase, ten identical dark phases (ambient 0, night 1, ground 105), four bright phases; the cone is read from the can-see flags of each."""
    base = json.loads((HERE / "r_vis_night_full.json").read_text())
    base.pop("climate", None)
    base.update(hour=12.0, dark=True, climate=dict(D_BASE), climate_colours=WHITE, phase_settle=240, settle_frames=420)
    dark = {"FLOAT_AMBIENT": 0.0, "FLOAT_NIGHT_STRENGTH": 1.0}
    bright = {"FLOAT_AMBIENT": 0.5, "FLOAT_NIGHT_STRENGTH": 0.0}
    phases = [{"name": "b00", "climate": bright}] + [{"name": f"d{i:02d}", "climate": dark} for i in range(1, 11)] + [{"name": f"b{i:02d}", "climate": bright} for i in range(1, 5)]
    d = dict(base, phases=phases, description="Cone value over time after a switch to darkness and back.")
    (HERE / "r_lt_vd.json").write_text(json.dumps(d, indent=1) + "\n")


def identity_scenes():
    """The natural night (clock free at hour 1.0, DayLength 27) with the overrides of the replay added one at a time and cumulatively, each to its natural value:
    which override, if any, changes the ground light."""
    steps = [("none", {}, None), ("amb", {"FLOAT_AMBIENT": 0.0}, None), ("night", {"FLOAT_NIGHT_STRENGTH": 1.0}, None), ("day", {"FLOAT_DAYLIGHT_STRENGTH": 0.0}, None),
             ("glob", {"FLOAT_GLOBAL_LIGHT_INTENSITY": 0.4}, None), ("desat", {"FLOAT_DESATURATION": 0.0394}, None),
             ("colour", {}, {"COLOR_GLOBAL_LIGHT": {"ext": (0.31, 0.31, 0.31), "int": (0.105, 0.1125, 0.3875)}})]
    climate = {}
    for i, (tag, ch, col) in enumerate(steps):
        climate.update(ch)
        extra = dict(DAY_BOX)
        extra["climate"] = dict(climate)
        if col:
            extra["climate_colours"] = col
        d = dict(BASE, description=f"Natural night at hour 1.0, overrides to their natural values: {', '.join(t for t, _, _ in steps[:i + 1])}.", hour=1.0, settle_frames=(3000 if i == 0 else 600),
                 dark=True, phases=[{"name": "lit"}])
        d.update(extra)
        (HERE / f"r_lt_id_{i}_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


def sweep_scenes():
    """Fine sweep of the ground light law on the empty field with the white colour: ambient 0 to 0.7 in steps of 0.025 at night strength 0, 0.5 and 1 (one phase each)."""
    phases = []
    for night in (0.0, 0.5, 1.0):
        for step in range(0, 29):
            a = round(step * 0.025, 4)
            phases.append({"name": f"n{int(night * 10):02d}_a{step:02d}", "climate": {"FLOAT_AMBIENT": a, "FLOAT_NIGHT_STRENGTH": night}})
    d = dict(BASE, description="Ground light law sweep on the empty field, white colour.", phases=phases, x=FIELD[0], y=FIELD[1], facing="N", hour=12.0,
             climate=dict(D_BASE), climate_colours=WHITE, settle_frames=420, vis={"radius": 6, "zmin": 0, "zmax": 0}, dark=True)
    d.pop("clock")
    (HERE / "r_lt_sweep.json").write_text(json.dumps(d, indent=1) + "\n")


def final_pass_scenes():
    """The doorway with the lighting off (the picture still goes through the final pass) and the climate's floats moved one at a time: which of them change the colours."""
    base = json.loads((HERE / "r_doorway.json").read_text())
    tests = {"rest": {}, "des35": {"FLOAT_DESATURATION": 0.35}, "des70": {"FLOAT_DESATURATION": 0.7}, "des100": {"FLOAT_DESATURATION": 1.0}, "des00": {"FLOAT_DESATURATION": 0.0},
             "amb00": {"FLOAT_AMBIENT": 0.0}, "night100": {"FLOAT_NIGHT_STRENGTH": 1.0}, "glob00": {"FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0},
             "glob100": {"FLOAT_GLOBAL_LIGHT_INTENSITY": 1.0}, "day00": {"FLOAT_DAYLIGHT_STRENGTH": 0.0}, "cloud100": {"FLOAT_CLOUD_INTENSITY": 1.0},
             "fog50": {"FLOAT_FOG_INTENSITY": 0.5}, "rain100": {"FLOAT_PRECIPITATION_INTENSITY": 1.0}}
    for tag, ch in tests.items():
        d = dict(base, description=f"r_doorway (lighting off) with {ch}.", climate=dict(dict(REST, FLOAT_CLOUD_INTENSITY=0.0, FLOAT_FOG_INTENSITY=0.0, FLOAT_PRECIPITATION_INTENSITY=0.0, FLOAT_WIND_INTENSITY=0.0), **ch), weather="natural")
        (HERE / f"r_lt_fp_{tag}.json").write_text(json.dumps(d, indent=1) + "\n")


if __name__ == "__main__":
    fireplace_fuel_scene()
    generator_fuel_scene()
    street_scenes()
    cone_trait_scenes()
    cone_cadence_scene()
    cone_weights_scene()
    cone_stale_scenes()
    cone_adapt_scene()
    torch_drain_scene()
    night_darkness_scene()
    cone_trigger_scene()
    generator_range_scene2()
    cone_history_scene()
    cone_colour_scene()
    cone_darkness_scenes2()
    level_scenes()
    generator_range_scene()
    history_scenes()
    torch_law_scenes()
    cone_darkness_scenes()
    cone_ground_scenes()
    season_pair_scene()
    cone_dynamics_scene()
    cone_grid_scenes()
    generator_scene()
    interior_scenes()
    smoothing2_scene()
    machine_scenes()
    location_scenes()
    alpha_scenes()
    sprite_desat_scenes()
    torch_scene()
    weather_natural_scenes()
    smoothing_scene()
    object_scenes()
    field_reference_scene()
    window_scenes()
    vision_night_scenes()
    weather_float_scenes()
    identity_scenes()
    sweep_scenes()
    hour_scenes()
    final_pass_scenes()
    source_scenes()
    replay_scenes()
    law_scenes()
    colour_scenes()
    lamp_scenes()
    one_factor_scenes()
    day_trace()
    probe_scenes()
    override_scenes()
