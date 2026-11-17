#!/usr/bin/env python3
"""Writes the scenes of the wind sway research of 2026-11-15 (spec/render/wind-objects.md) into tests/oracle/wind/scenes/.

    python3 tests/oracle/wind/make_wind_scenes.py
    python3 tests/oracle/wind/run_wind.py --run-id wo-1 --scene r_wind_trees --scene r_wind_plants

Groups (every phase sets all the weather channels it uses; clock held at noon, lighting off, the player hidden at the scene's square):
  r_wind_trees   three rows of five trees of one wind type each (e_virginiapine_1 type 1, e_americanlinden_1 type 2, e_americanholly_1 type 3), zoom 2.5 (the game's zoom z shows 1/z of the world: 2.5 is the widest view; the trees stand north-west of the player so none is faded, tree-fade TF);
  r_wind_plants  grass (e_newgrass_1 types 1, 2, 3), bushes (f_bushes_1 types 2 and 1) and a plant row (d_plants_1 type 2), zoom 1.25;
  r_wind_fire    one fire, wind 0 and 1.0 (both signs of the wind angle);
  r_wind_off     the tree rows with the client option off (wind 0 and 1.0 only), for the no-sway reference.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "scenes"
CX, CY = 10652, 9311        # the open field of the tree scenes (r_char_ar_tree_ord)
BASE = {"zoom": 1.0, "hour": 12.0, "weather": "natural", "ui": False, "player": "hidden", "objects": [], "probes": [], "settle_frames": 420,
        "look_around": 70, "phase_settle": 480, "facing": "W", "ox": 0.5, "oy": 0.5,
        "debug_options": {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False},
        "vis": {"radius": 12, "zmin": 0, "zmax": 0}}
F = {"p": "FLOAT_PRECIPITATION_INTENSITY", "w": "FLOAT_WIND_INTENSITY", "a": "FLOAT_WIND_ANGLE_INTENSITY", "f": "FLOAT_FOG_INTENSITY", "c": "FLOAT_CLOUD_INTENSITY"}
WINDS = (0.0, 0.1, 0.2, 0.3, 0.5, 0.7, 1.0)
REPEATS = 3


def phase(name, w=0.0, a=1.0, p=0.0, snow=False, **extra):
    d = {"name": name, "climate": {F["p"]: p, F["w"]: w, F["a"]: a, F["f"]: 0.0, F["c"]: 0.0}, "bool": {"BOOL_IS_SNOW": snow}}
    d.update(extra)
    return d


def wind_phases(winds, repeats):
    ph = []
    for w in winds:
        for k in range(repeats):
            ph.append(phase(f"w{int(round(w * 100)):03d}_{k}", w=w))
    ph.append(phase("w050_neg", w=0.5, a=-1.0))
    ph.append(phase("w100_neg", w=1.0, a=-1.0))
    return ph


def grid(rows, columns, row_step, base_dx, base_dy, col_step=1):
    """rows: list of (label, sprite). Square of column c (0 to columns - 1) of row r: a screen-horizontal line (x + col_step, y - col_step per column), rows row_step squares apart."""
    objs = []
    half = columns // 2
    for r, (label, sprite) in enumerate(rows):
        rr = r - (len(rows) - 1) / 2
        for c in range(columns):
            x = CX + (c - half) * col_step + int(round(row_step * rr)) + base_dx
            y = CY - (c - half) * col_step + int(round(row_step * rr)) + base_dy
            objs.append({"kind": "tile", "x": x, "y": y, "z": 0, "arg": sprite, "label": f"{label}c{c}"})
    return objs


def scene(name, description, objs, phases, **extra):
    s = dict(BASE, description=description, x=CX, y=CY, z=0)
    s.update(extra)
    s["objects"] = [{k: v for k, v in o.items() if k != "label"} for o in objs]
    s["probe_labels"] = [{"label": o["label"], "x": o["x"], "y": o["y"], "z": o["z"]} for o in objs]
    s["phases"] = phases
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def tree_rows():
    return [("t1", "tree:e_virginiapine_1_3:N:closed"), ("t2", "tree:e_americanlinden_1_3:N:closed"), ("t3", "tree:e_americanholly_1_3:N:closed")]


def main():
    trees = grid(tree_rows(), 5, 4, -6, -6, col_step=4)
    scene("r_wind_trees", "Three rows of five trees (two squares apart) of the wind types 1, 2, 3 (tree size 4) in the open field, the wind 0 to 1 with a positive wind angle, three pictures each. Lighting off.",
          trees, wind_phases(WINDS, REPEATS), zoom=2.5)
    plants = grid([("g1", "e_newgrass_1_0"), ("g2", "e_newgrass_1_8"), ("g3", "e_newgrass_1_16"), ("b2", "f_bushes_1_0"), ("b1", "f_bushes_1_8"), ("p2", "d_plants_1_0")],
                  10, 2, 0, 0)
    scene("r_wind_plants", "Rows of ten grass tufts (wind types 1, 2, 3), bushes (types 2 and 1) and a plant row (type 2), the wind 0 to 1, three pictures each. Lighting off.",
          plants, wind_phases(WINDS, 2), zoom=1.25)
    fire_at = {"kind": "fire", "x": CX, "y": CY + 2, "z": 0, "arg": ""}
    fire = []
    for k in range(2):
        fire += [phase(f"fire_w000_{k}", w=0.0, acts=[fire_at]), phase(f"fire_w100p_{k}", w=1.0, a=1.0, acts=[fire_at]), phase(f"fire_w100n_{k}", w=1.0, a=-1.0, acts=[fire_at])]
    scene("r_wind_fire", "A fire on one square, the wind 0 and 1.0 with the two wind angle signs: does the smoke bend. Lighting off.", [], fire, zoom=1.0)
    off = [phase("w000_0", w=0.0), phase("w100_0", w=1.0), phase("w100_1", w=1.0)]
    scene("r_wind_off", "The tree rows with the sprite effects option off: wind 0, then 1.0. Lighting off.", trees, off, zoom=2.5)


if __name__ == "__main__":
    main()
