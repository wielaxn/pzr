#!/usr/bin/env python3
"""Writes the floor-item scenes (r_item_*.json) of roadmap step S3.6 into this directory.

    python3 tools/oracle/screen_scenes/make_item_scenes.py

One scene per item type on the gravel road at P = (10690, 9377), noon, clear, lighting off: two rows of eight items of the type, the first on the
floor and the second raised to a table's height, each item at the middle of its own square turned by 0, 45, ... 315 degrees (the turn the mod
gives the item before it joins the square). `r_item_control` has no item: the frame the others are subtracted from, so the pixels of an item
come out alone. The objinfo listing of each sidecar gives the turn the game holds (`rot=`).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10690, 9377
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
LOOK_FRAMES = 70
TURNS = [0, 45, 90, 135, 180, 225, 270, 315]
RAISED = 0.302      # the height of a table top in levels (the office desks of int-g3)
ROW_FLOOR = (-3, -3)   # first square of the floor row (dx, dy from the player)
ROW_RAISED = (-4, 1)   # first square of the raised row
TYPES = ["Paperwork", "Newspaper_New", "MarkerRed", "Calculator", "Pillow", "Cologne", "Apple", "Nails", "Axe", "Hammer", "PillsAntiDep",
         "BookCooking1"]


def objects_of(full_type):
    objects = []
    for first, height in ((ROW_FLOOR, 0), (ROW_RAISED, RAISED)):
        for index, turn in enumerate(TURNS):
            objects.append({"kind": "item", "x": PX + first[0] + index, "y": PY + first[1],
                            "arg": f"Base.{full_type}@0.5,0.5,{height},{turn}"})
    return objects


def write(name, description, objects):
    scene = {"x": PX, "y": PY, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": objects,
             "probes": [], "settle_frames": 4 * LOOK_FRAMES + 140, "description": description, "phases": [{"name": "items"}],
             "debug_options": FULLBRIGHT, "look_around": LOOK_FRAMES, "vis": {"radius": 8, "zmin": 0, "zmax": 0}, "objinfo": True}
    (HERE / f"{name}.json").write_text(json.dumps(scene, indent=1) + "\n")


def main():
    write("r_item_control", "No item: the frame the r_item_* scenes are subtracted from. Lighting off.", [])
    for full_type in TYPES:
        write(f"r_item_{full_type.lower()}", f"Sixteen Base.{full_type} on the road, turned 0 to 315 degrees, floor row and raised row. Lighting off.",
              objects_of(full_type))


if __name__ == "__main__":
    main()
