#!/usr/bin/env python3
"""Writes the scenes of the debug-mode renderer toggles research of 2026-11-11 (spec/ui/debug-mode.md, rules DB30 to DB39).

    python3 tools/oracle/screen_scenes/make_debug_scenes.py

Every scene is a variant of the house_a scene (the player inside, then outside at its east door; lighting off and vision polygon off as in the cut-away
audit scenes, so the only thing that differs between variants is the one toggle) or of the tree scene (the visible player behind a tree).
Run (one stock client start; the runner takes the client lock; silenced; scratch profile):
    python3 tools/oracle/resource_guard.py run --role screens -- python3 tools/oracle/screens.py --accept-tos --run-id dbg-toggles \
        --scene dbg_house_base --scene dbg_house_cutaway_off ... (the names printed by this script)
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE_OPTS = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
HOUSE = {"x": 10702, "y": 9383, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [], "probes": [],
         "settle_frames": 420, "vis": {"radius": 6, "zmin": 0, "zmax": 1}, "look_around": 70,
         "phases": [{"name": "inside", "px": 10698, "py": 9385}, {"name": "outside", "px": 10702, "py": 9383}]}
TREE = {"x": 10656, "y": 9292, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "visible", "objects": [], "probes": [],
        "settle_frames": 420, "vis": {"radius": 5, "zmin": 0, "zmax": 0}, "look_around": 70, "phases": [{"name": "tree_behind", "player": "visible"}]}

HOUSE_VARIANTS = {
    "base": {},
    "cutaway_off": {"Terrain.RenderTiles.Cutaway": False},
    "full_alpha": {"Terrain.RenderTiles.ForceFullAlpha": True},
    "walls_off": {"Terrain.RenderTiles.IsoGridSquare.Walls.Render": False},
    "objects_off": {"Terrain.RenderTiles.IsoGridSquare.Objects": False},
    "squares_off": {"Terrain.RenderTiles.RenderGridSquares": False},
    "sprites_off": {"IsoSprite.Render.Sprites": False},
}
TREE_VARIANTS = {"base": {}, "full_alpha": {"Terrain.RenderTiles.ForceFullAlpha": True}}


def write(name, base, extra, text):
    s = dict(base, description=text)
    s["debug_options"] = dict(BASE_OPTS, **extra)
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")
    print(name)


for key, extra in HOUSE_VARIANTS.items():
    write(f"dbg_house_{key}", HOUSE, extra, f"house_a, player inside then outside; lighting off, vision polygon off; toggle: {extra or 'none (baseline)'}")
for key, extra in TREE_VARIANTS.items():
    write(f"dbg_tree_{key}", TREE, extra, f"tree scene, visible player behind the tree; lighting off, vision polygon off; toggle: {extra or 'none (baseline)'}")
