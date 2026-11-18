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
import os
import sys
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


# The owner's report of the circle after a run (2026-11-11): running one way, then the keys walked round in a circle (the run key held the whole time):
# the player sometimes crawls until the circling stops. The ring is the key sets in the order of the owner's log (A, A+S, S, S+D, D, D+W, W, W+A: a
# 45 degree step of the wanted direction at each key change); `circle4` uses the four single keys only (a 90 degree step).
CIRCLE_LEAD = 120          # updates of running in the first direction before the circle (about two seconds)
CIRCLE_LAPS = 4
CIRCLE_PERIODS = (4, 6, 8, 10, 14, 20, 30)      # updates between two key changes
CIRCLE_RINGS = {
    "8": {"asdw": ("A", "SA", "S", "SD", "D", "WD", "W", "WA"), "wdsa": ("A", "WA", "W", "WD", "D", "SD", "S", "SA")},
    "4": {"asdw": ("A", "S", "D", "W"), "wdsa": ("A", "W", "D", "S")},
}


def circle(gait, order, period, ring="8", laps=CIRCLE_LAPS, lead=CIRCLE_LEAD):
    """Run (or sprint) in one direction for `lead` updates, then walk the key set round the ring, `period` updates on each key set, `laps` laps, the
    gait key held throughout. Names circle_<gait>_<order>_<period> (ring of eight sets), circle4_... (ring of four)."""
    keys = CIRCLE_RINGS[ring][order]
    held = GAITS[gait]
    steps = [(lead, held + keys[0])] + [(period, held + keys[i % len(keys)]) for i in range(1, laps * len(keys) + 1)]
    prefix = "circle" if ring == "8" else "circle" + ring
    return scenario(f"{prefix}_{gait}_{order}_{period}", steps, tail=60,
                    note=f"{gait} {keys[0]} for {lead} updates, then the ring {'-'.join(keys)} {laps} laps, a key change every {period} updates")


def circle_catalog():
    return [circle(gait, order, period, ring) for ring in CIRCLE_RINGS for gait in ("run", "sprint") for order in ("asdw", "wdsa") for period in CIRCLE_PERIODS]


# The owner's report of spamming A and D (2026-11-11): the stock player makes forward progress, ours does not. A and D are opposite world directions
# (south-west and north-east), so each flip asks for a half turn. The scenarios alternate A and D for about 2.5 seconds in four facings of the body, from
# rest (a prep walk to turn the body, a stand, then the alternation) or from a gait run in the facing direction. Names:
# adspam_<rest|lead>_<gait>_<face>_p<period>[_<variant>]; variants: g1 (one update with no direction key between two presses), o1 / o2 (both keys
# down for 1 / 2 updates between two presses: the way a hand spams), d (D first), own (the gaps of the owner's log: 1 to 3 none, A 3 to 5, A+D 1 to 2, D 2 to 3).
ADSPAM_START = (10670.5, 9385.5, 0)      # open ground in every direction that matters: the walls and fences of START are 3.5 and 4 tiles away; here the way is clear south, east, north and the diagonals south-west and north-east for 8 tiles (ours; the stock's rows say `hit`)
ADSPAM_GAITS = {"walk": "", "run": "R", "sprint": "P", "sneak": "C"}
ADSPAM_FACES = {"se": "S", "sw": "A", "nw": "W", "ne": "D", "e": "SD", "s": "SA", "w": "WA", "n": "WD"}      # the keys that turn the body to a compass direction
ADSPAM_PERIODS = (2, 3, 4, 6, 8, 12)
ADSPAM_UPDATES = 150
ADSPAM_PREP = 30        # updates of walking to turn the body (rest mode)
ADSPAM_STAND = 45       # updates standing after the prep, the body settled
ADSPAM_LEAD = 45        # updates of the gait along the facing direction before the alternation (lead mode)
ADSPAM_GAP = {"g1": 1}              # updates with no direction key after every press
ADSPAM_OVERLAP = {"o1": 1, "o2": 2}       # updates with both keys down after every press
ADSPAM_OWN = (1, 2)       # the owner's rhythm: A for `period`, A+D for 1, D for period - 1, none for 2 (his log: 3 to 5, 1 to 2, 2 to 3, 1 to 3)


def adspam_presses(held, first, second, period, variant):
    """The (updates, keys) steps of the alternation, until ADSPAM_UPDATES updates are covered."""
    steps, elapsed, i = [], 0, 0
    while elapsed < ADSPAM_UPDATES:
        if variant == "own":
            overlap, gap = ADSPAM_OWN
            cycle = [(period, held + "A"), (overlap, held + "AD"), (max(period - 1, 1), held + "D"), (gap, held)]
        else:
            cycle = [(period, held + (first if i % 2 == 0 else second))]
            if variant in ADSPAM_OVERLAP:
                cycle.append((ADSPAM_OVERLAP[variant], held + "AD"))
            if variant in ADSPAM_GAP:
                cycle.append((ADSPAM_GAP[variant], held))
        steps += cycle
        elapsed += sum(c for c, _ in cycle)
        i += 1
    return steps


def adspam(mode, gait, face, period, variant=""):
    """The alternation window starts at the update the head's `window` names (the first press) and lasts ADSPAM_UPDATES updates."""
    held = ADSPAM_GAITS[gait]
    steps = []
    if mode == "rest":
        if face != "se":                      # the body rests facing south-east: no prep for that facing
            steps += [(ADSPAM_PREP, ADSPAM_FACES[face]), (ADSPAM_STAND, "")]
        else:
            steps += [(ADSPAM_STAND, "")]
    else:
        steps += [(ADSPAM_LEAD, held + ADSPAM_FACES[face])]
    start = sum(c for c, _ in steps)
    first, second = ("D", "A") if variant == "d" else ("A", "D")
    steps += adspam_presses(held, first, second, period, variant)
    elapsed = sum(c for c, _ in steps) - start
    suffix = f"_{variant}" if variant else ""
    lines = scenario(f"adspam_{mode}_{gait}_{face}_p{period}{suffix}", steps, tail=60, start=ADSPAM_START,
                     note=f"{gait}: {mode} {face}, A and D alternating every {period} updates for {ADSPAM_UPDATES} updates from update {start}, variant {variant or 'plain'}")
    lines[0]["window"] = [start, start + elapsed]
    return lines


# The second sweep: the gaits the core leaves out (sprint, sneak), the facings along the A and D axis, a run in the facing direction first, and the variants.
ADSPAM_EXTRA = (
    {f"adspam_rest_{g}_{f}_p{p}" for g in ("sprint", "sneak") for f in ("se", "e", "s", "sw", "ne") for p in (2, 4, 8)}
    | {f"adspam_rest_{g}_{f}_p{p}" for g in ("walk", "run") for f in ("sw", "ne") for p in (2, 4, 8)}
    | {f"adspam_lead_{g}_{f}_p{p}" for g in ("walk", "run", "sprint") for f in ("e", "s", "sw") for p in (2, 4, 8)}
    | {f"adspam_rest_{g}_{f}_p4_{v}" for g, f in (("run", "se"), ("run", "e"), ("walk", "se"), ("sprint", "se")) for v in ("g1", "o1", "o2", "own", "d")}
)


def adspam_catalog():
    out = []
    for gait in ADSPAM_GAITS:
        for face in ("se", "e", "s", "w", "n", "sw", "ne"):
            for period in ADSPAM_PERIODS:
                out.append(adspam("rest", gait, face, period))
    for gait in ("walk", "run", "sprint", "sneak"):
        for face in ("e", "s", "w", "sw", "ne"):
            for period in ADSPAM_PERIODS:
                out.append(adspam("lead", gait, face, period))
    for gait in ("walk", "run", "sprint"):
        for face in ("se", "e", "s"):
            for period in (3, 4, 8):
                for variant in ("g1", "o1", "o2", "own", "d"):
                    out.append(adspam("rest", gait, face, period, variant))
    return out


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


# The crouch frame scenarios (`crouch_<facing>`, group `crouch`; the per-drawn-frame harness, `frames_report.py`): the player stands, crouches in place,
# stands, then crouch-walks; the facing is the one the held direction makes and the start faces it before the settle. Screen names say where the
# face points on the screen: `down` is toward the camera.
FACING_KEYS = {"SD": "down", "WA": "up", "WD": "right", "SA": "left", "D": "downright", "S": "downleft", "W": "upright", "A": "upleft"}
CROUCH_STAND, CROUCH_IN_PLACE, CROUCH_RISEN, CROUCH_WALK, CROUCH_TAIL = 60, 90, 90, 150, 30


def key_vector(keys):
    x = (1 if "D" in keys else 0) - (1 if "A" in keys else 0)
    y = (1 if "S" in keys else 0) - (1 if "W" in keys else 0)
    length = math.hypot(x, y)
    return (x / length, y / length)


def crouch_scenario(keys):
    """Stand, crouch in place, stand, crouch-walk toward `keys`, all facing that way; the per-frame rows are asked for."""
    lines = scenario(f"crouch_{FACING_KEYS[keys]}", [(CROUCH_STAND, ""), (CROUCH_IN_PLACE, "C"), (CROUCH_RISEN, ""), (CROUCH_WALK, "C" + keys)],
                     tail=CROUCH_TAIL, note=f"stand, crouch, stand, crouch-walk, facing {FACING_KEYS[keys]} on the screen")
    lines[0]["facing"] = list(key_vector(keys))
    lines[0]["frames"] = True
    return lines


def zoom_scenario(name, keys, wheels, updates):
    """A zoom case with real wheel events (the stock's pointer path, so not update-exact): `wheels` is (update, +1 in / -1 out)."""
    lines = scenario(name, [(updates, keys)], tail=0, note="wheel steps while " + ("walking" if keys else "standing"))
    lines[0]["frames"] = True
    lines[0]["updates"] = updates
    lines.insert(1, {"u": -1, "screen": [640, 360]})
    for update, direction in wheels:
        lines.append({"u": update, "wheel": direction})
    return lines


def frames_catalog():
    """The scenarios of the per-frame harness: crouch in the eight facings, wheel zoom standing and walking, and a real-key walk start."""
    out = [crouch_scenario(keys) for keys in FACING_KEYS]
    out.append(zoom_scenario("zoomframes_stand", "", [(60, 1), (120, 1), (180, -1), (240, -1)], 330))
    out.append(zoom_scenario("zoomframes_walk", "A", [(90, 1), (150, 1), (210, -1), (270, -1)], 330))
    start = scenario("keysmode_framestart", [(60, ""), (90, "A")], tail=30, note="a walk start through real key events, per drawn frame")
    crouch = scenario("keysmode_framecrouch", [(60, ""), (3, "C"), (87, ""), (3, "C")], tail=90, note="the crouch key pressed twice through real key events (a press toggles)")
    for lines in (start, crouch):
        lines[0].update(input="keys", frames=True)
        out.append(lines)
    return out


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


# Object-collision scenarios (spec/sim/object-collision.md; tests/oracle/object_collision): one walk into a street or yard object per target square of
# `.local/object_collision/targets.json` (made by tests/oracle/object_collision/find_squares.py on this machine from the install's map and tile dump;
# without the file the group is empty). The player starts LANE squares from the last free square and walks along the target's direction with two keys
# (a compass direction), the squares of the lane and the next one are probed in the stock (replay.lua, rows pmo and pmv).
OBJCOL_FILES = (("objcol", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets.json"),
                ("objcolb", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_b.json"),
                ("furn", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_furn.json"),
                ("furn2", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_furn2.json"),
                ("furn3", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_furn3.json"),
                ("tbl", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_tbl.json"),
                ("porch", Path(__file__).resolve().parents[3] / ".local" / "object_collision" / "targets_porch.json"))
OBJCOL_KEYS = {"E": "SD", "W": "WA", "S": "SA", "N": "WD"}
OBJCOL_VECTOR = {"E": (1.0, 0.0), "W": (-1.0, 0.0), "S": (0.0, 1.0), "N": (0.0, -1.0)}
OBJCOL_WALK_UPDATES = 240
OBJCOL_SETTLE = 60
OBJCOL_RUN_KINDS_PREFIX = ("fence_low", "fence_tall", "gate", "hedge", "bush", "road_block", "tree_nosolid", "road_cone")


def objcol_scenario(index, target, gait, prefix="objcol"):
    d = target["dir"]
    sx, sy = target["start"]
    lane = target["lane"]
    final, reach = target["final"], target["reach"]
    probe = [[final[0] - OBJCOL_VECTOR[d][0] * k, final[1] - OBJCOL_VECTOR[d][1] * k, 0] for k in range(lane, 0, -1)]
    probe = [[int(x), int(y), z] for x, y, z in probe]
    probe.append([final[0], final[1], 0, [int(OBJCOL_VECTOR[d][0]), int(OBJCOL_VECTOR[d][1])]])
    probe.append([reach[0], reach[1], 0])
    if target["target"] not in ([final[0], final[1]], [reach[0], reach[1]]):
        probe.append([target["target"][0], target["target"][1], 0])
    if prefix == "tbl":    # the squares south and east of the target decide the see-through-solid exception (OB2): what they hold is read in the stock too
        probe += [[target["target"][0], target["target"][1] + 1, 0], [target["target"][0] + 1, target["target"][1], 0]]
    name = f"{prefix}_{target['kind']}_{index}_{gait}"
    ox, oy = target.get("offset", (0.0, 0.0))
    lines = scenario(name, [(OBJCOL_WALK_UPDATES, GAITS[gait] + OBJCOL_KEYS[d])], tail=60, start=(sx + 0.5 + ox, sy + 0.5 + oy, 0), settle=OBJCOL_SETTLE,
                     note=f"{gait} {d} into {target['kind']} ({target['tile']}) at {target['target']}")
    lines[0].update(facing=list(OBJCOL_VECTOR[d]), probe=probe, target=target)
    return lines


def objcol_catalog():
    """The object-collision scenarios, [] when the target lists were not made (`objcol_*` from targets.json, `objcolb_*` from targets_b.json)."""
    out = []
    for prefix, file in OBJCOL_FILES:
        if not file.exists():
            continue
        data = json.loads(file.read_text())
        counts = {}
        for target in data["targets"]:
            target = dict(target, lane=data["lane"])
            counts[target["kind"]] = counts.get(target["kind"], 0) + 1
            index = counts[target["kind"]]
            out.append(objcol_scenario(index, target, "walk", prefix))
            if index == 1 and target["kind"].startswith(OBJCOL_RUN_KINDS_PREFIX):
                out.append(objcol_scenario(index, target, "run", prefix))
    return out


# Fence and character scenarios (spec/render/char-fence-depth.md): the character beside a fence, standing and walking past it, with the fence between
# the character and the camera (the character one square north of a fence piece on the north edge of the square south of it: the camera looks from the
# south-east). The pictures are taken by frames.py at the updates it is given: the stock's body must be hidden where the fence is in front, standing and walking alike.
FENCE_BODY_PLACES = {"low": (10694.5, 9389.5, 0), "tall": (10706.5, 9389.5, 0)}
FENCE_BODY_WALKS = {"e": "SD", "w": "WA"}


def fence_body_catalog():
    out = []
    for kind, start in FENCE_BODY_PLACES.items():
        out.append(scenario(f"fencebody_{kind}_stand", [(90, "")], tail=0, start=start, note=f"standing one square north of a {kind} fence"))
        for way, keys in FENCE_BODY_WALKS.items():
            out.append(scenario(f"fencebody_{kind}_walk_{way}", [(120, keys)], tail=30, start=start, note=f"walking {way} along a {kind} fence, the fence in front"))
    return out


# Diagonal and sliding approaches to the shuttered front (the owner's character stood closer to the wall than the straight walk's 0.5 tile): the north key alone
# (up-right on the screen) and the west key alone (up-left) slide along the wall; both together walk straight at it. Walk, run and sprint, two squares.
SHUTTER_DIAGONAL_KEYS = {"ne": "D", "nw": "W", "n": "WD"}


def shutter_diagonal_catalog():
    out = []
    for gait in ("walk", "run", "sprint"):
        for way, keys in SHUTTER_DIAGONAL_KEYS.items():
            for name, x in SHUTTER_BODY_PLACES.items():
                out.append(scenario(f"shutdiag_{gait}_{way}_{name}", [(150, GAITS[gait] + keys)], tail=30, start=(x, SHUTTER_FRONT_ROW + 2.0, 0),
                                    note=f"{gait} with the keys {keys} from two squares south of the wall of the {name} square of the shuttered front"))
    return out


# Window-state scenarios (spec/sim/object-collision.md, "Window shutters and porch posts"): the walks into a window of the porch group (`porch_win_*`, the two windows of
# the shuttered front) again with the window opened, smashed, or smashed with the glass taken out (head field `windows`, put into that state by replay.lua before the
# walk). The walking player is stopped at the wall's edge in every state (the way through a window is the climb).
PORCH_WINDOW_STATES = ("open", "smashed", "glass_removed")
PORCH_WINDOW_KINDS = ("win_shutter_a", "win_plain_a", "site_n_10761", "site_n_10767")


def porch_window_catalog():
    file = dict(OBJCOL_FILES)["porch"]
    if not file.exists():
        return []
    data = json.loads(file.read_text())
    out, counts = [], {}
    for target in data["targets"]:
        if not target["kind"].startswith(PORCH_WINDOW_KINDS):
            continue
        target = dict(target, lane=data["lane"])
        counts[target["kind"]] = counts.get(target["kind"], 0) + 1
        for state in PORCH_WINDOW_STATES:
            lines = objcol_scenario(counts[target["kind"]], target, "walk", f"porchwin_{state}")
            x, y = target["target"]
            lines[0]["windows"] = [{"x": x, "y": y, "z": 0, "edge": target["edge"], "op": state}]
            out.append(lines)
    return out


# Shutter-and-window scenarios (spec/sim/object-collision.md, "Window shutters and porch posts"; owner report of 2026-11-15: the character's head is covered by
# a window's shutter): the south front of a house of the start map whose north-edge wall pieces carry shutters (the squares of row 9490, x 10760 to 10769).
# The pictures are taken at the updates frames.py or capture_ours.py are given: standing in front of the window square and of the square beside it, and
# walking north into the wall until the stop 0.5 tile short of it.
SHUTTER_FRONT_ROW = 9490
SHUTTER_BODY_PLACES = {"win": 10767.5, "right": 10768.5}
SHUTTER_GRID_X = (10767.2, 10767.6, 10768.0, 10768.4, 10768.8, 10769.2)
SHUTTER_GRID_Y = (0.2, 0.5, 0.9)


def shutter_body_catalog():
    out = []
    for name, x in SHUTTER_BODY_PLACES.items():
        out.append(scenario(f"shutbody_{name}_stand", [(130, "")], tail=0, start=(x, SHUTTER_FRONT_ROW + 0.5, 0),
                            note=f"standing 0.5 tile south of the wall of the {name} square of the shuttered front"))
        out.append(scenario(f"shutbody_{name}_walk_n", [(130, "WD")], tail=0, start=(x, SHUTTER_FRONT_ROW + 2.5, 0),
                            note=f"walking north into the wall of the {name} square until it stops the walk"))
    rest = scenario("shutbody_rest_n", [(130, "")], tail=0, start=(10768.348, SHUTTER_FRONT_ROW + 0.481, 0),
                    note="standing where our window client's character came to rest against the wall beside the shutter, facing north")
    rest[0]["facing"] = [0.0, -1.0]
    out.append(rest)
    for x in SHUTTER_GRID_X:
        for y in SHUTTER_GRID_Y:
            out.append(scenario(f"shutbody_grid_{round((x - 10767) * 10)}_{round(y * 10)}", [(40, "")], tail=0, start=(x, SHUTTER_FRONT_ROW + y, 0),
                                note=f"standing at ({x}, {SHUTTER_FRONT_ROW + y}) in front of the shuttered window and its right shutter"))
    return out


# The owner's report of 2026-11-12 (second recording): the played character standing behind the translucent shop shelves looks faded where the shelves overlap
# the body, and fully solid as soon as it moves. The player stands on the square north-west of a shelf piece of a shop (the shelf piece one square south and one
# east: the squares of C14 that fade to 0.66), still, then walks east along the shelf's north side at each gait, and taps the south key (toward the shelf).
RACK_BODY_START = (10670.5, 10621.5, 0)
RACK_BODY_SETTLE = 180
RACK_BODY_TAP = (8, 22)


def rack_body_catalog():
    out = [scenario("rackbody_stand", [(150, "")], tail=0, start=RACK_BODY_START, settle=RACK_BODY_SETTLE, note="standing north-west of a shop shelf")]
    for gait in ("walk", "run", "sprint"):
        out.append(scenario(f"rackbody_{gait}_e", [(30, ""), (90, GAITS[gait] + "SD")], tail=30, start=RACK_BODY_START, settle=RACK_BODY_SETTLE,
                            note=f"standing 30 updates, then {gait} east along the shelf's north side"))
    down, up = RACK_BODY_TAP
    out.append(scenario("rackbody_tap_s", [(30, ""), (down, "S"), (up, ""), (down, "S"), (up, "")], tail=30, start=RACK_BODY_START, settle=RACK_BODY_SETTLE,
                        note="the south key tapped twice, toward the shelf"))
    return out


# The owner's report of 2026-11-12: the arms look wrong with the aim (or pan) input held, the camera zoomed in as far as it goes, the pointer straight below the
# player (above for the mirror case), moving left (right for the mirror case), and worse when the aim ends into a run or a sprint. Scenarios `armleft_<mode>_...`
# (groups `armleft*`, not in `all`): the zoom is stepped in the settle (the stock's own scroll: three steps to 0.25), the pointer is placed in screen pixels from
# the chest's place at that zoom (head flag `zoomed`: replay.lua divides the world offsets by the zoom), the aim button (or the pan key) is pressed, and the keys
# follow. The settle is timed (head flag `timed`): lines with a negative `u` happen at their update. The stock moves a real pointer, so these are steady states
# and phases, not update-exact numbers; the camera pan builds slowly at the maximum zoom (time constant 1 / (0.6875 zoom) seconds: 5.8 s at 0.25).
# Modes: rest (the aim is held 4 s before the keys), held (walking, then the aim is pressed), tap (the key tapped every `period` updates, `down` of them
# down; two to three updates for the shorter periods), rel (the aim is released at update 60 while the keys stay: into walk, run or sprint), spr (the sprint key pressed at update 60 with the aim held).
ARM_START = (10675.5, 9388.5, 0)      # open ground: the stock walked 31 by 27 tiles round it without a collision (adspam captures)
ARM_SETTLE = 300
ARM_HOLD = 120
ARM_TAIL = 30
ARM_POINTER_AT, ARM_BUTTON_AT, ARM_ZOOM_AT = -240, -235, -299
ARM_ZOOM_STEPS = {25: 3, 50: 2, 100: 0}      # wheel steps in from the resting zoom 1.0 of a profile with all ten levels
ARM_BELOW = (60, 200, 400, 600)       # pointer distances in screen pixels from the chest's place (the feet are 93 / zoom pixels below it)
ARM_ABOVE = (60, 120, 246)
# At 1920 by 1080 the aim pan has a dead zone (spec camera P3: the pointer must be 360 px or more from the window centre along the short side): the pointer
# 600 px below the chest (window row 986) or 246 above it (row 140; a pointer at row 13, over the top edge, was taken by the interface and did not aim) pulls
# the camera at the zoom 0.25 (the feet are 372 px below the chest); 400 below and 200 above do not. At other zooms the same rows: `arm_engaged_distance`.
ARM_ENGAGED = (("b", 600), ("a", 246))
ARM_QUIET = (("b", 400), ("a", 200))
ARM_ANGLES = (-20, -5, -1, 1, 5, 20)  # degrees the aim is turned off the straight line (the world angle, clockwise positive)
ARM_PERIODS = (2, 3, 4, 6, 8, 12)
ARM_FACINGS = {"se": FACING_START, "sw": (-0.70710678, 0.70710678), "ne": (0.70710678, -0.70710678), "nw": (-0.70710678, -0.70710678)}
ARM_KEYS = ("A", "D", "W", "S", "SA", "SD", "WA", "WD")
ARM_RELEASE_AT = 60
ARM_RELEASE_HOLD = 120


def arm_engaged_distance(side, zoom):
    """The distance from the chest that puts the pointer on the window row of the engaged cases (986 below, 140 above) at the zoom (percent)."""
    chest_row = WINDOW_HEIGHT / 2 + (56.0 - 94.6) / (zoom / 100.0)
    return round(986 - chest_row) if side == "b" else round(chest_row - 140)


WINDOW_HEIGHT = 1080


def arm_pointer(side, distance, angle=0):
    """The pointer's screen offset (pixels, x right, y down) from the chest: `distance` pixels below (side b) or above (side a), the aim turned `angle`
    degrees (clockwise) off the straight line in the world: the pixel offset (dx, dy) faces atan2(2 dy - dx, 2 dy + dx) in the world."""
    dy = distance if side == "b" else -distance
    dx = round(-2 * dy * math.tan(math.radians(angle)))
    return [dx, dy]


def arm_head(name, zoom, facing, note, updates, settle=ARM_SETTLE):
    return {"kind": "scenario", "name": name, "actor": "player", "start": list(ARM_START), "facing": list(facing), "settle": settle,
            "updates": updates, "window": [1920, 1080], "timed": True, "zoomed": True, "zoom": zoom / 100.0, "note": note}


def arm_lines(name, mode, side, distance, keys, gait, zoom=25, angle=0, facing="se", button="right", period=None, down=1, release=None):
    """One armleft scenario. `release` (modes rel, spr): the gait after the aim ends ('walk', 'run', 'sprint')."""
    held = GAITS[gait]
    pointer = arm_pointer(side, distance, angle)
    note = f"{mode}: zoom {zoom / 100:.2f}, pointer {distance} px {'below' if side == 'b' else 'above'} the chest turned {angle} degrees, keys {keys} at {gait}, facing {facing}, button {button}"
    updates = ARM_HOLD + ARM_TAIL
    lines = [None]
    lead = [{"u": ARM_ZOOM_AT, "zoomscroll": -ARM_ZOOM_STEPS[zoom]}] if ARM_ZOOM_STEPS[zoom] else []
    if mode in ("rest", "tap", "rel", "spr"):
        lines += lead + [{"u": ARM_POINTER_AT, "mouse": pointer, "button": "none"}, {"u": ARM_BUTTON_AT, "button": button}]
    if mode == "held":
        lines += lead + [{"u": ARM_POINTER_AT, "mouse": pointer, "button": "none"}, {"u": -150, "keys": held + keys}, {"u": 0, "button": button}]
        lines += [{"u": ARM_HOLD, "keys": ""}]
    elif mode == "rest":
        lines += [{"u": 0, "keys": held + keys}, {"u": ARM_HOLD, "keys": ""}]
    elif mode == "tap":
        u = 0
        while u < ARM_HOLD:
            lines.append({"u": u, "keys": held + keys})
            lines.append({"u": u + down, "keys": ""})
            u += period
        lines.append({"u": ARM_HOLD, "keys": ""})
        note += f", tapped every {period} updates, down {down}"
    elif mode == "rel":
        after = {"walk": "", "run": "R", "sprint": "P"}[release]
        lines += [{"u": 0, "keys": after + keys}, {"u": ARM_RELEASE_AT, "button": "none"}, {"u": ARM_RELEASE_AT + ARM_RELEASE_HOLD, "keys": ""}]
        updates = ARM_RELEASE_AT + ARM_RELEASE_HOLD + ARM_TAIL
        note += f", the aim released at update {ARM_RELEASE_AT} into {release}"
    elif mode == "spr":
        lines += [{"u": 0, "keys": keys}, {"u": ARM_RELEASE_AT, "keys": "P" + keys}, {"u": ARM_RELEASE_AT + ARM_RELEASE_HOLD, "keys": ""}]
        updates = ARM_RELEASE_AT + ARM_RELEASE_HOLD + ARM_TAIL
        note += f", the sprint key pressed at update {ARM_RELEASE_AT} with the aim held"
    lines[0] = arm_head(name, zoom, ARM_FACINGS[facing], note, updates)
    return lines


def arm_name(mode, side, distance, keys, gait, zoom, angle=0, facing="se", button="right", extra=""):
    tag = f"{side}{distance}" + (f"{'m' if angle < 0 else 'p'}{abs(angle)}" if angle else "")
    return f"armleft_{mode}_{tag}_{keys.lower()}_{gait}_z{zoom}" + ("" if facing == "se" else f"_f{facing}") + ("" if button == "right" else "_pan") + (f"_{extra}" if extra else "")


def armleft_catalog():
    """The scenarios of the owner's arm report, in a stable order: the core grid, the distances, the zoom levels, the aim turned off the straight line,
    the held and tapped keys, the aim released into a gait, and the pan key."""
    out = []

    def add(mode, side, distance, keys, gait, zoom=25, angle=0, facing="se", button="right", extra="", **options):
        name = arm_name(mode, side, distance, keys, gait, zoom, angle, facing, button, extra)
        out.append(arm_lines(name, mode, side, distance, keys, gait, zoom, angle, facing, button, **options))

    for side, distance in ARM_ENGAGED:
        for keys in ARM_KEYS:
            for gait in ("walk", "run"):
                add("rest", side, distance, keys, gait)
    for side, distance in ARM_QUIET:
        for keys in ("A", "D"):
            for gait in ("walk", "run"):
                add("rest", side, distance, keys, gait)
    for side, dists in (("b", ARM_BELOW), ("a", ARM_ABOVE)):
        for distance in dists:
            for keys in ("A", "D"):
                if (side, distance) not in ARM_ENGAGED + ARM_QUIET:
                    add("rest", side, distance, keys, "walk")
    for zoom in (50, 100):
        for side, keys in (("b", "A"), ("a", "D"), ("b", "D"), ("a", "A")):
            add("rest", side, arm_engaged_distance(side, zoom), keys, "walk", zoom=zoom)
    for angle in ARM_ANGLES:
        for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
            add("rest", side, distance, keys, "walk", angle=angle)
    for facing in ("sw", "ne", "nw"):
        for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
            for gait in ("walk", "run"):
                add("held", side, distance, keys, gait, facing=facing)
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
        for gait in ("walk", "run"):
            add("held", side, distance, keys, gait)
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
        for gait in ("walk", "run"):
            for period in ARM_PERIODS:
                add("tap", side, distance, keys, gait, period=period, down=min(2, period - 1), extra=f"p{period}")
        for down in (1, 3):
            add("tap", side, distance, keys, "walk", period=6, down=down, extra=f"p6dn{down}")
    for side, distance, keys_list in (("b", 600, ("A", "D", "W", "S")), ("a", 246, ("D", "A"))):
        for keys in keys_list:
            for after in ("walk", "run", "sprint"):
                add("rel", side, distance, keys, "walk", release=after, extra=f"to{after}")
    for facing in ("sw", "ne", "nw"):
        add("rel", "b", 600, "A", "walk", facing=facing, release="sprint", extra="tosprint")
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D"), ("b", 600, "D")):
        add("spr", side, distance, keys, "walk", extra="sprint_while_aim")
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
        for gait in ("walk", "run"):
            add("rest", side, distance, keys, gait, button="pan")
    return out


ARM_POSE_REST_SHOT = [90]
ARM_POSE_RELEASE_SHOTS = [55, 61, 62, 63, 64, 66, 72, 90, 120]      # consecutive updates round the release: a dump with weight left to the previous pose is rebuilt from the dump before it
ARM_POSE_TAP_SHOTS = [18, 19, 20, 21, 22, 23, 24, 25]


def armleft_pose_catalog():
    """The pictures and bone dumps of the arm report (`armleft_pose_*`, group `armleft_pose`; the java agent of the README, `--debug`, 1920 by 1080): the
    steady aim of the core cases at update 90, and the release into a gait with shots round the release at update 60. A shot pauses the world and the update
    after it is a double step (README), so these are for the pose, not for the speeds."""
    out = []
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D"), ("b", 600, "D"), ("a", 246, "A"), ("b", 600, "W"), ("b", 600, "S")):
        name = arm_name("pose", side, distance, keys, "walk", 25)
        lines = arm_lines(name, "rest", side, distance, keys, "walk")
        lines[0].update(name=name, shots=ARM_POSE_REST_SHOT)
        out.append(lines)
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
        for after in ("walk", "run", "sprint"):
            name = arm_name("pose", side, distance, keys, "walk", 25, extra=f"to{after}")
            lines = arm_lines(name, "rel", side, distance, keys, "walk", release=after)
            lines[0].update(name=name, shots=ARM_POSE_RELEASE_SHOTS)
            out.append(lines)
    for side, distance, keys in (("b", 600, "A"), ("a", 246, "D")):
        name = arm_name("pose", side, distance, keys, "walk", 25, extra="tapp8")
        lines = arm_lines(name, "tap", side, distance, keys, "walk", period=8, down=2)
        lines[0].update(name=name, shots=ARM_POSE_TAP_SHOTS)
        out.append(lines)
    return out


# Recorded runs (a person's hands in our window client, `pzr --position-log`): the scripts are made from the recording by `recording_script.py` (keys, aim button, pointer
# place, zoom steps per update). The recordings are not in the repository: the folder is `PM_RECORDINGS` (default `.local/recordings`), a scenario exists when its file does.
# Scenario name -> recording file (without `.jsonl`). Groups `owner_arm`, `owner_adadad2`, `owner_rec`; not in `all`; the matrix compares them (`recording` head flag).
RECORDINGS_DIR = Path(os.environ.get("PM_RECORDINGS") or Path(__file__).resolve().parents[3] / ".local" / "recordings")
RECORDINGS = {"owner_arm": "arm", "owner_adadad2": "adadad2"}
_RECORDING_CACHE = {}


def recording_catalog():
    """The stock-form script of every recording that is present."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import recording_script
    out = []
    for name, file in RECORDINGS.items():
        path = RECORDINGS_DIR / f"{file}.jsonl"
        if not path.exists():
            continue
        stamp = (str(path), path.stat().st_mtime_ns)
        if _RECORDING_CACHE.get(name, (None,))[0] != stamp:
            built = recording_script.build(path, name, SETTLE, START, FACING_START)
            _RECORDING_CACHE[name] = (stamp, built[0], built[1])
        out.append(_RECORDING_CACHE[name][1])
    return out


def recording_headless(name):
    """The no-camera form of a recording (the one our headless run plays): the aim vector from the chest in place of the pointer's window place, no zoom lines."""
    recording_catalog()
    return _RECORDING_CACHE[name][2]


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
    for lines in frames_catalog():
        add(lines)
    for lines in circle_catalog():
        add(lines)
    for lines in adspam_catalog():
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
    for lines in objcol_catalog():
        add(lines)
    for lines in fence_body_catalog():
        add(lines)
    for lines in shutter_body_catalog():
        add(lines)
    for lines in porch_window_catalog():
        add(lines)
    for lines in shutter_diagonal_catalog():
        add(lines)
    for lines in rack_body_catalog():
        add(lines)
    for lines in armleft_catalog():
        add(lines)
    for lines in armleft_pose_catalog():
        add(lines)
    for lines in recording_catalog():
        add(lines)
    for lines in turning_audit_catalog():
        add(lines)
    return out


def turning_audit_catalog():
    """The turning audit's corpus (tools/parity/turning_audit/gen.py), names prefixed `ta_`: random presses, A and D, W and S, diagonal and quarter-turn spam at 1 to 12 presses a second,
    holds, steady holds, a fence start, obstacles, and loaded copies (`ta_ld<N>_...`, head `load` N: the stock puts the character at heavy-load level N; ours cannot yet, see the
    queue task LOCO-LOAD-HEADER). Groups `turnaudit`, `turnaudit_loaded`; not in `all`."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "turning_audit"))
    import gen  # noqa: E402
    out = []
    for name, lines in gen.build(gen.DEFAULT_SEED).items():
        head = dict(lines[0], name=f"ta_{name}")
        out.append([head] + lines[1:])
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
    "crouch": lambda n: n.startswith("crouch_"),
    "circle": lambda n: n.startswith("circle"),
    "circle8": lambda n: n.startswith("circle_"),
    "circle4": lambda n: n.startswith("circle4_"),
    "adspam": lambda n: n.startswith("adspam_"),
    "adspam_core": lambda n: n.startswith("adspam_") and n.split("_")[2] in ("walk", "run") and n.split("_")[3] in ("se", "e", "s", "w", "n") and n.split("_")[4] in ("p2", "p4", "p8") and n.count("_") == 4 and n.split("_")[1] == "rest",
    "adspam_extra": lambda n: n in ADSPAM_EXTRA,
    "adspam_lead": lambda n: n.startswith("adspam_lead_"),
    "adspam_var": lambda n: n.startswith("adspam_") and n.count("_") == 5,
    "circle_core": lambda n: n.startswith("circle_") and n.split("_")[-1] in ("6", "8", "10"),
    "zoomframes": lambda n: n.startswith("zoomframes_"),
    "frames": lambda n: n.startswith(("crouch_", "zoomframes_")) or n.startswith("keysmode_frame"),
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
    "objcol": lambda n: n.startswith("objcol_"),
    "objcolb": lambda n: n.startswith("objcolb_"),
    "furn": lambda n: n.startswith("furn_"),
    "furn2": lambda n: n.startswith("furn2_"),
    "furn3": lambda n: n.startswith("furn3_"),
    "tbl": lambda n: n.startswith("tbl_"),
    "porch": lambda n: n.startswith("porch_"),
    "shutbody": lambda n: n.startswith("shutbody_"),
    "porchwin": lambda n: n.startswith("porchwin_"),
    "shutdiag": lambda n: n.startswith("shutdiag_"),
    "fencebody": lambda n: n.startswith("fencebody_"),
    "rackbody": lambda n: n.startswith("rackbody_"),
    "armleft": lambda n: n.startswith("armleft_") and not n.startswith("armleft_pose_"),
    "armleft_pose": lambda n: n.startswith("armleft_pose_"),
    "armleft_rest": lambda n: n.startswith("armleft_rest_"),
    "armleft_core": lambda n: n.startswith("armleft_rest_") and n.endswith("_z25") and n.split("_")[2] in ("b600", "a246"),
    "armleft_held": lambda n: n.startswith("armleft_held_"),
    "armleft_tap": lambda n: n.startswith("armleft_tap_"),
    "armleft_rel": lambda n: n.startswith(("armleft_rel_", "armleft_spr_")),
    "armleft_angle": lambda n: n.startswith("armleft_rest_") and n.split("_")[2][4:5] in ("m", "p"),
    "armleft_pan": lambda n: n.startswith("armleft_") and n.endswith("_pan"),
    "owner_arm": lambda n: n == "owner_arm",
    "owner_adadad2": lambda n: n == "owner_adadad2",
    "owner_rec": lambda n: n.startswith("owner_") and n in RECORDINGS,
    "turnaudit": lambda n: n.startswith("ta_"),
    "turnaudit_loaded": lambda n: n.startswith("ta_ld"),
    "all": lambda n: not n.startswith(("ta_", "owner_", "keysmode_", "pose_", "sneakpose_", "crouch_", "zoomframes_", "circle", "adspam_", "objcol_", "objcolb_", "furn_", "furn2_", "furn3_", "tbl_", "porch_", "porchwin_", "shutdiag_", "shutbody_", "fencebody_", "rackbody_", "armleft_")),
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


def lua_load(head):
    """`load=N,` for a head carrying `"load": N` (the heavy-load level the stock puts the character at: replay.lua `applyLoad`), else an empty text."""
    return f"load={int(head['load'])}," if head.get("load") else ""


def lua_probe(head):
    """`,probe={{x,y,z,{dx,dy}},...}` for a scenario that lists squares to dump (the object-collision study), else an empty text."""
    if not head.get("probe"):
        return ""
    rows = []
    for q in head["probe"]:
        link = f",{{{q[3][0]},{q[3][1]}}}" if len(q) > 3 else ""
        rows.append(f"{{{q[0]},{q[1]},{q[2]}{link}}}")
    return ",probe={" + ",".join(rows) + "}"


def lua_windows(head):
    """`,windows={{x=,y=,z=,edge=,op=},...}` for a scenario that puts windows into a state before the walk (replay.lua `setWindowState`), else an empty text."""
    if not head.get("windows"):
        return ""
    rows = [f'{{x={w["x"]},y={w["y"]},z={w.get("z", 0)},edge="{w["edge"]}",op="{w["op"]}"}}' for w in head["windows"]]
    return ",windows={" + ",".join(rows) + "}"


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
            if "mouse" in l or "button" in l or "screen" in l or "wheel" in l or "zoomscroll" in l:
                fields = [f'u={l["u"]}']
                if "zoomscroll" in l:
                    fields.append(f'zoomscroll={l["zoomscroll"]}')
                if "wheel" in l:
                    fields.append(f'wheel={l["wheel"]}')
                if "mouse" in l:
                    fields.append(f'mouse={{{l["mouse"][0]},{l["mouse"][1]}}}')
                if "screen" in l:
                    fields.append(f'screen={{{l["screen"][0]},{l["screen"][1]}}}')
                if "button" in l:
                    fields.append(f'button="{l["button"]}"')
                pointer.append("{" + ",".join(fields) + "}")
        shot = ",".join(str(u) for u in shots.get(head["name"], head.get("shots", [])))
        probe = lua_probe(head) + lua_windows(head)
        out.append(f'  {{name="{head["name"]}",start={{{",".join(map(str, head["start"]))}}},facing={{{",".join(map(str, head["facing"]))}}},'
                   f'settle={head["settle"]},updates={head["updates"]},input="{head.get("input", "autowalk")}",frames={"true" if head.get("frames") else "false"},{lua_equip(head)}{lua_load(head)}fullbright={"true" if head.get("fullbright", True) else "false"},timed={"true" if head.get("timed") else "false"},zoomed={"true" if head.get("zoomed") else "false"},notwist={"true" if head.get("notwist") else "false"},stumble={"true" if head.get("stumble") else "false"},steps={{{",".join(steps)}}},pointer={{{",".join(pointer)}}},shots={{{shot}}}{probe}}},')
    out.append("}")
    return "\n".join(out) + "\n"
