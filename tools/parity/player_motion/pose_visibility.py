#!/usr/bin/env python3
"""How far does the hand move for a given spine twist or clip weight difference? The source of the pose-visibility limits of matrix.py (`severity()`).

    python3 tools/parity/player_motion/pose_visibility.py                 # every dump of pose-a, pose-b, twist-states: the numbers and the limits they give
    python3 tools/parity/player_motion/pose_visibility.py --json FILE     # the same as json

Input: the stock's own bone dumps (`.local/golden/player_motion/pose-a/bones`, `pose-b/bones`, `twist-states`: per bone the final model matrices, per live
track every bone's local matrix of the clip alone, `twist_check.py` rebuilds every dump from its tracks within 0.001). The pose maths is twist_check.py's
(AC12 mix, AC19b twist), so no rule is assumed here, only what the stock's pose pipeline does.

Two measurements, in the model's own units, then in centimetres under ONE stated assumption: the standing character is CHARACTER_HEIGHT_M (1.8 m) tall (the
head bone of the dumps is HEAD_HEIGHT_SHARE of the height; the model has no unit of its own that a public doc gives).

 (1) TWIST. Per dump with an aiming player: rebuild the pose with the stock's shoulder twist angle and again with it turned by delta degrees (the
     difference of two `targetTwist` values is that delta), and measure how far the hand and the elbow bones move (the largest over both arms). The twist
     turns the spine chain about the vertical; the hand is about 0.5 m from that axis, so the arc is about 0.5 m x delta.
 (2) WEIGHT. A node weight difference w between two clips A and B puts the blended bones off by w times the distance between A's and B's poses; the distance
     of the hands is measured between every pair of clips that appear in the dumps (all samples of A against all samples of B, a clip's own cycle included, so
     the 25th percentile is the safe value: the two sides' clips are not at the same phase). The limit is the weight at which the hand moves HAND_VISIBLE_CM.

The visible limit of the hand's motion, HAND_VISIBLE_CM = 5 cm (the owner's brief; about 3 percent of the height, about 3 degrees of the arm at the shoulder):
below it the pose difference is under what the eye tells apart from the sway of the animation itself (the stock's own repeats put a clip a few
hundredths of a second apart: the hand of a walk cycle moves 40 to 60 cm in a step).
"""
import argparse
import glob
import itertools
import json
import math
import statistics
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import twist_check as tc  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "player_motion"
DUMP_GLOBS = ("pose-a/bones/*.json", "pose-b/bones/*.json", "twist-states/*.json")
CHARACTER_HEIGHT_M = 1.8      # assumption: the one stated, a standing character
HEAD_HEIGHT_SHARE = 0.93      # assumption: the head bone's height over the feet, as a share of the character's height
HAND_VISIBLE_CM = 5.0
ARM_BONES = ("Bip01_L_Hand", "Bip01_R_Hand", "Bip01_L_Forearm", "Bip01_R_Forearm")
HANDS = ("Bip01_L_Hand", "Bip01_R_Hand")
TWIST_STEPS = (1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 10.0)
MIN_SAMPLES = 8


def model_height(data, models):
    by = data["by_name"]
    return float(models[by["Bip01_Head"]["i"]][3, 1] - min(models[by[n]["i"]][3, 1] for n in ("Bip01_L_Foot", "Bip01_R_Foot")))


def pose_after(data, twist_angle):
    skipped = {n for n, _ in tc.REPARENTED} | tc.ROOT_BONES
    locals_, _ = tc.mix_bones(data, skipped)
    tc.apply_twist(data, locals_, data["player"]["aiming"], data["player"]["shoulderTwistWeight"], twist_angle)
    tc.reparent(data, locals_)
    return tc.model_matrices(data["bones"], locals_)


def twist_rows(paths):
    """[{delta, hand_units_per_degree}] over the aiming dumps: the largest arm bone move for each delta, in model units."""
    rows, heights = [], []
    for path in paths:
        data = tc.load(path)
        player = data["player"]
        if not (player["characterAllowsTwist"] and player["aiming"]):
            continue
        try:
            base = pose_after(data, player["shoulderTwistAngle"])
        except Exception:  # noqa: BLE001  (a dump with a bone the mix cannot rebuild)
            continue
        heights.append(model_height(data, base))
        for delta in TWIST_STEPS:
            moved = pose_after(data, player["shoulderTwistAngle"] + math.radians(delta))
            move = max(float(np.linalg.norm(moved[data["by_name"][b]["i"]][3, :3] - base[data["by_name"][b]["i"]][3, :3])) for b in ARM_BONES)
            rows.append({"delta": delta, "units": move, "dump": Path(path).name})
    return rows, heights


def clip_hands(path):
    """{clip: [hand positions (both hands, relative to the pelvis), ...]} for every track of a dump, the clip alone."""
    data = tc.load(path)
    out = {}
    pelvis = data["by_name"]["Bip01_Pelvis"]["i"]
    for track in data.get("tracks", []):
        models = tc.model_matrices(data["bones"], track["locals"])
        origin = models[pelvis][3, :3]
        pose = [models[data["by_name"][h]["i"]][3, :3] - origin for h in HANDS]
        out.setdefault(track["name"], []).append(pose)
    return out


def clip_pair_distances(paths):
    samples = {}
    for path in paths:
        for clip, poses in clip_hands(path).items():
            samples.setdefault(clip, []).extend(poses)
    names = sorted(c for c, s in samples.items() if len(s) >= MIN_SAMPLES)
    out = {}
    for a, b in itertools.combinations(names, 2):
        d = [max(float(np.linalg.norm(pa[k] - pb[k])) for k in range(2)) for pa in samples[a] for pb in samples[b]]
        out[(a, b)] = {"p25": float(np.percentile(d, 25)), "median": float(np.median(d)), "n": len(d)}
    return out, samples


def measure():
    paths = sorted(p for g in DUMP_GLOBS for p in glob.glob(str(GOLDEN / g)))
    rows, heights = twist_rows(paths)
    scale = CHARACTER_HEIGHT_M * 100.0 * HEAD_HEIGHT_SHARE / statistics.median(heights)         # centimetres per model unit
    twist = {}
    for delta in TWIST_STEPS:
        v = [r["units"] * scale for r in rows if r["delta"] == delta]
        twist[delta] = {"median_cm": statistics.median(v), "min_cm": min(v), "max_cm": max(v), "dumps": len(v)}
    pairs, samples = clip_pair_distances(paths)
    p25 = sorted(v["p25"] * scale for v in pairs.values())
    med = sorted(v["median"] * scale for v in pairs.values())
    return {"dumps": len(paths), "cm_per_unit": scale, "model_height_units": statistics.median(heights), "twist": twist,
            "clips": {c: len(s) for c, s in samples.items() if len(s) >= MIN_SAMPLES},
            "pairs": {f"{a} | {b}": {"p25_cm": v["p25"] * scale, "median_cm": v["median"] * scale} for (a, b), v in pairs.items()},
            "pair_p25_cm": {"min": p25[0], "q1": p25[len(p25) // 4], "median": p25[len(p25) // 2]},
            "pair_median_cm": {"min": med[0], "q1": med[len(med) // 4], "median": med[len(med) // 2]}}


def limits(m):
    """The two limits the matrix uses: the twist in degrees and the weight."""
    per_degree = statistics.median(v["median_cm"] / d for d, v in m["twist"].items())
    twist_limit = HAND_VISIBLE_CM / per_degree
    weight_limit = HAND_VISIBLE_CM / m["pair_median_cm"]["q1"]
    return {"cm_per_degree_of_twist": per_degree, "twist_limit_deg": twist_limit, "weight_limit": weight_limit}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()
    m = measure()
    lim = limits(m)
    print(f"{m['dumps']} dumps; model height {m['model_height_units']:.3f} units = {CHARACTER_HEIGHT_M * HEAD_HEIGHT_SHARE:.2f} m (assumed): {m['cm_per_unit']:.1f} cm per unit")
    print("TWIST: the largest move of a hand or forearm bone for a spine twist turned by delta degrees (cm over the aiming dumps)")
    for d, v in m["twist"].items():
        print(f"  {d:4.0f} deg: median {v['median_cm']:6.2f}  min {v['min_cm']:6.2f}  max {v['max_cm']:6.2f}  ({v['dumps']} dumps)  = {v['median_cm'] / d:.2f} cm per degree")
    print(f"WEIGHT: distance of the hands between two clips, over every pair of the {len(m['clips'])} clips with {MIN_SAMPLES}+ samples ({len(m['pairs'])} pairs): "
          f"25th percentile min {m['pair_p25_cm']['min']:.1f}, quartile {m['pair_p25_cm']['q1']:.1f}, median {m['pair_p25_cm']['median']:.1f} cm; "
          f"median distance: min {m['pair_median_cm']['min']:.1f}, quartile {m['pair_median_cm']['q1']:.1f}, median {m['pair_median_cm']['median']:.1f} cm")
    closest = sorted(m["pairs"].items(), key=lambda kv: kv[1]["median_cm"])[:6]
    print("  closest pairs (median hand distance cm): " + "; ".join(f"{k} {v['median_cm']:.1f}" for k, v in closest))
    print(f"LIMITS at {HAND_VISIBLE_CM:.0f} cm of hand motion: twist {lim['twist_limit_deg']:.1f} degrees ({lim['cm_per_degree_of_twist']:.2f} cm per degree); "
          f"node weight difference {lim['weight_limit']:.2f} (5 cm over the lower quartile of the clip pairs' median hand distance)")
    if args.json:
        args.json.write_text(json.dumps({**m, "limits": lim}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
