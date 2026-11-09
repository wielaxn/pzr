#!/usr/bin/env python3
"""Checks the stock's pose pipeline after the track mix (the spine twist and the re-parenting of thighs, clavicles and props) against bone dumps.

    python3 tools/parity/player_motion/twist_check.py .local/golden/player_motion/pose-a/bones            # every dump of a folder
    python3 tools/parity/player_motion/twist_check.py DUMP.json --verbose                                    # one dump, per bone errors
    python3 tools/parity/player_motion/twist_check.py DIR --table                                            # the aim grid by key direction against the facing

A dump is what the java agent of `.local/oracle-hooks/` writes at a paused update (`docs/parity/oracle.md`, "Player motion"): per bone the stock's final local
and model matrices, per live track the track's own local matrix of every bone, its blend weight and bone weights, and the animation player's angles.
This script does the rest of the update from the tracks alone: (1) the bone mix of spec animation-clips AC12, (2) the twist of AC19b, (3) the re-parenting of AC20b,
and compares the model matrices with the stock's. It is the reference for the numbers of those rules and the check an implementation can be held to
(the same maths on our side must give the same matrices within `TOLERANCE`).

Matrices: the dump holds the 16 fields m00 m01 m02 m03 m10 ... in the order the game's class names them; the matrix they make is the transpose of the 4 by 4
they form (row vectors, translation in the bottom row, a bone's model matrix is its local matrix times its parent's model matrix).
Python 3.11+ and numpy.
"""
import argparse
import glob
import json
import math
import os
import sys

import numpy as np

TWIST_BONES = ["Bip01_Pelvis", "Bip01_Spine", "Bip01_Spine1", "Bip01_Neck", "Bip01_Head"]
SHOULDER_BONE = "Bip01_Spine1"
REPARENTED = [("Bip01_L_Thigh", "Bip01"), ("Bip01_R_Thigh", "Bip01"), ("Bip01_L_Clavicle", "Bip01_Spine1"),
              ("Bip01_R_Clavicle", "Bip01_Spine1"), ("Bip01_Prop1", "Bip01_R_Hand"), ("Bip01_Prop2", "Bip01_L_Hand")]
ROOT_BONES = {"Dummy01", "Bip01", "Translation_Data"}
TOLERANCE = 2e-3          # largest difference of a matrix element (the dumps are single-precision text)
NEGLIGIBLE_WEIGHT = 0.001
LINEAR_BLEND_BELOW = 0.1  # the quaternion blend is plain linear when 1 - |dot| is not above this


def matrix(flat):
    return np.array(flat, float).reshape(4, 4).T


def load(path):
    data = json.load(open(path))
    for bone in data["bones"]:
        bone["model_matrix"], bone["local_matrix"] = matrix(bone["model"]), matrix(bone["local"])
    for track in data.get("tracks", []):
        track["locals"] = [matrix(m) for m in track["loc"]]
    data["by_name"] = {b["name"]: b for b in data["bones"]}
    return data


def to_quaternion(r):
    """(x, y, z, w) of a rotation given the way the stock builds its matrices (inverse of `to_matrix`)."""
    trace = r[0, 0] + r[1, 1] + r[2, 2]
    if trace > 0:
        s = math.sqrt(trace + 1) * 2
        q = [(r[2, 1] - r[1, 2]) / s, (r[0, 2] - r[2, 0]) / s, (r[1, 0] - r[0, 1]) / s, s / 4]
    elif r[0, 0] > r[1, 1] and r[0, 0] > r[2, 2]:
        s = math.sqrt(1 + r[0, 0] - r[1, 1] - r[2, 2]) * 2
        q = [s / 4, (r[0, 1] + r[1, 0]) / s, (r[0, 2] + r[2, 0]) / s, (r[2, 1] - r[1, 2]) / s]
    elif r[1, 1] > r[2, 2]:
        s = math.sqrt(1 + r[1, 1] - r[0, 0] - r[2, 2]) * 2
        q = [(r[0, 1] + r[1, 0]) / s, s / 4, (r[1, 2] + r[2, 1]) / s, (r[0, 2] - r[2, 0]) / s]
    else:
        s = math.sqrt(1 + r[2, 2] - r[0, 0] - r[1, 1]) * 2
        q = [(r[0, 2] + r[2, 0]) / s, (r[1, 2] + r[2, 1]) / s, s / 4, (r[1, 0] - r[0, 1]) / s]
    q = np.array(q)
    return q / np.linalg.norm(q)


def to_matrix(q):
    x, y, z, w = np.asarray(q, float) / np.linalg.norm(q)
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
                     [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
                     [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]])


def blend(a, b, fraction):
    """The engine's quaternion blend: spherical, or plain linear weights when the two are close (|dot| above 0.9)."""
    dot = float(np.dot(a, b))
    weight_a, weight_b = 1.0 - fraction, fraction
    if 1.0 - abs(dot) > LINEAR_BLEND_BELOW:
        angle = math.acos(abs(dot))
        weight_a = math.sin(angle * (1 - fraction)) / math.sin(angle)
        weight_b = math.sin(angle * fraction) / math.sin(angle)
    return weight_a * a + (-weight_b if dot < 0 else weight_b) * b


def model_matrices(bones, locals_):
    models = [None] * len(bones)
    for bone in bones:
        i = bone["i"]
        models[i] = locals_[i] if bone["parent"] < 0 else locals_[i] @ models[bone["parent"]]
    return models


def model_of(bones, locals_, i):
    result, p = locals_[i], bones[i]["parent"]
    while p >= 0:
        result, p = result @ locals_[p], bones[p]["parent"]
    return result


def rotation_and_position(rotation, position):
    m = np.eye(4)
    m[:3, :3] = to_matrix(rotation)
    m[3, :3] = position
    return m


def mix_bones(data, skipped):
    """AC12: the live tracks, last entry first, with a unit budget, for every bone not in `skipped`. Returns (local matrices, bones left unmixed)."""
    bones = data["bones"]
    locals_ = [b["local_matrix"].copy() for b in bones]
    unmixed = []
    for bone in bones:
        if bone["name"] in skipped:
            continue
        i = bone["i"]
        budget, total, position, rotation = 1.0, 0.0, None, None
        for track in reversed(data["tracks"]):
            raw = track["weight"] * track["bw"][i]
            if track["bw"][i] <= NEGLIGIBLE_WEIGHT or raw <= NEGLIGIBLE_WEIGHT:
                continue
            weight = min(max(raw, 0.0), budget)
            budget = max(0.0, budget - raw)
            m = track["locals"][i]
            p, q = m[3, :3].copy(), to_quaternion(m[:3, :3])
            if position is None:
                position, rotation, total = p * weight, q, weight
            else:
                fraction = weight / (weight + total)
                total += weight
                position = position + p * weight
                rotation = blend(rotation, q, fraction)
            if budget <= NEGLIGIBLE_WEIGHT:
                break
        if position is None or budget > NEGLIGIBLE_WEIGHT:
            unmixed.append(bone["name"])         # a share is left to the previous update's pose, which a dump does not hold
            continue
        locals_[i] = rotation_and_position(rotation, position)
    return locals_, unmixed


def heading(model):
    """Heading of a bone: the angle of the horizontal part of its reference axis (local -Z) in model space, atan2(x, z)."""
    v = np.array([0, 0, -1.0]) @ model[:3, :3]
    return math.atan2(v[0], v[2])


def turn_about_vertical(delta):
    """The rotation (row-vector form) that adds `delta` to the heading of every horizontal vector."""
    c, s = math.cos(delta), math.sin(delta)
    return np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]])


def wrap(angle):
    return (angle + math.pi) % (2 * math.pi) - math.pi


def apply_twist(data, locals_, aiming, weight, twist_angle):
    """AC19b. Returns the full turn asked of the upper body (radians)."""
    bones, by_name = data["bones"], data["by_name"]
    chain = [by_name[n]["i"] for n in TWIST_BONES]
    head = chain[-1]
    full_turn = wrap(twist_angle - heading(model_matrices(bones, locals_)[head]))
    share = weight / (len(chain) - 1)
    half = np.array([0, math.sin(full_turn / 2), 0, math.cos(full_turn / 2)])
    step = blend(np.array([0, 0, 0, 1.0]), half, share)
    step_turn = 2 * math.atan2(step[1], step[3])
    for i in chain[:-1] + [by_name[SHOULDER_BONE]["i"] if aiming else head]:
        models = model_matrices(bones, locals_)
        turned = models[i].copy()
        position = turned[3, :3].copy()
        turned[3, :3] = 0
        adjust = np.eye(4)
        adjust[:3, :3] = turn_about_vertical(step_turn)
        turned = turned @ adjust
        turned[3, :3] = position
        locals_[i] = turned @ np.linalg.inv(models[bones[i]["parent"]])
    return full_turn


def reparent(data, locals_):
    """AC20b, in the order of REPARENTED; each bone is moved onto its new parent's current transform. False when a bone has weight left over."""
    bones, by_name = data["bones"], data["by_name"]
    for name, new_parent in REPARENTED:
        a, b = by_name[name]["i"], by_name[new_parent]["i"]
        old_parent = bones[a]["parent"]
        models = model_matrices(bones, locals_)
        budget, total, position, rotation = 1.0, 0.0, None, None
        for track in reversed(data["tracks"]):
            raw = track["weight"] * track["bw"][a]
            if track["bw"][a] <= NEGLIGIBLE_WEIGHT or raw <= NEGLIGIBLE_WEIGHT:
                continue
            weight = min(max(raw, 0.0), budget)
            budget = max(0.0, budget - raw)
            own = track["locals"][a]
            placed = (own @ model_of(bones, track["locals"], old_parent) @ np.linalg.inv(model_of(bones, track["locals"], b))
                      @ models[b] @ np.linalg.inv(models[old_parent]))
            p, q = placed[3, :3].copy(), to_quaternion(placed[:3, :3])
            if position is None:
                position, rotation, total = p * weight, q, weight
            else:
                fraction = weight / (weight + total)
                total += weight
                position = position + p * weight
                rotation = blend(rotation, q, fraction)
            if budget <= NEGLIGIBLE_WEIGHT:
                break
        if position is None or budget > NEGLIGIBLE_WEIGHT:
            return False
        locals_[a] = rotation_and_position(rotation, position)
    return True


def root_rotation_error(data):
    """How far the root bone's rotation is from the plain mix of the tracks' own rotations: nothing is taken out of it for tracks without deferred rotation
    (AC20a). Large for a turn clip, whose heading is replaced (AC20)."""
    locals_, unmixed = mix_bones(data, {n for n, _ in REPARENTED} | {"Dummy01", "Translation_Data"})
    root = data["by_name"]["Bip01"]["i"]
    if "Bip01" in unmixed:
        return None
    return float(np.abs(locals_[root][:3, :3] - data["bones"][root]["local_matrix"][:3, :3]).max())


def check(path):
    """Rebuilds the final pose of a dump from its tracks and compares. Returns a dict of the numbers."""
    data = load(path)
    player = data["player"]
    skipped = {name for name, _ in REPARENTED} | ROOT_BONES
    locals_, unmixed = mix_bones(data, skipped)
    before = model_matrices(data["bones"], locals_)
    full_turn = 0.0
    if player["characterAllowsTwist"]:
        full_turn = apply_twist(data, locals_, player["aiming"], player["shoulderTwistWeight"], player["shoulderTwistAngle"])
    complete = reparent(data, locals_)
    after = model_matrices(data["bones"], locals_)
    errors = {b["name"]: float(np.abs(after[b["i"]] - b["model_matrix"]).max()) for b in data["bones"]}
    return {"data": data, "unmixed": unmixed, "complete": complete, "full_turn": full_turn, "errors": errors, "before": before, "after": after,
            "root_error": root_rotation_error(data)}


SCREEN_ORDER = ["n", "ne", "e", "se", "s", "sw", "w", "nw"]


def bone_heading(models, data, name):
    return math.degrees(heading(models[data["by_name"][name]["i"]]))


def line_heading(models, data, a, b):
    v = models[data["by_name"][b]["i"]][3, :3] - models[data["by_name"][a]["i"]][3, :3]
    return math.degrees(math.atan2(v[0], v[2]))


def key_angle_from_facing(path):
    """From a `pose_aim_<pointer>_<keys>_90.json` name: the move key's angle from the pointer in steps of 45 degrees round the screen clock (0 toward it,
    2 to the right of the facing, 4 backward, 6 to the left), or 'none' for no key. None for any other name."""
    parts = os.path.basename(path).removeprefix("pose_aim_").removesuffix("_90.json").split("_")
    if len(parts) != 2 or parts[0] not in SCREEN_ORDER or path.split(os.sep)[-1].startswith("pose_aimnt_"):
        return None
    return "none" if parts[1] == "none" else (SCREEN_ORDER.index(parts[1]) - SCREEN_ORDER.index(parts[0])) % 8


def print_aim_table(files):
    """The table of animation-clips AC19c: for each key case the headings before (the mix) and after the twist, over every pointer direction."""
    cases = {}
    for path in files:
        case = key_angle_from_facing(path)
        result = check(path) if case is not None else None
        if result is None or result["unmixed"] or not result["complete"]:
            continue
        data, before, after = result["data"], result["before"], result["after"]
        cases.setdefault(case, []).append({
            "clips": " + ".join(f"{t['name']} {t['weight']:.2f}" for t in data["tracks"] if t["layer"] == 0 and t["weight"] > 0.01),
            "turn": math.degrees(result["full_turn"]),
            **{name: (bone_heading(before, data, bone), bone_heading(after, data, bone))
               for name, bone in (("pelvis", "Bip01_Pelvis"), ("shoulders", "Bip01_Spine1"), ("head", "Bip01_Head"))},
            "shoulder_line": (line_heading(before, data, "Bip01_L_UpperArm", "Bip01_R_UpperArm"), line_heading(after, data, "Bip01_L_UpperArm", "Bip01_R_UpperArm")),
            "hip_line": (line_heading(before, data, "Bip01_L_Thigh", "Bip01_R_Thigh"), line_heading(after, data, "Bip01_L_Thigh", "Bip01_R_Thigh"))})
    def span(values):
        return f"{min(values):6.1f} to {max(values):6.1f}"
    for case in [0, 1, 2, 3, 4, 5, 6, 7, "none"]:
        rows = cases.get(case, [])
        if not rows:
            continue
        print(f"key {case}: {len(rows)} pointer directions; layer 0: {rows[0]['clips']}")
        print(f"    full turn {span([r['turn'] for r in rows])}")
        for name in ("shoulders", "head", "pelvis", "shoulder_line", "hip_line"):
            print(f"    {name:14s} mix {span([r[name][0] for r in rows])}   after the twist {span([r[name][1] for r in rows])}")


def dump_files(target):
    if os.path.isdir(target):
        return [f for f in sorted(glob.glob(os.path.join(target, "*.json"))) if not f.endswith("_bg.json")]
    return [target]


def report_line(path, result):
    player = result["data"]["player"]
    worst = max(result["errors"], key=result["errors"].get)
    return (f"{os.path.basename(path):34s} aiming={int(player['aiming'])} twist_on={int(player['characterAllowsTwist'])} weight={player['shoulderTwistWeight']:.2f} "
            f"twist_angle={math.degrees(player['shoulderTwistAngle']):7.2f} full_turn={math.degrees(result['full_turn']):7.2f} "
            f"worst={result['errors'][worst]:.4f} ({worst}) root_rotation_error={result['root_error']} unmixed={len(result['unmixed'])}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("target", help="a dump or a folder of dumps")
    parser.add_argument("--verbose", action="store_true", help="every bone above the tolerance")
    parser.add_argument("--table", action="store_true", help="the aim grid: key direction against the facing")
    args = parser.parse_args()
    if args.table:
        print_aim_table(dump_files(args.target))
        return 0
    checked = passed = skipped = 0
    worst_all = 0.0
    for path in dump_files(args.target):
        if "nt_" in os.path.basename(path) or "aimnt" in os.path.basename(path) or "turnnt" in os.path.basename(path):
            continue            # twist-off dumps are not rebuilt by this check
        result = check(path)
        if result["unmixed"] or not result["complete"]:
            skipped += 1        # bones with weight left to the previous pose cannot be rebuilt from one dump
            if not args.table:
                print("skipped", report_line(path, result))
            continue
        checked += 1
        worst = max(result["errors"].values())
        worst_all = max(worst_all, worst)
        passed += worst <= TOLERANCE
        if not args.table:
            print(report_line(path, result))
            if args.verbose:
                for name, e in result["errors"].items():
                    if e > TOLERANCE:
                        print("    ", name, round(e, 4))
    print(f"{checked} dumps rebuilt, {passed} within {TOLERANCE}, worst error {worst_all:.5f}; {skipped} skipped (weight left to the previous pose)")
    return 0 if checked and passed == checked else 1


if __name__ == "__main__":
    sys.exit(main())
