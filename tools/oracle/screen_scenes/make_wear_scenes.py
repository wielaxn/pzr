#!/usr/bin/env python3
"""Writes the worn-change scenes (r_wear_*.json) of the stock picture check of the played character's clothes (QUESTIONS render.worn.stockpicture.001).

    python3 tools/oracle/screen_scenes/make_wear_scenes.py

Every scene is on the gravel road at P = (10690, 9377), noon, clear, lighting off, zoom 0.5 (the body about twice its size at zoom 1), the player visible
and facing one direction. One description for all scenes (`DESCRIPTION`, set through the Lua calls of the player and its HumanVisual before the scene settles,
the starting worn list through setWornItem), so the character is the same on the stock side and on ours (the hair colour is the one our game starts with: see the note at `DESCRIPTION`). The first phase of a scene hides the player: the frame
without the body, whose difference to every other frame of the scene is the body's own mask on any scenery. The other phases wear (`wear`: a new item of the
type through the shipped wear action) and take off (`takeoff`) one garment at a time, in an order that repeats each change three times (a state is shot several
times: the stock's own spread between those shots is the tolerance of the compare, tools/parity/wear_stockpic/compare.py).
  r_wear_jacket[_NW|_SW|_NE]  bare, jacket on, off, on, off, on, off (facing SE, which is the way our new game's character stands at the start, and NW, SW and NE, which
                        our side reaches by one tap of the key W, A or D: the scene's `ours_keys`, read by tools/parity/wear_stockpic/capture_ours.py, not by the runner)
  r_wear_trousers       bare, trousers on and off three times
  r_wear_shirt          a denim shirt worn, a lumberjack shirt put on over it (it takes the place), the denim one back, three times
  r_wear_hat            bare head with short hair, a cap on and off three times
  r_wear_stack          bare, trousers, a shirt, a jacket, the shirt off, the trousers off
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PX, PY = 10690, 9377
FULLBRIGHT = {"FBORenderChunk.NoLighting": True, "FBORenderChunk.RenderVisionPolygon": False}
LOOK_FRAMES = 70
ZOOM = 0.5
# An item spec is TYPE or TYPE#r:g:b (the mod and our driver pin a new item's base texture, texture choice and tint: a new instance's own are random); the trousers are tinted.
JACKET, TROUSERS, HAT = "Base.Jacket_Black", "Base.Trousers_Denim#0.55:0.65:0.95", "Base.Hat_BaseballCap"
SHIRT_A, SHIRT_B = "Base.Shirt_Denim", "Base.Shirt_Lumberjack"
# The hair colour is the one our new game's character has (the Lua class ImmutableColor has no constructor on our side yet, so the colour cannot be set there: QUESTIONS render.worn.stockpicture.001);
# the stock is set to it, and the harness checks that both sides read the same description back.
DESCRIPTION = {"female": "0", "hair": "Short", "haircolor": "0.6509804,0.6431373,0.6235294", "beard": "", "skin": "0", "bodyhair": "0"}


def phase(name, state, wear=(), takeoff=()):
    """`state` labels the worn list the phase ends with (the compare groups the shots of one state: the stock's own spread); the runner does not read it."""
    ph = {"name": name, "player": "visible", "state": state}
    if takeoff:
        ph["takeoff"] = list(takeoff)
    if wear:
        ph["wear"] = list(wear)
    return ph


def scene(name, description, facing, phases, worn=(), ours_keys=""):
    s = {"x": PX, "y": PY, "z": 0, "zoom": ZOOM, "hour": 12.0, "weather": "clear", "ui": False, "player": "visible", "objects": [], "probes": [],
         "settle_frames": 4 * LOOK_FRAMES + 140, "description": description, "facing": facing, "look_around": LOOK_FRAMES, "debug_options": FULLBRIGHT,
         "dress": DESCRIPTION, "worn": list(worn), "ours_keys": ours_keys, "phases": [{"name": "nobody", "player": "hidden"}] + phases}
    (HERE / f"{name}.json").write_text(json.dumps(s, indent=1) + "\n")


def on_off(item, times=3):
    """bare, then the item on and off `times` times: the shots are bare_1, on_1, off_1, on_2, off_2, ..."""
    phases = [phase("bare_1", "bare")]
    for n in range(1, times + 1):
        phases.append(phase(f"on_{n}", "worn", wear=[item]))
        phases.append(phase(f"off_{n}", "bare", takeoff=[item.split("#")[0]]))
    return phases


def main():
    for facing, suffix, keys in (("SE", "", ""), ("NW", "_NW", "w"), ("SW", "_SW", "a"), ("NE", "_NE", "d")):
        scene(f"r_wear_jacket{suffix}", f"A bare character puts a jacket on and takes it off, three times, facing {facing}. Lighting off.", facing, on_off(JACKET), ours_keys=keys)
    scene("r_wear_trousers", "A bare character puts trousers on and takes them off, three times, facing SE. Lighting off.", "SE", on_off(TROUSERS))
    scene("r_wear_hat", "A character with short hair puts a cap on and takes it off, three times, facing SE. Lighting off.", "SE", on_off(HAT))
    shirts = [phase("denim_1", "denim")]
    for n in range(1, 4):
        shirts.append(phase(f"lumber_{n}", "lumber", wear=[SHIRT_B]))
        shirts.append(phase(f"denim_{n + 1}", "denim", wear=[SHIRT_A]))
    scene("r_wear_shirt", "A shirt is replaced by another shirt (a worn denim shirt, a lumberjack shirt put on, the denim one again), three times, facing SE. Lighting off.",
          "SE", shirts, worn=[SHIRT_A])
    stack = [phase("bare", "bare"), phase("trousers", "trousers", wear=[TROUSERS]), phase("shirt", "trousers+shirt", wear=[SHIRT_A]),
             phase("jacket", "trousers+shirt+jacket", wear=[JACKET]), phase("no_shirt", "trousers+jacket", takeoff=[SHIRT_A]),
             phase("no_trousers", "jacket", takeoff=[TROUSERS.split("#")[0]])]
    scene("r_wear_stack", "Trousers, a shirt and a jacket put on, then the shirt and the trousers taken off, facing SE. Lighting off.", "SE", stack)


if __name__ == "__main__":
    main()
