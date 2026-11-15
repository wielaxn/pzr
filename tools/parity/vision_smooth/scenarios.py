"""Scenarios of the vision-smoothing harness (queue task VIS-SMOOTH): key and pointer scripts in the player-motion format
(tools/parity/player_motion/scripts.py: the same file drives the stock replay and our `pzr script`), each with the box of world squares the stock probe
reads at every update (tests/oracle/vision_smooth/vis_replay.lua) and, for the doorway, the objects whose alpha it reads.

A repeat of a scenario stands on ground the player has never seen (the seen memory is a state of the chunk, so a repeat on the same ground would see
nothing new): PLACES are windows of the stock map holding nothing but ground tiles (tools/parity/vision_smooth/find_open.py) at least 50 squares apart.

Directions are the screen compass of the player-motion scripts: the key D (screen east) walks to the world north-east, W (screen up) to the north-west,
S to the south-east, A to the south-west; a screen compass direction and its key set: E D, SE SD, S S, SW SA, W A, NW WA, N W, NE WD.
Python 3.11+, standard library only."""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "player_motion"))
import scripts as sc  # noqa: E402

# Centres of 28 by 28 windows of nothing but ground, level 0, at least 50 squares apart (find_open.py --side 28 --min-gap 50).
PLACES = [
    (10792.5, 9096.5), (10936.5, 9142.5), (10960.5, 9306.5), (10784.5, 9358.5), (10854.5, 9360.5), (10492.5, 9484.5), (10418.5, 9578.5),
    (10924.5, 9902.5), (10926.5, 9952.5), (10268.5, 10310.5), (10488.5, 10354.5), (10254.5, 10400.5), (10266.5, 10450.5),
]
SETTLE = 150
BOX_HALF_X, BOX_HALF_Y = 13, 10            # the squares read at every update: a box of 27 by 21 round the place (walks: shifted along the way)
POINTER_PIXELS = 250                       # the pointer's distance from the character; a press with the pointer left of 345 pixels from the window's edge does not aim
COMPASS_KEYS = {"N": "W", "NE": "WD", "E": "D", "SE": "SD", "S": "S", "SW": "SA", "W": "A", "NW": "WA"}
# the world facing of each screen compass direction (x east, y south), for the start facing of a scenario
COMPASS_FACING = {"N": (-0.7071, -0.7071), "NE": (0.0, -1.0), "E": (0.7071, -0.7071), "SE": (1.0, 0.0), "S": (0.7071, 0.7071), "SW": (0.0, 1.0),
                  "W": (-0.7071, 0.7071), "NW": (-1.0, 0.0)}

DOOR_START = (10712.5, 9383.5, 0)          # east of the house whose east wall has a door at (10700, 9383); walking west goes through it
DOOR_OBJECTS = [[x, y] for x in range(10692, 10703) for y in range(9379, 9388)]
DOOR_FRAME_OBJECTS = [[10700, 9382], [10700, 9383], [10700, 9384], [10699, 9383], [10701, 9383], [10700, 9381], [10700, 9385]]


def head(name, place, facing_dir, updates, note, settle=SETTLE):
    return {"kind": "scenario", "name": name, "actor": "player", "start": [place[0], place[1], 0], "facing": list(COMPASS_FACING[facing_dir]),
            "settle": settle, "updates": updates, "note": note}


def walk(name, place, direction, gait, hold, tail, repeat=None):
    keys = sc.GAITS[gait] + COMPASS_KEYS[direction]
    lines = [head(name, place, direction, hold + tail, f"{gait} {direction} for {hold} updates from rest, then stand")]
    return lines + [{"u": 0, "keys": keys}, {"u": hold, "keys": ""}]


def aim_turn(name, place, first, second, at=40, hold=240, tail=60):
    """The aim button held with the pointer at `first`, then moved to `second` at update `at` and held; the button is let go `hold` updates later."""
    lines = [head(name, place, first, at + hold + tail, f"aim at {first}, pointer to {second} at update {at}, button up at {at + hold}")]
    lines.append({"u": -SETTLE + 20, "mouse": sc.pointer_offset(first, POINTER_PIXELS), "button": "right"})
    lines.append({"u": at, "mouse": sc.pointer_offset(second, POINTER_PIXELS)})
    lines.append({"u": at + hold, "button": "none"})
    return lines


def key_turn(name, place, first, second, gait, lead=90, hold=150, tail=60):
    lines = [head(name, place, first, lead + hold + tail, f"{gait} {first} for {lead} updates, then {second} for {hold}, then stand")]
    return lines + [{"u": 0, "keys": sc.GAITS[gait] + COMPASS_KEYS[first]}, {"u": lead, "keys": sc.GAITS[gait] + COMPASS_KEYS[second]},
                    {"u": lead + hold, "keys": ""}]


def pan(name, place, direction, at=40, hold=200, tail=260):
    """The pan key held with the pointer `POINTER_PIXELS`... 400 px towards `direction` from update `at` on, released `hold` updates later; the player stands still."""
    lines = [head(name, place, direction, at + hold + tail, f"pan key held, pointer 400 px {direction}, from update {at} to {at + hold}")]
    lines.append({"u": -SETTLE + 20, "mouse": sc.pointer_offset(direction, 400), "button": "none"})
    lines.append({"u": at, "button": "pan"})
    lines.append({"u": at + hold, "button": "none"})
    return lines


def door_in(name, hold=380, tail=150):
    lines = [head(name, DOOR_START, "NW", hold + tail, "walk west from 12 squares east of the house, through its east door, into the room, then stand")]
    return lines + [{"u": 0, "keys": COMPASS_KEYS["NW"]}, {"u": hold, "keys": ""}]


def box_of(place, shift_x=(0, 0)):
    x, y = int(place[0]), int(place[1])
    return {"x0": x - BOX_HALF_X + shift_x[0], "x1": x + BOX_HALF_X + shift_x[1], "y0": y - BOX_HALF_Y, "y1": y + BOX_HALF_Y, "z": 0}


def catalog():
    """name -> (script lines, cfg) where cfg is the probe's box and objects."""
    out = {}

    def add(lines, cfg=None):
        place = lines[0]["start"]
        out[lines[0]["name"]] = (lines, cfg or {"box": box_of(place)})

    k = 0
    for rep in range(3):
        add(aim_turn(f"turn90_aim_r{rep}", PLACES[k], "E", "S")); k += 1
    for rep in range(3):
        add(aim_turn(f"turn180_aim_r{rep}", PLACES[k], "E", "W")); k += 1
    for rep in range(3):
        add(walk(f"walk_e_r{rep}", PLACES[k], "E", "walk", 150, 120)); k += 1
    for rep in range(2):
        add(walk(f"run_e_r{rep}", PLACES[k], "E", "run", 120, 120)); k += 1
    for rep in range(2):
        add(key_turn(f"keyturn90_walk_r{rep}", PLACES[k], "E", "S", "walk"), {"box": box_of(PLACES[k])}); k += 1
    for rep in range(3):
        add(pan(f"pan_e_r{rep}", PLACES[rep], "E"))
        add(pan(f"pan_n_r{rep}", PLACES[3 + rep], "N"))
    door_box = {"x0": 10690, "x1": 10716, "y0": 9376, "y1": 9390, "z": 0}
    for rep in range(2):
        add(door_in(f"door_in_r{rep}"), {"box": door_box, "objs": DOOR_OBJECTS, "frames": True, "frame_objs": DOOR_FRAME_OBJECTS, "open_doors": [[10700, 9383]]})
    return out


GROUPS = {
    "turn": lambda n: n.startswith("turn"),
    "walk": lambda n: n.startswith(("walk", "run", "keyturn")),
    "pan": lambda n: n.startswith("pan"),
    "door": lambda n: n.startswith("door"),
    "all": lambda n: True,
}


def select(spec):
    cat = catalog()
    names = []
    for item in spec.split(","):
        item = item.strip()
        if item in GROUPS:
            names += [n for n in cat if GROUPS[item](n)]
        elif item in cat:
            names.append(item)
        else:
            raise SystemExit(f"unknown scenario or group {item!r}; groups {sorted(GROUPS)}; scenarios {sorted(cat)}")
    seen = []
    for n in names:
        if n not in seen:
            seen.append(n)
    return seen


def write_script(name, directory):
    """Writes the key script file of a scenario (the file both sides read) and returns its path."""
    lines, cfg = catalog()[name]
    b = cfg["box"]
    head = dict(lines[0], box=[b["x0"], b["y0"], b["x1"], b["y1"]])      # the box of the flag log of our client (`--flag-log`); the stock replay ignores it
    path = Path(directory) / f"{name}.jsonl"
    path.write_text("\n".join(json.dumps(line) for line in [head] + lines[1:]) + "\n")
    return path


def lua_cfg(names):
    """Lua source of vs_cfg.lua: the box and objects of each scenario."""
    cat = catalog()
    parts = ["return {", "  default = { box = { x0 = 0, y0 = 0, x1 = 0, y1 = 0, z = 0 } },"]
    for n in names:
        cfg = cat[n][1]
        b = cfg["box"]
        fields = [f'box = {{ x0 = {b["x0"]}, y0 = {b["y0"]}, x1 = {b["x1"]}, y1 = {b["y1"]}, z = {b["z"]} }}']
        if "objs" in cfg:
            fields.append("objs = {" + ",".join(f"{{{o[0]},{o[1]}}}" for o in cfg["objs"]) + "}")
        if cfg.get("open_doors"):
            fields.append("openDoors = {" + ",".join(f"{{{o[0]},{o[1]}}}" for o in cfg["open_doors"]) + "}")
        if cfg.get("frames"):
            fields.append("frames = true")
            fields.append("frameObjs = {" + ",".join(f"{{{o[0]},{o[1]}}}" for o in cfg["frame_objs"]) + "}")
        parts.append(f'  ["{n}"] = {{ {", ".join(fields)} }},')
    parts.append("}")
    return "\n".join(parts) + "\n"


if __name__ == "__main__":
    for name, (lines, cfg) in catalog().items():
        print(name, lines[0]["start"], lines[0]["updates"], cfg["box"])
