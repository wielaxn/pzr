#!/usr/bin/env python3
"""The locomotion and animation matrix: every stock scenario that has a clean golden, ours against the stock, per update, in one sweep.

    python3 tools/parity/player_motion/matrix.py                       # play ours (probe, no window) for every scenario that has a stock golden, compare, write the report
    python3 tools/parity/player_motion/matrix.py --ours DIR            # compare an existing run of ours (a folder of position logs, `scripts/` beside them)
    python3 tools/parity/player_motion/matrix.py --scenarios start,stop_run_d,circle_owner --detail start_run_d --range 0:40
    python3 tools/parity/player_motion/matrix.py --noise               # only the stock's own repeat noise per variable and the tolerance table check
    python3 tools/parity/player_motion/matrix.py --strict              # exit 1 when a scenario is outside its tolerance (the runner harness `locomotion_matrix`)

What it compares, per update, over the clean stretch of each scenario (see "Clean" below):
  pos       path error: |(ours - ours at update 0) - (stock - stock at update 0)| in tiles (the stock's placement is off by 0.02 to 0.055 tile between runs)
  speed     the step of the place per update, tiles a second
  body      the body angle, radians (short way round);  facing: the forward direction, radians
  twist     the spine twist target (animation variable targetTwist), degrees
  flags     isTurning, isTurning90, isTurningAround: updates at which the three differ (a count, tolerance 0)
  nodes     the live node names of every animation layer: updates at which a layer's set differs (a count, tolerance 0)
  gait      the gait word (walk, run, sprint) and the sneak flag the log carries: updates at which they differ (a count, tolerance 0)
  weight    per layer and clip the blend weight (node weight x track share on ours): the largest difference of a clip logged by both sides
  cliptime  per layer and clip with weight 0.1 or more on both sides: the clip's time, seconds
  root      the update's root motion: the length (tiles) and, above 0.01, the direction (radians; ours is (side, forward) in the body's frame)
and per scenario: net progress (the net displacement and the path length), crawl updates (a direction key held, speed under a quarter of the run's
own steady speed), and the first update at which any variable leaves its tolerance (a `sustained` run of 2 updates for the continuous ones: the stock's own
repeats put a blend one update earlier now and then). A scenario matches when every variable is inside its tolerance for the whole clean stretch.

Tolerances (TOLERANCE below, one table, one source for each): the larger of the variable's resolution and the stock's own spread between clean repeats of the
same scenario (`--noise` measures it over every repeat pair of every golden folder and lists any pair that the table would fail: none may). A scenario that
has repeats widens a tolerance only by twice its own measured spread (the rule of compare.py); the widening is printed. No tolerance is raised to make ours pass.

The idle blend's variant: the stock draws one of two idle weight vectors per game start (spec render/animation-state.md AS39: variant X 0.989, 0.011, 0; variant Y
0, 0, 1), which shows in every weight row of an idle update. Ours is played with the variant of the stock run it is compared with (the first clean run of the scenario,
read by idle_variant.py from the idle updates of its game start's runs; X when none idles): the client gets `--set number.extra-idle-blend-variant=1|2`. probe.py has
`--idle-variant X|Y` for a run of your own.

Clean: a stock run is used only when its end line says no frame-time hitch (logs.is_clean). The compared stretch ends two updates before the first
obstacle on either side (a state, node, clip or hit of a fence, tree, window, wall: the stock climbs a fence where ours is stopped by it) and, for scenarios that
take pictures, before the first shot (the paused picture makes the next update a double step). A scenario whose stock keys differ from the script's keys,
that is played through real key events (`keysmode_*`: 1 to 3 updates of delay per edge), or whose clean stretch is under MIN_UPDATES is left out and says why.

Stock state differs: a stock run whose walk or run variable (`WalkSpeed` while walking, `RunSpeed` always; the log's `debug_vars`) is 0.1 or more under the fresh
0.8 and 0.65 outside tree squares was played by a character that was not fresh (player-locomotion PL-B7: a wound the replay did not heal). The scenario is taken
from another clean run of the same scenario when one reads fresh; when none does it is listed apart (`status` "stock_state", the table "stock state differs")
and counts neither as match nor as differ. The sand squares (0.05 under, PL-B6) and the tree factor are not a wound. The stock's aim flag is the animator's
`aim` variable.

Python 3.11+, standard library only (numpy only for the optional pose check).
"""
import argparse
import json
import math
import os
import re
import statistics
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import idle_variant  # noqa: E402
import logs  # noqa: E402
import scripts as sc  # noqa: E402

GOLDEN_ROOT = ROOT / ".local" / "golden" / "player_motion"
CLIENT = ROOT / "crates" / "target" / "release" / "pz-client"
DEFAULT_OUT = ROOT / ".local" / "matrix"
UPS = 60.0
MIN_UPDATES = 30
SUSTAIN = 2                  # a continuous variable must be out for this many updates in a row to count as a divergence
OBSTACLE_MARGIN = 2          # updates left out before the first obstacle
NOISE_FACTOR = 2.0           # a scenario with repeats widens a tolerance by this many times its own spread (compare.py)
CRAWL_SHARE = 0.25           # a speed under this share of the run's own steady speed with a direction key held is a crawl
ROOT_DIRECTION_MIN = 0.01    # tiles: below this the root motion's direction is not compared
ROOT_VECTOR_RESOLUTION = 1.5e-4   # tiles: both logs print the root motion to 4 decimals (5e-5 a component), so two equal vectors differ by up to 1.4e-4; a direction error
                                  # whose vector error is no larger is rounding (a root motion of 0.012 tile turns by 0.006 rad for it, three times the tolerance); derived from the digits
CLIP_TIME_MIN_WEIGHT = 0.1
CLIP_ABSENT_WEIGHT = 0.02    # a clip lighter than this on one side is not playing there (ours logs a track share to 3 digits): the pose-visibility "clip on one side only" test
TRACK_PRESENT = 0.05          # a track at least this heavy counts as carrying the clip (a clip time is compared only when one track carries it on both sides)
MOVE_KEYS = set("WASD")
# The fence vault of a run or a sprint (state climbfence, the vaultOver nodes and clips) is no obstacle: both sides play it (TRV2, spec player-traversal TV2 to TV7).
# Its stumble (the Fail clips and nodes) is a random draw and ends the compared stretch; every other climb, fall or bump does too.
OBSTACLE_STATES = ("climbwindow", "climbwall", "climbrope", "climbdownrope", "climbladder", "collide", "bumped", "falldown", "smash", "openwindow", "closewindow")
OBSTACLE_CLIPS = ("ValultOver_RunFail", "ValultOver_SprintFail", "Trees", "Climb", "Fence", "Collide", "Bump", "LowSneak")        # LowSneak: the stooped sneak the stock plays next to a wall (nearWallCrouching)
OBSTACLE_NODES = ("vaultOverRunFail", "vaultOverSprintFail", "climb", "inTrees", "collide", "bump", "fall", "sneakWalkLow", "sneakRunLow")
EXTRA_SCRIPTS = {                              # scenarios made from a recording: their key scripts are not in the catalog
    "circle_owner": ROOT / ".local" / "motion-circle" / "owner.jsonl",
    "adspam_owner": ROOT / ".local" / "motion-adspam" / "adspam_owner.jsonl",
    "adspam_owner_ad": ROOT / ".local" / "motion-adspam" / "adspam_owner_ad.jsonl",
}

# Tolerance classes, one table. The value of a continuous variable is the 95th percentile of the stock's own repeat noise (`--noise`: 203 pairs of clean repeats
# of key-driven scenarios, all golden folders, 2026-11-12, the largest sustained error of a pair over its clean stretch) rounded up to a clean number and not
# below the resolution of our log; the discrete ones are 0 updates (the stock's repeats agree on every flag and node set but in the scenarios listed by
# `--noise`). Never set from ours. Where a scenario has repeats its tolerance is widened to twice its own spread (printed as `widened`).
#   pos      tile       p95 0.025, p99 0.069, max 0.39 (the stock's placement alone differs 0.02 to 0.055; the update-0 offset is taken out): 0.03
#   speed    tile/s     p95 0.083, p99 0.25: 0.09 (a difference of two places 1/60 s apart: 60 x the place noise)
#   body, facing  rad   p95 0.0006 (facing 0): 0.001 (the stock's float text resolves 1e-6)
#   twist    deg        p95 0.037: 0.04 (the animator's variable text has 7 digits)
#   weight             p95 0.0004: 0.002 (the resolution of ours: a track share is logged to 3 digits, 0.0005 on a node of weight 1, two clips 0.001)
#   cliptime s          p95 0.0005, max 0.0009: 0.001 (ours logs 4 digits); see clip_time_error: event clips by their time, looping clips by their step
#   root_len tile       p95 0.0016: 0.002; root_dir rad p95 0.0014: 0.002 (above 0.01 tile of root motion)
#   crawl    updates    the two sides count with the same rule; the stock's own repeats differ by 0 (circle report: identical in all 9 pairs): 2, the resolution of
#                       the one-update shift in two onsets
#   no_node  updates    updates with no live node in any layer (an animation hole: the pose is left to whatever was last drawn): the stock has 0 to 1 in a run
#                       (the update a state changes), 2 leaves room for that; our holes after a sprint stop were 12 to 29
#   net      tile       adspam report: repeats within 0.02 in 89 of 93, 0.05 in 91, 0.15 in 92: 0.1 for the net displacement of the clean stretch
#   dist     tile       the same report: path length within 0.15
#   steady   tile/s     (informational, not in the verdict) the mean speed over the steady stretch of the long holds (the gait's own speed): the stock's repeats agree to 0.0001 (resolution of the places 0.00002
#                       x 60), 0.005 leaves room for the float text; it shows a speed that is a little off from update 1 on, which the path error only shows as drift
TOLERANCE = {
    "pos": 0.03, "speed": 0.09, "body": 0.001, "facing": 0.001, "twist": 0.04, "weight": 0.002, "cliptime": 0.001, "root_len": 0.002, "root_dir": 0.002,
    "flags": 0, "nodes": 0, "gait": 0, "crawl": 2, "no_node": 2, "net": 0.1, "dist": 0.15, "steady": 0.005,
}
UNITS = {"pos": "tile", "speed": "tile/s", "body": "rad", "facing": "rad", "twist": "deg", "weight": "", "cliptime": "s", "root_len": "tile",
         "root_dir": "rad", "flags": "updates", "nodes": "updates", "gait": "updates", "crawl": "updates", "no_node": "updates", "net": "tile", "dist": "tile", "steady": "tile/s"}
CONTINUOUS = ("pos", "speed", "body", "facing", "twist", "weight", "cliptime", "root_len", "root_dir")
DISCRETE = ("flags", "nodes", "gait")
VARIABLES = CONTINUOUS + DISCRETE
EXTRA_SERIES = ("clipmiss", "flagclip")       # per-update series the pose-visibility test reads; not variables of the verdict
SCENARIO_VALUES = ("crawl", "no_node", "net", "dist", "steady")
INFORMATIONAL = ("steady",)        # reported, not part of the verdict: the stock's steady speed differs by direction by up to 1 percent and ours does not; the path error carries it into the verdict once it adds up        # compared once per scenario

# How often the family occurs in the player's real play, most often first: the ranking of the report orders the differing families by this and by size.
PLAY_ORDER = ["start", "stop", "turn", "release", "reversal", "sneak", "strafe", "circle", "adspam", "spam", "mash", "pivot", "turnaudit", "recording"]


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# families
WORLD_DIRECTION = {"W": (-1, -1), "A": (-1, 1), "S": (1, 1), "D": (1, -1)}     # east, south: the world direction a key set walks (D is north-east)


def key_world_angle(keys):
    """Degrees of the world direction a key set walks (east 0, south 90), None when no direction key is down."""
    x = sum(WORLD_DIRECTION[k][0] for k in keys if k in WORLD_DIRECTION)
    y = sum(WORLD_DIRECTION[k][1] for k in keys if k in WORLD_DIRECTION)
    return math.degrees(math.atan2(y, x)) if x or y else None


def angle_between(a, b):
    return abs((a - b + 180) % 360 - 180)


def held_sets(lines):
    sets = []
    for line in lines[1:]:
        letters = "".join(k for k in line.get("keys", "") if k in MOVE_KEYS)
        if letters and (not sets or sets[-1] != letters):
            sets.append(letters)
    return sets


def turn_degrees(lines):
    """The angle between the first two held movement key sets of a script (0 to 180), None if there are not two."""
    sets = held_sets(lines)
    if len(sets) < 2:
        return None
    return angle_between(key_world_angle(sets[0]), key_world_angle(sets[1]))


def start_turn_degrees(lines):
    """The angle between the player's facing at the start and the first key set (0 to 180): how far the body has to turn before it can walk."""
    sets = held_sets(lines)
    facing = lines[0].get("facing")
    if not sets or not facing:
        return None
    return angle_between(math.degrees(math.atan2(facing[1], facing[0])), key_world_angle(sets[0]))


def bucket(angle):
    """The angle in steps of 45 degrees."""
    return "?" if angle is None else str(int(round(angle / 45.0)) * 45)


def gait_label(lines):
    """The gait of the first held key set as the keys say it: walk, run, sprint, and sneak walk, sneak run, sneak sprint."""
    keys = next((l["keys"] for l in lines[1:] if l.get("keys") and MOVE_KEYS & set(l["keys"])), "")
    base = "sprint" if "P" in keys else "run" if "R" in keys else "walk"
    return f"sneak {base}" if "C" in keys else base


def gait_of(name, lines):
    keys = "".join(l.get("keys", "") for l in lines[1:])
    if "C" in keys:
        return "sneak"
    for g in ("sprint", "run", "walk"):
        if f"_{g}" in name:
            return g
    return "sprint" if "P" in keys else "run" if "R" in keys else "walk"


def classify(name, lines):
    """(family, sub): the family is one of PLAY_ORDER; sub says gait and, for starts and turns, the angle the body turns."""
    gait = gait_of(name, lines)
    if name.startswith(("start_", "keysmode_start")):
        return "start", f"{gait} turn{bucket(start_turn_degrees(lines))}"
    if name.startswith("pose_walk_"):
        return "start", f"{gait} turn{bucket(start_turn_degrees(lines))}"
    if name.startswith(("stop_", "stopopen_", "rest_", "reststeady_", "keysmode_stop", "keysmode_rest")):
        return "stop", gait
    if name.startswith("release_"):
        return "release", gait
    if name.startswith(("reversal_", "keysmode_reversal")):
        return "reversal", gait
    if name.startswith(("turn_", "pose_turn", "sneak_turn")):
        angle = turn_degrees(lines)
        return "turn", f"{gait} turn{bucket(angle)}"
    if name.startswith("sneakpose_turn"):
        return "turn", f"sneak turn{bucket(turn_degrees(lines))}"
    if name.startswith(("sneak_", "sneakpose_")):
        return "sneak", gait
    if name.startswith(("aim_", "noaim_", "pan_", "armed", "aimui_", "pose_aim")):
        return "strafe", gait
    if name.startswith("standaim_"):
        return "pivot", "stand"
    if name.startswith("circle"):
        return "circle", gait
    if name.startswith("adspam_"):
        return "adspam", gait
    if name.startswith("spam_"):
        return "spam", gait
    if name.startswith("mash_"):
        return "mash", gait
    if name.startswith("ta_"):
        return "turnaudit", name.split("_")[1]
    if name in sc.RECORDINGS:
        return "recording", gait
    return "other", gait


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# reading a run
def flag(vars_, name):
    value = (vars_ or {}).get(name)
    if value is None:
        value = (vars_ or {}).get(name.lower())
    return str(value).lower() == "true"


def number(vars_, name):
    value = (vars_ or {}).get(name)
    if value is None:
        value = (vars_ or {}).get(name.lower())
    try:
        return float(value)
    except (TypeError, ValueError):
        return None


def stock_layers(anim):
    """[{nodes: set of names, clips: {clip: weight}, times: {clip: time of the heaviest track}}] per layer, from the animator's listing."""
    out = []
    for index, layer in enumerate(anim.get("layers") or []):
        out.append({"nodes": set(layer.get("nodes") or []), "clips": {}, "times": {}, "best": {}, "count": {}})
    for t in anim.get("tracks") or []:
        i = t.get("layer", 0)
        while len(out) <= i:
            out.append({"nodes": set(), "clips": {}, "times": {}, "best": {}, "count": {}})
        layer = out[i]
        layer["clips"][t["clip"]] = layer["clips"].get(t["clip"], 0.0) + t["weight"]
        if t["weight"] >= TRACK_PRESENT:
            layer["count"][t["clip"]] = layer["count"].get(t["clip"], 0) + 1
        if t["weight"] >= layer["best"].get(t["clip"], -1.0):
            layer["best"][t["clip"]], layer["times"][t["clip"]] = t["weight"], t["time"]
    return out


def ours_layers(anim):
    out = []
    for layer in anim.get("layers") or []:
        entry = {"nodes": set(), "clips": {}, "times": {}, "best": {}, "count": {}}
        for node in layer.get("nodes") or []:
            entry["nodes"].add(node["name"])
            for t in node.get("tracks") or []:
                w = node["weight"] * t["share"]
                entry["clips"][t["clip"]] = entry["clips"].get(t["clip"], 0.0) + w
                if w >= TRACK_PRESENT:
                    entry["count"][t["clip"]] = entry["count"].get(t["clip"], 0) + 1
                if w >= entry["best"].get(t["clip"], -1.0):
                    entry["best"][t["clip"]], entry["times"][t["clip"]] = w, t["time"]
        out.append(entry)
    return out


def read_run(path, settle):
    """-> (header, end, [record]) of a position log of either side. Records carry su (script update, 0 the first after the settle)."""
    lines = logs.read_lines(path)
    header = next((l for l in lines if l.get("kind") == "header"), {})
    end = next((l for l in reversed(lines) if l.get("kind") == "end"), {})
    stock = header.get("side") == "stock"
    out, previous = [], None
    for line in lines:
        if line.get("kind") != "update":
            continue
        su = line["su"] if stock else line["n"] - 1 - settle
        x, y = line["pos"][0], line["pos"][1]
        speed = 0.0 if previous is None else math.hypot(x - previous[0], y - previous[1]) * UPS
        previous = (x, y)
        if su < 0:
            continue
        anim = line.get("anim") or {}
        vars_ = anim.get("debug_vars") if stock else anim.get("vars")
        layers = (stock_layers if stock else ours_layers)(anim)
        twist = number(vars_, "targetTwist")
        out.append({
            "su": su, "x": x, "y": y, "speed": speed, "body": line.get("body"), "facing": line.get("facing"), "keys": line.get("keys", "") or "",
            "flags": tuple(flag(vars_, n) for n in ("isTurning", "isTurning90", "isTurningAround")), "twist": twist,
            "layers": layers, "root": anim.get("root_motion"), "state": anim.get("state") or "", "hit": line.get("hit"),
            # the stock's log has no aim field of its own: its aim is the animator's `aim` variable
            "aim": flag(vars_, "aim") if stock else bool(line.get("aim")),
            "gait": line.get("gait"), "sneak": bool(line.get("sneak")),
            "walk_variable": number(vars_, "WalkSpeed"), "run_variable": number(vars_, "RunSpeed"), "walk_injury": number(vars_, "WalkInjury"),
            "in_trees": flag(vars_, "inTrees"),
        })
    return header, end, out


FRESH_WALK_VARIABLE, FRESH_RUN_VARIABLE = 0.8, 0.65     # the variables of a healthy, shod, unloaded character (PL-V1)
STATE_DEFICIT = 0.1         # a stock run whose walk or run variable is this much under the fresh value outside tree squares was played by a character that was not fresh (PL-B7)


def under_fresh(value, fresh):
    return value is not None and fresh - value >= STATE_DEFICIT - 1e-4


def state_deficit(r):
    """Whether the stock's variables of this record are those of a wounded character. The run variable is read always; the walk variable only while the
    character walks (while it runs the stock sets the walk variable to the run variable's value) and has no limping leg (a limp replaces it)."""
    if under_fresh(r["run_variable"], FRESH_RUN_VARIABLE):
        return True
    walking = r["walk_variable"] is not None and r["run_variable"] is not None and abs(r["walk_variable"] - r["run_variable"]) > 1e-4
    limping = abs(r["walk_injury"] or 0.0) > 0.1
    return walking and not limping and under_fresh(r["walk_variable"], FRESH_WALK_VARIABLE)


def first_state_deficit(records, end_u=None):
    """The script update of the first record outside tree squares whose variables are those of a wounded character (the sand's 0.05 and the tree factor
    are not it), None if there is none."""
    for r in records:
        if end_u is not None and r["su"] >= end_u:
            break
        if not r["in_trees"] and state_deficit(r):
            return r["su"]
    return None


BLOCKED_STEADY = 10         # updates the keys, the flags and the live nodes stood unchanged before a drop of speed counts as a block
BLOCKED_DROP = 0.8          # the speed falls under this share of the steady speed ...
BLOCKED_FOR = 4             # ... for this many updates, with the keys, the flags and the nodes still unchanged


def steady_signature(r):
    return (frozenset(r["keys"]), r["flags"], tuple(frozenset(l["nodes"]) for l in r["layers"]))


def blocked_update(records):
    """The first update at which the stock's speed falls while nothing that moves a player changed: the keys, the turn flags and the live nodes are the same
    as for the BLOCKED_STEADY updates before, and the speed is under BLOCKED_DROP of the steady one for BLOCKED_FOR updates. A walk that stops dead or slides along
    something in the world (`pose_walk_s_sw` stops at update 39 on `defaultWalk` at y 9378.55, a wall edge ours walks through; `pose_walk_s_w` slides at 70 percent
    speed along it). Looked for on the stock's side only: a stall of ours with the flags down is a difference to be measured, not an obstacle."""
    for i in range(BLOCKED_STEADY, len(records) - BLOCKED_FOR + 1):
        before = records[i - BLOCKED_STEADY:i]
        if not MOVE_KEYS & set(records[i]["keys"]) or any(steady_signature(x) != steady_signature(records[i]) for x in before + records[i:i + BLOCKED_FOR]):
            continue
        if any(x["state"] == "climbfence" for x in records[i:i + BLOCKED_FOR]):
            continue                                  # the slower step of a fence vault is the vault, which both sides play (TRV2)
        steady = sum(x["speed"] for x in before[:BLOCKED_STEADY // 2]) / (BLOCKED_STEADY // 2)
        if steady > 0.5 and all(x["speed"] < BLOCKED_DROP * steady for x in records[i:i + BLOCKED_FOR]):
            return records[i]["su"]
    return None


def obstacle_update(records, stock):
    """The script update of the first obstacle in a run, None if there is none."""
    if stock:
        blocked = blocked_update(records)
        first = obstacle_update_events(records, stock)
        return min(x for x in (blocked, first) if x is not None) if blocked is not None or first is not None else None
    return obstacle_update_events(records, stock)


def clean_stretch_end(records):
    """The script update the stock's clean stretch ends at: two updates before its first obstacle, the end of the run if there is none."""
    obstacle = obstacle_update(records, True)
    return None if obstacle is None else obstacle - OBSTACLE_MARGIN


def obstacle_update_events(records, stock):
    """The first update with an obstacle state, hit, node or clip."""
    for r in records:
        if stock and r["state"].startswith(OBSTACLE_STATES):
            return r["su"]
        if r["hit"]:
            return r["su"]
        for layer in r["layers"]:
            if any(n.startswith(OBSTACLE_NODES) for n in layer["nodes"]):
                return r["su"]
            if any(c.startswith(("Bob_Climb", "Bob_Trees")) or any(k in c for k in OBSTACLE_CLIPS) for c, w in layer["clips"].items() if w > 0.05):
                return r["su"]
    return None


def stock_runs(folders, name):
    """Paths of every run of a scenario in the golden folders: name.jsonl, name@N.jsonl."""
    out = []
    for folder in folders:
        out += sorted(Path(folder).glob(f"{name}.jsonl")) + sorted(Path(folder).glob(f"{name}@*.jsonl"))
    return out


def holds_stock_logs(folder):
    """True when the folder's position logs are the stock's (header `side`: stock). A folder of OUR logs (`objcol-ours-a`, `objcol-ours-b`: the object-collision
    harness keeps its own output beside the goldens) must not count as stock repeats: it widened the tolerance to the size of the difference and made 38 object
    scenarios `match` with a body angle 2.3 rad off."""
    for path in sorted(Path(folder).glob("*.jsonl")):
        first = path.read_text().split("\n", 1)[0]
        try:
            return json.loads(first).get("side") == "stock"
        except json.JSONDecodeError:
            continue
    return False


def golden_folders(paths):
    if paths:
        return [Path(p) for p in paths]
    return [d for d in sorted(GOLDEN_ROOT.iterdir()) if d.is_dir() and d.name not in ("current", "frames", "twist-states") and not d.name.startswith("pose-smoke")
            and holds_stock_logs(d)]


def stock_names(folders):
    names = {}
    for folder in folders:
        for p in Path(folder).glob("*.jsonl"):
            m = re.match(r"(.+?)(@\d+)?\.jsonl$", p.name)
            names.setdefault(m.group(1), []).append(p)
    return names


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# per-update errors
def angle_diff(a, b):
    if a is None or b is None:
        return 0.0
    return abs((a - b + math.pi) % (2 * math.pi) - math.pi)


def degrees_between(a, b):
    """The short-way difference of two angles in degrees (the twist variable runs through 360)."""
    return abs((a - b + 180.0) % 360.0 - 180.0)


def root_world(record, stock):
    """The root motion of an update as a world vector (east, south), None when the side does not say. Ours is (side, forward) in the body's frame."""
    root = record["root"]
    if not root or len(root) < 2:
        return None
    if stock:
        return (root[0], root[1])
    b = record["body"] or 0.0
    return (root[1] * math.cos(b) - root[0] * math.sin(b), root[1] * math.sin(b) + root[0] * math.cos(b))


NON_LOOPING = ("To", "Turn", "Vault", "Valult", "Climb", "Stop", "Fall", "Start")      # the clips named for an event play once; the gait cycles and the idles loop


def is_looping(clip):
    return not any(k in clip for k in NON_LOOPING)


def clip_time_error(clip, now_a, before_a, now_b, before_b):
    """The error of a clip's time between the two sides, or None when it cannot be compared. A clip named for an event (a turn, a start, a stop) starts at
    time 0 at a node of its own, so its time itself is compared. A looping clip (a gait cycle, an idle) takes the phase of the idle it starts from, and the
    idle's phase is not the script's (the stock's repeats of `start_walk_a` differ by a constant 0.029 against 0.339 s from update 0 to 179, the walk clip
    that starts from it copies the offset), so the time step of the update is compared (the clip's own speed), and an update at which either side wrapped
    (time falls) is left out."""
    if not is_looping(clip):
        return abs(now_a - now_b)
    if before_a is None or before_b is None:
        return None
    step_a, step_b = now_a - before_a, now_b - before_b
    if step_a < 0 or step_b < 0:
        return None
    return abs(step_a - step_b)


SHIFTED = ("speed", "body", "twist", "weight", "cliptime", "root_len", "root_dir")      # compared with the stock's neighbour updates too (see SHIFT)
SHIFT = 1       # the stock's own repeats put an event (a blend's onset, a node switch, a speed step) one update earlier or later now and then
                # (owner2-a `release_run_sa_a_g0` against its repeat: the idle blend starts one update earlier, 10 updates of weight differences up to 0.15), so the
                # error of a shifted variable at update u is the smallest against the stock's updates u - 1, u and u + 1; the place and the flags and node sets are strict


def clip_entry(layer, clip):
    """(weight, time, tracks carrying it) of a clip in a layer."""
    return layer["clips"].get(clip, 0.0), layer["times"].get(clip), layer["count"].get(clip, 0)


def before_time(record, layer, clip):
    """The clip's time in the update before when one track carried it then too, else None."""
    if record is None or layer >= len(record["layers"]):
        return None
    w, t, n = clip_entry(record["layers"][layer], clip)
    return t if w >= CLIP_TIME_MIN_WEIGHT and n == 1 else None


def pair_errors(a, a_before, b, b_before, ours_is_stock, vocab):
    """The errors of the shifted variables between one record of each side (a: ours, b: the stock's)."""
    out = {"speed": abs(a["speed"] - b["speed"]), "body": angle_diff(a["body"], b["body"]),
           "twist": 0.0 if a["twist"] is None or b["twist"] is None else degrees_between(a["twist"], b["twist"])}
    worst_w, worst_t, worst_miss = 0.0, 0.0, 0.0
    for i in range(max(len(a["layers"]), len(b["layers"]))):
        la = a["layers"][i] if i < len(a["layers"]) else EMPTY_LAYER
        lb = b["layers"][i] if i < len(b["layers"]) else EMPTY_LAYER
        for clip in set(la["clips"]) | set(lb["clips"]):
            if vocab is not None and clip not in vocab and clip not in la["clips"]:
                continue
            wa, ta, na = clip_entry(la, clip)
            wb, tb, nb = clip_entry(lb, clip)
            worst_w = max(worst_w, abs(wa - wb))
            if min(wa, wb) < CLIP_ABSENT_WEIGHT:
                worst_miss = max(worst_miss, max(wa, wb))
            if wa >= CLIP_TIME_MIN_WEIGHT and wb >= CLIP_TIME_MIN_WEIGHT and na == 1 and nb == 1:
                e = clip_time_error(clip, ta, before_time(a_before, i, clip), tb, before_time(b_before, i, clip))
                worst_t = max(worst_t, e or 0.0)
    out["weight"], out["cliptime"], out["clipmiss"] = worst_w, worst_t, worst_miss
    ra, rb = root_world(a, ours_is_stock), root_world(b, True)
    la_len = math.hypot(*ra) if ra else 0.0
    lb_len = math.hypot(*rb) if rb else 0.0
    out["root_len"] = abs(la_len - lb_len)
    out["root_dir"] = 0.0
    if la_len > ROOT_DIRECTION_MIN and lb_len > ROOT_DIRECTION_MIN and math.hypot(ra[0] - rb[0], ra[1] - rb[1]) > ROOT_VECTOR_RESOLUTION:
        out["root_dir"] = angle_diff(math.atan2(ra[1], ra[0]), math.atan2(rb[1], rb[0]))
    return out


EMPTY_LAYER = {"nodes": set(), "clips": {}, "times": {}, "count": {}}


def per_update_errors(ours, ref, ours_is_stock=False, ours_vocab=None):
    """{variable: [(su, error)]} over the common updates, ours against ref. Clips are compared only where both sides log them (ours_vocab: the clips
    ours ever lists in this scenario; the stock's transition clips are not in our log, see `unlogged`)."""
    o = {r["su"]: r for r in ours}
    s = {r["su"]: r for r in ref}
    common = sorted(set(o) & set(s))
    out = {v: [] for v in VARIABLES + EXTRA_SERIES}
    if not common:
        return out, common
    ox, oy = o[common[0]]["x"] - s[common[0]]["x"], o[common[0]]["y"] - s[common[0]]["y"]
    for u in common:
        a, b = o[u], s[u]
        out["pos"].append((u, math.hypot(a["x"] - ox - b["x"], a["y"] - oy - b["y"])))
        out["facing"].append((u, angle_diff(a["facing"], b["facing"])))
        out["flags"].append((u, 0.0 if a["flags"] == b["flags"] else 1.0))
        out["gait"].append((u, 0.0 if (a["gait"], a["sneak"]) == (b["gait"], b["sneak"]) else 1.0))
        nodes_differ = any((a["layers"][i]["nodes"] if i < len(a["layers"]) else set()) != (b["layers"][i]["nodes"] if i < len(b["layers"]) else set())
                           for i in range(max(len(a["layers"]), len(b["layers"]))))
        out["nodes"].append((u, float(nodes_differ)))
        out["flagclip"].append((u, float(nodes_differ and a["flags"] != b["flags"])))
        best = None
        for d in range(-SHIFT, SHIFT + 1):
            if u + d in s:
                e = pair_errors(a, o.get(u - 1), s[u + d], s.get(u + d - 1), ours_is_stock, ours_vocab)
                best = e if best is None else {k: min(best[k], e[k]) for k in best}
        for v in SHIFTED + ("clipmiss",):
            out[v].append((u, best[v]))
    return out, common


def weight_detail(a, b, vocab):
    """(clip, layer, ours weight, stock weight) of the clip whose blend weight differs most between two records."""
    best = (None, 0, 0.0, 0.0)
    for i in range(max(len(a["layers"]), len(b["layers"]))):
        la = a["layers"][i] if i < len(a["layers"]) else EMPTY_LAYER
        lb = b["layers"][i] if i < len(b["layers"]) else EMPTY_LAYER
        for clip in set(la["clips"]) | set(lb["clips"]):
            if vocab is not None and clip not in vocab and clip not in la["clips"]:
                continue
            wa, wb = la["clips"].get(clip, 0.0), lb["clips"].get(clip, 0.0)
            if abs(wa - wb) > abs(best[2] - best[3]):
                best = (clip, i, wa, wb)
    return best


def first_out(series, tol, sustain):
    """First update at which the error exceeds tol for `sustain` updates in a row (the update the run starts), None if never."""
    run = 0
    for index, (u, e) in enumerate(series):
        run = run + 1 if e > tol else 0
        if run >= sustain:
            return series[index - sustain + 1][0]
    return None


def sustained_max(series, sustain=SUSTAIN):
    """The largest error that lasts `sustain` updates in a row (the smallest of a window of that many, largest over the windows): what first_out tests."""
    errs = [e for _, e in series]
    if len(errs) < sustain:
        return max(errs, default=0.0)
    return max(min(errs[i:i + sustain]) for i in range(len(errs) - sustain + 1))


def rms(values):
    return math.sqrt(sum(v * v for v in values) / len(values)) if values else 0.0


def summarize(series, tol):
    errs = [e for _, e in series]
    return {"max": max(errs, default=0.0), "max_sustained": sustained_max(series), "rms": rms(errs), "out": sum(1 for e in errs if e > tol)}


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# per-scenario values
HOLD_MIN = 60          # a hold of one key set shorter than this has no steady stretch
HOLD_SKIP = 45         # updates after the key change before the speed is read


def hold_segments(lines, end):
    """[(first, last)] script updates of every hold of one key set with a direction key in it, at least HOLD_MIN updates long."""
    changes = [(l["u"], l.get("keys", "")) for l in lines[1:] if "keys" in l]
    out = []
    for index, (u, keys) in enumerate(changes):
        last = changes[index + 1][0] if index + 1 < len(changes) else end
        if MOVE_KEYS & set(keys) and last - u >= HOLD_MIN:
            out.append((u + HOLD_SKIP, last - 1))
    return out


def steady_speed(records, lines=None):
    """The gait's own speed: the mean speed over the steady stretch of every long hold with no turn flag up (tiles a second); without holds the 90th percentile
    of the speeds of the clean stretch."""
    if lines is not None and records:
        values = []
        for first, last in hold_segments(lines, records[-1]["su"] + 1):
            window = [r for r in records if first <= r["su"] <= last]
            if len(window) >= HOLD_MIN - HOLD_SKIP and not any(any(r["flags"]) for r in window):
                values.append(sum(r["speed"] for r in window) / len(window))
        if values:
            return statistics.mean(values)
    speeds = sorted(r["speed"] for r in records)
    return speeds[int(0.9 * (len(speeds) - 1))] if speeds else 0.0


def crawl_updates(records):
    steady = steady_speed(records)
    return sum(1 for r in records if MOVE_KEYS & set(r["keys"]) and r["speed"] < CRAWL_SHARE * steady)


def crawl_straddle(ours, ref):
    """Updates with a direction key held at which one side is under the crawl line and the other is not, while the two speeds agree within the speed tolerance: a
    speed that sits on the line (a start that walks at 0.54 tile/s, the line is 0.54) puts a few updates on either side of it for a difference of 0.02 tile/s. Such
    updates are not a difference of the crawl (the speed variable already is compared); they are taken off the crawl count's difference."""
    line_o, line_s = CRAWL_SHARE * steady_speed(ours), CRAWL_SHARE * steady_speed(ref)
    s = {r["su"]: r for r in ref}
    count = 0
    for r in ours:
        q = s.get(r["su"])
        if q and MOVE_KEYS & set(r["keys"]) and (r["speed"] < line_o) != (q["speed"] < line_s) and abs(r["speed"] - q["speed"]) <= TOLERANCE["speed"]:
            count += 1
    return count


def no_node_updates(records):
    """Updates in which no animation layer has a live node."""
    return sum(1 for r in records if not any(layer["nodes"] for layer in r["layers"]))


def net_values(records):
    if len(records) < 2:
        return {"net": 0.0, "dist": 0.0}
    a, b = records[0], records[-1]
    return {"net": math.hypot(b["x"] - a["x"], b["y"] - a["y"]),
            "dist": sum(math.hypot(q["x"] - p["x"], q["y"] - p["y"]) for p, q in zip(records, records[1:]))}


def net_error(ours, ref):
    """The distance between the two net displacement vectors (tiles), over the common updates."""
    o, s = {r["su"]: r for r in ours}, {r["su"]: r for r in ref}
    common = sorted(set(o) & set(s))
    if len(common) < 2:
        return 0.0
    a, z = common[0], common[-1]
    return math.hypot((o[z]["x"] - o[a]["x"]) - (s[z]["x"] - s[a]["x"]), (o[z]["y"] - o[a]["y"]) - (s[z]["y"] - s[a]["y"]))


def keys_agree(a, b):
    o = {r["su"]: set(r["keys"]) - {"C"} for r in a}        # our log keeps the sneak key in its own field; the gait variable compares it
    s = {r["su"]: set(r["keys"]) - {"C"} for r in b}
    common = sorted(set(o) & set(s))
    bad = [u for u in common if o[u] != s[u]]
    return bad[0] if bad else None


def unlogged_clips(ours, ref, threshold=0.3):
    """Clips the stock has at weight above threshold that ours never lists in this run: {clip: updates}."""
    vocab = {c for r in ours for layer in r["layers"] for c in layer["clips"]}
    out = {}
    for r in ref:
        for layer in r["layers"]:
            for c, w in layer["clips"].items():
                if w > threshold and c not in vocab:
                    out[c] = out.get(c, 0) + 1
    return out


# Size classes of a difference (they are not tolerances: a scenario outside its tolerance is `differ` whatever its size). Owner policy 2026-11-12: `visible` and
# `large` are bugs to fix; `small` stays only when a player cannot notice it (docs/parity/matrix-small-signoff.md lists what stays and why).
#   large    the place parts by half a tile or more, or the crawl (or no-node) counts differ by 10 updates or more, or the body angle parts by 0.5 rad
#   visible  the place parts by 0.1 tile or the crawl counts by 3 updates (not counting the updates at which the two speeds agree within the speed tolerance and only
#            the line between them falls: `crawl_straddle`) or the speed by 0.5 tile a second or the body angle by 0.1 rad (6 degrees; each sustained
#            2 updates), or any of the POSE reasons below
#   small    everything else outside the tolerance, none of which a player can see
# A size or a pose reason counts only where its variable is itself outside its tolerance (which a scenario with repeats widens to twice its own spread): a place
# error of 0.4 tile that sits inside the stock's own repeat noise of that scenario is not a difference.
# POSE reasons (SEVERITY_RULES 2; `pose_visibility.py` derives the limits from the stock's bone dumps: a spine twist moves the hand 0.76 cm a degree, so 3 degrees
# are 2.3 cm and 6.5 degrees the 5 cm that is the eye's limit; a node weight w puts the hand off by w times the 29 to 48 cm that two clips' hands are apart, so 0.1 is
# 2.9 to 4.8 cm). Each must last POSE_SUSTAIN updates in a row (shorter is a blend onset a frame early, which the stock's own repeats show):
#   weight    a clip's blend weight differs by more than POSE_WEIGHT_LIMIT
#   clip      a clip is live (above POSE_WEIGHT_LIMIT) on one side and absent (under CLIP_ABSENT_WEIGHT) on the other
#   flags     a turn flag differs AND the live node set differs in the same update (the flag changes the clip that plays)
#   twist     the spine twist target differs by more than POSE_TWIST_LIMIT degrees
LARGE_PLACE, VISIBLE_PLACE, LARGE_CRAWL, VISIBLE_CRAWL, VISIBLE_SPEED, LARGE_BODY, VISIBLE_BODY = 0.5, 0.1, 10, 3, 0.5, 0.5, 0.1
POSE_SUSTAIN, POSE_WEIGHT_LIMIT, POSE_TWIST_LIMIT = 3, 0.1, 3.0
SEVERITY_RULES = 2         # the version of the rules above: a baseline's severities are compared only with a run of the same version (regressions())
SEVERITY_ORDER = {"match": 0, "small": 1, "visible": 2, "large": 3}


def pose_summary(errs):
    """The pose numbers of a scenario: the largest value of each pose series that lasts POSE_SUSTAIN updates in a row (the flag series: 1 when 3 in a row)."""
    return {"weight": sustained_max(errs["weight"], POSE_SUSTAIN), "clipmiss": sustained_max(errs["clipmiss"], POSE_SUSTAIN),
            "flagclip": sustained_max(errs["flagclip"], POSE_SUSTAIN), "twist": sustained_max(errs["twist"], POSE_SUSTAIN),
            "weight_updates": sum(1 for _, e in errs["weight"] if e > POSE_WEIGHT_LIMIT), "twist_updates": sum(1 for _, e in errs["twist"] if e > POSE_TWIST_LIMIT)}


def severity_reasons(res):
    """(level, [reason]) of a differing scenario: every rule of the table above that holds, as short text with its number."""
    if res["status"] == "match":
        return "match", []
    var, scen = res["variables"], res["scenario_values"]
    out = lambda v: not var[v]["ok"]            # a size counts only where the variable itself is outside its (own-noise widened) tolerance
    place = max(res["worst"]["pos"] if out("pos") else 0.0, scen["net"]["diff"] if not scen["net"]["ok"] else 0.0, scen["dist"]["diff"] if not scen["dist"]["ok"] else 0.0)
    crawl = max(scen[k]["diff"] if not scen[k]["ok"] else 0 for k in ("crawl", "no_node"))
    crawl_seen = max(0, scen["crawl"]["diff"] - scen["crawl"].get("straddle", 0)) if not scen["crawl"]["ok"] else 0       # a small crawl difference counts only beyond the threshold artifact
    speed = var["speed"]["max_sustained"] if out("speed") else 0.0
    body = var["body"]["max_sustained"] if out("body") else 0.0
    pose = res.get("pose") or {}
    large, visible = [], []
    if place >= LARGE_PLACE:
        large.append(f"place {place:.2f} tile")
    elif place >= VISIBLE_PLACE:
        visible.append(f"place {place:.2f} tile")
    if crawl >= LARGE_CRAWL:
        large.append(f"crawl {crawl} updates")
    elif max(crawl_seen, scen["no_node"]["diff"] if not scen["no_node"]["ok"] else 0) >= VISIBLE_CRAWL:
        visible.append(f"crawl {crawl} updates ({scen['crawl'].get('straddle', 0)} of them at speeds within the speed tolerance of the line)")
    if body >= LARGE_BODY:
        large.append(f"body {body:.2f} rad")
    elif body >= VISIBLE_BODY:
        visible.append(f"body {body:.2f} rad")
    if speed >= VISIBLE_SPEED:
        visible.append(f"speed {speed:.2f} tile/s")
    if out("weight") and pose.get("weight", 0.0) > POSE_WEIGHT_LIMIT:
        visible.append(f"pose: weight {pose['weight']:.2f} for {POSE_SUSTAIN}+ updates ({pose['weight_updates']} over the limit)")
    if out("weight") and pose.get("clipmiss", 0.0) > POSE_WEIGHT_LIMIT:
        visible.append(f"pose: a clip at {pose['clipmiss']:.2f} on one side only for {POSE_SUSTAIN}+ updates")
    if out("flags") and out("nodes") and pose.get("flagclip", 0.0) > 0:
        visible.append(f"pose: a turn flag and the live node differ for {POSE_SUSTAIN}+ updates")
    if out("twist") and pose.get("twist", 0.0) > POSE_TWIST_LIMIT:
        visible.append(f"pose: twist {pose['twist']:.1f} degrees for {POSE_SUSTAIN}+ updates ({pose['twist_updates']} over the limit)")
    return ("large" if large else "visible" if visible else "small"), large + visible


def severity(res):
    return severity_reasons(res)[0]


# Repeatability (owner rule 2026-11-12: every difference is to be fixed when the stock does the same thing every run; where the stock's own repeats disagree it
# does not matter). A differing scenario is
#   repeatable    some variable that is outside its tolerance has a stock spread (the largest sustained difference of a clean repeat against the first clean run)
#                 inside the variable's class tolerance: the stock does that one the same every run, so the difference is ours to fix
#   unrepeatable  every variable outside its tolerance has a stock spread above the class tolerance: the stock's own repeats part there, the difference is noise
#                 until a rule is found in the stock (only a `large` one stays firm)
#   pointer       one clean stock run only, the scenario is pointer-driven (the stock moves a real pointer) and every variable outside its tolerance is within
#                 the 99th percentile of the stock's own pointer repeat pairs (POINTER_NOISE): expected unrepeatable, not counted as a bug
#   unknown       one clean stock run only and not within that noise: nothing to say (a second stock run is the task)
# measured by `matrix.py --noise`, pointer group, 34 pairs of clean repeats of one scenario, 2026-11-12: the 99th percentile of the largest sustained difference of a pair
POINTER_NOISE = {"pos": 0.373, "speed": 0.392, "body": 0.541, "facing": 0.439, "twist": 16.83, "weight": 0.627, "root_len": 0.006, "root_dir": 0.072, "cliptime": 0.001,
                 "flags": 4, "nodes": 9, "gait": 0}


def pointer_within_noise(res):
    """True when every variable outside its tolerance is within the pointer repeat noise (a scenario value counts through the place noise; the crawl never does)."""
    for v, s in res["variables"].items():
        if not s["ok"] and s["max"] > POINTER_NOISE[v] and not (v in DISCRETE and s["out"] <= POINTER_NOISE[v]):
            return False
    for k, s in res["scenario_values"].items():
        if k in INFORMATIONAL or s["ok"]:
            continue
        if k not in ("net", "dist") or s["diff"] > POINTER_NOISE["pos"]:
            return False
    return True


def repeatability(res):
    """{"class", "noisy", "firm"} of a differing scenario; see the comment above."""
    if res["status"] != "differ":
        return None
    if res["stock_clean_runs"] < 2:
        pointer = res["scenario"].startswith(POINTER_PREFIXES) and pointer_within_noise(res)
        return {"class": "pointer" if pointer else "unknown", "noisy": [], "firm": []}
    noisy, firm = [], []
    for v, s in res["variables"].items():
        if not s["ok"]:
            (noisy if s["spread"] > s["class_tol"] else firm).append(v)
    for k, s in res["scenario_values"].items():
        if k not in INFORMATIONAL and not s["ok"]:
            (noisy if s["spread"] > TOLERANCE[k] else firm).append(k)
    return {"class": "repeatable" if firm else "unrepeatable", "noisy": noisy, "firm": firm}


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the scenario
def script_lines_of(name, ours_dir):
    cat = sc.catalog()
    if name in cat:
        return cat[name]
    path = ours_dir / "scripts" / f"{name}.jsonl"
    if path.exists():
        return sc.read_jsonl(path)
    if name in EXTRA_SCRIPTS and EXTRA_SCRIPTS[name].exists():
        return sc.read_jsonl(EXTRA_SCRIPTS[name])
    return None


def own_spread(clean_runs, window_end, vocab_of_first):
    """The stock's spread between its own clean repeats of the scenario, per variable: the largest of the maxima of repeat k against repeat 0."""
    spread = {v: 0.0 for v in VARIABLES}
    first = clean_runs[0]
    for other in clean_runs[1:]:
        errs, _ = per_update_errors([r for r in other if r["su"] < window_end], [r for r in first if r["su"] < window_end], True, None)
        for v in VARIABLES:
            spread[v] = max(spread[v], sustained_max(errs[v], SUSTAIN) if v in CONTINUOUS else sum(e for _, e in errs[v]))
    return spread


def compare_scenario(name, lines, runs, ours_path, ours_dir):
    """-> the scenario's result dict."""
    family, sub = classify(name, lines)
    res = {"scenario": name, "family": family, "sub": sub, "status": None, "reason": None, "stock_clean_runs": 0, "stock_runs": len(runs)}
    if lines[0].get("zoomed") and not lines[0].get("recording"):
        return {**res, "status": "excluded", "reason": "camera zoom and pan: the script runner has no camera and no zoom lines (armleft.py and armleft_live.py compare these)"}
    if lines[0].get("equip"):
        return {**res, "status": "excluded", "reason": "ours: the script runner has no equip event (the weapon in hand is not played; the node names differ from update 0)"}
    if lines[0].get("ui"):
        return {**res, "status": "excluded", "reason": "ours: a script run has no HUD under the pointer (the stock's click over its panels does not aim; ours aims: net 1.4 against 4.3 tiles)"}
    if lines[0].get("input") == "keys" or name.startswith("keysmode_"):
        return {**res, "status": "excluded", "reason": "real key events (1 to 3 updates of delay per edge: not update-exact)"}
    settle = lines[0]["settle"]
    clean = []
    for p in runs:
        if not logs.is_clean(p):
            continue
        header, end, recs = read_run(p, settle)
        if recs:
            clean.append((p, header, recs))
    res["stock_clean_runs"] = len(clean)
    if not clean:
        return {**res, "status": "excluded", "reason": "no clean stock run (frame-time hitches)"}
    if not ours_path.exists():
        return {**res, "status": "missing_ours", "reason": "no run of ours"}
    _, _, ours = read_run(ours_path, settle)
    if not ours:
        return {**res, "status": "missing_ours", "reason": "our log has no updates"}
    fresh = [c for c in clean if first_state_deficit(c[2], clean_stretch_end(c[2])) is None]
    if not fresh:
        first = min(first_state_deficit(c[2], clean_stretch_end(c[2])) for c in clean)
        return {**res, "status": "stock_state", "first_deficit": first,
                "reason": f"every clean stock run was played by a character whose walk or run variable is {STATE_DEFICIT} or more under the fresh value (from update {first}): a wound the harness did not heal (PL-B7)"}
    clean = fresh
    res["stock_clean_runs"] = len(clean)
    start = lines[0].get("start")
    header0 = clean[0][1]
    if start and header0.get("start_place") and math.hypot(header0["start_place"][0] - start[0], header0["start_place"][1] - start[1]) > 0.05:
        return {**res, "status": "excluded", "reason": "the stock's start place differs from the script's (the script changed since the capture)"}
    stock_recs = [c[2] for c in clean]
    ref = stock_recs[0]
    # window: up to two updates before the first obstacle of either side and before the first shot, over the common updates
    end_u = min(max(r["su"] for r in ref), max(r["su"] for r in ours)) + 1
    reasons = []
    obstacle = [x for x in (obstacle_update(ref, True), obstacle_update(ours, False)) if x is not None]
    if obstacle:
        end_u = min(end_u, min(obstacle) - OBSTACLE_MARGIN)
        reasons.append(f"obstacle at update {min(obstacle)} (stock {obstacle_update(ref, True)}, ours {obstacle_update(ours, False)})")
    shots = lines[0].get("shots")
    if shots:
        end_u = min(end_u, min(shots) + 1)
        reasons.append(f"first picture at update {min(shots)}")
    if end_u < MIN_UPDATES:
        return {**res, "status": "excluded", "reason": "; ".join(reasons) + f"; clean stretch {max(end_u, 0)} updates"}
    bad_keys = keys_agree([r for r in ours if r["su"] < end_u], [r for r in ref if r["su"] < end_u])
    if bad_keys is not None:
        return {**res, "status": "excluded", "reason": f"the stock's keys differ from the script's from update {bad_keys} (the script changed since the capture)"}
    window = lambda recs: [r for r in recs if r["su"] < end_u]
    ours_w, ref_w = window(ours), window(ref)
    vocab = {c for r in ours_w for layer in r["layers"] for c in layer["clips"]}
    errs, common = per_update_errors(ours_w, ref_w, False, vocab)
    spread = own_spread([window(r) for r in stock_recs], end_u, vocab) if len(stock_recs) > 1 else {v: 0.0 for v in VARIABLES}
    variables = {}
    first_div = []
    for v in VARIABLES:
        base = TOLERANCE[v]
        tol = max(base, NOISE_FACTOR * spread[v])
        sustain = SUSTAIN if v in CONTINUOUS else 1
        s = summarize(errs[v], tol)
        first = first_out(errs[v], tol, sustain) if v in CONTINUOUS else (first_out(errs[v], 0, 1) if s["out"] > tol else None)
        s.update({"tol": tol, "class_tol": base, "widened": tol > base, "first": first, "spread": spread[v], "unit": UNITS[v],
                  "ok": first is None if v in CONTINUOUS else s["out"] <= tol})
        if v == "weight" and first is not None:
            clip, layer, wa, wb = weight_detail({r["su"]: r for r in ours_w}[first], {r["su"]: r for r in ref_w}[first], vocab)
            s["at_first"] = {"clip": clip, "layer": layer, "ours": round(wa, 4), "stock": round(wb, 4)}
        variables[v] = s
        if first is not None:
            first_div.append((first, v))
    first_div.sort()
    nv, nr = net_values(ours_w), net_values(ref_w)
    cr_o, cr_s = crawl_updates(ours_w), crawl_updates(ref_w)
    steady_o, steady_s = steady_speed(ours_w, lines), steady_speed(ref_w, lines)
    cr_noise = max((abs(crawl_updates(window(r)) - cr_s) for r in stock_recs[1:]), default=0)
    net_noise = max((net_error(window(r), ref_w) for r in stock_recs[1:]), default=0.0)
    dist_noise = max((abs(net_values(window(r))["dist"] - nr["dist"]) for r in stock_recs[1:]), default=0.0)
    net_err = net_error(ours_w, ref_w)
    dist_err = abs(nv["dist"] - nr["dist"])
    nn_s, nn_o = no_node_updates(ref_w), no_node_updates(ours_w)
    nn_noise = max((abs(no_node_updates(window(r)) - nn_s) for r in stock_recs[1:]), default=0)
    steady_noise = max((abs(steady_speed(window(r), lines) - steady_s) for r in stock_recs[1:]), default=0.0)
    scen = {
        "steady": {"stock": steady_s, "ours": steady_o, "diff": abs(steady_o - steady_s),
                   "tol": max(TOLERANCE["steady"], NOISE_FACTOR * steady_noise), "spread": steady_noise},
        "crawl": {"stock": cr_s, "ours": cr_o, "straddle": crawl_straddle(ours_w, ref_w), "diff": abs(cr_o - cr_s), "tol": max(TOLERANCE["crawl"], NOISE_FACTOR * cr_noise), "spread": cr_noise},
        "no_node": {"stock": nn_s, "ours": nn_o, "diff": abs(nn_o - nn_s), "tol": max(TOLERANCE["no_node"], NOISE_FACTOR * nn_noise), "spread": nn_noise},
        "net": {"stock": nr["net"], "ours": nv["net"], "diff": net_err, "tol": max(TOLERANCE["net"], NOISE_FACTOR * net_noise), "spread": net_noise},
        "dist": {"stock": nr["dist"], "ours": nv["dist"], "diff": dist_err, "tol": max(TOLERANCE["dist"], NOISE_FACTOR * dist_noise), "spread": dist_noise},
    }
    for k, v in scen.items():
        v["ok"] = v["diff"] <= v["tol"]
    ok = all(v["ok"] for v in variables.values()) and all(v["ok"] for k, v in scen.items() if k not in INFORMATIONAL)
    res.update({
        "status": "match" if ok else "differ", "window": [0, end_u - 1], "window_updates": len(common), "note": "; ".join(reasons) or None,
        "variables": variables, "scenario_values": scen, "first_divergence": ({"update": first_div[0][0], "variable": first_div[0][1]} if first_div else None),
        "first_by_variable": {v: variables[v]["first"] for v in VARIABLES if variables[v]["first"] is not None},
        "unlogged_clips": unlogged_clips(ours_w, ref_w), "aim_ours": any(r["aim"] for r in ours_w), "aim_stock": any(r["aim"] for r in ref_w),
        "worst": {"pos": variables["pos"]["max"], "net": net_err, "dist": dist_err},
    })
    res["pose"] = pose_summary(errs)
    res["severity"], res["severity_reasons"] = severity_reasons(res)
    res["repeatability"] = repeatability(res)
    return res


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the stock's own noise: every clean repeat pair, measured with the same functions
POINTER_PREFIXES = ("aim_", "noaim_", "pan_", "armed", "aimui_", "standaim_", "pose_", "sneakpose_", "owner_arm")       # the stock moves a real pointer: its repeats are not update-exact


def measure_noise(folders, names=None):
    """{group: {variable: [maximum over the clean stretch of each repeat pair]}}, pairs per group and per scenario, for the key-driven scenarios ("keys") and
    the pointer-driven ones ("pointer")."""
    rows = {"keys": {v: [] for v in VARIABLES}, "pointer": {v: [] for v in VARIABLES}}
    pairs = {"keys": 0, "pointer": 0}
    per_scenario = {}
    for name, paths in sorted(stock_names(folders).items()):
        if names and name not in names:
            continue
        lines = script_lines_of(name, DEFAULT_OUT / "ours")
        if lines is None or name.startswith("keysmode_"):
            continue
        group = "pointer" if name.startswith(POINTER_PREFIXES) else "keys"
        settle = lines[0]["settle"]
        clean = [read_run(p, settle)[2] for p in paths if logs.is_clean(p)]
        clean = [c for c in clean if c]
        if len(clean) < 2:
            continue
        end_u = min(max(r["su"] for r in c) for c in clean) + 1
        obstacle = [x for x in (obstacle_update(c, True) for c in clean) if x is not None]
        if obstacle:
            end_u = min(end_u, min(obstacle) - OBSTACLE_MARGIN)
        if lines[0].get("shots"):
            end_u = min(end_u, min(lines[0]["shots"]) + 1)
        if end_u < MIN_UPDATES:
            continue
        first = [r for r in clean[0] if r["su"] < end_u]
        for other in clean[1:]:
            errs, _ = per_update_errors([r for r in other if r["su"] < end_u], first, True, None)
            pairs[group] += 1
            for v in VARIABLES:
                m = sustained_max(errs[v], SUSTAIN) if v in CONTINUOUS else sum(e for _, e in errs[v])
                rows[group][v].append(m)
                entry = per_scenario.setdefault(name, {"group": group})
                entry[v] = max(entry.get(v, 0.0), m)
    return rows, pairs, per_scenario


def percentile(values, p):
    values = sorted(values)
    return values[min(len(values) - 1, int(p * (len(values) - 1) + 0.5))] if values else 0.0


def print_noise(folders):
    rows, pairs, per_scenario = measure_noise(folders)
    bad = {}
    for group, title in (("keys", "key-driven scenarios (update-exact input)"), ("pointer", "pointer-driven scenarios (the stock moves a real pointer: aim, pan, standaim, pose)")):
        print(f"stock repeat noise, {title}: {pairs[group]} pairs of clean runs of one scenario, {len(folders)} golden folders (maximum over the clean stretch of a pair)")
        print(f"{'variable':10} {'unit':8} {'median':>9} {'p95':>9} {'p99':>9} {'max':>9} {'class tol':>10}  pairs over the class tolerance")
        for v in CONTINUOUS + DISCRETE:
            vals = rows[group][v]
            tol = TOLERANCE[v]
            over = [n for n, d in per_scenario.items() if d["group"] == group and d.get(v, 0.0) > tol]
            if group == "keys":
                bad[v] = over
            print(f"{v:10} {UNITS[v]:8} {percentile(vals, .5):9.4f} {percentile(vals, .95):9.4f} {percentile(vals, .99):9.4f} {max(vals, default=0):9.4f} {tol:10.4f}  {len(over)}"
                  + (f" ({', '.join(over[:5])}{' ...' if len(over) > 5 else ''})" if over else ""))
        print()
    return rows, pairs, bad


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# playing ours
def snapshot_client(out_dir):
    """A copy of the release client that all scripts of one sweep run through (another agent may rebuild the original while the sweep runs: the
    copy keeps one binary for the whole run). Returns the copy's path."""
    import shutil
    target = out_dir / "pz-client-snapshot"
    out_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(CLIENT, target)
    return target


def golden_idle_variant(name, folders):
    """The idle blend's variant of the stock run a scenario is compared with (its first clean run): 'X' or 'Y'; 'X' when no run of its game start idles (then no weight
    of the idle blend is compared; the pin only keeps ours from drawing)."""
    for path in stock_runs(folders, name):
        if logs.is_clean(path):
            return idle_variant.variant_of_session(path) or "X"
    return "X"


def play_ours(names, extra_scripts, out_dir, jobs, variants):
    import probe  # noqa: E402  (probe.py of this folder)
    probe.CLIENT = snapshot_client(out_dir.parent).resolve()
    scripts_dir = out_dir / "scripts"
    cat = sc.catalog()
    todo = []
    for name in names:
        if name in cat:
            lines = cat[name]
        elif name in extra_scripts:
            lines = sc.read_jsonl(extra_scripts[name])
        else:
            continue
        if lines[0].get("recording"):
            lines = sc.recording_headless(name)       # a recorded window run: ours plays the no-camera form (the aim vector from the chest, no zoom lines)
        elif lines[0].get("zoomed"):
            continue                # the armleft scenarios have a camera: armleft.py plays them
        script = scripts_dir / f"{name}.jsonl"
        sc.write_jsonl(lines, script)
        todo.append((script, out_dir / f"{name}.jsonl", idle_variant.pin_arguments(variants[name])))
    started = time.time()
    failures = []

    def play_one(job):
        """One script that our client refuses (an event the runner does not know yet: another agent's new scenario) must not stop the sweep: it is listed and the
        scenario is reported as without a run of ours."""
        try:
            probe.play(job[0], job[1], job[2])
        except SystemExit as err:
            failures.append((job[0].stem, str(err).strip().splitlines()[-1] if str(err).strip() else "failed"))
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        list(pool.map(play_one, todo))
    print(f"played {len(todo) - len(failures)} of {len(todo)} scripts of ours in {time.time() - started:.0f} s into {out_dir}")
    for name, why in failures:
        print(f"  not played: {name}: {why}")


def binary_facts():
    facts = {"binary": str(CLIENT.relative_to(ROOT))}
    if CLIENT.exists():
        import hashlib
        facts["binary_sha256"] = hashlib.sha256(CLIENT.read_bytes()).hexdigest()[:16]
        st = CLIENT.stat()
        facts["binary_mtime"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(st.st_mtime))
        facts["binary_bytes"] = st.st_size
        newest = 0.0
        newest_file = None
        for sub in ("plugins/simulation/animation", "plugins/simulation/player", "apps/client", "libs/skeleton", "plugins/simulation/actors"):
            base = ROOT / "crates" / sub
            for p in base.rglob("*.rs"):
                if "/tests/" in str(p) or "/examples/" in str(p):
                    continue            # tests and examples are not in the binary
                m = p.stat().st_mtime
                if m > newest:
                    newest, newest_file = m, p
        facts["newest_animation_player_client_source"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(newest))
        facts["newest_source_file"] = str(newest_file.relative_to(ROOT)) if newest_file else None
        facts["binary_older_than_sources"] = bool(newest and newest > st.st_mtime)
    try:
        out = subprocess.run(["git", "status", "--short", "crates/plugins/simulation/animation", "crates/plugins/simulation/player"], cwd=ROOT,
                             capture_output=True, text=True, timeout=60).stdout.splitlines()
        facts["git_status_animation_player"] = {"changed_files": len(out), "modified": sum(1 for l in out if l[:2].strip() == "M"),
                                                  "deleted": sum(1 for l in out if "D" in l[:2]), "untracked": sum(1 for l in out if l.startswith("??"))}
    except Exception as err:  # noqa: BLE001
        facts["git_status_animation_player"] = f"unavailable: {err}"
    facts["run_at"] = time.strftime("%Y-%m-%d %H:%M:%S")
    return facts


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# reports
def family_table(results):
    fam = {}
    for r in results:
        key = (r["family"], r["sub"])
        f = fam.setdefault(key, {"family": r["family"], "sub": r["sub"], "scenarios": 0, "match": 0, "differ": 0, "excluded": 0, "worst_pos": 0.0, "worst_net": 0.0,
                                 "worst_crawl": 0, "first": [], "names_differ": [], "large": 0, "visible": 0, "small": 0})
        if r["status"] in ("excluded", "missing_ours", "stock_state"):
            f["excluded"] += 1
            continue
        f["scenarios"] += 1
        if r["status"] == "match":
            f["match"] += 1
        else:
            f["differ"] += 1
            f[r["severity"]] += 1
            f["names_differ"].append(r["scenario"])
            if r.get("first_divergence"):
                f["first"].append((r["first_divergence"]["update"], r["first_divergence"]["variable"], r["scenario"]))
        f["worst_pos"] = max(f["worst_pos"], r["worst"]["pos"])
        f["worst_net"] = max(f["worst_net"], r["worst"]["net"])
        f["worst_crawl"] = max(f["worst_crawl"], r["scenario_values"]["crawl"]["diff"])
    return sorted(fam.values(), key=lambda f: (PLAY_ORDER.index(f["family"]) if f["family"] in PLAY_ORDER else 99, f["sub"]))


def variable_table(results):
    """Per family and variable: scenarios outside the tolerance."""
    table = {}
    for r in results:
        if r["status"] not in ("match", "differ"):
            continue
        for v, s in r["variables"].items():
            t = table.setdefault((r["family"], v), {"n": 0, "out": 0, "worst": 0.0, "worst_name": None})
            t["n"] += 1
            if not s["ok"]:
                t["out"] += 1
            if s["max"] > t["worst"]:
                t["worst"], t["worst_name"] = s["max"], r["scenario"]
    return table


def severity_totals(results):
    """{repeatability class: {severity: count}} over the differing scenarios, and the total of all under "all"."""
    totals = {k: {"large": 0, "visible": 0, "small": 0} for k in ("all", "repeatable", "unrepeatable", "pointer", "unknown")}
    for r in results:
        if r["status"] == "differ":
            totals["all"][r["severity"]] += 1
            totals[r["repeatability"]["class"]][r["severity"]] += 1
    return totals


def print_severity(results, w):
    """The totals by severity with and without the unrepeatable scenarios, the unrepeatable ones by family, the unknown ones, and the reason of every
    visible and large scenario."""
    t = severity_totals(results)
    fmt = lambda d: f"{sum(d.values())} ({d['large']} large, {d['visible']} visible, {d['small']} small)"
    w(f"severity of the {sum(t['all'].values())} differing scenarios (rules {SEVERITY_RULES}; a scenario is visible when the place, crawl, speed or body limits or a pose reason holds): {fmt(t['all'])}")
    w(f"  repeatable (the stock agrees with itself on a variable that differs): {fmt(t['repeatable'])}; unrepeatable (the stock's repeats part on every variable that differs): "
      f"{fmt(t['unrepeatable'])}; pointer-driven with one stock run and every difference inside the pointer repeat noise (expected unrepeatable): {fmt(t['pointer'])}; "
      f"unknown (one clean stock run, not within that noise): {fmt(t['unknown'])}")
    fix = {k: t['repeatable'][k] + t['unknown'][k] for k in ("large", "visible", "small")}
    w(f"  to fix (repeatable and unknown; without the unrepeatable and the pointer ones): {sum(fix.values())} ({fix['large']} large, {fix['visible']} visible, {fix['small']} small)")
    by_family = {}
    for r in results:
        if r["status"] == "differ" and r["repeatability"]["class"] in ("unrepeatable", "pointer"):
            by_family.setdefault(r["family"], []).append(r)
    if by_family:
        w("unrepeatable and pointer-noise by family (count; the large ones stay firm and are named): " + "; ".join(
            f"{fam} {len(rs)}" + (" [large: " + ", ".join(r["scenario"] for r in rs if r["severity"] == "large") + "]" if any(r["severity"] == "large" for r in rs) else "")
            for fam, rs in sorted(by_family.items(), key=lambda kv: -len(kv[1]))))
    unknown = [r["scenario"] for r in results if r["status"] == "differ" and r["repeatability"]["class"] in ("unknown", "pointer")]
    if unknown:
        w(f"repeatability unknown or estimated from the pointer noise (one clean stock run, a second stock run wanted): {len(unknown)}: {', '.join(unknown)}")
    w()
    w("visible and large scenarios and why (severity, repeatability, first divergence, reasons)")
    for r in sorted((r for r in results if r["status"] == "differ" and r["severity"] in ("large", "visible")),
                    key=lambda r: (r["severity"] != "large", r["family"], r["scenario"])):
        fd = r["first_divergence"]
        w(f"  {r['severity']:7} {r['repeatability']['class'][:5]:5} {r['family']:8} {r['scenario']}: first {fd['variable'] if fd else '-'} at {fd['update'] if fd else '-'}; "
          + "; ".join(r["severity_reasons"]))
    w()


def print_report(doc, out=sys.stdout, top=3):
    meta = doc["meta"]
    results = doc["scenarios"]
    w = lambda s="": print(s, file=out)
    w("locomotion matrix: ours against the stock, per update")
    w(f"run {meta['run_at']}; ours played by a copy of the client of {meta.get('ours_binary_mtime')} (sha {meta.get('ours_binary_sha256')}); release binary now {meta.get('binary_mtime')} "
      f"(sha {meta.get('binary_sha256')}; newest animation, player, client or skeleton source {meta.get('newest_animation_player_client_source')}, "
      f"binary {'OLDER than' if meta.get('binary_older_than_sources') else 'newer than'} the sources); git status animation+player: {meta['git_status_animation_player']}")
    counted = [r for r in results if r["status"] in ("match", "differ")]
    w(f"{len(results)} scenarios with a stock golden: {len(counted)} compared ({sum(r['status'] == 'match' for r in counted)} match, {sum(r['status'] == 'differ' for r in counted)} differ), "
      f"{sum(r['status'] == 'excluded' for r in results)} left out, {sum(r['status'] == 'missing_ours' for r in results)} without a run of ours, "
      f"{sum(r['status'] == 'stock_state' for r in results)} with a stock state that differs (neither match nor differ)")
    w()
    print_severity(results, w)
    w(f"{'family':9} {'sub':16} {'scen':>5} {'match':>5} {'differ':>6} {'large':>5} {'visible':>7} {'small':>5} {'left out':>8} {'worst pos':>10} {'worst net':>10} {'worst crawl':>11}")
    for f in family_table(results):
        w(f"{f['family']:9} {f['sub']:16} {f['scenarios']:5} {f['match']:5} {f['differ']:6} {f['large']:5} {f['visible']:7} {f['small']:5} {f['excluded']:8} {f['worst_pos']:10.3f} {f['worst_net']:10.3f} {f['worst_crawl']:11}")
    w()
    steady = {}
    for r in results:
        if r["status"] in ("match", "differ") and r["family"] in ("start", "stop", "reversal", "turn", "release", "sneak"):
            lines = script_lines_of(r["scenario"], Path(doc["meta"]["ours"]))
            sets = held_sets(lines) if lines else []
            if sets and hold_segments(lines, r["window"][1] + 1):
                sv = r["scenario_values"]["steady"]
                steady.setdefault((gait_label(lines), sets[0]), []).append((sv["stock"], sv["ours"]))
    if steady:
        w("steady speed (mean over the steady stretch of the long holds, tiles a second) by gait and first key set, stock | ours | ours minus stock in percent; the stock's repeats agree to 0.0001")
        for key, vals in sorted(steady.items()):
            a = statistics.mean(v[0] for v in vals)
            b = statistics.mean(v[1] for v in vals)
            w(f"  {key[0]:12} {key[1]:3} {len(vals):3} scenarios  {a:7.4f} | {b:7.4f}  {100 * (b - a) / a:+5.2f}%")
        w()
    w("variables outside the tolerance, by family (scenarios out / compared; worst maximum and the scenario)")
    families = [f for f in PLAY_ORDER if any(r["family"] == f and r["status"] in ("match", "differ") for r in results)]
    vt = variable_table(results)
    w(f"{'family':9} " + " ".join(f"{v:>14}" for v in VARIABLES))
    for fam in families:
        w(f"{fam:9} " + " ".join(f"{vt[(fam, v)]['out']:>4}/{vt[(fam, v)]['n']:<4}{vt[(fam, v)]['worst']:>6.2f}" if (fam, v) in vt else f"{'-':>14}" for v in VARIABLES))
    w()
    w("ranked differences (families in the order of how often they occur in play; per family the scenarios that differ, by the size of the path or net error; size classes: large 0.5 tile or 10 crawl updates, visible 0.1 tile or 3 crawl updates or 0.5 tile/s, small the rest)")
    for fam in families:
        differ = [r for r in results if r["family"] == fam and r["status"] == "differ"]
        if not differ:
            continue
        differ.sort(key=lambda r: -max(r["worst"]["pos"], r["worst"]["net"]))
        total = sum(1 for r in results if r["family"] == fam and r["status"] in ("match", "differ"))
        hist = {}
        for r in differ:
            if r["first_divergence"]:
                hist[r["first_divergence"]["variable"]] = hist.get(r["first_divergence"]["variable"], 0) + 1
        sev = {k: sum(1 for r in differ if r["severity"] == k) for k in ("large", "visible", "small")}
        w(f"- {fam}: {len(differ)} of {total} differ ({sev['large']} large, {sev['visible']} visible, {sev['small']} small); first variable to leave its tolerance: "
          + ", ".join(f"{v} {n}" for v, n in sorted(hist.items(), key=lambda kv: -kv[1])))
        for r in differ[:top]:
            fd = r["first_divergence"]
            vs = ", ".join(f"{v} {s['max']:.3g}" for v, s in r["variables"].items() if not s["ok"])
            if "at_first" in r["variables"]["weight"]:
                af = r["variables"]["weight"]["at_first"]
                vs += f" (weight first on {af['clip']}: ours {af['ours']}, stock {af['stock']})"
            sv = r["scenario_values"]
            extra = f"; crawl {sv['crawl']['stock']}/{sv['crawl']['ours']}" if not sv["crawl"]["ok"] else ""
            extra += f"; net {sv['net']['stock']:.2f}/{sv['net']['ours']:.2f}" if not sv["net"]["ok"] else ""
            w(f"    {r['scenario']}: first {fd['variable'] if fd else '-'} at update {fd['update'] if fd else '-'}; outside: {vs}{extra}")
    w()
    stateful = [r for r in results if r["status"] == "stock_state"]
    w(f"stock state differs ({len(stateful)}): the stock's character was not fresh (a walk or run variable {STATE_DEFICIT} or more under 0.8 and 0.65 outside tree squares, PL-B7); not compared, "
      f"take the scenario again from a healed session")
    for r in sorted(stateful, key=lambda r: (r["family"], r["scenario"])):
        w(f"  {r['scenario']}: from update {r['first_deficit']}")
    w()
    left = [r for r in results if r["status"] in ("excluded", "missing_ours")]
    reasons = {}
    for r in left:
        reasons.setdefault(re.sub(r"\d+", "N", r["reason"] or ""), []).append(r["scenario"])
    w("left out (reason: count)")
    for reason, names in sorted(reasons.items(), key=lambda kv: -len(kv[1])):
        w(f"  {len(names):4}  {reason}: {', '.join(names[:5])}{' ...' if len(names) > 5 else ''}")
    for p in doc.get("pose_check", []):
        w(f"pose dumps (stock's own bone dumps, rebuilt from their tracks by twist_check.py): {p['folder']}: {p['summary']}")
    unlogged = {}
    for r in counted:
        for c, n in (r.get("unlogged_clips") or {}).items():
            unlogged[c] = unlogged.get(c, 0) + n
    if unlogged:
        w()
        w("stock clips at weight above 0.3 that our log never lists (log gap, not compared): " + ", ".join(f"{c} {n}" for c, n in sorted(unlogged.items(), key=lambda kv: -kv[1])[:12]))


def regressions(doc, baseline):
    """What moved against an accepted baseline, as lines of text. A line that starts with REGRESSION or `worse` fails the gate: a scenario that was a match and
    differs, a scenario whose severity got worse (small to visible or large, visible to large) even if it already differed, a differing one whose path error grew
    by more than 10 percent. `fixed`, `better` lines are improvements. The severity is compared only when the baseline records the same SEVERITY_RULES (an old
    baseline has no severity, or severities of other rules: then only match and differ are gated and the first line says so)."""
    old = {r["scenario"]: r for r in baseline["scenarios"] if r["status"] in ("match", "differ")}
    same_rules = (baseline.get("meta") or {}).get("severity_rules") == SEVERITY_RULES
    out = [] if same_rules else ["note: the baseline has no severity of the current rules (SEVERITY_RULES %d): only match and differ are gated; accept a run to record them" % SEVERITY_RULES]
    for r in doc["scenarios"]:
        o = old.get(r["scenario"])
        if not o or r["status"] not in ("match", "differ"):
            continue
        if o["status"] == "match" and r["status"] == "differ":
            out.append(f"REGRESSION {r['scenario']}: was a match, now differs ({r['first_divergence']}; {r.get('severity')}: {'; '.join(r.get('severity_reasons') or [])})")
        elif o["status"] == "differ" and r["status"] == "match":
            out.append(f"fixed {r['scenario']}")
        elif o["status"] == "differ" and r["status"] == "differ":
            was, now = o.get("severity"), r.get("severity")
            if same_rules and was in SEVERITY_ORDER and now in SEVERITY_ORDER and SEVERITY_ORDER[now] != SEVERITY_ORDER[was]:
                worse = SEVERITY_ORDER[now] > SEVERITY_ORDER[was]
                out.append(f"{'REGRESSION' if worse else 'better'} {r['scenario']}: severity {was} -> {now} ({'; '.join(r.get('severity_reasons') or []) or 'no reason left'})")
                continue
            a, b = o["worst"]["pos"], r["worst"]["pos"]
            if b > a * 1.1 + 0.01:
                out.append(f"worse {r['scenario']}: path error {a:.3f} -> {b:.3f}")
            elif b < a * 0.9 - 0.01:
                out.append(f"better {r['scenario']}: path error {a:.3f} -> {b:.3f}")
    return out


def print_detail(name, doc, ours_dir, golden, first, last):
    lines = script_lines_of(name, ours_dir)
    settle = lines[0]["settle"]
    runs = [p for p in stock_runs(golden, name) if logs.is_clean(p)]
    if not runs:
        raise SystemExit(f"{name}: no clean stock run")
    ref = read_run(runs[0], settle)[2]
    ours = read_run(ours_dir / f"{name}.jsonl", settle)[2]
    errs, _ = per_update_errors(ours, ref, False, None)
    byu = {v: dict(errs[v]) for v in VARIABLES}
    s, o = {r["su"]: r for r in ref}, {r["su"]: r for r in ours}
    print(f"{name}: stock {runs[0].parent.name}/{runs[0].name}; columns stock | ours; errors pos speed body twist weight cliptime root")
    print(f"{'u':>4} {'keys':>5} {'speed s/o':>13} {'body s/o':>15} {'flags s/o':>9} {'nodes (layer 0) s | o':<44} {'pos':>6} {'dv':>5} {'dbody':>7} {'dw':>5} {'dt':>5}")
    for u in range(first, last):
        if u not in s or u not in o:
            continue
        a, b = s[u], o[u]
        fl = lambda r: "".join("1" if f else "0" for f in r["flags"])
        nodes = lambda r: "+".join(sorted(r["layers"][0]["nodes"])) if r["layers"] else "-"
        print(f"{u:4} {a['keys']:>5} {a['speed']:6.2f}/{b['speed']:<6.2f} {a['body']:7.3f}/{b['body']:<7.3f} {fl(a)}/{fl(b)} {nodes(a):<20.20}| {nodes(b):<20.20}"
              f" {byu['pos'][u]:6.3f} {byu['speed'][u]:5.2f} {byu['body'][u]:7.4f} {byu['weight'][u]:5.2f} {byu['cliptime'][u]:5.2f}")


POSE_FOLDERS = ("pose-a/bones", "pose-b/bones", "twist-states")
POSE_EXTRA = (ROOT / ".local" / "oracle-hooks" / "out" / "sneak-a",)


def pose_check():
    """Runs twist_check.py over the bone dump folders of the goldens (pose-a, pose-b, twist-states, and the sneak dumps of the oracle hooks' output) and
    returns [{folder, status, last line}]. The dumps are the stock's own: the check rebuilds the pose from the tracks (the rules of animation-clips AC12, AC19b,
    AC20b, which ours is held to by the skeleton crate's golden_dumps test); ours has no bone dump of its own in the position log, so the pose-level
    comparison of ours is the `twist` and `body` variables and the node and weight variables at the picture updates of the `pose_*` and `sneakpose_*` scenarios."""
    out = []
    for folder in [GOLDEN_ROOT / f for f in POSE_FOLDERS] + list(POSE_EXTRA):
        if not folder.is_dir():
            continue
        done = subprocess.run([sys.executable, str(HERE / "twist_check.py"), str(folder)], cwd=ROOT, capture_output=True, text=True, timeout=900)
        lines = (done.stdout or done.stderr).strip().splitlines()
        out.append({"folder": str(folder.relative_to(ROOT)), "status": done.returncode, "summary": lines[-1] if lines else ""})
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--golden", action="append", default=[], type=Path, help="a golden folder (repeatable); default: every folder of .local/golden/player_motion")
    ap.add_argument("--ours", type=Path, help="compare an existing run of ours (folder of position logs) instead of playing the scenarios")
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT, help="where ours is played and the report written (default .local/matrix)")
    ap.add_argument("--scenarios", default="stock", help="'stock' (every scenario with a stock golden), or names and groups as in scripts.py")
    ap.add_argument("--jobs", type=int, default=3)
    ap.add_argument("--json", type=Path)
    ap.add_argument("--report", type=Path)
    ap.add_argument("--baseline", type=Path, help="the json of an accepted run: print what got worse and what was fixed; exit 1 on a regression, 3 when the file is missing")
    ap.add_argument("--accept", action="store_true", help="after the comparison write this run's json as the baseline (the file --baseline names, default OUT/baseline.json)")
    ap.add_argument("--play-only", action="store_true", help="only play ours into OUT/ours (the probe step of the runner harness)")
    ap.add_argument("--strict", action="store_true")
    ap.add_argument("--noise", action="store_true", help="only the stock's repeat noise and the tolerance table check")
    ap.add_argument("--no-pose-check", action="store_true", help="skip twist_check.py on the bone dump folders of the goldens")
    ap.add_argument("--detail")
    ap.add_argument("--range", default="0:60")
    ap.add_argument("--top", type=int, default=3)
    args = ap.parse_args()
    folders = golden_folders(args.golden)
    if not folders:
        print("no golden folder: capture the stock first (tools/oracle/player_motion_stock.py)", file=sys.stderr)
        return 3
    if args.noise:
        print_noise(folders)
        return 0
    available = stock_names(folders)
    if args.scenarios == "stock":
        names = sorted(n for n in available if script_lines_of(n, args.out / "ours") is not None)
    else:
        names = []
        for item in args.scenarios.split(","):
            names += [item] if item in EXTRA_SCRIPTS else sc.select(item)
        names = [n for n in dict.fromkeys(names) if n in available]
    if not names:
        print("no scenario has a stock golden", file=sys.stderr)
        return 3
    ours_dir = args.ours or args.out / "ours"
    if args.ours is None:
        if not CLIENT.exists():
            print(f"{CLIENT} is missing: build it (cd crates && cargo build --release -p pz-client)", file=sys.stderr)
            return 3
        variants = {n: golden_idle_variant(n, folders) for n in names}
        play_ours(names, {n: p for n, p in EXTRA_SCRIPTS.items() if p.exists()}, ours_dir, args.jobs, variants)
    if args.play_only:
        return 0
    if args.detail:
        first, last = (int(v) for v in args.range.split(":"))
        print_detail(args.detail, None, ours_dir, folders, first, last)
        return 0
    results = []
    for name in names:
        lines = script_lines_of(name, ours_dir)
        results.append(compare_scenario(name, lines, stock_runs(folders, name), ours_dir / f"{name}.jsonl", ours_dir))
    snap = args.out / "pz-client-snapshot"
    ours_binary = {}
    if snap.exists():
        import hashlib
        ours_binary = {"ours_binary": str(snap), "ours_binary_mtime": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(snap.stat().st_mtime)),
                       "ours_binary_sha256": hashlib.sha256(snap.read_bytes()).hexdigest()[:16]}
    doc = {"meta": {**binary_facts(), **ours_binary, "golden_folders": [str(f.relative_to(ROOT)) for f in folders], "ours": str(ours_dir),
                    "tolerance": {v: {"value": TOLERANCE[v], "unit": UNITS[v]} for v in TOLERANCE}, "sustain": SUSTAIN,
                    "severity_rules": SEVERITY_RULES, "severity_limits": {"place": [VISIBLE_PLACE, LARGE_PLACE], "crawl": [VISIBLE_CRAWL, LARGE_CRAWL], "speed": VISIBLE_SPEED,
                                                                         "body": [VISIBLE_BODY, LARGE_BODY], "pose_sustain": POSE_SUSTAIN, "pose_weight": POSE_WEIGHT_LIMIT,
                                                                         "pose_twist_deg": POSE_TWIST_LIMIT}},
           "scenarios": results, "families": family_table(results)}
    if not args.no_pose_check:
        doc["pose_check"] = pose_check()
    args.out.mkdir(parents=True, exist_ok=True)
    json_path = args.json or args.out / "matrix.json"
    json_path.write_text(json.dumps(doc, indent=1, default=lambda o: sorted(o) if isinstance(o, set) else str(o)))
    report_path = args.report or args.out / "matrix.txt"
    with open(report_path, "w") as f:
        print_report(doc, f, args.top)
    print_report(doc, sys.stdout, args.top)
    counted = [r for r in results if r["status"] in ("match", "differ")]
    differ = [r for r in counted if r["status"] == "differ"]
    status = 1 if (args.strict and differ) else 0
    baseline = args.baseline or (args.out / "baseline.json" if args.accept else None)
    note = ""
    if baseline is not None and baseline.exists() and not args.accept:
        print()
        changes = regressions(doc, json.loads(baseline.read_text()))
        for line in changes:
            print(line)
        bad = [l for l in changes if l.startswith(("REGRESSION", "worse"))]
        note = (f"; against the baseline {len(bad)} regressions, {sum(l.startswith('fixed') for l in changes)} fixed, "
                f"{sum(l.startswith(('better', 'fixed')) for l in changes)} improved")
        status = status or (1 if bad else 0)
    elif args.baseline is not None and not args.accept:
        print(f"no baseline {args.baseline}: run once with --accept after a run you trust", file=sys.stderr)
        status = 3
    if args.accept:
        baseline.write_text(json_path.read_text())
        note = f"; baseline written to {baseline}"
    print(f"result: {len(counted)} scenarios compared, {len(counted) - len(differ)} match, {len(differ)} differ{note}")
    return status


if __name__ == "__main__":
    sys.exit(main())
