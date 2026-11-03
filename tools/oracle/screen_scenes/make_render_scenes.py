#!/usr/bin/env python3
"""Writes the render-oracle scene files (r_*.json) of roadmap step 8.2 into this directory.

    python3 tools/oracle/screen_scenes/make_render_scenes.py

Every scene stands on the gravel road at P = (10690, 9377), level 0, at noon, clear weather, no UI. The scenes that
measure pixels switch the game's lighting off (debug options, which start the client with -debug) so a sprite's pixels
are not darkened by the vision cone; scenes that measure light and visibility keep it on. A phase is one held frame:
the scene's own tiles stay and the phase adds its tiles (and may change zoom, the player's place in the square, the
player's visibility). The frame pairs "without / with" are what the checkers under tests/oracle/render/ subtract.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10690, 9377
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
BASE = {"x": PX, "y": PY, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden",
        "objects": [], "probes": [], "settle_frames": 300}


def scene(name, description, phases, **extra):
    s = dict(BASE, description=description, phases=phases)
    s.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def tile(dx, dy, sprite, dz=0):
    return {"x": PX + dx, "y": PY + dy, "z": dz, "sprite": sprite}


def camera():
    positions = [("pos00", 0.0, 0.0), ("pos99", 0.99, 0.99), ("pos2575", 0.25, 0.75), ("pos7525", 0.75, 0.25),
                 ("pos0050", 0.0, 0.5), ("pos5000", 0.5, 0.0)]
    phases = [{"name": "base"}]
    phases += [{"name": n, "ox": ox, "oy": oy} for n, ox, oy in positions]
    for zoom in (0.25, 0.5, 0.75, 1.25, 1.5, 1.75, 2.0, 2.5):
        phases.append({"name": f"zoom{int(zoom * 100):03d}", "zoom": zoom})
    phases.append({"name": "zoom200_pos2575", "zoom": 2.0, "ox": 0.25, "oy": 0.75})
    phases.append({"name": "zoom050_pos7525", "zoom": 0.5, "ox": 0.75, "oy": 0.25})
    scene("r_cam", "Camera centring: the player stands at several places inside the square and the zoom takes every value of the zoom list. Lighting off.",
          phases, debug_options=FULLBRIGHT, vis={"radius": 2, "zmin": 0, "zmax": 0})


def zoom_pairs():
    wall = tile(1, 1, "walls_exterior_house_01_1")
    phases = []
    for zoom in (0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5):
        n = f"z{int(zoom * 100):03d}"
        phases.append({"name": n + "_empty", "zoom": zoom})
        phases.append({"name": n + "_wall", "zoom": zoom, "tiles": [wall]})
    scene("r_zoom", "A wall piece placed one square diagonally below the player, with and without, at every zoom. Lighting off.",
          phases, debug_options=FULLBRIGHT)


SPRITES = [
    "walls_exterior_house_01_0", "walls_exterior_house_01_1", "walls_exterior_house_01_2", "walls_exterior_house_01_3",
    "walls_interior_house_01_0", "walls_commercial_01_0", "fixtures_doors_01_0", "fixtures_doors_01_1",
    "fixtures_windows_01_0", "fixtures_windows_01_1", "furniture_seating_outdoor_01_16", "furniture_tables_low_01_0",
    "furniture_bedding_01_0", "floors_interior_tilesandwood_01_0", "floors_interior_tilesandwood_01_68",
    "vegetation_foliage_01_0", "vegetation_gardening_01_0", "fencing_01_0", "lighting_outdoor_01_0", "carpentry_01_0",
    "roofs_02_0", "roofs_02_1", "blood_floor_large_01", "e_americanhollyJUMBO_1_0", "e_americanhollyJUMBOXXL_1_0",
]


def sprites():
    phases = [{"name": "empty"}]
    for sp in SPRITES:
        phases.append({"name": sp, "tiles": [tile(1, 1, sp)]})
    scene("r_sprites", "One sprite at a time on the square diagonally below the player, after an empty frame. Lighting off.",
          phases, debug_options=FULLBRIGHT)


def order_configs():
    """name: (tile offsets relative to the player's square). N wall = ..._1, W wall = ..._0."""
    n, w = "walls_exterior_house_01_1", "walls_exterior_house_01_0"
    return {
        "c1_N_here": tile(0, 0, n), "c2_N_south1": tile(0, 1, n), "c3_W_here": tile(0, 0, w),
        "c4_W_east1": tile(1, 0, w), "c5_N_south2": tile(0, 2, n), "c6_N_north1": tile(0, -1, n),
    }


ORDER_PLAN = {  # player position name -> configs shot with the player visible
    "A": ("c1_N_here", "c2_N_south1", "c3_W_here", "c4_W_east1", "c5_N_south2", "c6_N_north1"),
    "B": ("c2_N_south1", "c5_N_south2"),
    "C": ("c3_W_here", "c4_W_east1"),
    "D": ("c1_N_here", "c6_N_north1"),
}
ORDER_POS = {"A": (0.5, 0.5), "B": (0.5, 0.95), "C": (0.95, 0.5), "D": (0.5, 0.05)}


def order_player():
    cfgs = order_configs()
    phases = []
    for name, t in cfgs.items():
        phases.append({"name": f"wallonly_{name}", "player": "hidden", "tiles": [t]})
    for pos, names in ORDER_PLAN.items():
        ox, oy = ORDER_POS[pos]
        phases.append({"name": f"{pos}_empty_hidden", "player": "hidden", "ox": ox, "oy": oy})
        phases.append({"name": f"{pos}_empty_visible", "player": "visible", "ox": ox, "oy": oy})
        for c in names:
            phases.append({"name": f"{pos}_{c}", "player": "visible", "ox": ox, "oy": oy, "tiles": [cfgs[c]]})
    scene("r_order", "Draw order of the player against a wall piece: wall-only frames, empty frames with the player hidden and visible, and frames with both. Lighting off.",
          phases, debug_options=FULLBRIGHT)


def order_zombie():
    cfgs = order_configs()
    phases = [{"name": "empty"}] + [{"name": c, "tiles": [t]} for c, t in cfgs.items()]
    scene("r_order_zombie", "Draw order of a standing zombie (placed at the middle of the player's square) against the same wall pieces. Lighting off.",
          phases, debug_options=FULLBRIGHT, objects=[{"kind": "zombie", "x": PX, "y": PY, "arg": "Generic01"}])


def order_items():
    table = tile(0, 0, "furniture_tables_low_01_0")
    chair = tile(0, 0, "furniture_seating_outdoor_01_16")
    phases = [
        {"name": "items_only"},
        {"name": "table", "tiles": [table]},
        {"name": "chair", "tiles": [chair]},
        {"name": "wall_in_front", "tiles": [tile(0, 1, "walls_exterior_house_01_1")]},
        {"name": "wall_behind", "tiles": [tile(0, 0, "walls_exterior_house_01_1")]},
    ]
    scene("r_order_items", "Two floor items on one square (one on the floor, one raised as if on a table) with a table, a chair, a wall in front and a wall behind. Lighting off.",
          phases, debug_options=FULLBRIGHT,
          objects=[{"kind": "item", "x": PX, "y": PY, "arg": "Base.Axe@0.25,0.5,0"},
                   {"kind": "item", "x": PX, "y": PY, "arg": "Base.Hammer@0.75,0.5,0.45"}])


def order_stack():
    """Two overlapping objects on one square added in both orders."""
    table = tile(0, 0, "furniture_tables_low_01_0")
    bed = tile(0, 0, "furniture_bedding_01_0")
    chair = tile(0, 0, "furniture_seating_outdoor_01_16")
    phases = [
        {"name": "empty"},
        {"name": "table_then_chair", "tiles": [table, chair]},
        {"name": "chair_then_table", "tiles": [chair, table]},
        {"name": "bed_then_chair", "tiles": [bed, chair]},
        {"name": "chair_then_bed", "tiles": [chair, bed]},
        {"name": "table_then_wallN", "tiles": [table, tile(0, 0, "walls_exterior_house_01_1")]},
        {"name": "wallN_then_table", "tiles": [tile(0, 0, "walls_exterior_house_01_1"), table]},
    ]
    scene("r_order_stack", "Several objects on the same square, added in both orders. Lighting off.", phases, debug_options=FULLBRIGHT)


def light():
    scene("r_light_dark", "The road with the stock lighting and vision cone, player facing south, light and visibility listed for 14 squares around.",
          [{"name": "lit"}], vis={"radius": 14, "zmin": 0, "zmax": 0})
    for facing in ("N", "E", "W"):
        scene(f"r_light_{facing}", f"Same as r_light_dark with the player facing {facing}.", [{"name": "lit"}], facing=facing,
              vis={"radius": 14, "zmin": 0, "zmax": 0})
    scene("r_light_full", "The road with lighting and vision polygon switched off.", [{"name": "full"}],
          debug_options=FULLBRIGHT, vis={"radius": 14, "zmin": 0, "zmax": 0})
    scene("r_light_night", "The road at midnight with the stock lighting.", [{"name": "night"}], hour=0.0, vis={"radius": 8, "zmin": 0, "zmax": 0})
    night = {"FLOAT_NIGHT_STRENGTH": 1.0, "FLOAT_DAYLIGHT_STRENGTH": 0.0, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.0}
    scene("r_light_night2", "The road with the climate's night strength at 1 and daylight at 0 (the clock alone does not change the light).",
          [{"name": "night2"}], hour=0.0, climate=night, vis={"radius": 8, "zmin": 0, "zmax": 0})
    dusk = {"FLOAT_NIGHT_STRENGTH": 0.5, "FLOAT_DAYLIGHT_STRENGTH": 0.5, "FLOAT_GLOBAL_LIGHT_INTENSITY": 0.5}
    scene("r_light_dusk2", "The road with night strength 0.5 and daylight 0.5.", [{"name": "dusk2"}], hour=19.0, climate=dusk,
          vis={"radius": 8, "zmin": 0, "zmax": 0})
    scene("r_light_dusk", "The road at dusk (hour 19).", [{"name": "dusk"}], hour=19.0, vis={"radius": 8, "zmin": 0, "zmax": 0})


def places():
    """Visibility and cutaway scenes in the house east of the road and by a tree north of it."""
    house = {"x": 10697, "y": 9383}
    scene("r_indoor", "Player inside the house (room at 10692..10699, 9378..9386), stock lighting; squares, light and object alpha listed on levels 0 and 1.",
          [{"name": "indoor"}], vis={"radius": 9, "zmin": 0, "zmax": 1}, **house)
    scene("r_indoor_full", "Same as r_indoor with lighting and the vision polygon off, so the cutaway geometry shows.",
          [{"name": "indoor_full"}], debug_options=FULLBRIGHT, vis={"radius": 9, "zmin": 0, "zmax": 1}, **house)
    scene("r_indoor_fullvis", "Same as r_indoor with only the lighting off (the vision polygon stays).",
          [{"name": "indoor_fullvis"}], debug_options={"FBORenderChunk.NoLighting": True}, vis={"radius": 9, "zmin": 0, "zmax": 1}, **house)
    door = {"x": 10700, "y": 9383}
    scene("r_doorway", "Player on the doorway square of the house, lighting off.", [{"name": "doorway"}], debug_options=FULLBRIGHT,
          vis={"radius": 9, "zmin": 0, "zmax": 1}, **door)
    out = {"x": 10704, "y": 9383}
    scene("r_house_out", "Player outside the house to the east of it, lighting off.", [{"name": "outside"}], debug_options=FULLBRIGHT,
          vis={"radius": 9, "zmin": 0, "zmax": 1}, facing="W", **out)
    tree = (10657, 9293)   # an American holly (sprite e_americanholly_1_2), found with the visibility listing of the first tree run
    spots = {"behind": (tree[0] - 1, tree[1] - 1), "aside": (tree[0] + 2, tree[1]), "far": (tree[0] - 4, tree[1] - 4)}
    for n, (x, y) in spots.items():
        scene(f"r_tree_{n}", f"Natural tree at {tree[0]},{tree[1]}; the visible player stands at {x},{y} ({n}). Lighting off.",
              [{"name": f"tree_{n}", "player": "visible"}], debug_options=FULLBRIGHT, vis={"radius": 5, "zmin": 0, "zmax": 0},
              x=x, y=y, player="visible")
    scene("r_roof_z1", "Player on the flat roof patio at 10628,9385 on level 1, lighting off; levels 0 to 1 listed.", [{"name": "roof"}],
          debug_options=FULLBRIGHT, vis={"radius": 7, "zmin": 0, "zmax": 1}, x=10628, y=9385, z=1)


def main():
    places()
    camera()
    zoom_pairs()
    sprites()
    order_player()
    order_zombie()
    order_items()
    order_stack()
    light()


if __name__ == "__main__":
    main()
