"""Key scripts of the player-motion harness: the catalog of scenarios and the one JSONL format both sides read.

A script file is JSON lines:

    {"kind":"scenario","name":"reversal_run_da","actor":"player","start":[10690.5,9377.5,0],"facing":[0.7071,0.7071],"settle":120,"updates":280}
    {"u":0,"keys":"RD"}                  from script update 0 the keys R and D are held
    {"u":70,"keys":"RA"}                 from update 70 on, R and A
    {"u":140,"event":"spawn","kind":"zombie",...}     an event (see EVENTS; an event neither side can run fails the run, naming what is missing)

    {"u":-50,"mouse":[400,0],"button":"right"}      the pointer 400 pixels right of the character on the screen, the right button held
A "screen":[x,y] in place of "mouse" is an absolute screen pixel (to point at the HUD). "button" may also be "pan": the pan-camera key held
(the stock binds it for the run). A scenario line may carry "equip":{"item":"Base.Axe","two_handed":true}: the stock puts the item in the
player's hands; ours does not yet.
Pointer lines: "mouse" is an offset in screen pixels from the character's place on the screen (the camera follows the character, so the
offset is what the player aims at), "button" is "right" (down) or "none" (up); both stay as they are until a line changes them. A
negative "u" is during the settle (-50: fifty updates before the settle ends); the pointer is set at the start of the settle, so a steady
aim is there before update 0. The stock moves a real pointer (a key event tool on the hidden display), so it is not update-exact: use it
for steady states. Ours takes the same lines as `mouse` and `aim` of the script keys (see crates/apps/client/src/logic/input_script.rs).

The first line may also carry "shots":[90] (updates at which the stock pauses the world and takes its pictures; with the java agent of `.local/oracle-hooks/` also a dump of the bones, README "Bone dumps")
and "notwist":true (the stock's spine twist switched off for the run, a debug option). Ours ignores both.

Keys are letters: W A S D (forward, left, backward, right), R (run), P (sprint), C (sneak while the letter is in the set). A line with
"keys" replaces the set; "u" counts the updates of the script, update 0 being the first update after the settle (the player stands
still for `settle` updates before it, on both sides). The state line of update u is the state after that update ran.
The actor is `player` for now; the field is there so that later kinds (zombie:<n>, vehicle:<type>, animal:<type>) are additions.

Python 3.11+, standard library only.
"""
import json
import math
from pathlib import Path

START = (10690.5, 9377.5, 0)       # the scene start of our client: open ground
FACING_START = (0.70710678, 0.70710678)   # south-east: the resting direction of a standing player
SETTLE = 120
GAITS = {"walk": "", "run": "R", "sprint": "P"}
DIRS = {"W": "W", "WD": "WD", "D": "D", "SD": "SD", "S": "S", "SA": "SA", "A": "A", "WA": "WA"}     # the eight directions as key sets
OPPOSITE = {"W": "S", "WD": "SA", "D": "A", "SD": "WA", "S": "W", "SA": "WD", "A": "D", "WA": "SD"}
PERIOD = 70        # the owner's recording: a reversal about once a second

# Events a script may hold and who can run them. A side that cannot run one fails the whole run with this table printed.
EVENTS = {
    "set_time": {"stock": "lua", "ours": False, "note": "time of day"},
    "spawn": {"stock": "todo", "ours": False, "note": "zombie, animal or vehicle at a place with attributes; stock needs the add-zombies / add-vehicle Lua calls"},
    "use_item": {"stock": "todo", "ours": False, "note": "equip or use an item through a timed action; needs the inventory and timed-action Lua API"},
    "attack": {"stock": "todo", "ours": False, "note": "swing, shove or fire at a target at an update"},
    "door": {"stock": "todo", "ours": False, "note": "open or close a door on a square"},
    "vehicle": {"stock": "todo", "ours": False, "note": "enter, exit or drive a vehicle (input steps for the drive keys)"},
    "set_variable": {"stock": "lua", "ours": False, "note": "set an animation variable of the actor"},
}


def scenario(name, steps, tail=60, start=START, settle=SETTLE, note=""):
    """steps: list of (updates, keys); the script ends after `tail` more updates of no keys."""
    lines, u = [], 0
    for count, keys in steps:
        lines.append({"u": u, "keys": keys})
        u += count
    lines.append({"u": u, "keys": ""})
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(start), "facing": list(FACING_START), "settle": settle,
            "updates": u + tail, "note": note}
    return [head] + lines


def reversal(gait, first, period=PERIOD, halves=4):
    second = OPPOSITE[first]
    keys = GAITS[gait]
    steps = [(period, keys + (first if i % 2 == 0 else second)) for i in range(halves)]
    return scenario(f"reversal_{gait}_{first.lower()}{second.lower()}", steps, note=f"{first} then {second} every {period} updates at {gait}")


def start_from_rest(gait, direction, hold=90):
    return scenario(f"start_{gait}_{direction.lower()}", [(hold, GAITS[gait] + DIRS[direction])], tail=90)


def stop_from(gait, direction="D", hold=120):
    return scenario(f"stop_{gait}_{direction.lower()}", [(hold, GAITS[gait] + DIRS[direction])], tail=120)


# The start place has a fence and a house wall about four tiles to the north-east and north (y below 9373.3): the stock climbs the fence
# where ours is stopped by the wall, so a scenario that keeps going that way (D, W, WD for more than about 45 updates) is not comparable past
# that point (`stop_run_d`, `stop_sprint_d`, `turn_run_d_w`: the stock's rows are fence climbs). The release scenarios below go south, over
# open ground, so that a difference is the locomotion's.
RELEASE_HOLD = 40
RELEASE_GAPS = (1, 3, 6, 9, 12)
# the two keys held (south) and the key that stays held after the first release, in both orders: SA -> A leaves the west key (south-west), SA -> S the south key (south-east)
RELEASE_KEYS = (("SA", "A"), ("SA", "S"))


def release(gait, first, second, gap, hold=RELEASE_HOLD):
    """Two keys held, one let go (`second` stays), and `gap` updates later the other (gap 0: both at once): a partial release, the turn
    to the key that stays, and the stop. Names release_<gait>_<first>_<second>_g<gap>."""
    keys = GAITS[gait]
    steps = [(hold, keys + first)] + ([(gap, keys + second)] if gap else [])
    return scenario(f"release_{gait}_{first.lower()}_{second.lower()}_g{gap}", steps, tail=150,
                    note=f"{gait}: keys {first} for {hold} updates, then {second} for {gap}, then none")


SPAM_PERIODS = (10, 20, 30, 45)
SPAM_FLIPS = 8


def spam(gait, period, flips=SPAM_FLIPS):
    """The owner's key spam: A and D alternating every `period` updates (shorter than a turn-around takes, so the turn-around is cut short
    or not played), starting south-west where the way is open. Names spam_<gait>_<period>."""
    keys = GAITS[gait]
    steps = [(period, keys + ("A" if i % 2 == 0 else "D")) for i in range(flips)]
    return scenario(f"spam_{gait}_{period}", steps, tail=90, note=f"{gait}: A and D alternating every {period} updates, {flips} times")


MASH_PERIODS = (1, 3, 10)
MASH_UPDATES = 120
MASH_CYCLE = ("D", "W", "S")


def mash(gait, period, updates=MASH_UPDATES):
    """The owner's third report: in the middle of a sharp turn (A held for 70 updates, then D for 4: the body is turning round) the keys D, W and
    S are mashed, one after the other, each held `period` updates, for `updates` updates. Does the player freeze (no movement while a key
    is held)? Names mash_<gait>_<period>."""
    keys = GAITS[gait]
    steps = [(70, keys + "A"), (4, keys + "D")]
    cycles = max(updates // period, 1)
    steps += [(period, keys + MASH_CYCLE[i % len(MASH_CYCLE)]) for i in range(cycles)]
    return scenario(f"mash_{gait}_{period}", steps, tail=60, note=f"{gait}: A 70, D 4, then D, W, S each {period} updates for {updates} updates")


CARDINALS = {"N": "WD", "E": "SD", "S": "SA", "W": "WA"}      # the keys of the four compass directions (two keys each)


def rest(gait, cardinal, hold=40, prefix="rest"):
    """A stop from a steady gait along a compass direction (two keys held), the body already facing it: does the facing settle to a diagonal
    (client-rates T1) and play the turn-in-place clip, or does the player coast on? Names rest_<gait>_<n|e|s|w>."""
    return scenario(f"{prefix}_{gait}_{cardinal.lower()}", [(hold, GAITS[gait] + CARDINALS[cardinal])], tail=150, note=f"{gait} {cardinal}, keys {CARDINALS[cardinal]} for {hold} updates, then none")


def stop_from_open(gait, direction, hold=120):
    """A stop from a steady gait over open ground (south-west or south-east of the start place): the stop distance and updates, with the
    body already on the direction (the old `stop_<gait>_d` scenarios run into the fence)."""
    return scenario(f"stopopen_{gait}_{direction.lower()}", [(hold, GAITS[gait] + DIRS[direction])], tail=120, note=f"{gait} {direction} over open ground, then every key up")


def turn(gait, a, b, hold=90):
    return scenario(f"turn_{gait}_{a.lower()}_{b.lower()}", [(hold, GAITS[gait] + DIRS[a]), (hold, GAITS[gait] + DIRS[b])], tail=60)


AIM_DISTANCES = (150, 400)
# weapons of the armed aim grid: (name, item type, held in both hands)
WEAPONS = (("onehand", "Base.Hammer", False), ("twohand", "Base.Axe", True), ("gun", "Base.Pistol", False))
# a place on the screen over the always-visible HUD buttons (the inventory button of the left column): absolute pixels, not an offset
UI_POINT = [33, 142]
# the compass directions on the screen (x right, y down), as unit steps; the movement keys of the same directions
SCREEN_STEPS = {"N": (0, -1), "NE": (1, -1), "E": (1, 0), "SE": (1, 1), "S": (0, 1), "SW": (-1, 1), "W": (-1, 0), "NW": (-1, -1)}
KEYS_OF_SCREEN = {"N": "W", "NE": "WD", "E": "D", "SE": "SD", "S": "S", "SW": "SA", "W": "A", "NW": "WA"}   # W is screen up (north-west in the world)
SCREEN_ORDER = list(SCREEN_STEPS)
AIM_HOLD = 120
AIM_SETTLE = 60


def pointer_offset(direction, distance):
    """The screen offset of the pointer `distance` pixels from the character towards a compass direction."""
    dx, dy = SCREEN_STEPS[direction]
    length = math.hypot(dx, dy)
    return [round(dx / length * distance), round(dy / length * distance)]


def aim_scenario(mouse_dir, distance, move_dir, gait, aiming=True):
    """The right button (or not) held with the pointer `distance` pixels away towards `mouse_dir`, the keys of `move_dir` held (with the gait
    key) for AIM_HOLD updates after AIM_SETTLE: steady speed against the angle between the move direction and the facing."""
    kind = "aim" if aiming else "noaim"
    name = f"{kind}_{mouse_dir.lower()}{distance}_{move_dir.lower()}_{gait}"
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(START), "facing": list(FACING_START), "settle": AIM_SETTLE,
            "updates": AIM_HOLD + 20, "window": [1920, 1080],
            "note": f"{kind}: pointer {distance} px {mouse_dir}, keys {move_dir} at {gait}"}
    return [head, {"u": -AIM_SETTLE + 10, "mouse": pointer_offset(mouse_dir, distance), "button": "right" if aiming else "none"},
            {"u": 0, "keys": GAITS[gait] + KEYS_OF_SCREEN[move_dir]}, {"u": AIM_HOLD, "keys": ""}]


def pan_scenario(mouse_dir, distance, move_dir, gait):
    """The pan-camera key held (no right button), the pointer away: the camera looks towards the pointer, the player is not aiming."""
    lines = aim_scenario(mouse_dir, distance, move_dir, gait, aiming=False)
    lines[0]["name"] = f"pan_{mouse_dir.lower()}{distance}_{move_dir.lower()}_{gait}"
    lines[0]["note"] = f"pan key held, pointer {distance} px {mouse_dir}, keys {move_dir} at {gait}"
    lines[1]["button"] = "pan"
    return lines


def armed_aim_scenario(weapon, mouse_dir, distance, move_dir, gait):
    """The right button held with a weapon in the hands (`equip` in the first line: item type and whether both hands hold it)."""
    name, item, two_handed = next(w for w in WEAPONS if w[0] == weapon)
    lines = aim_scenario(mouse_dir, distance, move_dir, gait, True)
    lines[0]["name"] = f"armed{name}_{mouse_dir.lower()}{distance}_{move_dir.lower()}_{gait}"
    lines[0]["equip"] = {"item": item, "two_handed": two_handed}
    lines[0]["note"] = f"{name} ({item}) in hand, right button, pointer {distance} px {mouse_dir}, keys {move_dir} at {gait}"
    return lines


def aim_over_ui_scenario(move_dir, gait):
    """The right button pressed with the pointer over a button of the HUD: the press belongs to the HUD, not to the world."""
    lines = aim_scenario("N", 400, move_dir, gait, True)
    lines[0]["name"] = f"aimui_{move_dir.lower()}_{gait}"
    lines[0]["ui"] = True
    lines[0]["note"] = f"right button with the pointer over the HUD at {UI_POINT}, keys {move_dir} at {gait}"
    del lines[1]["mouse"]
    lines[1]["screen"] = UI_POINT
    return lines


POSE_SETTLE, POSE_UPDATES, POSE_SHOT = 60, 100, 90


def pose_scenario(mouse_dir, move_dir, aiming=True, twist=True, gait="walk", sneak=False):
    """A steady aim (or none) with the keys of `move_dir` (None: standing), to be photographed and its bones dumped at update POSE_SHOT:
    the pointer 400 px `mouse_dir`, the right button down when aiming. `twist` false switches the stock's spine twist off (a debug option)
    for the same script. Names: pose_aim_<pointer>_<keys>, pose_aimnt_..., pose_walk_<pointer>_<keys> (no button)."""
    kind = ("pose_aim" if aiming else "pose_walk") + ("" if twist else "nt")
    name = f"{kind}_{mouse_dir.lower()}_{(move_dir or 'none').lower()}" + ("" if gait == "walk" else "_" + gait) + ("_sneak" if sneak else "")
    keys = ("C" if sneak else "") + GAITS[gait] + (KEYS_OF_SCREEN[move_dir] if move_dir else "")
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(START), "facing": list(FACING_START), "settle": POSE_SETTLE,
            "updates": POSE_UPDATES, "window": [1920, 1080], "notwist": not twist, "shots": [POSE_SHOT],
            "note": f"{'aim' if aiming else 'no aim'}, pointer 400 px {mouse_dir}, keys {move_dir or 'none'} at {gait}, twist {'on' if twist else 'off'}"}
    return [head, {"u": -POSE_SETTLE + 10, "mouse": pointer_offset(mouse_dir, 400), "button": "right" if aiming else "none"},
            {"u": 0, "keys": keys}, {"u": POSE_UPDATES, "keys": ""}]


def pose_armed_scenario(weapon, mouse_dir, move_dir):
    """The steady aim of `pose_scenario` with a weapon in the hands (the weapons of the armed aim grid): the other aim clips and nodes."""
    name, item, two_handed = next(w for w in WEAPONS if w[0] == weapon)
    lines = pose_scenario(mouse_dir, move_dir)
    lines[0]["name"] = f"pose_armed{name}_{mouse_dir.lower()}_{(move_dir or 'none').lower()}"
    lines[0]["equip"] = {"item": item, "two_handed": two_handed}
    lines[0]["note"] = f"{name} ({item}) in hand, " + lines[0]["note"]
    return lines


TURN_HOLD = 60
TURN_SHOTS = [62, 64, 66, 68, 70, 72, 75, 80, 90]


def pose_turn_scenario(first_dir, second_dir, twist=True, gait="walk", sneak=False):
    """Walking one way and then another (no aim): the body lags the new direction and the stock twists the spine meanwhile. Shots (pictures and
    bone dumps) at the updates of TURN_SHOTS after the change at update TURN_HOLD. Names pose_turn_<a>_<b>[_run], pose_turnnt_... (twist off)."""
    name = ("pose_turn" if twist else "pose_turnnt") + f"_{first_dir.lower()}_{second_dir.lower()}" + ("" if gait == "walk" else "_" + gait) + ("_sneak" if sneak else "")
    held = ("C" if sneak else "") + GAITS[gait]
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(START), "facing": list(FACING_START), "settle": POSE_SETTLE,
            "updates": TURN_HOLD + 60, "window": [1920, 1080], "notwist": not twist, "shots": TURN_SHOTS,
            "note": f"{gait} {first_dir} then {second_dir} at update {TURN_HOLD}, twist {'on' if twist else 'off'}"}
    return [head, {"u": 0, "keys": held + KEYS_OF_SCREEN[first_dir]}, {"u": TURN_HOLD, "keys": held + KEYS_OF_SCREEN[second_dir]},
            {"u": TURN_HOLD + 60, "keys": ""}]


SNEAK_HOLD = 90
STAND_AIM_ANGLES = (10, 20, 30, 40, 50, 60, 90, 135, 180)


def standing_aim_scenario(theta, side):
    """A standing player, still facing south-east (the resting direction), the aim input pressed at update 1 with the pointer `theta` degrees round from
    the facing, towards the screen east (`side` E) or west (W): does the body turn at once or only past the standing aim's maximum twist (45 degrees)?
    Names standaim_<side><theta>. No shots (a shot makes the next update a double step: README)."""
    sign = 1 if side == "E" else -1
    dx, dy = round(sign * 400 * math.sin(math.radians(theta))), round(400 * math.cos(math.radians(theta)))
    head = {"kind": "scenario", "name": f"standaim_{side.lower()}{theta}", "actor": "player", "start": list(START), "facing": list(FACING_START),
            "settle": AIM_SETTLE, "updates": 140, "window": [1920, 1080], "note": f"standing, aim pressed at update 0, pointer {theta} degrees round to the {side}"}
    return [head, {"u": 1, "mouse": [dx, dy], "button": "right"}, {"u": 0, "keys": ""}]


def sneak_scenario(name, gait, direction):
    """Sneaking (the key C held in the script) at a gait in one direction from rest: the steady speed and the nodes."""
    return scenario(name, [(30, ""), (SNEAK_HOLD, "C" + GAITS[gait] + DIRS[direction])], tail=90, note=f"sneak on, {gait} {direction}")


def sneak_turn_scenario(gait, first, second):
    """Sneaking and turning: the body angle step per update, the node, the twist (it must stay off while sneaking)."""
    held = "C" + GAITS[gait]
    return scenario(f"sneak_turn_{gait}_{first.lower()}_{second.lower()}", [(SNEAK_HOLD, held + DIRS[first]), (SNEAK_HOLD, held + DIRS[second])], tail=60,
                    note=f"sneaking {gait} {first} then {second}")


def sneak_catalog():
    """The sneak scenarios of the stealth measurement (player-locomotion PL-V1, animation-clips AC19a): speeds by gait and direction, the
    turn, and the pose dumps (twist switch and weight) of a sneaking turn and a sneaking aim. `sneak_walk_d` is in the core set."""
    out = []
    for direction in ("W", "S", "A", "WD", "SA"):
        out.append(sneak_scenario(f"sneak_walk_{direction.lower()}", "walk", direction))
    for direction in ("D", "W", "S"):
        out.append(sneak_scenario(f"sneak_run_{direction.lower()}", "run", direction))
    for direction in ("D", "A"):
        out.append(sneak_scenario(f"sneak_sprint_{direction.lower()}", "sprint", direction))
    for gait, first, second in (("walk", "D", "S"), ("walk", "D", "A"), ("run", "D", "W"), ("run", "D", "A")):
        out.append(sneak_turn_scenario(gait, first, second))
    for first, second, gait in (("E", "S", "walk"), ("E", "W", "walk"), ("E", "S", "run")):
        lines = pose_turn_scenario(first, second, True, gait, sneak=True)
        lines[0]["name"] = "sneakpose_" + lines[0]["name"][len("pose_"):]
        out.append(lines)
    for move_dir in ("W", "N", None):
        lines = pose_scenario("S", move_dir, True, True, "walk", sneak=True)
        lines[0]["name"] = "sneakpose_" + lines[0]["name"][len("pose_"):]
        out.append(lines)
    return out


def catalog():
    """name -> script lines of every scenario, in a stable order."""
    out = {}

    def add(lines):
        out[lines[0]["name"]] = lines

    for gait in GAITS:
        add(reversal(gait, "D"))
    add(reversal("run", "A"))
    add(reversal("run", "W"))
    add(reversal("run", "WD"))
    add(reversal("run", "SD"))
    for gait in ("walk", "run"):
        for d in DIRS:
            add(start_from_rest(gait, d))
    for gait in GAITS:
        add(stop_from(gait))
    for gait in GAITS:
        add(stop_from_open(gait, "A"))
    for gait in GAITS:
        for period in SPAM_PERIODS:
            add(spam(gait, period))
    for gait in GAITS:
        for period in MASH_PERIODS:
            add(mash(gait, period))
    for gait in GAITS:
        for cardinal in CARDINALS:
            add(rest(gait, cardinal))
    for gait in GAITS:
        for cardinal in ("E", "S"):
            add(rest(gait, cardinal, hold=120, prefix="reststeady"))
    for gait in GAITS:
        for first, second in RELEASE_KEYS:
            for gap in (0, *RELEASE_GAPS):
                add(release(gait, first, second, gap))
    add(scenario("sneak_walk_d", [(30, ""), (90, "CD")], tail=90, note="sneak on, walk D"))
    for base in KEYS_MODE_BASES:        # the same scripts through real key events: measures the delay of the key path
        copy = [dict(line) for line in out[base]]
        copy[0].update(name="keysmode_" + base, input="keys", note="real key events (xdotool), not update-exact: the delay is the point")
        add(copy)
    for aiming in (True, False):
        for mouse_dir in ("E", "N"):
            for move_dir in SCREEN_ORDER:
                for gait in ("walk", "run"):
                    add(aim_scenario(mouse_dir, 400, move_dir, gait, aiming))
    for mouse_dir in SCREEN_ORDER:
        if mouse_dir not in ("E", "N"):
            for distance in AIM_DISTANCES:
                for move_dir in SCREEN_ORDER:
                    for gait in ("walk", "run"):
                        add(aim_scenario(mouse_dir, distance, move_dir, gait, True))
    for mouse_dir in ("E", "N"):
        for move_dir in SCREEN_ORDER:
            add(aim_scenario(mouse_dir, 150, move_dir, "walk", True))
    for move_dir in SCREEN_ORDER:
        for gait in ("walk", "run"):
            add(pan_scenario("N", 400, move_dir, gait))
    for weapon, _, _ in WEAPONS:
        for move_dir in SCREEN_ORDER:
            add(armed_aim_scenario(weapon, "N", 400, move_dir, "walk"))
        for move_dir in ("N", "E"):
            add(armed_aim_scenario(weapon, "N", 400, move_dir, "run"))
    for move_dir in SCREEN_ORDER:
        add(aim_over_ui_scenario(move_dir, "walk"))
    for mouse_dir in SCREEN_ORDER:
        for move_dir in [*SCREEN_ORDER, None]:
            add(pose_scenario(mouse_dir, move_dir))
    for mouse_dir in ("S", "E"):
        for move_dir in [*SCREEN_ORDER, None]:
            add(pose_scenario(mouse_dir, move_dir, twist=False))
    for move_dir in SCREEN_ORDER:
        add(pose_scenario("S", move_dir, aiming=False))
    for weapon, _, _ in WEAPONS:
        for move_dir in ("N", "E", "W", None):
            add(pose_armed_scenario(weapon, "S", move_dir))
    for first, second, gait in (("E", "S", "walk"), ("E", "W", "walk"), ("E", "S", "run"), ("E", "W", "run")):
        for twist in (True, False):
            add(pose_turn_scenario(first, second, twist, gait))
    for lines in sneak_catalog():
        add(lines)
    for theta in STAND_AIM_ANGLES:
        add(standing_aim_scenario(theta, "E"))
    for theta in (40, 50, 90):
        add(standing_aim_scenario(theta, "W"))
    names = list(DIRS)
    for gait in ("walk", "run"):
        for a in names:
            for b in names:
                if a != b:
                    add(turn(gait, a, b))
    return out


# The scenarios `python3 tools/parity.py run player_motion` runs: the owner's reversals, starts and stops, a sneak and a few turns.
CORE = {"reversal_walk_da", "reversal_run_da", "reversal_sprint_da", "reversal_run_ad", "start_walk_a", "start_walk_d", "start_run_a",
        "start_run_d", "start_run_w", "start_run_s", "stop_walk_d", "stop_run_d", "stop_sprint_d", "sneak_walk_d", "turn_run_d_a",
        "turn_walk_d_a", "turn_run_w_s", "turn_run_d_w", "turn_walk_d_s"}

KEYS_MODE_BASES = ("reversal_walk_da", "start_walk_d", "stop_walk_d", "reststeady_walk_e", "reststeady_run_e", "reststeady_sprint_e")

GROUPS = {
    "keysmode": lambda n: n.startswith("keysmode_"),
    "reversal": lambda n: n.startswith("reversal_"),
    "start": lambda n: n.startswith("start_"),
    "stop": lambda n: n.startswith("stop_"),
    "stopopen": lambda n: n.startswith("stopopen_"),
    "release": lambda n: n.startswith("release_"),
    "spam": lambda n: n.startswith("spam_"),
    "mash": lambda n: n.startswith("mash_"),
    "rest": lambda n: n.startswith("rest_"),
    "reststeady": lambda n: n.startswith("reststeady_"),
    "owner2": lambda n: n.startswith(("spam_run_", "spam_sprint_", "stopopen_run_", "stopopen_sprint_")) or (n.startswith("release_") and n.split("_")[1] in ("run", "sprint") and n.split("_")[-1] in ("g0", "g1", "g3", "g6", "g12")),
    "turn": lambda n: n.startswith("turn_"),
    "sneak": lambda n: n.startswith("sneak_"),
    "sneakpose": lambda n: n.startswith("sneakpose_"),
    "standaim": lambda n: n.startswith("standaim_"),
    "core": lambda n: n in CORE,
    "aim_core": lambda n: n.startswith(("aim_e400_", "aim_n400_", "noaim_e400_", "noaim_n400_")),
    "aim_e": lambda n: n.startswith("aim_e400_"),
    "aim": lambda n: n.startswith("aim_"),
    "pan": lambda n: n.startswith("pan_"),
    "armed": lambda n: n.startswith("armed"),
    "aimui": lambda n: n.startswith("aimui_"),
    "aim_more": lambda n: n.startswith(("pan_", "armed", "aimui_")),
    "noaim": lambda n: n.startswith("noaim_"),
    "pose": lambda n: n.startswith("pose_"),
    "pose_aim": lambda n: n.startswith("pose_aim_"),
    "pose_nt": lambda n: n.startswith("pose_aimnt_"),
    "pose_walk": lambda n: n.startswith("pose_walk_"),
    "pose_turn": lambda n: n.startswith("pose_turn"),
    "pose_armed": lambda n: n.startswith("pose_armed"),
    "pose_grid": lambda n: n.startswith(("pose_aim", "pose_walk_")),
    "all": lambda n: not n.startswith(("keysmode_", "pose_", "sneakpose_")),
}


def select(spec):
    """Scenario names for a comma list of names and group names, in catalog order."""
    cat = catalog()
    wanted = []
    for item in spec.split(","):
        item = item.strip()
        if item in GROUPS:
            wanted += [n for n in cat if GROUPS[item](n)]
        elif item in cat:
            wanted.append(item)
        else:
            raise SystemExit(f"unknown scenario or group {item!r}; groups {sorted(GROUPS)}, scenarios {len(cat)} (see scripts.py)")
    seen = []
    for n in wanted:
        if n not in seen:
            seen.append(n)
    return seen


def write_jsonl(lines, path):
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines))


def read_jsonl(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def keys_at(lines, u):
    """The key set held at script update u."""
    keys = ""
    for line in lines[1:]:
        if "keys" in line and line["u"] <= u:
            keys = line["keys"]
    return keys


def lua_equip(head):
    equip = head.get("equip")
    return f'equip={{item="{equip["item"]}",two={"true" if equip["two_handed"] else "false"}}},' if equip else ""


def lua_table(scripts, shots=None):
    """Lua source of pm_scenarios.lua for the stock replay mod: the scenarios as plain tables. shots: {name: [updates]}."""
    shots = shots or {}
    out = ["return {"]
    for lines in scripts:
        head = lines[0]
        steps = [f'{{u={l["u"]},keys="{l["keys"]}"}}' for l in lines[1:] if "keys" in l]
        events = [l for l in lines[1:] if "event" in l]
        if events:
            raise SystemExit(f"{head['name']}: events {sorted({e['event'] for e in events})} are not implemented in the stock replay: capabilities {json.dumps(EVENTS)}")
        pointer = []
        for l in lines[1:]:
            if "mouse" in l or "button" in l or "screen" in l:
                fields = [f'u={l["u"]}']
                if "mouse" in l:
                    fields.append(f'mouse={{{l["mouse"][0]},{l["mouse"][1]}}}')
                if "screen" in l:
                    fields.append(f'screen={{{l["screen"][0]},{l["screen"][1]}}}')
                if "button" in l:
                    fields.append(f'button="{l["button"]}"')
                pointer.append("{" + ",".join(fields) + "}")
        shot = ",".join(str(u) for u in shots.get(head["name"], head.get("shots", [])))
        out.append(f'  {{name="{head["name"]}",start={{{",".join(map(str, head["start"]))}}},facing={{{",".join(map(str, head["facing"]))}}},'
                   f'settle={head["settle"]},updates={head["updates"]},input="{head.get("input", "autowalk")}",{lua_equip(head)}fullbright={"true" if head.get("fullbright", True) else "false"},notwist={"true" if head.get("notwist") else "false"},steps={{{",".join(steps)}}},pointer={{{",".join(pointer)}}},shots={{{shot}}}}},')
    out.append("}")
    return "\n".join(out) + "\n"
