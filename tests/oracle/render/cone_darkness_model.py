#!/usr/bin/env python3
"""Model of the cone's darkness term (spec/render/vision.md V16b to V16g) against the recorded readings of the lighting runs.

    python3 tests/oracle/render/cone_darkness_model.py [RUN ...] [--slack DEGREES] [-v]

The model keeps one number per game session, the smoothed darkness (rule V16c). Per phase it takes the brightness of the player's square from the
bytes of the listing (rule V16b: weights 0.299, 0.587, 0.114 on red, green and blue), moves the smoothed value by a tenth of its distance to the target
until it is within a tenth of it (V16c), caps it outdoors with the night share (V16d) and turns the result into the number the oracle prints. The readings
come from `cone_darkness.rows` (the comparison code is not repeated here). The constants are the ones of the rules; none is fitted to these readings:
the resting value of the smoothed darkness in bright light is what remains after it falls from full darkness (V16c), and the oracle's own cosine offset
(`COS_OFFSET` of cone_darkness.py) is only used to turn a model cone value into the reading that script prints.
"""
import argparse
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cone_darkness as cd  # noqa: E402

LUMA_WEIGHTS = (0.299, 0.587, 0.114)      # V16b
STEP_FRACTION = 0.1                       # V16c: share of the distance moved per update
DEAD_BAND = 0.1                           # V16c: no move when closer than this
SPAN = cd.DARKNESS_SPAN                   # 126 degrees at full darkness
START_VALUE = cd.START_VALUE              # 144 degrees
TRAIT_SPAN = 36.0                         # V16 (Eagle Eyed, Night Vision)
CONE_FLOOR, CONE_CEILING = 18.0, 180.0
OFFSET_DEGREES = (cd.COS_OFFSET - 1.0) / cd.COS_SLOPE   # the oracle's cosine offset as degrees of cone value (12.38)

MAX_BRACKET_WIDTH = 5.0                   # degrees: a wider bracket (a scene with few could-see squares) says nothing about the cone

RUNS = ["lt-r5", "lt-r6", "lt-r8", "lt-r14", "lt-r17", "lt-e9", "lt-e11", "lt-e12", "lt-e16", "lt-r20", "lt-r21"]


def resting_after_full_darkness():
    """Where the smoothed darkness stops when it falls from 1 towards 0 (V16c): the first value below the dead band."""
    value = 1.0
    while value >= DEAD_BAND:
        value -= (value - 0.0) * STEP_FRACTION
    return value


def square_darkness_target(ground_bytes):
    """One minus the brightness of a square (V16b), the brightness being the weighted sum of its three light bytes."""
    r, g, b = (c / 255.0 for c in ground_bytes)
    luma = LUMA_WEIGHTS[0] * r + LUMA_WEIGHTS[1] * g + LUMA_WEIGHTS[2] * b
    return 1.0 - luma


def settle(smoothed, target):
    """Update until the dead band stops the movement (the game updates several times a frame; a phase is long enough to finish)."""
    for _ in range(10000):
        if abs(target - smoothed) < DEAD_BAND:
            return smoothed
        smoothed += (target - smoothed) * STEP_FRACTION
    raise RuntimeError("no settling")


def trait_of(scene):
    if "_vc_ee" in scene or "_tn_ee" in scene:
        return "eagle"
    if "_vc_nv" in scene or "_tn_nv" in scene or scene.startswith("r_lt_vn_nv"):
        return "night"
    return None


NIGHT_VISION_GAIN = "one_minus_daylight"      # V16d reading of the source; the other candidate is "night_strength" (V16, V26). Decided by the trait grid of run lt-r21 (lighting.md Li23)


def cone_value(darkness, daylight, trait, night=0.0):
    """The cone value of V16 with only the darkness term and a trait (no tiredness, drink, panic or worn items in these scenes)."""
    cone = max(CONE_FLOOR, min(CONE_CEILING, START_VALUE - SPAN * darkness))
    if trait == "eagle":
        cone += TRAIT_SPAN * daylight
    elif trait == "night":
        cone += TRAIT_SPAN * ((1.0 - daylight) if NIGHT_VISION_GAIN == "one_minus_daylight" else night)
    return cone


def reading_for(darkness, daylight, trait, night=0.0):
    """The darkness-term reading the oracle prints (cone_darkness.py) for a model cone value."""
    printed_value = cone_value(darkness, daylight, trait, night) + OFFSET_DEGREES
    return (START_VALUE - printed_value) / SPAN


def half_angle_for(darkness, daylight, trait, night=0.0):
    """The half angle the oracle would find for the model's cone value (its own cosine law, so the comparison is made in the oracle's units)."""
    printed_value = cone_value(darkness, daylight, trait, night) + OFFSET_DEGREES
    return math.degrees(math.acos(max(-1.0, min(1.0, cd.COS_OFFSET - printed_value * cd.COS_SLOPE))))


UNMODELLED_SCENES = ("r_lt_fp", "r_lt_gen", "r_lt_machine", "r_lt_nw")


def group_of(name, history_known):
    """For the report: the phases that follow a scene held in the bright base light (the game's history is known), by kind of scene."""
    if name.startswith(UNMODELLED_SCENES):
        return "scenes with placed objects, a room or natural weather (front square, room and clock not modelled)"
    if not history_known:
        return "history before the first bright scene (not recorded)"
    if trait_of(name):
        return "trait scenes (Eagle Eyed, Night Vision)"
    if "_cc" in name:
        return "coloured light"
    return "white light, no trait"


GROUND_BASE, GROUND_PER_AMBIENT = 0.3, 1.7      # lighting.md Li10: the ground light of an open square for night strength 0 (white colour)


def base_target(scene):
    """Every scene is held in its base climate for hundreds of frames before the first phase, so the smoothed darkness has settled on the base light
    of the scene file. The target of that light (white colour only) comes from the ground law of lighting.md Li10; None for a coloured base."""
    base = scene.get("climate", {})
    colours = scene.get("climate_colours", {}).get("COLOR_GLOBAL_LIGHT", {}).get("ext", [1, 1, 1])
    if any(c != 1 for c in colours) or base.get("FLOAT_NIGHT_STRENGTH", 0.0) != 0.0:
        return None
    return 1.0 - min(1.0, GROUND_BASE + GROUND_PER_AMBIENT * base.get("FLOAT_AMBIENT", 0.0))


FACING_STEP = {"N": (0, -1), "E": (1, 0), "S": (0, 1), "W": (-1, 0)}
ROOM_FLAG = 32


def sampled_squares(sidecar):
    """The two squares the darkness term looks at (V16b), from the listing of the phase: the player's square and the square next to it in the facing direction, as
    (bytes, in a room) for the player's square and bytes for the square in front (None when the listing has no reading for it, which the rule counts as black)."""
    vis = sidecar["visibility"]
    px, py = int(vis["characters"][0][1]), int(vis["characters"][0][2])
    facing = vis.get("player_dir") or sidecar["scene"].get("facing") or "S"
    dx, dy = FACING_STEP[facing]
    squares = {(q[0], q[1]): q for q in vis["squares"] if q[2] == int(vis["characters"][0][3])}

    def bytes_of(q):
        return tuple(round(c * 255) for c in q[4:7]) if q is not None and q[4] >= 0 else None
    own = squares.get((px, py))
    return bytes_of(own), bool(own[3] & ROOM_FLAG) if own else False, bytes_of(squares.get((px + dx, py + dy)))


def brightness(bytes_):
    """V16b: the weighted sum of the three light fractions; no stored light counts as black."""
    if bytes_ is None:
        return 0.0
    return sum(w * c / 255.0 for w, c in zip(LUMA_WEIGHTS, bytes_))


USE_FRONT_SQUARE = True       # V16b: the larger brightness of the player's square and the square in front
USE_ROOM = True               # V16d: indoors the term is S itself, with no daylight cap


def run_model(run_id):
    smoothed = resting_after_full_darkness()
    out = []
    sidecars = cd.Run(run_id).sidecars
    scene = None
    history_known = False
    for r in sorted(cd.rows(run_id), key=lambda row: sidecars[row["name"]]["visibility"]["ms"]):     # the order the phases were played
        if r["ground"] is None:
            continue
        if r["name"].split("__")[0] != scene:
            scene = r["name"].split("__")[0]
            base = base_target(sidecars[r["name"]]["scene"])
            if base is not None:
                smoothed = settle(smoothed, base)
                history_known = True
        own, in_room, front = sampled_squares(sidecars[r["name"]])
        light = max(brightness(own), brightness(front)) if USE_FRONT_SQUARE else brightness(own)
        smoothed = settle(smoothed, 1.0 - light)
        used = smoothed if (in_room and USE_ROOM) else min(1.0 - r["daylight"], smoothed)
        r["group"] = group_of(r["name"], history_known)
        r["model_half"] = half_angle_for(used, r["daylight"], trait_of(r["name"]), r["night"])
        out.append((r, reading_for(used, r["daylight"], trait_of(r["name"]), r["night"])))
    return out


def informative(row):
    lo, hi = row["bracket"]
    return hi - lo <= MAX_BRACKET_WIDTH


def inside_bracket(row, slack):
    lo, hi = row["bracket"]
    return lo - slack <= row["model_half"] <= hi + slack


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="*", default=RUNS)
    ap.add_argument("--slack", type=float, default=0.0, help="degrees of half angle allowed outside the bracket")
    ap.add_argument("-v", action="store_true", help="print every phase")
    args = ap.parse_args()
    total = agree = uninformative = 0
    by_group = {}
    print(f"resting value of the smoothed darkness after a fall from full darkness: {resting_after_full_darkness():.4f}")
    for run_id in args.runs:
        try:
            pairs = run_model(run_id)
        except Exception as exc:  # a run that is not on this disk
            print(f"{run_id}: not read ({exc.__class__.__name__}: {exc})")
            continue
        ok = count = 0
        for r, predicted in pairs:
            if not informative(r):
                uninformative += 1
                continue
            good = inside_bracket(r, args.slack)
            ok += good
            count += 1
            tally = by_group.setdefault(r["group"], [0, 0])
            tally[0] += good
            tally[1] += 1
            if args.v or not good:
                lo, hi = r["bracket"]
                print(f"  {'ok ' if good else 'OFF'} {r['name']:<40} ground {'/'.join(map(str, r['ground'])):<11} d {r['daylight']:.2f} "
                      f"read {r['term']:+.3f} model {predicted:+.3f}  bracket {lo:.2f} to {hi:.2f} model half {r['model_half']:.2f}")
        print(f"{run_id}: {ok} of {count} model half angles inside the bracket (slack {args.slack} degrees)")
        total += count
        agree += ok
    print(f"all: {agree} of {total}; {uninformative} phases left out (bracket wider than {MAX_BRACKET_WIDTH} degrees)")
    for group, (good, count) in sorted(by_group.items()):
        print(f"  {group}: {good} of {count}")


if __name__ == "__main__":
    main()
