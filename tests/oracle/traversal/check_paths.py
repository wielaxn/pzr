#!/usr/bin/env python3
"""Rebuilds the traversal paths from the rules of spec/sim/player-traversal.md (TV rules) and compares them with the stock's per-update positions.

    python3 tests/oracle/traversal/check_paths.py                                  # fences in .local/golden/player_motion/*, then every client run below
    python3 tests/oracle/traversal/check_paths.py --fence-only
    python3 tests/oracle/traversal/check_paths.py --client .local/golden/motion/terrain/clean-terrain/mod_output.jsonl --window --stairs
    python3 tests/oracle/traversal/check_paths.py --client .local/motion/trv-*/mod_output.jsonl --stairs --ladder --falls

Fences (position logs of tools/parity/player_motion, `anim.state == climbfence`): for every segment
  F1 the gait at entry is run or sprint (TV1); F2 the state lasts the predicted number of updates: the vault clip's half-time event at the clip's own
  length times its node's speed scale (TV3); F3 the facing is the cardinal direction of the vault from the second update on (TV4); F4 the position
  moves along the vault axis only, and each step equals the blended root motion of the playing clips (clip data x track weight, x 1.6 motion scale) times the
  sine of the body angle to the axis (TV4), within one float step of the position grid; F5 the state is left to the gait that is held (TV5).
Client rows (`row` lines of tests/oracle/motion): window (TV8), stairs (TV14), ladder (TV12), falls (TV16, TV17).
Prints the counts; exit 1 when a rule fails in more than the allowed number of cases. Standard library only; reads the clips of the install
(`tools/oracle/pzmodel_read.py`, `.local/config.toml`). Never writes outside stdout.
"""
import argparse
import glob
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402

MOTION_SCALE = 1.6                  # media/AnimSets/Defaults.xml
UPDATE_SECONDS = 1.0 / 60.0         # the stock's fixed step in these logs
MAX_TRACK_STEP = 0.03              # a track moves less than this many clip seconds in one update (speed scale up to 1.6 at 1/60 s)
PAIR_GAP = 40                       # a vault that starts this many updates after the previous one ended is the second fence of a pair
GRID = 0.0012                       # one float step of the position grid at the map's far coordinates (about 0.001)
FENCE_NODE_SPEED = {"Bob_ValultOver_Run": 0.80, "Bob_ValultOver_Sprint": 0.80, "Bob_ValultOver_SprintFail": 0.72, "Bob_ValultOver_RunFail": 0.80}


class Clips:
    """Forward travel of a clip's root bone against time (units of the clip file), by clip name."""

    def __init__(self):
        self.media = r.install_media()
        self.cache = {}

    def get(self, name):
        if name not in self.cache:
            for ext in (".X", ".x"):
                path = self.media / "anims_X" / "Bob" / (name + ext)
                if path.exists():
                    break
            else:
                self.cache[name] = (1.0, [(0.0, 0.0), (1.0, 0.0)])
                return self.cache[name]
            data = r.read_x(path, keep_keys_of=("Translation_Data",))
            sets, tps = data["animation_sets"][0], data["ticks_per_second"]
            duration = sets["last_tick"] / tps
            points = [(0.0, 0.0), (duration, 0.0)]
            for track in sets["tracks"]:
                if track["bone"] == "Translation_Data":
                    points = [(tick / tps, -value[2]) for tick, value in track["keys"][2]["data"]]
            self.cache[name] = (duration, points)
        return self.cache[name]

    def travel_at(self, name, t):
        duration, points = self.get(name)
        loops, t = divmod(t, duration)
        total = points[-1][1] - points[0][1]
        value = points[-1][1]
        for (a, va), (b, vb) in zip(points, points[1:]):
            if t <= b:
                value = va + (vb - va) * (t - a) / (b - a) if b > a else vb
                break
        return loops * total + value

    def length(self, name):
        return self.get(name)[0]


def updates_of(path):
    rows = [json.loads(line) for line in open(path)]
    head = rows[0]
    return head, [x for x in rows if x.get("kind") == "update"]


def blended_step(clips, now, before):
    """The root-motion length of one update from the logged tracks: sum over the tracks of weight x clip travel between the two track times x 1.6."""
    prev = {(t["layer"], t["index"]): t for t in before["anim"].get("tracks", [])}
    total = 0.0
    for t in now["anim"].get("tracks", []):
        if t["weight"] <= 0:
            continue
        key = (t["layer"], t["index"])
        t0 = prev[key]["time"] if key in prev and prev[key]["clip"] == t["clip"] else 0.0
        dt = t["time"] - t0
        if dt < 0:
            duration = clips.length(t["clip"])
            if t0 + 2 * MAX_TRACK_STEP < duration:
                return None                       # the track was set to another phase (a blend that re-synchronises its clips): no rule here
            dt += duration
        if dt > 2 * MAX_TRACK_STEP:
            return None
        total += t["weight"] * (clips.travel_at(t["clip"], t0 + dt) - clips.travel_at(t["clip"], t0)) * MOTION_SCALE
    return total


def cardinal_axis(facing):
    """0 for x (facing east or west), 1 for y; the facing is the angle of the game's direction (east 0, south a quarter turn)."""
    return 1 if abs(math.sin(facing)) > 0.7 else 0


def predicted_state_updates(clips, clip, speed_scale):
    """TV3: the updates from the entry update to the last update in the state: the clip plays from the entry update on at speed x 1/60 of a second per
    update; its half-time event sets the finished flag in the update that crosses it, the machine leaves in the next."""
    half = 0.5 * clips.length(clip)
    return math.ceil(half / (speed_scale * UPDATE_SECONDS)) + 1


def fence_segments(paths):
    for path in paths:
        head, rows = updates_of(path)
        i = 1
        while i < len(rows):
            if rows[i]["anim"].get("state") == "climbfence" and rows[i - 1]["anim"].get("state") != "climbfence":
                j = i
                while j + 1 < len(rows) and rows[j + 1]["anim"].get("state") == "climbfence":
                    j += 1
                yield path, rows, i, j
                i = j
            i += 1


def vault_clip(rows, i, j):
    for k in range(i, j + 1):
        for t in rows[k]["anim"].get("tracks", []):
            if t["clip"].startswith("Bob_ValultOver") and t["weight"] > 0.5:
                return t["clip"]
    return None


def check_fences(paths, verbose):
    clips = Clips()
    tally = {k: [0, 0] for k in ("F1 gait", "F2 duration", "F3 facing", "F4 axis only", "F4 step", "F5 exit")}
    per_gait = {}
    pairs, stumbles, last_end = [], [], {}
    resynced = 0
    worst = 0.0
    for path, rows, i, j in fence_segments(paths):
        gait = rows[i - 1]["gait"]
        entry = per_gait.setdefault(gait, [])
        entry.append(j - i + 1)
        tally["F1 gait"][0] += 1
        tally["F1 gait"][1] += gait in ("run", "sprint")
        clip = vault_clip(rows, i, j)
        stumble = bool(clip and "Fail" in clip)
        if last_end.get(path) is not None and i - last_end[path] <= PAIR_GAP:
            pairs.append((Path(path).stem, i - last_end[path]))
        last_end[path] = j
        if stumble:
            stumbles.append((gait, j - i + 1, rows[min(j + 1, len(rows) - 1)]["anim"].get("state"),
                             math.hypot(rows[j]["pos"][0] - rows[i]["pos"][0], rows[j]["pos"][1] - rows[i]["pos"][1])))
        elif clip:
            tally["F2 duration"][0] += 1
            want = predicted_state_updates(clips, clip, FENCE_NODE_SPEED[clip])
            tally["F2 duration"][1] += abs((j - i + 1) - want) <= 1
        axis = cardinal_axis(rows[min(i + 1, j)]["facing"])
        cardinal = all(abs(rows[k]["facing"] % (math.pi / 2)) < 1e-3 or abs(rows[k]["facing"] % (math.pi / 2) - math.pi / 2) < 1e-3 for k in range(i + 1, j + 1))
        tally["F3 facing"][0] += 1
        tally["F3 facing"][1] += cardinal
        for k in range(i + 1, j + 1):
            row, before = rows[k], rows[k - 1]
            delta = [row["pos"][0] - before["pos"][0], row["pos"][1] - before["pos"][1]]
            tally["F4 axis only"][0] += 1
            tally["F4 axis only"][1] += abs(delta[1 - axis]) <= GRID or abs(row["pos"][1 - axis] % 1 - 0.95) < 0.003 or abs(row["pos"][1 - axis] % 1 - 0.05) < 0.003
            body = row["anim"].get("anim_angle")
            body = math.radians(body) if body is not None else row["body"]
            step = blended_step(clips, row, before)
            if step is None:
                resynced += 1
                continue
            expected = step * math.sin(body if axis == 1 else body + math.pi / 2)
            error = abs(abs(delta[axis]) - abs(expected))
            worst = max(worst, error)
            tally["F4 step"][0] += 1
            tally["F4 step"][1] += error <= 3 * GRID
        after = rows[min(j + 1, len(rows) - 1)]["anim"].get("state")
        held = rows[j]["gait"]
        if j + 1 < len(rows):
            tally["F5 exit"][0] += 1
            tally["F5 exit"][1] += after in ("run", "sprint", "movement", "idle", "getup")
        if verbose:
            print(f"  {Path(path).parent.name}/{Path(path).stem}: {gait} {j - i + 1} updates, clip {clip}, axis {'y' if axis else 'x'}, then {after} ({held} held)")
    print("fence segments (state climbfence):")
    for key, (n, ok) in tally.items():
        print(f"  {key:14s} {ok} of {n}")
    for gait, lengths in sorted(per_gait.items()):
        print(f"  entered from {gait}: {len(lengths)} segments, updates in state min {min(lengths)} max {max(lengths)}")
    print(f"  worst step error {worst:.4f} tile; {resynced} updates left out where a blend re-synchronised its tracks")
    print(f"  a second vault within {PAIR_GAP} updates of the first (two fences in a row, TV7): {len(pairs)} pairs, gaps in updates {sorted(g for _, g in pairs)}")
    print(f"  stumbles (the clip of a failed vault): {len(stumbles)} of {sum(len(v) for v in per_gait.values())} segments: {stumbles}")
    return all(ok == n for key, (n, ok) in tally.items() if key not in ("F4 step", "F2 duration")) and tally["F4 step"][1] >= 0.9 * tally["F4 step"][0]


# ---------------------------------------------------------------------------- client rows (tests/oracle/motion recorder)
def client_rows(paths):
    out = {}
    for path in paths:
        for line in open(path):
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if d.get("kind") == "row":
                out.setdefault(d["tag"], []).append(d)
    return out


def state_runs(rows, field):
    runs, prev = [], None
    for k, row in enumerate(rows):
        name = row["p"][field]
        if name != prev:
            runs.append([name, k, k])
        else:
            runs[-1][2] = k
        prev = name
    return runs


def check_window(tags):
    print("window climb (state climbwindow, old harness rows):")
    for tag, rows in sorted(tags.items()):
        if "open_walk_hold_e" not in tag:
            continue
        runs = [x for x in state_runs(rows, "an") if x[0] == "climbwindow"]
        for name, a, b in runs:
            x0, x1 = rows[a]["p"]["x"], rows[b]["p"]["x"]
            y0, y1 = rows[a]["p"]["y"], rows[b]["p"]["y"]
            print(f"  {tag}: {b - a + 1} updates, x {x0:.3f} to {x1:.3f}, y {y0:.3f} to {y1:.3f}, net {math.hypot(x1 - x0, y1 - y0):.3f} tile")


def check_stairs(tags):
    """TV23: the steady stretch on the stair (z between 0.1 and 0.9, the gait's state, no collision), speed and the step per update."""
    print("stairs (steady stretch with z between 0.1 and 0.9, in the gait's state):")
    for tag, rows in sorted(tags.items()):
        if "stairs" not in tag:
            continue
        points = [row["p"] for row in rows]
        on = [(k, p) for k, p in enumerate(points) if 0.1 < p["z"] < 0.9 and p["st"].startswith("PlayerMovement")]
        if len(on) < 5:
            print(f"  {tag}: {len(on)} updates between z 0.1 and 0.9 in the gait's state")
            continue
        first, segment = on[0][0], []
        for k, p in on:
            if k == first + len(segment):
                segment.append(p)
        steps = [math.hypot(b["x"] - a["x"], b["y"] - a["y"]) for a, b in zip(segment, segment[1:])]
        dist = math.hypot(segment[-1]["x"] - segment[0]["x"], segment[-1]["y"] - segment[0]["y"])
        print(f"  {tag}: {len(segment)} updates, {dist:.3f} tile, {dist / ((len(segment) - 1) * UPDATE_SECONDS):.3f} tile/s, step {min(steps):.4f} to {max(steps):.4f}, "
              f"z {segment[0]['z']:.3f} to {segment[-1]['z']:.3f}")


def check_ladder(tags):
    print("ladder:")
    rows = tags.get("trv_ladder_up")
    if not rows:
        print("  no trv_ladder_up rows (the ladder could not be built: see the ladder_built event)")
        return
    zs = [row["p"]["z"] for row in rows]
    runs = state_runs(rows, "an")
    print("  states:", [(n, b - a + 1) for n, a, b in runs])
    steps = [b - a for a, b in zip(zs, zs[1:]) if b - a > 1e-6]
    if steps:
        print(f"  height per update: min {min(steps):.5f} max {max(steps):.5f} median {sorted(steps)[len(steps) // 2]:.5f}; z {zs[0]:.3f} to {zs[-1]:.3f}")


def check_falls(tags):
    print("falls:")
    for tag, rows in sorted(tags.items()):
        if not tag.startswith(("trv_fall", "fall_h")):
            continue
        runs = state_runs(rows, "st")
        zs = [row["p"]["z"] for row in rows]
        start = next((k for k, z in enumerate(zs) if z > 0.05), 0)
        end = next((k for k in range(start, len(zs)) if zs[k] <= 0.001), len(zs) - 1)
        h = max(zs)
        model = math.sqrt(2.0 * h / 5.0010414) * 60.0
        print(f"  {tag}: height {h:.3f}, airborne {end - start + 1} updates (model {model:.1f}), states {[(n.replace('Player', '').replace('State', ''), b - a + 1) for n, a, b in runs]}, "
              f"end ({rows[-1]['p']['x'] - rows[start]['p']['x']:+.2f}, {rows[-1]['p']['y'] - rows[start]['p']['y']:+.2f}) from the start")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--fence-only", action="store_true")
    ap.add_argument("--golden", default=str(ROOT / ".local/golden/player_motion/*/*.jsonl"))
    ap.add_argument("--client", action="append", default=[], help="mod_output.jsonl of a client run (glob ok)")
    ap.add_argument("--window", action="store_true")
    ap.add_argument("--stairs", action="store_true")
    ap.add_argument("--ladder", action="store_true")
    ap.add_argument("--falls", action="store_true")
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    ok = check_fences(sorted(glob.glob(a.golden)), a.verbose)
    if not a.fence_only and a.client:
        paths = [p for pattern in a.client for p in glob.glob(pattern)]
        tags = client_rows(paths)
        if a.window:
            check_window(tags)
        if a.stairs:
            check_stairs(tags)
        if a.ladder:
            check_ladder(tags)
        if a.falls:
            check_falls(tags)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
