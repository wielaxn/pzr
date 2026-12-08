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

The overlap scenes `r_wear_layers_*` (queue BUG-CLOTHING-OVERLAP-STOCK, spec/render/clothing-layers.md): one garment worn under another, in a cycle that repeats three times, each
state shot three times. A scene's `leaks` key lists the pairs of states the leak tool (tools/parity/wear_stockpic/leaks.py) compares: the state with the covered item and the same
state without it (the outer item stays); the pixels that differ, less the pixels that differ between two shots of one state (the idle animation), are what the stock draws of
the covered garment. The runner ignores the key.
  r_wear_layers_shirt_jacket        a denim shirt, a black jacket over it, glasses over both (glasses off, shirt off, jacket off)
  r_wear_layers_jumper_jacket       a V-neck jumper and a jacket (white-tint type tinted): a man; _f the same on a woman; _round a round-neck jumper and the black jacket; _hoodie a hoodie and the jacket
  r_wear_layers_pants_jacket        denim trousers and the tinted jacket; r_wear_layers_shorts_jacket boxing shorts and the same jacket
  r_wear_layers_tshirt_shirt_jacket a T-shirt, a lumberjack shirt, the black jacket, then each off from the inside out (two cycles)
  r_wear_layers_hat                 a bearded man: cap, cap and bandana mask, bandana mask, full balaclava, face balaclava; r_wear_layers_hat_jacket the cap on and off over the jacket
  r_wear_layers_bag[_NW]            the jacket and an ALICE pack (facing SE and NW), the pack alone
  r_wear_layers_fanny               a front fanny pack worn, the jacket put on over it, the pack alone off
  r_wear_layers_gloves              ice-hockey gloves on bare hands, over a shirt, over a shirt and the jacket
  r_wear_layers_holster             an ankle holster with a pistol attached, with and without trousers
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


def phase(name, state, wear=(), takeoff=(), acts=()):
    """`state` labels the worn list the phase ends with (the compare groups the shots of one state: the stock's own spread); the runner does not read it."""
    ph = {"name": name, "player": "visible", "state": state}
    if takeoff:
        ph["takeoff"] = list(takeoff)
    if wear:
        ph["wear"] = list(wear)
    if acts:
        ph["acts"] = list(acts)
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


BEARD = "Full"
# The overlap scenes: contrasting tints so that the covered garment's colour differs from the outer one's (a change row is a difference of pixels).
RED, BLUE, YELLOW = "0.9:0.25:0.25", "0.25:0.35:0.7", "0.9:0.8:0.25"
JACKET_TINTED = f"Base.Jacket_WhiteTINT#{BLUE}"
GLASSES = "Base.Glasses_Normal"
TSHIRT = "Base.Tshirt_ArmyGreen"
BALACLAVA_FULL, BALACLAVA_FACE, BANDANA = "Base.Hat_BalaclavaFull", "Base.Hat_BalaclavaFace", "Base.Hat_BandanaMask"
ALICE, FANNY = "Base.Bag_ALICEpack", "Base.Bag_FannyPackFront"
GLOVES = "Base.Gloves_IceHockeyGloves"
HOLSTER, PISTOL = "Base.HolsterAnkle", "Base.Pistol"


def cycle(steps, times=3, first_bare=True):
    """steps: (label, "+" or "-", item, state after); the phases of `times` repeats, named label_n; a bare first phase when `first_bare`.
    A step whose kind is "attach" has the item `Slot=Type` (an item attached at a slot of the character), "detach" clears the attached items."""
    phases = [phase("bare_1", "bare")] if first_bare else []
    for n in range(1, times + 1):
        for label, kind, item, state in steps:
            if kind in ("attach", "detach"):
                phases.append(phase(f"{label}_{n}", state, acts=[{"kind": kind, "arg": item}]))
            else:
                phases.append(phase(f"{label}_{n}", state, wear=[item] if kind == "+" else (), takeoff=[item.split("#")[0]] if kind == "-" else ()))
    return phases


def layers_scene(name, description, steps, leaks, facing="SE", keys="", dress=None, worn=(), times=3, first_bare=True):
    scene(f"r_wear_layers_{name}", description, facing, cycle(steps, times, first_bare), worn=worn, ours_keys=keys)
    path = HERE / f"r_wear_layers_{name}.json"
    data = json.loads(path.read_text())
    if dress:
        data["dress"] = {**DESCRIPTION, **dress}
    data["leaks"] = leaks
    path.write_text(json.dumps(data, indent=1) + "\n")


def pair_scene(name, description, inner, outer, inner_state, outer_state, dress=None, **kwargs):
    """inner on, outer on over it, inner off (the leak), outer off: bare, inner, inner+outer, outer, bare."""
    both = f"{inner_state}+{outer_state}"
    steps = [("in", "+", inner, inner_state), ("out", "+", outer, both), ("noin", "-", inner, outer_state), ("noout", "-", outer, "bare")]
    leaks = [{"name": f"{inner_state} under {outer_state}", "with": both, "without": outer_state}]
    if inner_state in ("trousers", "shorts"):       # the legs show below the jacket: only what lies inside the jacket's own silhouette is a leak
        leaks[0]["inside"] = {"outer": outer_state, "against": "bare"}
    layers_scene(name, description, steps, leaks, dress=dress, **kwargs)


def layer_scenes():
    shirt, jacket = SHIRT_A, JACKET
    layers_scene("shirt_jacket", "A denim shirt, a black jacket over it, glasses on both, taken off again, three times, facing SE. Lighting off.",
                 [("shirt", "+", shirt, "shirt"), ("sj", "+", jacket, "shirt+jacket"), ("sjg", "+", GLASSES, "shirt+jacket+glasses"), ("nog", "-", GLASSES, "shirt+jacket"),
                  ("noshirt", "-", shirt, "jacket"), ("nojacket", "-", jacket, "bare")],
                 [{"name": "shirt under jacket", "with": "shirt+jacket", "without": "jacket"},
                  {"name": "glasses added to shirt+jacket (D-2: more than the glasses?)", "with": "shirt+jacket+glasses", "without": "shirt+jacket"}])
    jumper = f"Base.Jumper_VNeck#{RED}"
    pair_scene("jumper_jacket", "A V-neck jumper and a tinted jacket over it, a man, three times, facing SE. Lighting off.", jumper, JACKET_TINTED, "jumper", "jacket")
    pair_scene("jumper_jacket_f", "A V-neck jumper and a tinted jacket over it, a woman, three times, facing SE. Lighting off.", jumper, JACKET_TINTED, "jumper", "jacket", dress={"female": "1"})
    pair_scene("jumper_round_jacket", "A round-neck jumper and the black jacket over it, three times, facing SE. Lighting off.", f"Base.Jumper_RoundNeck#{RED}", JACKET, "jumper", "jacket")
    pair_scene("hoodie_jacket", "A hooded sweater and a tinted jacket over it, three times, facing SE. Lighting off.", f"Base.HoodieDOWN_WhiteTINT#{RED}", JACKET_TINTED, "hoodie", "jacket")
    jacket_yellow = f"Base.Jacket_WhiteTINT#{YELLOW}"
    pair_scene("pants_jacket", "Denim trousers and a tinted jacket over them, three times, facing SE. Lighting off.", TROUSERS, jacket_yellow, "trousers", "jacket")
    pair_scene("shorts_jacket", "Boxing shorts and a tinted jacket over them, three times, facing SE. Lighting off.", "Base.Shorts_BoxingRed", jacket_yellow, "shorts", "jacket")
    tshirt_steps = [("t", "+", TSHIRT, "tshirt"), ("ts", "+", SHIRT_B, "tshirt+shirt"), ("tsj", "+", JACKET, "tshirt+shirt+jacket")]
    layers_scene("tshirt_shirt_jacket", "A T-shirt, a lumberjack shirt, the black jacket, then each taken off from the inside out (two ways), three times each, facing SE. Lighting off.",
                 [*tshirt_steps, ("nos", "-", SHIRT_B, "tshirt+jacket"), ("not", "-", TSHIRT, "jacket"), ("noj", "-", JACKET, "bare"),
                  *[(f"b{label}", kind, item, state) for label, kind, item, state in tshirt_steps],
                  ("not2", "-", TSHIRT, "shirt+jacket"), ("nos2", "-", SHIRT_B, "jacket"), ("noj2", "-", JACKET, "bare")],
                 [{"name": "shirt under jacket (T-shirt worn)", "with": "tshirt+shirt+jacket", "without": "tshirt+jacket"},
                  {"name": "T-shirt under jacket (shirt taken off)", "with": "tshirt+jacket", "without": "jacket"},
                  {"name": "T-shirt under shirt and jacket", "with": "tshirt+shirt+jacket", "without": "shirt+jacket"},
                  {"name": "shirt under jacket (no T-shirt)", "with": "shirt+jacket", "without": "jacket"}], times=3)
    cap = HAT
    hat_steps = [("cap", "+", cap, "cap"), ("capband", "+", BANDANA, "cap+bandana"), ("band", "-", cap, "bandana"), ("noband", "-", BANDANA, "bare"),
                 ("full", "+", BALACLAVA_FULL, "balaclava_full"), ("nofull", "-", BALACLAVA_FULL, "bare"), ("face", "+", BALACLAVA_FACE, "balaclava_face"),
                 ("noface", "-", BALACLAVA_FACE, "bare"), ("c2", "+", cap, "cap"), ("cface", "+", BALACLAVA_FACE, "cap+balaclava_face"), ("cfull", "+", BALACLAVA_FULL, "cap+balaclava_full"),
                 ("c2x", "-", BALACLAVA_FULL, "cap"), ("c2y", "-", cap, "bare")]
    layers_scene("hat", "A bearded man with short hair: a cap, the cap and a bandana mask, the mask alone, a full balaclava, a face balaclava, three times, facing SE. Lighting off.",
                 hat_steps, [], dress={"beard": BEARD})
    layers_scene("hat_jacket", "A character in a jacket puts a cap on and takes it off, three times, facing SE. Lighting off.",
                 [("cap", "+", cap, "jacket+cap"), ("nocap", "-", cap, "jacket")], [], worn=[JACKET], first_bare=False)
    pack_steps = [("j", "+", JACKET, "jacket"), ("jp", "+", ALICE, "jacket+pack"), ("p", "-", JACKET, "pack"), ("nop", "-", ALICE, "bare")]
    pack_leaks = [{"name": "the pack over the jacket: the pixels the pack adds", "with": "jacket+pack", "without": "jacket"}, {"name": "the pack alone: the pixels it adds to the bare body", "with": "pack", "without": "bare"},
                  {"name": "the jacket with the pack worn: the pixels the jacket adds", "with": "jacket+pack", "without": "pack"}]
    layers_scene("bag", "A jacket and an ALICE pack on the back, facing SE. Lighting off.", pack_steps, pack_leaks)
    layers_scene("bag_NW", "A jacket and an ALICE pack on the back, facing NW. Lighting off.", pack_steps, pack_leaks, facing="NW", keys="w")
    layers_scene("fanny", "A front fanny pack worn, a jacket put on over it, the pack taken off under the jacket, three times, facing SE. Lighting off.",
                 [("f", "+", FANNY, "fanny"), ("fj", "+", JACKET, "fanny+jacket"), ("j", "-", FANNY, "jacket"), ("noj", "-", JACKET, "bare")],
                 [{"name": "fanny pack under the jacket (the pack is not drawn when the jacket covers it?)", "with": "fanny+jacket", "without": "jacket"},
                  {"name": "fanny pack on the bare body (its pixels)", "with": "fanny", "without": "bare"}])
    layers_scene("gloves", "Ice-hockey gloves on bare hands, over a shirt, over a shirt and a jacket, three times, facing SE. Lighting off.",
                 [("g", "+", GLOVES, "gloves"), ("nog", "-", GLOVES, "bare"), ("s", "+", SHIRT_B, "shirt"), ("sg", "+", GLOVES, "shirt+gloves"), ("nog2", "-", GLOVES, "shirt"),
                  ("sj", "+", JACKET, "shirt+jacket"), ("sjg", "+", GLOVES, "shirt+jacket+gloves"), ("nog3", "-", GLOVES, "shirt+jacket"), ("noj", "-", JACKET, "shirt"),
                  ("nos", "-", SHIRT_B, "bare")],
                 [{"name": "gloves added over bare hands (skin of the hands)", "with": "gloves", "without": "bare"},
                  {"name": "gloves added over the shirt (the sleeves' cuffs at the hands)", "with": "shirt+gloves", "without": "shirt"},
                  {"name": "gloves added over shirt and jacket", "with": "shirt+jacket+gloves", "without": "shirt+jacket"}])


def holster_scenes():
    for name, slot, holster, over, over_name, over_state in (("ankle", "Holster Ankle", HOLSTER, TROUSERS, "trousers", "trousers"), ("shoulder", "Holster Shoulder", "Base.HolsterShoulder", JACKET, "a jacket", "jacket")):
        layers_scene(f"holster_{name}", f"A {name} holster with a pistol attached, {over_name} put on over it, the pistol taken off under them, {over_name} taken off, three times, facing SE. Lighting off.",
                     [("h", "+", holster, "holster"), ("hp", "attach", f"{slot}={PISTOL}", "holster+pistol"), ("hpo", "+", over, f"holster+pistol+{over_state}"),
                      ("ho", "detach", "", f"holster+{over_state}"), ("noo", "-", over, "holster"), ("noh", "-", holster, "bare")],
                     [{"name": f"the pistol on the {name} slot under {over_name}", "with": f"holster+pistol+{over_state}", "without": f"holster+{over_state}"},
                      {"name": f"the pistol on the {name} holster with nothing over it", "with": "holster+pistol", "without": "holster"}])


ZOMBIE_TINTS = {"top": "0.85:0.85:0.85", "pants": "0.3:0.35:0.45", "shoes": "0.6:0.6:0.6"}
ZOMBIE_BASE = [f"Base.Socks_Ankle", f"Base.Shoes_TrainerTINT#{ZOMBIE_TINTS['shoes']}", f"Base.Tshirt_DefaultTEXTURE_TINT#{ZOMBIE_TINTS['top']}", f"Base.Trousers_DefaultTEXTURE_TINT#{ZOMBIE_TINTS['pants']}"]


def zombie_scenes():
    """A stock zombie of the outfit Generic01 (placed at the middle of the player's square, the player hidden): untouched (its worn list read back), then its worn list pinned by Lua."""
    jumper, hoodie, jacket = f"Base.Jumper_VNeck#{RED}", f"Base.HoodieDOWN_WhiteTINT#{RED}", JACKET_TINTED
    lists = [("jj", "jumper+jacket", [jumper, jacket, *ZOMBIE_BASE]), ("j", "jacket", [jacket, *ZOMBIE_BASE]),
             ("hj", "hoodie+jacket", [hoodie, jacket, *ZOMBIE_BASE]), ("jumper", "jumper", [jumper, *ZOMBIE_BASE])]
    phases = [{"name": f"untouched_{n}", "player": "hidden", "state": "untouched", **({"acts": [{"kind": "zread", "arg": "untouched"}]} if n == 1 else {})} for n in (1, 2, 3)]
    for key, state, worn in lists:
        for n in (1, 2, 3):
            ph = {"name": f"{key}_{n}", "player": "hidden", "state": state}
            if n == 1:
                ph["acts"] = [{"kind": "zdress", "arg": ",".join(worn)}]
            phases.append(ph)
    s = {"x": PX, "y": PY, "z": 0, "zoom": ZOOM, "hour": 12.0, "weather": "clear", "ui": False, "player": "hidden", "objects": [{"kind": "zombie", "x": PX, "y": PY, "arg": "Generic01"}],
         "probes": [], "settle_frames": 4 * LOOK_FRAMES + 140, "description": "A stock zombie of the outfit Generic01: untouched, then its worn list pinned by Lua (jumper and jacket, the jacket alone, hoodie and jacket, the jumper alone). Lighting off.",
         "facing": "SE", "look_around": LOOK_FRAMES, "debug_options": FULLBRIGHT, "phases": phases, "dress": {"zombie_hold": "1"},
         "leaks": [{"name": "jumper under jacket (zombie)", "with": "jumper+jacket", "without": "jacket"}, {"name": "hoodie under jacket (zombie)", "with": "hoodie+jacket", "without": "jacket"},
                   {"name": "jacket over jumper (zombie): the jumper alone against the jumper and jacket", "with": "jumper+jacket", "without": "jumper"}]}
    (HERE / "r_wear_layers_zombie.json").write_text(json.dumps(s, indent=1) + "\n")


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
    layer_scenes()
    holster_scenes()
    zombie_scenes()


if __name__ == "__main__":
    main()
