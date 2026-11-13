#!/usr/bin/env python3
"""Rebuilds the player's world movement of one update from the live tracks of the stock log and the clips of the install, and reports how many
rows agree with the logged `root_motion` (spec/render/animation-clips.md AC16a, AC16b; QUESTIONS anim.root.turnlean.001).

    python3 tests/oracle/anim/check_turn_movement.py [--stock FOLDER ...] [--show 10]

Rule rebuilt (single numbers in double precision; the log's own rounding is 1e-6):
  1. Every live track of weight above 0.001 is taken from the last of the list to the first (sorted by layer, then by weight, ascending), with a budget
     of 1 that the track weights use up; a track contributes `min(weight, budget)`. A finished non-looping turn clip (its time at its duration)
     contributes nothing and uses up nothing.
  2. A run, walk or other plain clip moves by the difference of its movement bone (`Translation_Data`, forward is minus z, side is x) between the time
     it had at the update before and the time it has now. A turn clip (name ends 180L or 180R, or contains Turn180 or Turn90: the nodes of every turn clip name the bone `Bip01`, axis z, with deferred rotation) moves by the
     difference of `Bip01` (x and y); that difference is turned by minus the clip's own absolute twist at the current time, plus a quarter turn, and
     reversed.
  3. The sum of the weighted differences is turned by the body angle after this update's step plus a quarter turn, reversed, and multiplied by 1.6.
The clip files are read from the install at run time (tools/oracle/pzmodel_read.py); nothing of them is written. Exit status 1 when fewer than 99 percent
of the rows with a turn clip agree to 1e-4 tile.
"""
import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmodel_read as reader  # noqa: E402

MOTION_SCALE = 1.6
MIN_WEIGHT = 0.001
DEFAULT_STOCK = [ROOT / ".local/golden/player_motion" / name for name in ("circle-a", "circle-b", "core-b", "core-c", "mash-a", "owner2-a")]
BONES = ("Bip01", "Translation_Data")
FAMILIES = ("RunToTurn180", "WalkToTurn180", "IdleToRun180", "IdleToWalk180")      # the turn clip families of the run and walk, reported apart (any row that has one live)
LOCOMOTION_CLIPS = ("Bob_Run", "Bob_Walk", "Bob_WalkSlow")      # rows with only these and turn clips: the rule is checked on them; other rows (starts, stops, idle) are listed apart
_clips = {}


def clip(name):
    """Keys of the two movement bones of a clip: {'dur', bone: {0: rotation keys, 2: position keys}} (times in seconds)."""
    if name not in _clips:
        media = reader.install_media() / "anims_X"
        path = next((p for p in media.glob(f"*/{name}.[xX]")), None)
        if path is None:
            _clips[name] = None
        else:
            data = reader.read_x(path, keep_keys_of=BONES)
            sets = data["animation_sets"][0]
            tps = data["ticks_per_second"]
            out = {"dur": sets["last_tick"] / tps}
            for track in sets["tracks"]:
                if track["bone"] in BONES:
                    out[track["bone"]] = {k: [(t / tps, v) for t, v in track["keys"][k]["data"]] for k in track["keys"] if k in (0, 2)}
            _clips[name] = out
    return _clips[name]


def is_turn_clip(name):
    return name.endswith(("180L", "180R")) or "Turn180" in name or "Turn90" in name


def lerp(keys, t):
    if t <= keys[0][0]:
        return keys[0][1]
    if t >= keys[-1][0]:
        return keys[-1][1]
    for (t0, a), (t1, b) in zip(keys, keys[1:]):
        if t0 <= t <= t1:
            f = (t - t0) / (t1 - t0) if t1 > t0 else 0.0
            return [x + (y - x) * f for x, y in zip(a, b)]
    return keys[-1][1]


def nlerp_quat(keys, t):
    if t <= keys[0][0]:
        return keys[0][1]
    if t >= keys[-1][0]:
        return keys[-1][1]
    for (t0, a), (t1, b) in zip(keys, keys[1:]):
        if t0 <= t <= t1:
            f = (t - t0) / (t1 - t0) if t1 > t0 else 0.0
            if sum(x * y for x, y in zip(a, b)) < 0:
                b = [-x for x in b]
            q = [x + (y - x) * f for x, y in zip(a, b)]
            n = math.sqrt(sum(x * x for x in q))
            return [x / n for x in q]
    return keys[-1][1]


def twist_about_up(q):
    """Absolute twist of the movement bone's rotation (the file stores the conjugate): the angle of the turned x axis in the horizontal plane."""
    w, x, y, z = q[0], -q[1], -q[2], -q[3]
    rx = (w * w - (x * x + y * y + z * z)) + 2 * x * x
    ry = 2 * w * z + 2 * y * x
    return math.atan2(ry, rx)


def plain_step(data, t0, t1):
    bone = data.get("Translation_Data")
    if not bone or 2 not in bone:
        return (0.0, 0.0)
    a, b = lerp(bone[2], t0), lerp(bone[2], t1)
    return (b[0] - a[0], -(b[2] - a[2]))


def turn_step(data, t0, t1):
    bone = data.get("Bip01")
    if not bone or 2 not in bone or 0 not in bone:
        return (0.0, 0.0)
    a, b = lerp(bone[2], t0), lerp(bone[2], t1)
    dx, dy = b[0] - a[0], b[1] - a[1]
    length = math.hypot(dx, dy)
    if length == 0.0:
        return (0.0, 0.0)
    twist = twist_about_up(nlerp_quat(bone[0], t1))
    angle = -(twist + math.pi / 2)
    ux, uy = dx / length, dy / length
    rx, ry = ux * math.cos(angle) - uy * math.sin(angle), ux * math.sin(angle) + uy * math.cos(angle)
    return (-rx * length, -ry * length)


def track_step(name, t0, t1):
    data = clip(name)
    if data is None:
        return None
    if is_turn_clip(name):
        return turn_step(data, t0, t1)
    if t1 < t0:
        a, b = plain_step(data, t0, data["dur"]), plain_step(data, 0.0, t1)
        return (a[0] + b[0], a[1] + b[1])
    return plain_step(data, t0, t1)


def previous_time(track, before):
    """The time the same track had in the update before: a little less than now, or near the end of the clip when a looping track wrapped; 0 for a new track."""
    duration = clip(track["clip"])["dur"]
    near = [p["time"] for p in before if p["clip"] == track["clip"] and p["layer"] == track["layer"]
            and (track["time"] - 0.06 <= p["time"] <= track["time"] + 1e-6 or (p["time"] > track["time"] and p["time"] >= duration - 0.06 and track["time"] < 0.06))]
    return max(near, key=lambda t: t if t <= track["time"] else t - duration) if near else 0.0


def predicted_movement(row, before):
    tracks = [t for t in row["anim"]["tracks"] if t["weight"] > MIN_WEIGHT]
    tracks.sort(key=lambda t: (t["layer"], t["weight"]))
    budget, sx, sy = 1.0, 0.0, 0.0
    for t in reversed(tracks):
        if budget <= MIN_WEIGHT:
            break
        data = clip(t["clip"])
        if data is None:
            return None
        if is_turn_clip(t["clip"]) and t["time"] >= data["dur"] - 1e-5:
            continue
        step = track_step(t["clip"], previous_time(t, before["anim"]["tracks"]), t["time"])
        weight = min(t["weight"], budget)
        budget = max(0.0, budget - t["weight"])
        sx, sy = sx + step[0] * weight, sy + step[1] * weight
    length = math.hypot(sx, sy)
    if length == 0.0:
        return (0.0, 0.0)
    angle = row["body"] + math.pi / 2
    ux, uy = sx / length, sy / length
    rx, ry = ux * math.cos(angle) - uy * math.sin(angle), ux * math.sin(angle) + uy * math.cos(angle)
    return (-rx * length * MOTION_SCALE, -ry * length * MOTION_SCALE)


def rows_of(path):
    rows = {}
    for text in Path(path).read_text().splitlines():
        try:
            line = json.loads(text)
        except json.JSONDecodeError:
            continue
        if line.get("kind") == "update":
            rows[line["su"]] = line
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--stock", action="append")
    ap.add_argument("--show", type=int, default=0)
    args = ap.parse_args()
    folders = [Path(p) for p in args.stock] if args.stock else DEFAULT_STOCK
    count = {"turn": [0, 0, 0], "steady": [0, 0, 0], "other": [0, 0, 0]}
    skipped = shown = 0
    family = {name: [0, 0] for name in FAMILIES}
    for folder in folders:
        for path in sorted(folder.glob("*.jsonl")):
            rows = rows_of(path)
            for su, row in rows.items():
                before = rows.get(su - 1)
                if before is None or "root_motion" not in (row.get("anim") or {}) or not row["anim"].get("tracks"):
                    continue
                live = [t["clip"] for t in row["anim"]["tracks"] if t["weight"] > MIN_WEIGHT]
                if any(clip(c) is None for c in live):
                    skipped += 1
                    continue
                guess = predicted_movement(row, before)
                logged = row["anim"]["root_motion"]
                error = math.hypot(guess[0] - logged[0], guess[1] - logged[1])
                if not all(c in LOCOMOTION_CLIPS or is_turn_clip(c) for c in live):
                    kind = "other"
                else:
                    kind = "turn" if any(is_turn_clip(c) for c in live) else "steady"
                for name in FAMILIES:
                    if any(name in c for c in live):
                        family[name][0] += 1
                        family[name][1] += error < 1e-4
                count[kind][0] += 1
                count[kind][1] += error < 1e-4
                count[kind][2] += error < 1e-3
                if error >= 1e-3 and kind != "other" and shown < args.show:
                    shown += 1
                    print(f"{path.parent.name}/{path.name} su {su} error {error:.5f} tracks {[(t['clip'], round(t['time'], 3), round(t['weight'], 3)) for t in row['anim']['tracks'] if t['weight'] > MIN_WEIGHT]}")
    for kind, (n, a, b) in count.items():
        label = {"other": "other (starts, stops, idle tracks: not part of the check)"}.get(kind, kind)
        print(f"{label:8} rows {n}: within 1e-4 tile {a} ({100.0 * a / max(n, 1):.2f} %), within 1e-3 tile {b}")
    for name, (n, a) in family.items():
        print(f"  rows with a live {name} clip: {n}, within 1e-4 tile {a}")
    print(f"rows skipped (a clip not found): {skipped}")
    return 0 if count["turn"][0] and count["turn"][1] >= 0.99 * count["turn"][0] else 1


if __name__ == "__main__":
    sys.exit(main())
