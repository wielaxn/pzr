#!/usr/bin/env python3
"""Writes the gate scenes (r_gate_*.json): the stock's picture of the gates and fence doors, which it draws from 3D models
(spec/render/objects.md D2a, models-scene.md MS22), isolated on bare road and in place on the map.

    python3 tools/oracle/screen_scenes/make_gate_scenes.py

r_gate_iso:    every gate tile of the sheet fixtures_doors_fences_01 that has a model (spriteModels.txt), one at a time on the square
               diagonally below the player (as r_sprites), after an empty frame; zoom 1. The pictures: both edges, both hinge sides, closed
               and open, every gate family.
r_gate_iso_z2: a representative of each family at zoom 2.
r_gate_map_X_Y: the gate at the map square (X, Y), the player hidden on it; the gates the map holds near the spawn area.
Lighting off, as the other pixel scenes.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PX, PY = 10690, 9377
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
BASE = {"x": PX, "y": PY, "z": 0, "zoom": 1.0, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden",
        "objects": [], "probes": [], "settle_frames": 460, "look_around": 70, "debug_options": FULLBRIGHT}
SHEET = "fixtures_doors_fences_01"
# The gate squares of the map between x 10500 and 10900, y 9200 and 9600 (a scan of the map files), one scene each.
MAP_GATES = [(10612, 9390), (10624, 9390), (10637, 9341), (10651, 9567), (10670, 9417), (10664, 9503), (10667, 9569), (10676, 9513),
             (10680, 9361), (10681, 9421), (10686, 9443), (10699, 9406), (10707, 9402), (10707, 9558), (10715, 9396), (10716, 9536),
             (10721, 9522), (10736, 9505), (10738, 9528), (10738, 9556), (10774, 9530), (10779, 9515), (10778, 9549), (10791, 9528),
             (10822, 9514), (10824, 9409), (10841, 9545), (10871, 9535), (10691, 9569), (10717, 9569),
             (10613, 9390), (10781, 9515)]   # the last two: the double gates of two tiles (tiles 66, 67, 74, 75 and 114, 115, 122, 123)
FAMILY_REPRESENTATIVES = [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 128, 129, 130, 131]


def model_tiles():
    """The tile numbers of the sheet that have a model row in spriteModels.txt (the install is read from .local/config.toml)."""
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import pzmap
    text = (pzmap.install_media() / "spriteModels.txt").read_text(errors="replace")
    start = text.index(f"name = {SHEET},")
    end = text.find("tileset", start + 10)
    seg = text[start:end if end > 0 else len(text)]
    return sorted(int(m.group(1)) + 8 * int(m.group(2)) for m in re.finditer(r"xy = (\d+) (\d+)", seg))


def write(name, description, **extra):
    scene = dict(BASE, description=description)
    scene.update(extra)
    (HERE / f"{name}.json").write_text(json.dumps(scene, indent=1) + "\n")


def tile(sprite):
    return {"x": PX + 1, "y": PY + 1, "z": 0, "sprite": f"{SHEET}_{sprite}"}


def main():
    tiles = model_tiles()
    write("r_gate_iso", "Every gate tile with a model, one at a time on the square diagonally below the player, after an empty frame. Lighting off.",
          phases=[{"name": "empty"}] + [{"name": f"t{n}", "tiles": [tile(n)]} for n in tiles])
    write("r_gate_iso_z2", "A gate of each family at zoom 2.",
          phases=[{"name": "empty", "zoom": 2.0}] + [{"name": f"t{n}", "zoom": 2.0, "tiles": [tile(n)]} for n in FAMILY_REPRESENTATIVES])
    for x, y in MAP_GATES:
        write(f"r_gate_map_{x}_{y}", f"The map gate at {x},{y}, the player hidden on its square. Lighting off.",
              phases=[{"name": "gate"}], x=x, y=y, vis={"radius": 7, "zmin": 0, "zmax": 0})
    print(f"{len(tiles)} gate tiles, {len(MAP_GATES)} map gates")


if __name__ == "__main__":
    main()
