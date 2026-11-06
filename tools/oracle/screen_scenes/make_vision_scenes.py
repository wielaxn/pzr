#!/usr/bin/env python3
"""Writes the vision-oracle scene files (r_vis_*.json) of spec/render/vision.md, "scenes still to capture".

    python3 tools/oracle/screen_scenes/make_vision_scenes.py

Every scene stands on an empty field at P = (10652, 9311), level 0 (a 29 by 29 box with no wall, fence or solid object but one tree), at noon,
clear weather, no UI, and records the `vis` listing of every phase (flags could see / can see, objects and the open state of doors and
curtains). A phase is one held frame: its tiles are drawn on top of the scene's own and removed again before the next phase. Scenes are held with
--dwell (see tools/oracle/README.md). The facing is N; could-see does not depend on it.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10652, 9311
BASE = {"x": PX, "y": PY, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden",
        "objects": [], "probes": [], "settle_frames": 420, "facing": "N", "vis": {"radius": 14, "zmin": 0, "zmax": 0},
        "debug_options": {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}}

SOLID = "industry_02_129"            # a solid one-square object
WALL_N, WALL_W, WALL_NW = "walls_exterior_house_01_1", "walls_exterior_house_01_0", "walls_exterior_house_01_2"
DOOR_WALL_N, WINDOW_WALL_N = "walls_exterior_house_01_11", "walls_exterior_house_01_9"


def scene(name, description, phases, **extra):
    s = dict(BASE, description=description, phases=phases)
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def tile(dx, dy, sprite, dz=0):
    return {"x": PX + dx, "y": PY + dy, "z": dz, "sprite": sprite}


def rotations(a, b):
    """The same offset turned by 0, 90, 180 and 270 degrees: four obstacles whose shadows point four ways."""
    return [(a, b), (-b, a), (-a, -b), (b, -a)]


def diag(name, sprite, label, near=2, far=6):
    phases = []
    for a in range(near, far + 1):
        for b in range(0, a + 1):
            phases.append({"name": f"{label}_{a}_{b}", "tiles": [tile(dx, dy, sprite) for dx, dy in rotations(a, b)]})
    scene(name, f"Isolated one-square obstacles ({label}) at offsets (a, b) and their turns, one phase per offset, the player at P.", phases)


def diag_scenes():
    diag("r_vis_diag_s", SOLID, "solid", near=1, far=6)
    diag("r_vis_diag_n", WALL_N, "walln", near=2, far=5)
    diag("r_vis_diag_w", WALL_W, "wallw", near=2, far=5)
    diag("r_vis_diag_c", WALL_NW, "wallnw", near=2, far=5)


# ---------------------------------------------------------------- doors
ROOM_W, ROOM_D = 11, 6                  # squares inside; the south wall (the one the player looks at) is the row below the room
SLOTS = (1, 3, 5, 7, 9)                 # x offsets inside the wall where an opening can stand
DOOR_ROW = "closed"


def room_shell(x0, y0):
    """Walls of a closed room (x0..x0+W-1, y0..y0+D-1): north wall on row y0, west wall on column x0, south wall on row y0+D, east wall on column x0+W."""
    tiles = []
    for x in range(x0, x0 + ROOM_W):
        tiles.append({"x": x, "y": y0, "z": 0, "sprite": WALL_N})
        tiles.append({"x": x, "y": y0 + ROOM_D, "z": 0, "sprite": WALL_N})
    for y in range(y0, y0 + ROOM_D):
        tiles.append({"x": x0, "y": y, "z": 0, "sprite": WALL_W})
        tiles.append({"x": x0 + ROOM_W, "y": y, "z": 0, "sprite": WALL_W})
    tiles[0]["sprite"] = WALL_NW
    return tiles


# An opening is a list of (sprite or special argument) laid on the south wall's square; "replace" names the wall piece that stands there instead of the plain one.
OPENINGS = {
    "wood_closed": ("door:fixtures_doors_01_1:N:closed", DOOR_WALL_N, []),
    "wood_open": ("door:fixtures_doors_01_1:N:open", DOOR_WALL_N, []),
    "glass_closed": ("door:fixtures_doors_01_17:N:closed", DOOR_WALL_N, []),
    "glass_open": ("door:fixtures_doors_01_17:N:open", DOOR_WALL_N, []),
    "glass_curtain_closed": ("door:fixtures_doors_01_17:N:closed", DOOR_WALL_N, ["curtain:fixtures_windows_curtains_01_6:N:closed"]),
    "window": ("window:fixtures_windows_01_1:N:closed", WINDOW_WALL_N, []),
    "window_curtain_closed": ("window:fixtures_windows_01_1:N:closed", WINDOW_WALL_N, ["curtain:fixtures_windows_curtains_01_6:N:closed"]),
    "window_curtain_open": ("window:fixtures_windows_01_1:N:closed", WINDOW_WALL_N, ["curtain:fixtures_windows_curtains_01_6:N:open"]),
    "garage_closed": ("door:walls_garage_01_4:N:closed", None, []),
    "garage_open": ("door:walls_garage_01_4:N:open", None, []),
    "wood_curtain_open": ("door:fixtures_doors_01_1:N:closed", DOOR_WALL_N, ["curtain:fixtures_windows_curtains_01_6:N:open"]),
}


def opening_tiles(x, y, kind):
    special, frame, extras = OPENINGS[kind]
    tiles = []
    if frame:
        tiles.append({"x": x, "y": y, "z": 0, "sprite": frame})
    tiles.append({"x": x, "y": y, "z": 0, "sprite": special})
    for e in extras:
        tiles.append({"x": x, "y": y, "z": 0, "sprite": e})
    return tiles


def doors_scene(name, distance):
    x0, y0 = PX - ROOM_W // 2, PY - ROOM_D - distance
    wall_y = y0 + ROOM_D
    kinds = list(OPENINGS)
    base = [t for t in room_shell(x0, y0) if not (t["y"] == wall_y and t["x"] - x0 in SLOTS)]
    phases = []
    for k in range(len(kinds)):
        tiles = list(base)
        label = []
        for i, off in enumerate(SLOTS):
            kind = kinds[(k + i) % len(kinds)]
            tiles += opening_tiles(x0 + off, wall_y, kind)
            label.append(kind)
        phases.append({"name": f"p{k:02d}", "tiles": tiles, "slots": label})
    for ph in phases:
        ph.setdefault("note", ",".join(ph.pop("slots")))
    scene(name, f"A closed room 11 by 6 whose south wall has five openings (doors, glass doors, windows, curtains, a garage door in the states of the phase); the player stands "
          f"{distance} squares south of that wall, in the middle.", phases)


# ---------------------------------------------------------------- fences, hedge, tree, tables
def line_n(sprite, y_off, x_from=-6, x_to=6):
    return [tile(dx, y_off, sprite) for dx in range(x_from, x_to + 1)]


def line_w(sprite, x_off, y_from=-6, y_to=6):
    return [tile(x_off, dy, sprite) for dy in range(y_from, y_to + 1)]


def fence_scene():
    kinds = [("chain_n", "fencing_01_24", "n"), ("chain_w", "fencing_01_27", "w"), ("woodlow_n", "fencing_01_32", "n"), ("woodlow_w", "fencing_01_34", "w"),
             ("woodtall_n", "fencing_01_8", "n"), ("woodtall_w", "fencing_01_10", "w"), ("gate_n", "fencing_01_1", "n"),
             ("hedge_n", "f_bushes_1_8", "n"), ("tree_n", "e_redmapleJUMBO_1_0", "n"), ("table_n", "fixtures_counters_01_0", "n")]
    phases = []
    for name, sprite, axis in kinds:
        for dist in (2, 4):
            tiles = line_n(sprite, -dist) if axis == "n" else line_w(sprite, dist)
            phases.append({"name": f"{name}_{dist}", "tiles": tiles})
    scene("r_vis_fence", "Straight lines of fence pieces, a hedge row, trees and counters at 2 and 4 squares from the player (north row or east column).", phases)


# ---------------------------------------------------------------- player state: darkness, traits, tiredness, drunk, panic
NIGHT = {"FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0}
HALF = {"FLOAT_NIGHT_STRENGTH": 0.5, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.5}
FULLDAY = {"FLOAT_NIGHT_STRENGTH": 0.0, "FLOAT_DAYLIGHT_STRENGTH": 1.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 1.0}
# (name, hour, stats, traits, climate): the game's clock hour does not move the climate's day and night strengths in these scenes (measured: 0.851 and 0 at hours 0, 5, 12, 22), so
# the night is made by overriding the climate floats as the lighting scenes r_light_night2 and r_light_dusk2 do.
STATE_SCENES = [
    ("r_vis_state_base", 12.0, {}, [], None),
    ("r_vis_state_tired5", 12.0, {"FATIGUE": 0.5}, [], None),
    ("r_vis_state_tired10", 12.0, {"FATIGUE": 1.0}, [], None),
    ("r_vis_state_tired25", 12.0, {"FATIGUE": 0.25}, [], None),
    ("r_vis_state_tired75", 12.0, {"FATIGUE": 0.75}, [], None),
    ("r_vis_state_drunk", 12.0, {"INTOXICATION": 80}, [], None),
    ("r_vis_state_drunk40", 12.0, {"INTOXICATION": 40}, [], None),
    ("r_vis_state_drunk100", 12.0, {"INTOXICATION": 100}, [], None),
    ("r_vis_state_panic", 12.0, {"PANIC": 100}, [], None),
    ("r_vis_state_panic50", 12.0, {"PANIC": 50}, [], None),
    ("r_vis_state_eagle", 12.0, {}, ["EAGLE_EYED"], None),
    ("r_vis_state_eagle_day1", 12.0, {}, ["EAGLE_EYED"], FULLDAY),
    ("r_vis_night_full", 0.0, {}, [], NIGHT),
    ("r_vis_night_full_nv", 0.0, {}, ["NIGHT_VISION"], NIGHT),
    ("r_vis_night_full_ee", 0.0, {}, ["EAGLE_EYED"], NIGHT),
    ("r_vis_night_half", 19.0, {}, [], HALF),
    ("r_vis_night_half_nv", 19.0, {}, ["NIGHT_VISION"], HALF),
    ("r_vis_night_half_ee", 19.0, {}, ["EAGLE_EYED"], HALF),
]


def state_scenes():
    for name, hour, stats, traits, climate in STATE_SCENES:
        extra = {}
        if name.startswith("r_vis_night"):
            # the darkness term of the cone reads the brightness of the squares, so the night scenes keep the game's lighting on
            extra["debug_options"] = {"FBORenderChunk.RenderVisionPolygon": False}
        if climate:
            extra["climate"] = climate
        scene(name, f"Open field, hour {hour}, stats {stats}, traits {traits}, climate {climate}: the cone angle read from the can-see flags.", [{"name": "state"}],
              hour=hour, stats=stats, traits=traits, **extra)


# ---------------------------------------------------------------- levels: a stair tower of the map (no house nearby has an upper floor with rooms)
TOWER = (12113, 1445)
TOWER_TOP = (12118, 1441)


def levels_scenes():
    for name, (x, y), z in (("r_vis_levels_0", TOWER, 0), ("r_vis_levels_1", TOWER_TOP, 1), ("r_vis_levels_2", TOWER_TOP, 2)):
        scene(name, f"The stair tower at 12115, 1445 (stairs from level 0 to 3, railings): the player on level {z}; the listing covers levels 0 to 3.",
              [{"name": f"level{z}"}], x=x, y=y, z=z, vis={"radius": 14, "zmin": 0, "zmax": 3}, settle_frames=2400)   # the camera needs a long time to come to rest on an upper level


def server_sight_scenes():
    """Copies of three scenes with a house or the open (r_cut_a_1, r_cutout_s1, r_light_N) that also ask the server for its own could-see flags."""
    for src, name in (("r_cut_a_1", "r_vis_srv_a"), ("r_cutout_s1", "r_vis_srv_b"), ("r_light_N", "r_vis_srv_c")):
        d = json.loads((HERE / f"{src}.json").read_text())
        d["description"] = f"{src} with the server's could-see flags asked for in every phase (spec/sim/vision.md S2)."
        d["server_sight"] = True
        (HERE / f"{name}.json").write_text(json.dumps(d, indent=1) + "\n")


# ---------------------------------------------------------------- wall pieces on one square (spec/render/vision.md V31, V32)
# One edge of a square can carry several objects. These scenes put two or three tile objects on every square of a straight row (north edge) or column
# (west edge) and ask whether the game lets sight through that row, so the way the game combines the tile flags of one square shows. `r_vis_walls_cut`
# is the same idea for the cut-away flags of free-standing walls.
EDGE_PIECES = {   # name -> (north sprite, west sprite): the flags of the tile are in the comments
    "B": ("walls_exterior_house_01_1", "walls_exterior_house_01_0"),        # collide, wall piece
    "K": ("crafted_02_122", "crafted_02_114"),                              # collide only (no wall property)
    "T": ("location_community_police_01_11", "location_community_police_01_10"),   # transparent, door-wall-trans piece, no collide
    "X": ("fixtures_windows_01_1", "fixtures_windows_01_0"),                # transparent, window property, no collide, no cut flag
    "C": ("carpentry_02_101", "carpentry_02_100"),                          # collide and transparent (a low trans wall)
    "D": ("carpentry_01_49", "carpentry_01_48"),                            # door flag only
    "G": ("industry_trucks_01_35", "industry_trucks_01_32"),                # collide, wall piece and door flag in one tile
    "U": ("constructedobjects_01_59", "constructedobjects_01_58"),          # a wall piece (cut flag) with nothing else: no collide, no transparent, no door
    "V": ("constructedobjects_01_58", "constructedobjects_01_59"),          # the same piece of the other edge (west cut flag in the north slot, north cut flag in the west slot)
    "S": ("carpentry_02_43", "carpentry_02_43"),                            # the south-east corner post: west cut flag and the corner post flag
}
WALL_COMBOS_N = ["B", "K", "T", "X", "C", "D", "G", "BT", "TB", "BX", "XB", "BC", "CB", "BD", "DB", "KT", "TK", "KX", "KC", "KD", "DK", "BK", "BTK", "TBD", "BTD",
                 "U", "KTU", "KCU", "KXU", "CU", "TU", "KTV", "KTS", "KTUD"]
WALL_COMBOS_W = ["B", "K", "T", "C", "D", "BT", "TB", "BX", "BC", "CB", "BD", "DB", "KT", "TK", "KC", "BK", "R", "U", "KTU", "KCU", "CU", "KTV", "KTS", "KTSU"]
RAILING_W = ("fixtures_railings_01_42", "fixtures_railings_01_44")        # the tower's railing: collide only, and collide with transparent
ROW_HALF = 8


def wall_row_tiles(combo, axis):
    """Tiles of one phase: every square of the row (axis N, 3 squares north of the player) or column (axis W, 3 squares east) carries the pieces of `combo` in order.
    The letters are the keys of EDGE_PIECES; "R" is the tower's railing pair (west column only)."""
    tiles = []
    for k in range(-ROW_HALF, ROW_HALF + 1):
        if axis == "N":
            x, y = PX + k, PY - 3
        else:
            x, y = PX + 3, PY + k
        if combo == "R":
            sprites = list(RAILING_W)
        else:
            sprites = [EDGE_PIECES[c][0 if axis == "N" else 1] for c in combo]
        tiles += [{"x": x, "y": y, "z": 0, "sprite": sp} for sp in sprites]
    return tiles


def wall_cross_phases():
    """Pieces on the other edge: a blocking north piece with a see-through west piece on the same square, and the reverse."""
    out = []
    for name, first, second in (("cross_Bn_Tw", EDGE_PIECES["B"][0], EDGE_PIECES["T"][1]), ("cross_Bn_Cw", EDGE_PIECES["B"][0], EDGE_PIECES["C"][1]),
                                ("cross_Bn_Xw", EDGE_PIECES["B"][0], EDGE_PIECES["X"][1])):
        tiles = []
        for k in range(-ROW_HALF, ROW_HALF + 1):
            tiles += [{"x": PX + k, "y": PY - 3, "z": 0, "sprite": first}, {"x": PX + k, "y": PY - 3, "z": 0, "sprite": second}]
        out.append({"name": name, "tiles": tiles})
    return out


def wall_scenes():
    north = [{"name": f"n_{c}", "tiles": wall_row_tiles(c, "N")} for c in WALL_COMBOS_N] + wall_cross_phases()
    west = [{"name": f"w_{c}", "tiles": wall_row_tiles(c, "W")} for c in WALL_COMBOS_W]
    scene("r_vis_walls_n", "Rows of squares 3 north of the player, every square holding the tile objects of the phase on its north edge (flags in make_vision_scenes.py): does sight pass the row.", north)
    scene("r_vis_walls_w", "Columns of squares 3 east of the player, every square holding the tile objects of the phase on its west edge: does sight pass the column.", west)


CUT_COMBOS = ["B", "C", "T", "X", "CX", "XC", "TX", "XT", "BX", "K", "KX", "U", "UX", "BC", "CU"]


def wall_cut_scene():
    phases = []
    for c in CUT_COMBOS:
        tiles = [{"x": PX + k, "y": PY + dy, "z": 0, "sprite": EDGE_PIECES[p][0]} for dy in (3, -3) for k in range(-3, 4) for p in c]
        phases.append({"name": f"cut_{c}", "tiles": tiles})
    scene("r_vis_walls_cut", "Two rows of seven squares, 3 south and 3 north of the player, each square holding the tile objects of the phase: which squares get the cut-away flag (free-standing wall rule).", phases,
          vis={"radius": 14, "zmin": 0, "zmax": 0})


def main():
    server_sight_scenes()
    levels_scenes()
    fence_scene()
    state_scenes()
    diag_scenes()
    doors_scene("r_vis_doors_near", 2)
    doors_scene("r_vis_doors_far", 6)
    wall_scenes()
    wall_cut_scene()


if __name__ == "__main__":
    main()
