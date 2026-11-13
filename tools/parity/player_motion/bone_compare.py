#!/usr/bin/env python3
"""Compares the bones of two runs update by update: the largest differences of the bone matrices (spine, arms, hands), the clip weights and the twist angles,
and a stick figure of the spine and arm chains of both laid over each other.

    python3 tools/parity/player_motion/bone_compare.py OURS STOCK [--updates 487-497,913] [--top 4] [--svg OUT.svg]
    python3 tools/parity/player_motion/bone_compare.py BONE_LOG_DIR --updates 1200-1210 --svg arms.svg      # one run: the figure of ours alone

OURS and STOCK are each a folder of dumps (`<scenario>_<update>.json`: the stock agent's files under `.local/oracle-hooks/out/` such as `owner-flip`,
`owner-release`, `owner-taps`, `armleft-a`, or ours from `pzr script FILE --bone-dump DIR`, `bone_dump_ours.py`) or a bone log (`bones.jsonl` of `pzr --bone-log DIR`,
or the folder that holds it). Updates are paired by the file's stem (scenario and script update); when no stem is common the folders are paired by the update
number alone (`--by-number`: a folder per scenario). A bone log's line `n` is the same update as row `n` of the position log; `--settle S` turns it into a
script update (`n - 1 - S`) so that it pairs with a stock dump.

Bones are paired by name: ours has bones the stock's dumps leave out (the `...Nub` tips, `Body`), which are not compared, and `Translation_Data` hangs under another
bone in the two skeletons (it is no drawn bone), so the root bones are left out of the maximum. A difference is the largest absolute difference of an element of the 4 by 4
model matrix (translation in metres, rotation as the matrix elements; 0.002 is the stock's own rebuild accuracy). Per update the table prints the bones with the
largest differences within the compared group (`--group arms|spine|all`), the clip weights of both sides (clip, layer, weight; only those above 0.01) and the twist angles
in degrees. `--first-above X` prints the first update whose group maximum is above X; the exit status is 1 when any update is above `--tolerance`.

`--svg OUT.svg` draws, for the updates named by `--updates` (default: the first three above the tolerance, else the first three), the chains pelvis to head and
clavicle to hand of both sides in three views (front, side, from above); ours blue, the stock's orange. `--png` also makes OUT.png with `rsvg-convert` when it is installed.
Python 3.9+ and numpy."""
import argparse
import glob
import json
import math
import os
import re
import subprocess
import sys

import numpy as np

SPINE_BONES = ["Bip01_Pelvis", "Bip01_Spine", "Bip01_Spine1", "Bip01_Neck", "Bip01_Head"]
ARM_BONES = [f"Bip01_{s}_{b}" for s in "LR" for b in ("Clavicle", "UpperArm", "Forearm", "Hand", "Finger0", "Finger1")]
GROUPS = {"spine": SPINE_BONES, "arms": ARM_BONES, "all": None}
ROOT_BONES = {"Dummy01", "Bip01", "Translation_Data"}
CHAINS = {"spine": SPINE_BONES,
          "left arm": ["Bip01_Spine1", "Bip01_L_Clavicle", "Bip01_L_UpperArm", "Bip01_L_Forearm", "Bip01_L_Hand", "Bip01_L_Finger0"],
          "right arm": ["Bip01_Spine1", "Bip01_R_Clavicle", "Bip01_R_UpperArm", "Bip01_R_Forearm", "Bip01_R_Hand", "Bip01_R_Finger0"]}
WEIGHT_SHOWN = 0.01
OURS_COLOUR, STOCK_COLOUR = "#1f77b4", "#d95f02"
DEFAULT_TOLERANCE = 0.002


def matrix(numbers):
    return np.array(numbers, float).reshape(4, 4)


def record_of(data, bone_list=None):
    """A dump or a log line as {bones: {name: (local, model)}, tracks: [(clip, layer, weight)], player: {...}}."""
    bones = {}
    if "bones" in data and data["bones"] and isinstance(data["bones"][0], dict) and "model" in data["bones"][0]:
        for bone in data["bones"]:
            bones[bone["name"]] = (matrix(bone["local"]), matrix(bone["model"]))
    else:
        for name, local, model in zip(bone_list, data["local"], data["model"]):
            bones[name] = (matrix(local), matrix(model))
    tracks = [(t["name"], t.get("layer", 0), float(t["weight"])) for t in data.get("tracks", [])]
    return {"bones": bones, "tracks": tracks, "player": data.get("player", {}), "update": data.get("update", data.get("n"))}


def load_log(path, settle):
    """The lines of a bone log (`bones.jsonl`) by `log_<n>`, n the update number of the position log's rows; with `settle` by the script update `n - 1 - settle`."""
    records, bone_list = {}, None
    for line in open(path):
        data = json.loads(line)
        if data.get("kind") == "header":
            bone_list = [bone["name"] for bone in data["bones"]]
        elif data.get("kind") == "bones":
            stem = f"log_{data['n'] if settle is None else data['n'] - 1 - settle}"
            records[stem] = record_of(data, bone_list)
    return records


def load(target, settle):
    """-> {stem: record}. A folder of dumps, a folder with a `bones.jsonl`, or the log file itself."""
    if os.path.isfile(target):
        return load_log(target, settle)
    log = os.path.join(target, "bones.jsonl")
    if os.path.exists(log):
        return load_log(log, settle)
    records = {}
    for path in sorted(glob.glob(os.path.join(target, "*.json"))):
        name = os.path.basename(path)[:-5]
        if name.endswith("_bg"):
            continue
        records[name] = record_of(json.load(open(path)))
    return records


def update_of(stem):
    found = re.search(r"_(\d+)$", stem)
    return int(found.group(1)) if found else None


def pair(ours, stock, by_number):
    """-> [(label, ours record, stock record)] in update order."""
    if not by_number and set(ours) & set(stock):
        common = sorted(set(ours) & set(stock), key=lambda s: (s.rsplit("_", 1)[0], update_of(s) or 0))
        return [(s, ours[s], stock[s]) for s in common]
    ours_by = {update_of(s): (s, r) for s, r in ours.items() if update_of(s) is not None}
    stock_by = {update_of(s): (s, r) for s, r in stock.items() if update_of(s) is not None}
    return [(f"{ours_by[u][0]} | {stock_by[u][0]}", ours_by[u][1], stock_by[u][1]) for u in sorted(set(ours_by) & set(stock_by))]


def parse_updates(text):
    """'487-497,913' -> a set of updates."""
    wanted = set()
    for part in text.split(","):
        if "-" in part:
            low, high = part.split("-")
            wanted.update(range(int(low), int(high) + 1))
        elif part:
            wanted.add(int(part))
    return wanted


def bone_differences(a, b, group):
    """{bone: largest absolute element difference of the model matrix} for the bones both have; `group` limits them (None: all but the roots)."""
    names = group if group is not None else [n for n in a["bones"] if n not in ROOT_BONES]
    return {n: float(np.abs(a["bones"][n][1] - b["bones"][n][1]).max()) for n in names if n in a["bones"] and n in b["bones"]}


def weights_text(record):
    shown = [f"{clip} L{layer} {weight:.2f}" for clip, layer, weight in record["tracks"] if weight > WEIGHT_SHOWN]
    return "; ".join(shown) if shown else "(none)"


def weight_distance(a, b):
    """The largest difference of a clip's weight between the two (a clip one side lacks counts with weight 0)."""
    total = {}
    for sign, record in ((1, a), (-1, b)):
        for clip, layer, weight in record["tracks"]:
            total[(clip, layer)] = total.get((clip, layer), 0.0) + sign * weight
    return max((abs(v) for v in total.values()), default=0.0)


def degrees(player, key):
    return math.degrees(player[key]) if key in player else float("nan")


def print_update(label, a, b, args, group):
    """One update's lines: the largest bone differences, the clip weights and the twist angles (only ours when there is no reference)."""
    pa, pb = a["player"], b["player"]
    if args.stock is None:
        print(f"{label}: {weights_text(a)}")
        print("    twist (deg): applied shoulder {:.1f}  twist {:.1f}  target {:.1f}  body angle {:.1f}  aiming {}".format(
            degrees(pa, "shoulderTwistAngle"), degrees(pa, "twistAngle"), degrees(pa, "targetTwistAngle"), degrees(pa, "angle"), pa.get("aiming")))
        return 0.0
    diffs = bone_differences(a, b, group)
    top = sorted(diffs.items(), key=lambda item: -item[1])[: args.top]
    worst = top[0][1] if top else float("nan")
    print(f"{label}: largest {worst:.4f}  " + "  ".join(f"{n.removeprefix('Bip01_')} {d:.4f}" for n, d in top))
    print(f"    weights ours : {weights_text(a)}")
    print(f"    weights stock: {weights_text(b)}   (largest clip weight difference {weight_distance(a, b):.2f})")
    print("    twist (deg) ours/stock: applied shoulder {:.1f}/{:.1f}  twist {:.1f}/{:.1f}  target {:.1f}/{:.1f}  body angle {:.1f}/{:.1f}".format(
        degrees(pa, "shoulderTwistAngle"), degrees(pb, "shoulderTwistAngle"), degrees(pa, "twistAngle"), degrees(pb, "twistAngle"),
        degrees(pa, "targetTwistAngle"), degrees(pb, "targetTwistAngle"), degrees(pa, "angle"), degrees(pb, "angle")))
    return worst


def project(position, view):
    """Model-space (x, y up, z) to the plane of a view: (horizontal, vertical) as drawn (y of the picture grows downward)."""
    x, y, z = position
    return {"front": (x, -y), "side": (z, -y), "top": (x, z)}[view]


def chain_points(record, bones, view):
    """The model-space positions of a chain's bones projected to a view (unscaled)."""
    return [project(record["bones"][name][1][:3, 3], view) for name in bones if name in record["bones"]]


def fit_to_panel(points, left, top, size):
    """(scale, origin) that fit all `points` into the panel with a margin, centred, the same scale on both axes."""
    if not points:
        return 1.0, (left, top)
    low, high = np.min(points, axis=0), np.max(points, axis=0)
    margin = 0.12 * size
    scale = (size - 2 * margin) / max(float(np.max(high - low)), 1e-6)
    centre = (low + high) / 2
    return scale, (left + size / 2 - centre[0] * scale, top + size / 2 - centre[1] * scale)


def draw_panel(out, label, a, b, left, top, size, view):
    """One view of one update: the chains of both, ours blue, the stock's orange, fitted to the panel."""
    chains = [(record, colour, chain_points(record, chain, view)) for record, colour in ((b, STOCK_COLOUR), (a, OURS_COLOUR)) for chain in CHAINS.values()]
    scale, origin = fit_to_panel([p for _, _, points in chains for p in points], left, top, size)
    out.append(f'<rect x="{left}" y="{top}" width="{size}" height="{size}" fill="none" stroke="#ccc"/>')
    for _, colour, points in chains:
        if len(points) > 1:
            placed = [(origin[0] + h * scale, origin[1] + v * scale) for h, v in points]
            path = " ".join(f"{x:.1f},{y:.1f}" for x, y in placed)
            out.append(f'<polyline points="{path}" fill="none" stroke="{colour}" stroke-width="2.5" stroke-opacity="0.85"/>')
            out.append(f'<circle cx="{placed[-1][0]:.1f}" cy="{placed[-1][1]:.1f}" r="4" fill="{colour}"/>')
    out.append(f'<text x="{left + 6}" y="{top + 14}" font-size="11" fill="#555">{view}</text>')


def write_svg(path, chosen, args):
    size, gap = 260, 12
    rows = len(chosen)
    width = 3 * size + 4 * gap
    height = rows * (size + 36) + 40
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="sans-serif">',
           '<rect width="100%" height="100%" fill="#fff"/>',
           f'<text x="{gap}" y="18" font-size="13" fill="{OURS_COLOUR}">ours</text><text x="{gap + 50}" y="18" font-size="13" fill="{STOCK_COLOUR}">stock</text>'
           '<text x="120" y="18" font-size="12" fill="#555">spine, left arm, right arm: model space, unrotated by the body angle</text>']
    for row, (label, a, b, worst) in enumerate(chosen):
        top = 40 + row * (size + 36)
        out.append(f'<text x="{gap}" y="{top - 6}" font-size="12" fill="#222">{label}: largest arm or spine difference {worst:.3f}</text>')
        for column, view in enumerate(("front", "side", "top")):
            draw_panel(out, label, a, b, gap + column * (size + gap), top, size, view)
    out.append("</svg>")
    with open(path, "w") as handle:
        handle.write("\n".join(out))
    if args.png:
        png = os.path.splitext(path)[0] + ".png"
        try:
            subprocess.run(["rsvg-convert", "-o", png, path], check=True)
            print(f"wrote {png}")
        except (OSError, subprocess.CalledProcessError) as why:
            print(f"no PNG: {why}")
    print(f"wrote {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ours", help="a folder of dumps, a bone log or the folder holding bones.jsonl")
    parser.add_argument("stock", nargs="?", help="the reference; without it only OURS is shown (the clip weights, the twist angles and, with --svg, the figure)")
    parser.add_argument("--updates", help="only these updates (script updates; '487-497,913')")
    parser.add_argument("--group", choices=sorted(GROUPS), default="arms", help="bones compared: arms (clavicles to fingers), spine (pelvis to head), all (default: arms)")
    parser.add_argument("--top", type=int, default=3, help="bones listed with the largest differences")
    parser.add_argument("--tolerance", type=float, default=DEFAULT_TOLERANCE, help="exit 1 when an update's group maximum is above this")
    parser.add_argument("--first-above", type=float, metavar="X", help="print the first update whose group maximum is above X")
    parser.add_argument("--by-number", action="store_true", help="pair the two by the update number alone")
    parser.add_argument("--settle", type=int, default=None, help="a bone log's settle: its update n is then script update n - 1 - settle (to pair with a stock dump); without it a log is by n")
    parser.add_argument("--svg", metavar="OUT.svg")
    parser.add_argument("--png", action="store_true", help="with --svg: also a PNG (needs rsvg-convert)")
    parser.add_argument("--quiet", action="store_true", help="only the summary lines")
    args = parser.parse_args()
    group = GROUPS[args.group]
    ours = load(args.ours, args.settle)
    pairs = pair(ours, load(args.stock, args.settle), args.by_number) if args.stock else [(stem, record, record) for stem, record in ours.items()]
    if args.updates:
        wanted = parse_updates(args.updates)
        pairs = [p for p in pairs if update_of(p[0].split(" | ")[0]) in wanted]
    if not pairs:
        print("no update is in both folders" if args.stock else "no update to show")
        return 2
    worsts, above, first = [], 0, None
    chosen = []
    for label, a, b in pairs:
        worst = max(bone_differences(a, b, group).values(), default=float("nan"))
        worsts.append(worst)
        if args.stock is not None and worst > args.tolerance:
            above += 1
        if first is None and args.first_above is not None and worst > args.first_above:
            first = (label, worst)
        chosen.append((label, a, b, worst))
        if not args.quiet:
            print_update(label, a, b, args, group)
    if args.stock is None:
        print(f"{len(pairs)} updates shown")
    else:
        print(f"{len(pairs)} updates compared ({args.group} bones), {above} above {args.tolerance}, largest {np.nanmax(worsts):.4f}")
    if args.first_above is not None:
        print("first above {}: {}".format(args.first_above, f"{first[0]} ({first[1]:.4f})" if first else "none"))
    if args.svg:
        picked = [c for c in chosen if args.updates] or [c for c in chosen if c[3] > args.tolerance][:3] or chosen[:3]
        write_svg(args.svg, picked, args)
    return 1 if above else 0


if __name__ == "__main__":
    sys.exit(main())
