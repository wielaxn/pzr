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


LOOK_FRAMES = 70   # scenes with the lighting off turn the player through N, E, S, W this many frames each before the shot, so no square
                   # is black from never having been in the view cone (a fresh world; spec/render/lighting.md Li5)


def scene(name, description, phases, **extra):
    s = dict(BASE, description=description, phases=phases)
    s.update(extra)
    if s.get("debug_options") == FULLBRIGHT and "look_around" not in s and name != "r_light_full":
        s["look_around"] = LOOK_FRAMES
        s["settle_frames"] = max(s["settle_frames"], 4 * LOOK_FRAMES + 140)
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


DEPTH_A = {"N": "walls_exterior_house_01_1", "W": "walls_exterior_house_01_0"}      # grey-blue wall pieces, depth presets 5 and 4
DEPTH_B = {"N": "walls_exterior_wooden_01_1", "W": "walls_exterior_wooden_01_0"}    # brown wall pieces, the same presets
DEPTH_FLOOR = "floors_interior_tilesandwood_01_0"                                   # floor diamond, depth preset 0
DEPTH_RANGE = 2


def depth_pairs():
    """Two tile sprites on different squares, drawn in the same frame: the nearer pixel wins (spec/render/draw-order.md D1, O2).

    Single frames (base, A alone, B alone, floor alone, all at the reference square) give the sprites' own pixels; the pair
    frames put A on the reference square and B (or the floor) at offset (dx, dy). Lighting off, player hidden."""
    phases = [{"name": "base"}]
    for kind, sprite in list(DEPTH_A.items()) + [("fB" + k, v) for k, v in DEPTH_B.items()] + [("floor", DEPTH_FLOOR)]:
        name = f"alone_A{kind}" if kind in DEPTH_A else f"alone_{kind}"
        phases.append({"name": name, "tiles": [tile(0, 0, sprite)]})
    for ka, a in DEPTH_A.items():
        for kb, b in DEPTH_B.items():
            for dx in range(-DEPTH_RANGE, DEPTH_RANGE + 1):
                for dy in range(-DEPTH_RANGE, DEPTH_RANGE + 1):
                    if (dx, dy) != (0, 0):
                        phases.append({"name": f"A{ka}_B{kb}_{dx:+d}_{dy:+d}", "tiles": [tile(0, 0, a), tile(dx, dy, b)]})
        for dx in range(-1, 2):
            for dy in range(-1, 2):
                if (dx, dy) != (0, 0):
                    phases.append({"name": f"A{ka}_floor_{dx:+d}_{dy:+d}", "tiles": [tile(0, 0, a), tile(dx, dy, DEPTH_FLOOR)]})
    scene("r_depth_pairs", "Tile against tile: wall piece A on the reference square, wall piece B or a floor at an offset. Lighting off.",
          phases, debug_options=FULLBRIGHT)


EROSION_PLACES = {"a": (10690, 9377), "b": (10657, 9300), "c": (10650, 9400)}
EROSION_RADIUS = 28


def erosion():
    """Every square within 28 tiles listed with its objects, on a fresh world; the sandbox and seed come from the run (screens.py --sandbox, --seed)."""
    for n, (x, y) in EROSION_PLACES.items():
        scene(f"r_ero_{n}", f"Erosion survey around {x},{y}: all squares within {EROSION_RADIUS} tiles on level 0 with their objects, lighting off, no black squares.",
              [{"name": "survey"}], debug_options=FULLBRIGHT, vis={"radius": EROSION_RADIUS, "zmin": 0, "zmax": 0}, x=x, y=y,
              season_table=1993)

INTERIORS = {   # name: (player square, description); every player stands on a bare floor square at the south-east side of the building
    "office": ((10634, 9386), "Office block 10624..10635, 9375..9386: desks with computers, shelves, posters, sinks and counters."),
    "house_b2": ((10698, 9361), "House 10690..10702, 9351..9362: beds with items, kitchen counters with sinks, drawers with lamps, TV table, bathrooms, curtains."),
    "house_b3": ((10699, 9405), "House 10692..10699, 9391..9405: table with ten floor items, beds with items, stove, TV table, bathrooms."),
    "house_b4": ((10658, 9393), "House 10649..10659, 9387..9394: radio on drawers, lamps on tables, TV table, kitchen, bathroom, beds."),
    "house_b5": ((10657, 9421), "House 10652..10659, 9413..9422: kitchen counters with four items, beds with items, TV table, bathrooms."),
    "house_b6": ((10652, 9379), "House 10648..10657, 9372..9380: beds, computers, shelves, wall hangings, curtains."),
    "house_a": ((10698, 9385), "House 10692..10699, 9378..9386 (r_indoor): phone on drawers, clock and notices on walls, plant on a table, TV table, kitchen."),
}


ITEM_SCENES = {   # name: (player square, description); the player stands south-east of the items so they are behind him (not faded)
    "b3": ((10696, 9401), "Table at 10693, 9400 and 9401 with ten and six floor items, and the drawers and beds of the same house."),
    "b5": ((10655, 9415), "Kitchen counters at 10653, 9413 and 9414 with four items each, a fridge with items at 10656, 9413."),
    "office": ((10635, 9383), "Desk at 10635, 9382 with two items, a desk at 10632, 9384 with three, computers on the desks."),
}


def interiors():
    """Whole buildings seen from inside with the building collapsed to the player's level (visibility.md B1, B2), lighting off, with the
    dwell warm-up of screens.py (--dwell) so every square of the window has been seen. The sidecar lists every square within 14 tiles."""
    for name, ((x, y), text) in INTERIORS.items():
        scene(f"r_int_{name}", text + " Lighting off; run with --dwell.", [{"name": "inside"}], debug_options=FULLBRIGHT,
              vis={"radius": 14, "zmin": 0, "zmax": 1}, x=x, y=y, objinfo=True)


def item_scenes():
    """Floor items on tables, counters and beds as the map places them; the sidecar lists each item's type and its place in the square (objinfo)."""
    for name, ((x, y), text) in ITEM_SCENES.items():
        scene(f"r_int_items_{name}", text + " Lighting off; run with --dwell.", [{"name": "items"}], debug_options=FULLBRIGHT,
              vis={"radius": 8, "zmin": 0, "zmax": 0}, x=x, y=y, objinfo=True)


CUT_PLACES = {   # name: (x, y, facing, description); the player stands inside the building (visibility.md B2, cutaway.md): rooms and facings
    "a_n": (10698, 9385, "N", "house_a south-east room, facing north"),
    "a_e": (10698, 9385, "E", "house_a south-east room, facing east"),
    "a_w": (10698, 9385, "W", "house_a south-east room, facing west"),
    "a_1": (10694, 9380, "S", "house_a north-west room"),
    "a_2": (10697, 9380, "S", "house_a north-east room"),
    "a_3": (10694, 9385, "S", "house_a south-west room"),
    "b2_1": (10694, 9354, "S", "house_b2 north-west room"),
    "b2_2": (10699, 9354, "S", "house_b2 north-east room"),
    "b2_3": (10695, 9359, "S", "house_b2 south room"),
    "b3_1": (10696, 9393, "S", "house_b3 north annex"),
    "b3_2": (10694, 9398, "S", "house_b3 middle west"),
    "b3_3": (10697, 9400, "S", "house_b3 middle east"),
    "b4_1": (10652, 9390, "S", "house_b4 west part"),
    "b4_2": (10656, 9392, "S", "house_b4 east part"),
    "b5_1": (10655, 9417, "S", "house_b5 middle"),
    "b5_2": (10654, 9421, "S", "house_b5 south"),
    "b6_1": (10650, 9374, "S", "house_b6 west"),
    "b6_2": (10654, 9374, "S", "house_b6 east"),
    "off_1": (10630, 9378, "S", "office north"),
    "off_2": (10627, 9383, "S", "office west"),
    "off_3": (10633, 9381, "S", "office east"),
}


def cut_scenes():
    """The cut-away wall oracle (spec/render/cutaway.md): the player stands in several rooms and faces; the sidecar lists the cut-away flags and
    room ids of every square within 14 tiles (scene key vis; cuts). Lighting off; run with --dwell."""
    for name, (x, y, facing, text) in CUT_PLACES.items():
        scene(f"r_cut_{name}", text + ". Lighting off; run with --dwell.", [{"name": "inside"}], debug_options=FULLBRIGHT,
              vis={"radius": 14, "zmin": 0, "zmax": 1}, x=x, y=y, facing=facing, wiggle={"dx": -1, "dy": 0})


CUT_OUT = {   # name: (x, y, ox, oy, description); the player stands outside house_a (10692..10699, 9378..9386): which buildings and walls are cut
    "n1": (10695, 9375, 0.5, 0.5, "3 squares north of house_a"),
    "n2": (10695, 9372, 0.5, 0.5, "6 squares north of house_a"),
    "e1": (10702, 9382, 0.5, 0.5, "east of house_a"),
    "e2": (10705, 9382, 0.5, 0.5, "6 squares east of house_a"),
    "s1": (10695, 9389, 0.5, 0.5, "3 squares south of house_a"),
    "s2": (10695, 9392, 0.5, 0.5, "6 squares south of house_a"),
    "s3": (10699, 9389, 0.5, 0.5, "south-east of house_a"),
    "s1r": (10695, 9389, 0.9, 0.1, "3 squares south of house_a, in the right half of the square"),
    "s1l": (10695, 9389, 0.1, 0.9, "3 squares south of house_a, in the left half of the square"),
    "w1": (10689, 9382, 0.5, 0.5, "west of house_a"),
    "w2": (10686, 9382, 0.5, 0.5, "6 squares west of house_a"),
    "nw": (10689, 9375, 0.5, 0.5, "north-west of house_a"),
    "ne": (10702, 9375, 0.5, 0.5, "north-east of house_a"),
}


def cut_out_scenes():
    """The player outside a building (spec/render/cutaway.md C6 to C8): buildings in front of the player collapse and all their walls are cut."""
    for name, (x, y, ox, oy, text) in CUT_OUT.items():
        scene(f"r_cutout_{name}", text + ". Lighting off.", [{"name": "outside"}], debug_options=FULLBRIGHT,
              vis={"radius": 14, "zmin": 0, "zmax": 1}, x=x, y=y, ox=ox, oy=oy)


CUT_STORE = {   # name: (x, y, ox, oy, facing, description); the storage-unit block (rooms 10603..10624 by 9360..9382): the viewer's report of 2026-11-08
    "road": (10600, 9368, 0.5, 0.5, "S", "on the pavement north-west of the storage units, outside every room"),
    "lot": (10614, 9374, 0.5, 0.5, "S", "in the storage yard south-east of the units, outside every room"),
    "far": (10592, 9350, 0.5, 0.5, "S", "far north-west of the storage units, outside every room"),
    "in_s": (10606, 9372, 0.5, 0.5, "S", "inside one storage unit, facing south"),
    "in_e": (10606, 9372, 0.5, 0.5, "E", "inside one storage unit, facing east"),
    "in_n": (10606, 9372, 0.5, 0.5, "N", "inside one storage unit, facing north"),
}


def cut_store_scenes():
    """The cut-away of a block of storage units for a player outside, inside one unit and far away (spec/render/cutaway.md C1 to C7)."""
    for name, (x, y, ox, oy, facing, text) in CUT_STORE.items():
        scene(f"r_cutstore_{name}", text + ". Lighting off; run with --dwell.", [{"name": "stand"}], debug_options=FULLBRIGHT,
              vis={"radius": 14, "zmin": 0, "zmax": 1}, x=x, y=y, ox=ox, oy=oy, facing=facing)
    # Our own scene, not for the stock runner (the stock has always a character): the same place as `road` with no character at all,
    # which only the offscreen renderer can draw (a free camera, Q182).
    scene("r_cutstore_free", "On the pavement north-west of the storage units with no character at all (a free camera). Lighting off.",
          [{"name": "stand", "player": "absent"}], debug_options=FULLBRIGHT, vis={"radius": 14, "zmin": 0, "zmax": 1},
          x=10600, y=9368, ox=0.5, oy=0.5, facing="S")


FADE_WATCH = [(10700, 9383, 0), (10700, 9385, 0), (10700, 9380, 0), (10700, 9384, 0), (10697, 9382, 1), (10694, 9380, 1), (10699, 9384, 1),
              (10696, 9386, 1), (10695, 9381, 0), (10696, 9381, 0)]


def fade_scenes():
    """Fade speed (spec/render/cutaway.md C12): the hidden player stands outside house_a, walks in through the east door square (the scene moves it at
    once), and out again; each frame of the two later phases lists the alpha and target alpha of the watched squares' objects."""
    watch = [{"x": x, "y": y, "z": z} for x, y, z in FADE_WATCH]
    phases = [{"name": "outside", "px": 10702, "py": 9383},
              {"name": "inside", "px": 10698, "py": 9385, "watch": watch},
              {"name": "outside_again", "px": 10702, "py": 9383, "watch": watch}]
    scene("r_fade_house_a", "Player outside, inside, outside house_a; per-frame alpha of door, windows, wall and roof objects. Lighting off.", phases,
          debug_options=FULLBRIGHT, x=10702, y=9383, vis={"radius": 6, "zmin": 0, "zmax": 1})


FURN_PAIRS = {   # key: (sprite at the reference square, sprite at the offset square, why)
    "tbl_chair": ("furniture_tables_high_01_46", "furniture_seating_outdoor_01_17", "white table piece and white chair (the r_doorway case)"),
    "chair_tbl": ("furniture_seating_outdoor_01_17", "furniture_tables_high_01_47", "the same pair with the roles swapped"),
    "bbq_chair": ("appliances_cooking_01_45", "furniture_seating_outdoor_01_16", "black barbecue and white chair"),
    "bed_chair": ("furniture_bedding_01_0", "furniture_seating_outdoor_01_16", "bed and white chair"),
    "low_chair": ("furniture_tables_low_01_0", "furniture_seating_outdoor_01_16", "wooden low table and white chair"),
    "wall_chair": ("walls_exterior_house_01_1", "furniture_seating_outdoor_01_16", "an opaque wall piece (north edge) and white chair"),
    "wallw_chair": ("walls_exterior_house_01_0", "furniture_seating_outdoor_01_16", "an opaque wall piece (west edge) and white chair"),
}
FURN_RANGE = 1


def furn_pairs():
    """Two furniture pieces on neighbouring squares drawn in one frame: which one is on top where their pictures overlap
    (spec/render/objects.md D1 to D4). Single frames give each sprite's own pixels at both squares."""
    phases = [{"name": "base"}]
    seen = set()
    for key, (a, b, _) in FURN_PAIRS.items():
        for sprite in (a, b):
            if sprite not in seen:
                seen.add(sprite)
                phases.append({"name": f"alone_{sprite}", "tiles": [tile(0, 0, sprite)]})
    for key, (a, b, _) in FURN_PAIRS.items():
        for dx in range(-FURN_RANGE, FURN_RANGE + 1):
            for dy in range(-FURN_RANGE, FURN_RANGE + 1):
                if (dx, dy) != (0, 0):
                    phases.append({"name": f"{key}_{dx:+d}_{dy:+d}", "tiles": [tile(0, 0, a), tile(dx, dy, b)]})
    scene("r_furn_pairs", "Furniture against furniture and walls on neighbouring squares, both orders of position. Lighting off.", phases,
          debug_options=FULLBRIGHT)


# The tree fade scenes (R-tree): one real tree object placed on the client at an offset from the camera player, the player hidden
# and still at TF_P, so one frame without a tree is the background of every frame with one. The fade of a tree depends on where the
# tree stands against the player; moving the tree instead of the player keeps the camera, and so the background, the same.
TF_P = (10784, 9778)
TREE_SPRITES = {"ord": "e_americanholly_1_2", "xxl": "e_redmapleJUMBOXXL_1_0", "xl": "e_redmapleJUMBOXL_1_0", "jumbo": "e_redmapleJUMBO_1_1"}


def tree_tile(kind, dx, dy, dz=0):
    return {"x": TF_P[0] + dx, "y": TF_P[1] + dy, "z": dz, "sprite": f"tree:{TREE_SPRITES[kind]}:N:closed"}


def tree_scene(name, description, phases, zoom=1.0, psettle=180, **extra):
    extra.setdefault("x", TF_P[0])
    extra.setdefault("y", TF_P[1])
    extra.setdefault("debug_options", FULLBRIGHT)
    scene(name, description, phases, zoom=zoom, phase_settle=psettle, vis={"radius": 1, "zmin": 0, "zmax": 0}, **extra)


TF_ORD_OFFSETS = (-6, -3, -1, 0, 1, 3, 6, 9)       # the grid of tree places against the player, both axes
TF_XXL_OFFSETS = (-6, -3, 0, 3, 6, 9)
TF_SPEED_FRAMES = (2, 4, 6, 8, 12, 16, 24, 36)       # frames a fade-speed scene waits before its shot
TF_FADED_SPOT = (4, 4)                                # an ordinary tree here is faded at rest
TF_WHOLE_SPOT = (-6, -6)                              # and here it is whole


def tree_grid(kind, offsets, name, zoom=1.0):
    phases = [{"name": "bg"}, {"name": "whole", "tiles": [tree_tile(kind, *TF_WHOLE_SPOT)]}]
    for dx in offsets:
        for dy in offsets:
            phases.append({"name": f"{kind}_{dx:+d}_{dy:+d}", "tiles": [tree_tile(kind, dx, dy)]})
    tree_scene(name, f"One {TREE_SPRITES[kind]} tree object at a grid of places against the hidden player (offsets {list(offsets)} on both axes), "
               "each frame after 3 seconds, after a frame without a tree and one with the tree where it is whole. Lighting off.", phases, zoom=zoom)


def tree_zoom():
    spots = [(4, 4), (0, 3), (3, 0), (6, 6), (-3, 3), (3, -3), (9, 3), (3, 9)]
    for kind in ("ord", "xxl"):
        phases = []
        for zoom in (0.5, 1.5, 2.0, 2.5):
            tag = f"z{int(zoom * 100):03d}"
            phases.append({"name": f"{tag}_bg", "zoom": zoom})
            phases.append({"name": f"{tag}_whole", "zoom": zoom, "tiles": [tree_tile(kind, *TF_WHOLE_SPOT)]})
            for dx, dy in spots:
                phases.append({"name": f"{tag}_{kind}_{dx:+d}_{dy:+d}", "zoom": zoom, "tiles": [tree_tile(kind, dx, dy)]})
        tree_scene(f"r_tf_zoom_{kind}", f"The {kind} tree at {len(spots)} places at four zooms, each preceded by a frame without a tree and with the tree where it is whole. Lighting off.", phases)


def tree_speed():
    near, far = TF_P, (TF_P[0] + 10, TF_P[1] + 10)
    tree = {"kind": "tile", "x": TF_P[0] + TF_FADED_SPOT[0], "y": TF_P[1] + TF_FADED_SPOT[1], "z": 0, "arg": f"tree:{TREE_SPRITES['ord']}:N:closed"}
    for n in TF_SPEED_FRAMES:
        for direction, start, end in (("in", far, near), ("out", near, far)):
            phases = [{"name": "rest"}, {"name": "moved", "px": end[0], "py": end[1]}]
            tree_scene(f"r_tf_{direction}_{n:02d}", f"An ordinary tree at (4, 4) of the near place; the hidden player starts at the {'far' if direction == 'in' else 'near'} "
                       f"place, rests, then is put at the {'near' if direction == 'in' else 'far'} place and the shot is taken {n} frames after. Lighting off.",
                       phases, psettle=n, objects=[tree], x=start[0], y=start[1])


# The confirmation scenes of the tree fade rules (spec tree-fade.md): the place of the first grid (the game's own objects of this place that
# cover a tree are left out by the checkers: a tree under them has alpha 0, a faded one 0.05), the player on a square's middle.
TF_FIELD = TF_P
TF_EDGE_SPOTS = [(8, 0), (9, 0), (10, 0), (11, 0), (0, 8), (0, 9), (0, 10), (5, 5), (6, 6), (7, 7), (8, 4), (4, 8), (7, 3), (3, 7), (9, 4), (4, 9)]
TF_CORNER_SPOTS = [(4, 0), (5, 0), (5, 1), (6, 2), (4, 2), (3, 3), (2, 6), (6, 0)]


def field_scene(name, description, phases, **extra):
    extra.setdefault("x", TF_FIELD[0])
    extra.setdefault("y", TF_FIELD[1])
    tree_scene(name, description, phases, **extra)


def tree_mask():
    """Where a flagged ordinary tree is faded: places round the edge of the player's see-through picture at zoom 1, and places near the corners
    of the window at zooms 0.5, 0.75 and 1.25 (is the picture fixed in window pixels?)."""
    phases = [{"name": "bg"}, {"name": "whole", "tiles": [tree_tile("ord", *TF_WHOLE_SPOT)]}]
    for dx, dy in TF_EDGE_SPOTS:
        phases.append({"name": f"ord_{dx:+d}_{dy:+d}", "tiles": [tree_tile("ord", dx, dy)]})
    field_scene("r_tf_mask", "One ordinary tree at places round the edge of the see-through picture, each frame after 3 seconds, after a frame "
                "without a tree and one with the tree where it is whole. Open field. Lighting off.", phases)
    for zoom in (0.5, 0.75, 1.25):
        tag = f"z{int(zoom * 100):03d}"
        phases = [{"name": f"{tag}_bg", "zoom": zoom}, {"name": f"{tag}_whole", "zoom": zoom, "tiles": [tree_tile("ord", *TF_WHOLE_SPOT)]}]
        for dx, dy in TF_CORNER_SPOTS:
            phases.append({"name": f"{tag}_ord_{dx:+d}_{dy:+d}", "zoom": zoom, "tiles": [tree_tile("ord", dx, dy)]})
        field_scene(f"r_tf_maskz{int(zoom * 100):03d}", f"Ordinary tree near the corners of the window at zoom {zoom}. Open field. Lighting off.", phases)


def tree_box():
    """The trees that are far to one side at the zooms that show them: is there a limit on how far from the player's column a tree is still
    chosen for the fade (the XXL tree 21 squares east on the player's row stayed whole)? Ordinary trees along the player's row and column and a
    diagonal, at zooms 2.0 and 2.5 (and 1.5)."""
    for zoom, reach in ((1.5, 15), (2.0, 19), (2.5, 24)):
        tag = f"z{int(zoom * 100):03d}"
        phases = [{"name": f"{tag}_bg", "zoom": zoom}, {"name": f"{tag}_whole", "zoom": zoom, "tiles": [tree_tile("ord", *TF_WHOLE_SPOT)]}]
        for n in range(12, reach + 1):
            phases.append({"name": f"{tag}_ord_{n:+d}_+0", "zoom": zoom, "tiles": [tree_tile("ord", n, 0)]})
            phases.append({"name": f"{tag}_ord_+0_{n:+d}", "zoom": zoom, "tiles": [tree_tile("ord", 0, n)]})
        for dx, dy in ((20, 10), (24, 12), (30, 16), (14, 14), (20, 20)):
            if abs(dx - dy) * 64 / zoom < 640 + 100:
                phases.append({"name": f"{tag}_ord_{dx:+d}_{dy:+d}", "zoom": zoom, "tiles": [tree_tile("ord", dx, dy)]})
        field_scene(f"r_tf_boxz{int(zoom * 100):03d}", f"Ordinary trees far along the row, the column and the diagonals at zoom {zoom}. Open field. Lighting off.", phases)


def tree_boxfine():
    """Where exactly the box of the flag ends along the x axis of the screen: trees 9 to 12 squares to the side at zoom 1.5, and the player's place
    inside its square moved (the tree's offset in x - y then changes by a fraction)."""
    zoom, tag = 1.5, "z150"
    phases = [{"name": f"{tag}_bg", "zoom": zoom}, {"name": f"{tag}_whole", "zoom": zoom, "tiles": [tree_tile("ord", *TF_WHOLE_SPOT)]}]
    for n in (9, 10, 11, 12):
        phases.append({"name": f"{tag}_ord_{n:+d}_+0", "zoom": zoom, "tiles": [tree_tile("ord", n, 0)]})
        phases.append({"name": f"{tag}_ord_+0_{n:+d}", "zoom": zoom, "tiles": [tree_tile("ord", 0, n)]})
    for n in (10, 11, 12):
        phases.append({"name": f"{tag}_ord_{n + 1:+d}_+1", "zoom": zoom, "tiles": [tree_tile("ord", n + 1, 1)]})
    for ox, oy, label in ((0.05, 0.95, "a"), (0.95, 0.05, "b")):   # x - y of the player shifts by -0.9 and +0.9
        for n in (10, 11):
            phases.append({"name": f"{tag}_ord_{n:+d}_+0_{label}", "zoom": zoom, "ox": ox, "oy": oy, "tiles": [tree_tile("ord", n, 0)]})
    field_scene("r_tf_boxfine", "Ordinary trees 9 to 12 squares to the side at zoom 1.5, and with the player at other places of its square. Lighting off.", phases)


def tree_zoomedge():
    """The size of the see-through picture at the zooms above 1: ordinary trees on the diagonal (their pixels reach the lower edge of the picture
    as they go south) at zooms 1.5, 2 and 2.5, one frame without a tree and one with the tree where it is whole at each zoom."""
    for zoom in (1.5, 2.0, 2.5):
        tag = f"z{int(zoom * 100):03d}"
        phases = [{"name": f"{tag}_bg", "zoom": zoom}, {"name": f"{tag}_whole", "zoom": zoom, "tiles": [tree_tile("ord", *TF_WHOLE_SPOT)]}]
        for n in range(5, 14):
            phases.append({"name": f"{tag}_ord_{n:+d}_{n:+d}", "zoom": zoom, "tiles": [tree_tile("ord", n, n)]})
        for n in (6, 8, 10):
            phases.append({"name": f"{tag}_ord_{n + 4:+d}_{n - 4:+d}", "zoom": zoom, "tiles": [tree_tile("ord", n + 4, n - 4)]})
            phases.append({"name": f"{tag}_ord_{n - 4:+d}_{n + 4:+d}", "zoom": zoom, "tiles": [tree_tile("ord", n - 4, n + 4)]})
        field_scene(f"r_tf_zoomedge{int(zoom * 100):03d}", f"Ordinary trees on and beside the diagonal at zoom {zoom}. Lighting off.", phases)


SLOW = {"GameTime.Speed.Half": True, "GameTime.Speed.Quarter": True, "GameTime.Speed.Eighth": True}   # the game's debug slow motion: 1/64
TF_SLOW_STEPS = 6
TF_SLOW_FRAMES = 300


def tree_slow():
    """The fade frozen part way: the game's clock at 1/64 so the fade of 0.0225 a frame moves 0.00035 a frame; the tree's own fade and crown
    numbers are listed at every frame of the shot (the mod reads them) and the shot shows what they look like. The player starts where the tree is
    unflagged (the tree at (-2, -2) of it), then stands where it is flagged (the tree at (4, 4) of it) for six shots, then goes back for six.
    `r_tf_slownt` is the same scene without a tree: its frames are the backgrounds."""
    tree = {"kind": "tile", "x": TF_FIELD[0] + 4, "y": TF_FIELD[1] + 4, "z": 0, "arg": f"tree:{TREE_SPRITES['ord']}:N:closed"}
    watch = [{"x": TF_FIELD[0] + 4, "y": TF_FIELD[1] + 4, "z": 0}]
    far = (TF_FIELD[0] + 6, TF_FIELD[1] + 6)
    phases = [{"name": "rest", "watch": watch}]
    phases += [{"name": f"out_{i:02d}", "px": TF_FIELD[0], "py": TF_FIELD[1], "watch": watch} for i in range(TF_SLOW_STEPS)]
    phases += [{"name": f"in_{i:02d}", "px": far[0], "py": far[1], "watch": watch} for i in range(TF_SLOW_STEPS)]
    tree_scene("r_tf_slow", "An ordinary tree at (4, 4) of the near place; the hidden player starts at the far place (tree whole), is put at the near place "
               "for six shots and then back at the far place for six; slow motion 1/64; one shot every 300 frames; the tree's numbers are listed at every frame.",
               phases, psettle=TF_SLOW_FRAMES, objects=[tree], x=far[0], y=far[1], settle_frames=3600, debug_options=dict(FULLBRIGHT, **SLOW))
    tree_scene("r_tf_slownt", "The same scene as r_tf_slow with no tree (the same black squares of never-seen ground, at the same moments: the background of every shot).",
               phases, psettle=TF_SLOW_FRAMES, objects=[], x=far[0], y=far[1], settle_frames=3600, debug_options=dict(FULLBRIGHT, **SLOW))


TF_HOUSE = (10704, 9383)


def tree_slowcut():
    """The end of a tall tree's cut, frozen part way (tree-fade.md TF15): the game's clock at 1/64; a JUMBOXL tree 3 squares north-west of the
    player outside the house east of the road (cut: crown value 0), then the player 6 squares east of it (the tree 9.2 squares away: not cut), the crown
    value rising 0.00035 a frame; one shot every 300 frames at zoom 2. `r_tf_slowcutbg` holds the two places without a tree."""
    away = (TF_HOUSE[0] + 6, TF_HOUSE[1])
    tree = {"kind": "tile", "x": TF_HOUSE[0] - 3, "y": TF_HOUSE[1] - 3, "z": 0, "arg": f"tree:{TREE_SPRITES['xl']}:N:closed"}
    watch = [{"x": TF_HOUSE[0] - 3, "y": TF_HOUSE[1] - 3, "z": 0}]
    phases = [{"name": "cut", "watch": watch}] + [{"name": f"away_{i:02d}", "px": away[0], "py": away[1], "watch": watch} for i in range(6)]
    scene("r_tf_slowcut", "A JUMBOXL tree 3 squares north-west of the player beside the house (cut), then the player 6 squares east (not cut); slow motion 1/64; "
          "one shot every 300 frames; zoom 2; the tree's numbers are listed at every frame.", phases, phase_settle=TF_SLOW_FRAMES, objects=[tree], x=TF_HOUSE[0],
          y=TF_HOUSE[1], zoom=2.0, settle_frames=600, debug_options=dict(FULLBRIGHT, **SLOW), vis={"radius": 1, "zmin": 0, "zmax": 0})
    scene("r_tf_slowcutbg", "The same scene as r_tf_slowcut with no tree (same moments, same black squares): the background of every shot.", phases,
          phase_settle=TF_SLOW_FRAMES, objects=[], x=TF_HOUSE[0], y=TF_HOUSE[1], zoom=2.0, settle_frames=600, debug_options=dict(FULLBRIGHT, **SLOW),
          vis={"radius": 1, "zmin": 0, "zmax": 0})


def tree_scenes():
    tree_grid("ord", TF_ORD_OFFSETS, "r_tf_ord")
    tree_grid("xxl", TF_XXL_OFFSETS, "r_tf_xxl")
    tree_zoom()
    tree_speed()
    tree_mask()
    tree_box()
    tree_boxfine()
    tree_zoomedge()
    tree_slow()
    tree_slowcut()


def main():
    erosion()
    interiors()
    item_scenes()
    cut_scenes()
    cut_out_scenes()
    cut_store_scenes()
    fade_scenes()
    furn_pairs()
    depth_pairs()
    places()
    camera()
    zoom_pairs()
    sprites()
    order_player()
    order_zombie()
    order_items()
    order_stack()
    light()
    tree_scenes()


if __name__ == "__main__":
    main()
