#!/usr/bin/env python3
"""Writes the scene files r_char_*.json of the character-rendering oracle (spec/render/models-scene.md).

    python3 tools/oracle/screen_scenes/make_char_scenes.py

Same conventions as make_render_scenes.py (the road at P = (10690, 9377), noon, clear, no UI). Scenes:

  r_char_depth   the player (visible) against wall pieces on squares at offsets whose pictures overlap the body, both pieces
                 behind and in front of it: the stock frame says which one wins at each overlap pixel (question R-chardepth).
                 Frames: wallonly_<cfg> (player hidden, camera at A), <P>_empty_hidden, <P>_empty_visible, <P>_<cfg>.
  r_char_zoom    the player at each zoom, visible and hidden: size of the body and of its shadow per zoom.
  r_char_face_X  the player facing one of the eight directions, visible and hidden (silhouettes of the idle pose).
  r_char_lit_H   the stock lighting on (vision cone, free clock) at hour H: the player visible and hidden.
  r_char_ar_C    (C a class of object: trees, bushes, fences, house walls, a door, a window) one object placed at a grid of squares around the
                 player on an open field, the player visible and hidden at each (which rows of the body the object covers, which it does not).
  r_char_arf_C   the same object at the squares next to the player, the player at the corners and edges of its square (the offset of the
                 body behind its feet plane at the north, west, south and east edges).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10690, 9377
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
LOOK_FRAMES = 70
BASE = {"x": PX, "y": PY, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden",
        "objects": [], "probes": [], "settle_frames": 300}
N_WALL, W_WALL = "walls_exterior_house_01_1", "walls_exterior_house_01_0"
POSITIONS = {"A": (0.5, 0.5), "B": (0.5, 0.95), "C": (0.95, 0.5), "D": (0.5, 0.05)}


def scene(name, description, phases, **extra):
    s = dict(BASE, description=description, phases=phases)
    s.update(extra)
    if s.get("debug_options") == FULLBRIGHT and "look_around" not in s:
        s["look_around"] = LOOK_FRAMES
        s["settle_frames"] = max(s["settle_frames"], 4 * LOOK_FRAMES + 140)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def tile(dx, dy, sprite):
    return {"x": PX + dx, "y": PY + dy, "z": 0, "sprite": sprite}


def depth_configs():
    """name -> (dx, dy, wall). North walls whose pictures cross the body column have tx - ty in {-1, 0}; west walls 0 and 1."""
    cfgs = {}
    for kind, sprite, diffs in (("N", N_WALL, (-1, 0)), ("W", W_WALL, (0, 1))):
        for diff in diffs:
            for s in range(-4, 5):
                if (s - diff) % 2:
                    continue
                tx, ty = (s + diff) // 2, (s - diff) // 2
                cfgs[f"{kind}_{tx}_{ty}".replace("-", "m")] = (tx, ty, sprite)
    return cfgs


def char_depth():
    cfgs = depth_configs()
    phases = [{"name": f"wallonly_{n}", "player": "hidden", "tiles": [tile(dx, dy, sp)]} for n, (dx, dy, sp) in cfgs.items()]
    plan = {"A": list(cfgs), "B": ["N_0_0", "W_0_0", "N_1_1"], "C": ["N_0_0", "W_0_0", "W_1_0"], "D": ["N_0_0", "W_0_0", "N_m1_m1"]}
    for pos, names in plan.items():
        ox, oy = POSITIONS[pos]
        phases.append({"name": f"{pos}_empty_hidden", "player": "hidden", "ox": ox, "oy": oy})
        phases.append({"name": f"{pos}_empty_visible", "player": "visible", "ox": ox, "oy": oy})
        for n in names:
            dx, dy, sp = cfgs[n]
            phases.append({"name": f"{pos}_{n}", "player": "visible", "ox": ox, "oy": oy, "tiles": [tile(dx, dy, sp)]})
    scene("r_char_depth", "The player against wall pieces on squares around it (R-chardepth). Lighting off.", phases, debug_options=FULLBRIGHT)


def char_zoom():
    phases = []
    for z in (0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5):
        n = f"z{int(z * 100):03d}"
        phases.append({"name": n + "_hidden", "zoom": z, "player": "hidden"})
        phases.append({"name": n + "_visible", "zoom": z, "player": "visible"})
    scene("r_char_zoom", "The player at every zoom, hidden and visible. Lighting off.", phases, debug_options=FULLBRIGHT)


def char_faces():
    for d in ("N", "NE", "E", "SE", "S", "SW", "W", "NW"):
        scene(f"r_char_face_{d}", f"The player facing {d}, hidden and visible. Lighting off.",
              [{"name": "hidden", "player": "hidden"}, {"name": "visible", "player": "visible"}], debug_options=FULLBRIGHT, facing=d)


def char_lit():
    for hour in (12.0, 22.0, 6.0):
        name = f"r_char_lit_{int(hour):02d}"
        scene(name, f"Stock lighting on at hour {hour}: the player hidden and visible, free clock.",
              [{"name": "hidden", "player": "hidden"}, {"name": "visible", "player": "visible"}], hour=hour, clock="free", look_around=70, phase_settle=240,
              settle_frames=1800, vis={"radius": 3, "zmin": 0, "zmax": 0})


HOUSE_WALL = (10694, 9387)  # the north wall of this square: the siding house south of the road, its utility box and pipes at the base


def char_wall():
    """The player south of the house's long wall (siding over brick, a utility box and pipes at its base) at 0.3 to 1.95 squares from it, visible and hidden."""
    for name, y, offsets in (("r_char_wall_a", HOUSE_WALL[1], (0.3, 0.5, 0.95)), ("r_char_wall_b", HOUSE_WALL[1] + 1, (0.5, 0.95))):
        phases = []
        for oy in offsets:
            tag = f"d{int(round(((y - HOUSE_WALL[1]) + oy) * 100)):03d}"
            phases.append({"name": f"{tag}_hidden", "player": "hidden", "ox": 0.5, "oy": oy})
            phases.append({"name": f"{tag}_visible", "player": "visible", "ox": 0.5, "oy": oy})
        scene(name, "The player in front of the house wall, near and far (wall and wall-attached objects against the body). Lighting off.", phases,
              debug_options=FULLBRIGHT, x=HOUSE_WALL[0], y=y)


def char_objects():
    """The player beside and on the squares of the barbecue grill (10700, 9381) and the chair (10700, 9382) of the house's east wall, near the door."""
    plan = (("r_char_obj_a", 10701, 9381, ((0.5, 0.5), (0.1, 0.5), (0.5, 0.95))),
            ("r_char_obj_b", 10701, 9382, ((0.1, 0.5), (0.1, 0.1))),
            ("r_char_obj_c", 10700, 9382, ((0.5, 0.5), (0.5, 0.9))))
    for name, x, y, places in plan:
        phases = []
        for ox, oy in places:
            tag = f"o{int(ox * 100):02d}_{int(oy * 100):02d}"
            phases.append({"name": f"{tag}_hidden", "player": "hidden", "ox": ox, "oy": oy})
            phases.append({"name": f"{tag}_visible", "player": "visible", "ox": ox, "oy": oy})
        scene(name, "The player beside the grill and the chair on the squares of the house's east wall. Lighting off.", phases, debug_options=FULLBRIGHT, x=x, y=y)


# The open field of the vision scenes (spec vision.md: a 29 by 29 box with no wall, fence or solid object but one tree far to the north): the
# player stands at P and the object moves, so every frame of a scene has the same camera and the same ground.
FIELD = (10652, 9311)
AROUND_PLACES = ((0, 0), (0, -1), (0, -2), (0, 1), (0, 2), (1, 0), (2, 0), (-1, 0), (-2, 0),
                 (1, -1), (2, -2), (1, 1), (2, 2), (-1, 1), (-2, 2), (-1, -1), (-2, -2))
TREE_SETTLE, PLAIN_SETTLE = 200, 70
# class -> (sprites placed together, tree?). Trees are made as tree objects (they fade); the rest are plain tiles. Placed wall pieces, fences, doors and
# windows are left out on purpose: the stock cuts every such piece within a few squares of the player to a low stub (cut-away, spec cutaway.md C5), a client
# tile as much as a map one, and the cut-away of ours does not see client tiles; the frames of those (run `chararound-2`, wall_n and fence_hi_n) show the stubs.
# Real fences and walls are measured on the map itself (`char_real_map`).
AROUND_CLASSES = {
    "tree_ord": (["tree:e_americanholly_1_2:N:closed"], True),
    "tree_jumbo": (["tree:e_redmapleJUMBO_1_1:N:closed"], True),
    "tree_xxl": (["tree:e_redmapleJUMBOXXL_1_0:N:closed"], True),
    # no dead tree picture is in the install's packs (the tile sheet vegetation_trees_01 has no pictures); the stumps are plain sprites of the jumbo packs
    "stump": (["e_stumps_JUMBOXL_8"], False),
    "stump_roots": (["e_stumps_JUMBOXXL_8"], False),
    "bush": (["f_bushes_1_4"], False),
    "hedge": (["vegetation_ornamental_01_4"], False),
}


def around_tag(dx, dy):
    return f"x{dx:+d}y{dy:+d}".replace("+", "p").replace("-", "m")


def around_tiles(sprites, dx, dy):
    return [{"x": FIELD[0] + dx, "y": FIELD[1] + dy, "z": 0, "sprite": sp} for sp in sprites]


def around_phases(sprites, places, ox=0.5, oy=0.5, prefix=""):
    phases = []
    for dx, dy in places:
        tag = prefix + around_tag(dx, dy)
        for mode in ("hid", "vis"):
            phases.append({"name": f"{tag}_{mode}", "player": "hidden" if mode == "hid" else "visible", "ox": ox, "oy": oy,
                           "tiles": around_tiles(sprites, dx, dy)})
    return phases


def char_around():
    """One object at a grid of squares around the standing player (the object moves, the player and the camera stay), the player hidden and visible."""
    for name, (sprites, is_tree) in AROUND_CLASSES.items():
        phases = [{"name": f"bg_{m}", "player": "hidden" if m == "hid" else "visible", "ox": 0.5, "oy": 0.5} for m in ("hid", "vis")]
        phases += around_phases(sprites, AROUND_PLACES)
        scene(f"r_char_ar_{name}", f"The object {name} {sprites} at squares around the standing player (open field). Lighting off.", phases,
              debug_options=FULLBRIGHT, character="body", x=FIELD[0], y=FIELD[1], phase_settle=TREE_SETTLE if is_tree else PLAIN_SETTLE, vis={"radius": 1, "zmin": 0, "zmax": 0})


REAL_PLACES = {
    # name: (square x, square y, [(ox, oy), ...]): the player on the real map near a fence or wall, both sides of it, the pieces' own cut-away at work
    "fence_n_a": (10694, 9389, ((0.5, 0.1), (0.5, 0.5), (0.5, 0.9))),         # north of the low wooden fence along y = 9390, 0.9 to 0.1 squares from it
    "fence_n_b": (10694, 9388, ((0.5, 0.5), (0.5, 0.95))),                    # 1.5 and 1.05 squares north of it
    "fence_s_a": (10694, 9390, ((0.5, 0.05), (0.5, 0.5), (0.5, 0.95))),       # south of it, the fence behind
    "fence_s_b": (10694, 9391, ((0.5, 0.5),)),
    "hfence_n_a": (10703, 9389, ((0.5, 0.5), (0.5, 0.9))),                    # north of the high wooden fence (10702 and 10703, y = 9390)
    "hfence_n_b": (10703, 9388, ((0.5, 0.5),)),
    "hfence_s_a": (10703, 9390, ((0.5, 0.05), (0.5, 0.5), (0.5, 0.95))),
    "wfence_w_a": (10640, 9375, ((0.5, 0.5), (0.9, 0.5))),                    # west of the privacy fence along x = 10641 (y 9372 to 9379)
    "wfence_w_b": (10639, 9375, ((0.5, 0.5),)),
    "wfence_e_a": (10641, 9375, ((0.05, 0.5), (0.5, 0.5), (0.95, 0.5))),      # east of it
    "wfence_e_b": (10642, 9375, ((0.5, 0.5),)),
    "wall_n_a": (10695, 9377, ((0.5, 0.5), (0.5, 0.9))),                      # north of the wooden house wall along y = 9378 (outside), 0.5 and 0.1 squares from it
    "wall_n_b": (10695, 9376, ((0.5, 0.5), (0.5, 0.9))),
    "wall_e_a": (10700, 9380, ((0.5, 0.5), (0.1, 0.5))),                      # east of the siding house's east wall along x = 10700, outside, the wall behind
    "wall_w_a": (10699, 9380, ((0.5, 0.5), (0.9, 0.5))),                      # inside it, west of the wall, the wall in front
}


def char_real_map():
    """The player at places round real fences and house walls (their own cut-away stubs at work): hidden and visible at each, for the real-map gate."""
    for name, (x, y, spots) in REAL_PLACES.items():
        phases = []
        for ox, oy in spots:
            tag = f"p{int(round(ox * 100)):02d}_{int(round(oy * 100)):02d}"
            phases.append({"name": f"{tag}_hid", "player": "hidden", "ox": ox, "oy": oy})
            phases.append({"name": f"{tag}_vis", "player": "visible", "ox": ox, "oy": oy})
        scene(f"r_char_rm_{name}", f"The player at places round a real fence or wall on the map ({name}). Lighting off.", phases,
              debug_options=FULLBRIGHT, character="body", x=x, y=y, phase_settle=PLAIN_SETTLE)


FRACTION_PLACES = ((0, 0), (1, 0), (0, 1), (-1, 0), (0, -1))
FRACTION_PLAYER = ((0.1, 0.1), (0.9, 0.9), (0.5, 0.05), (0.95, 0.5))


def char_around_fractions():
    """The same objects at the squares next to the player, with the player at the corners and edge middles of its square."""
    for name in ("stump_roots",):
        sprites, is_tree = AROUND_CLASSES[name]
        phases = []
        for ox, oy in FRACTION_PLAYER:
            prefix = f"p{int(ox * 100):02d}_{int(oy * 100):02d}_"
            phases.append({"name": prefix + "bg_hid", "player": "hidden", "ox": ox, "oy": oy})
            phases.append({"name": prefix + "bg_vis", "player": "visible", "ox": ox, "oy": oy})
            phases += around_phases(sprites, FRACTION_PLACES, ox, oy, prefix)
        scene(f"r_char_arf_{name}", f"The object {name} next to the player, who stands at corners and edges of its square. Lighting off.", phases,
              debug_options=FULLBRIGHT, character="body", x=FIELD[0], y=FIELD[1], phase_settle=TREE_SETTLE if is_tree else PLAIN_SETTLE, vis={"radius": 1, "zmin": 0, "zmax": 0})


if __name__ == "__main__":
    char_around()
    char_around_fractions()
    char_real_map()
    char_objects()
    char_wall()
    char_depth()
    char_zoom()
    char_faces()
    char_lit()
