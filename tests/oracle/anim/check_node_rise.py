#!/usr/bin/env python3
"""Rebuilds the weight of every locomotion node (and every turn node) of the stock's per-update animation log from the entry rule and reports
how many rises agree (spec/render/animation-state.md AS30 to AS36, QUESTIONS anim.state.turnaround.runnode.rise.001).

    python3 tests/oracle/anim/check_node_rise.py [--golden DIR ...] [--show 40] [--json OUT.json] [--no-entries]

Inputs per update (the stock's position log, `anim`): the state and the live node names of each layer, the track weights and clip times of each
layer, the animation variables (`debug_vars` and `vars`) and `frame_multiplier` (the update's frame time is that number over 30 seconds).
The rule rebuilt (AS30 to AS36), for every layer:
  1. a layer whose state changed marks all its live nodes handed over; the nodes of the new state that pass their conditions are active; a
     node that is not handed over is revived, else a new node is made (AS27); a node that is not active and has weight 0.01 or less is removed;
  2. for every new node, the entries of the outgoing nodes (root layer: nodes active the update before and not now; other layers: every
     handed-over node still alive) are searched; the last entry found is the node's entry in, and is also the outgoing node's entry out;
  3. a node's progress moves up by frame time over its rise time while it is active and down over its fall time while it is not, and the
     weight is the ease curve of the progress. Rise time: no entry, the node's blend time; an entry without clip, its blend-in time, else its
     blend-out time, else the node's blend time; an entry with a clip, its blend-out time while its clip lives, else the node's blend time.
     Fall time: no entry out, the node's own fall time; an entry out without clip, its blend-out time, else its blend-in time; with a clip,
     its blend-in time; none given, the node's own fall time.
With `--no-entries` the entries are ignored (every node rises and falls over its own blend times): shows what the rule explains.
Not rebuilt from the rule: whether a turn node is active (the logged `targetTwist` is the value after the body's step, so the left and right
turn nodes are both taken as passing their twist condition), and the life of an entry's clip, which is read from the log (the clip's track is
in the layer's track list, its weight rises, holds, falls; AS32). A node alive in the first logged update is adopted with its logged weight.
A rise is a stretch of updates in which a locomotion node's logged weight goes up; it agrees when the rebuilt weight is within 0.01 of the
logged one in every update of it. Rises within 15 updates of a state outside idle, run, movement and sprint (a fence climb, a vault) are
listed apart (`--include-obstacles` counts them). Exit status 1 when a rise in a run without a frame-time hitch disagrees.
Python 3.11+, standard library only."""
import argparse
import collections
import glob
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import anim_nodes as nodes_mod  # noqa: E402
import logs  # noqa: E402

DEFAULT_GOLDEN = ["adspam-a", "adspam-b", "adspam-c", "circle-a", "circle-b", "owner2-a", "mash-a"]
GOLDEN_ROOT = ROOT / ".local" / "golden" / "player_motion"
LOCOMOTION_NODES = {"defaultRun", "defaultWalk", "defaultSprint", "sneakWalk", "sneakRun", "sneakWalkLow", "sneakRunLow"}
LOCOMOTION_STATES = {"idle", "run", "movement", "sprint"}
FRAME_SECONDS_PER_MULTIPLIER = 1.0 / 30.0
REMOVE_BELOW = 0.01             # AS13: a node that is not active and whose weight is at most this is removed
TOLERANCE = 0.01                # weight difference that counts as agreement
RISE_STEP = 0.001               # a logged weight step above this is part of a rise
OBSTACLE_WINDOW = 15            # updates around a rise searched for a state outside LOCOMOTION_STATES
CLIP_ZERO = 1e-12               # a transition clip whose weight is under this has finished its fade out (AS32)
FIRST_UPDATES_SKIPPED = 2


def ease(progress):
    """animation-clips AC13: the weight curve of a progress in 0 to 1."""
    return 2 * progress * progress if progress < 0.5 else 1 - 2 * (1 - progress) ** 2


def progress_of(weight):
    return math.sqrt(weight / 2) if weight < 0.5 else 1 - math.sqrt((1 - weight) / 2)


class LiveNode:
    """One live node of a layer (AS13, AS27)."""
    _ids = 0

    def __init__(self, definition, layer, update):
        LiveNode._ids += 1
        self.id = LiveNode._ids
        self.definition, self.layer, self.created = definition, layer, update
        self.active = self.was_active = self.handed_over = False
        self.is_new = True
        self.adopted = False
        self.progress = self.weight = 0.0
        self.rising = self.falling = False
        self.entry_in = self.entry_out = None
        self.last_clip_time = None
        self.rise_kind = None               # (what gave the rise time, the rise time) of the last update that rose

    def rise_time(self, clip_alive):
        entry = self.entry_in
        if entry is None:
            return self.definition.blend_time
        if entry.clip:
            return entry.blend_out if clip_alive and entry.blend_out is not None else self.definition.blend_time
        for given in (entry.blend_in, entry.blend_out):
            if given is not None:
                return given
        return self.definition.blend_time

    def rise_source(self, clip_alive):
        entry = self.entry_in
        if entry is None:
            return "node blend time"
        if entry.clip:
            return "entry with clip, clip alive" if clip_alive else "entry with clip, clip gone"
        return "entry without clip"

    def fall_time(self):
        entry = self.entry_out
        if entry is not None and entry.clip and entry.blend_in is not None:
            return entry.blend_in
        if entry is not None and not entry.clip:
            for given in (entry.blend_out, entry.blend_in):
                if given is not None:
                    return given
        return self.definition.own_blend_out_time()

    def advance(self, frame_seconds, clip_alive, main_active):
        if self.active != self.was_active:
            self.rising, self.falling = self.active, not self.active
            self.was_active = self.active
        if not main_active:
            return
        if self.rising:
            blend_time = self.rise_time(clip_alive)
            self.rise_kind = (self.rise_source(clip_alive), blend_time)
            self.progress, self.rising = _step(self.progress, blend_time, frame_seconds, +1)
        elif self.falling:
            self.progress, self.falling = _step(self.progress, self.fall_time(), frame_seconds, -1)
        self.weight = ease(self.progress)


def _step(progress, blend_time, frame_seconds, direction):
    """AS13: progress moves by frame time over blend time; a blend time of 0 jumps at once. -> (progress, still moving)."""
    if blend_time <= 0:
        return (1.0, False) if direction > 0 else (0.0, False)
    if direction > 0:
        time_now = progress * blend_time + frame_seconds
        return min(1.0, time_now / blend_time), time_now < blend_time
    time_now = (1 - progress) * blend_time + frame_seconds
    return max(0.0, 1 - time_now / blend_time), time_now < blend_time


def row_variables(row):
    anim = row["anim"]
    variables = {}
    for source in (anim.get("vars") or {}, anim.get("debug_vars") or {}):
        for key, value in source.items():
            variables[key.lower()] = str(value).lower() if isinstance(value, bool) else str(value)
    return variables


def split_tracks(live_nodes, tracks):
    """The summed weight of each live node's tracks, taking tracks in order by clip (a transition clip of another name is skipped)."""
    out, used, position = [], set(), 0
    for node in live_nodes:
        need, taken = node.definition.track_count, []
        index = position
        while len(taken) < need and index < len(tracks):
            if tracks[index][0] in node.definition.clips and index not in used:
                taken.append(index)
                used.add(index)
            index += 1
        out.append(sum(tracks[i][1] for i in taken) if len(taken) == need else None)
        if taken:
            position = taken[-1] + 1
    return out


class Simulation:
    """The layers of one run: layer 0 is simulated with weights, the other layers with weights as well (turn nodes) from the logged lists."""

    def __init__(self, states, use_entries=True, ignore_twist=True):
        self.states, self.use_entries = states, use_entries
        self.ignore = ("targettwist",) if ignore_twist else ()
        self.layers = {}                    # index -> {"state": name, "nodes": [LiveNode]}
        self.previous_clip_weights = {}
        self.first = True

    def definition_for(self, state, name):
        for candidate in [state, "idle", "run", "movement", "sprint", *self.states]:
            for node in self.states.get(candidate, []):
                if node.name.lower() == name.lower():
                    return node
        return None

    # --- one update
    def update(self, row):
        anim = row["anim"]
        layers = anim["layers"]
        variables = row_variables(row)
        frame_seconds = (anim.get("frame_multiplier") or 0.5) * FRAME_SECONDS_PER_MULTIPLIER
        update = row["su"]
        clip_weights = {}
        for layer in layers:
            for clip, weight in layer["tracks"]:
                clip_weights[clip] = max(clip_weights.get(clip, 0.0), weight)
        for index in list(self.layers):
            if index >= len(layers):
                self.layers[index] = {"state": None, "nodes": []}
        for index, layer in enumerate(layers):
            self.begin_layer(index, layer, anim, variables, update)
        self.transitions(variables)
        result = {"update": update, "root": [], "turn": [], "logged_names": list(layers[0]["nodes"]) if layers else []}
        for index, layer in enumerate(layers):
            state = self.layers[index]
            if index > 0:
                chosen = passing_state_nodes(self.states, state["state"], variables, self.ignore)
                for node in state["nodes"]:
                    node.active = not node.handed_over and any(node.definition is c for c in chosen)
            logged = split_tracks(state["nodes"], layer["tracks"])
            for node, weight in zip(state["nodes"], logged):
                clip_alive, main_active = self.clip_state(node, clip_weights, update)
                node.advance(frame_seconds, clip_alive, main_active)
                (result["root"] if index == 0 else result["turn"]).append(
                    (node.definition.name, node.id, node.weight, weight, node.active, node.adopted, node.rise_kind))
        self.previous_clip_weights = clip_weights
        for state in self.layers.values():
            for node in state["nodes"]:
                node.is_new = False
        self.first = False
        return result

    def begin_layer(self, index, layer, anim, variables, update):
        state_name = (layer["state"] or "").replace("player/", "").lower()
        state = self.layers.setdefault(index, {"state": None, "nodes": []})
        if self.first and index == 0:
            self.adopt(state, layer, state_name, variables, update)
        if state_name != state["state"]:
            for node in state["nodes"]:
                node.handed_over = True
        state["state"] = state_name
        if index == 0:
            self.root_nodes(state, state_name, variables, update)
        else:
            self.listed_nodes(state, index, layer, anim, state_name, update)

    def adopt(self, state, layer, state_name, variables, update):
        adopted = []
        for name in layer["nodes"]:
            definition = self.definition_for(state_name, name)
            if definition is not None:
                node = LiveNode(definition, 0, update - 1)
                node.is_new, node.was_active, node.adopted = False, True, True
                adopted.append(node)
        for node, weight in zip(adopted, split_tracks(adopted, layer["tracks"])):
            node.weight = min(1.0, weight or 0.0)
            node.progress = progress_of(node.weight)
        chosen = passing_state_nodes(self.states, state_name, variables, self.ignore) if state_name else []
        for node in adopted:
            node.active = any(node.definition is c for c in chosen)
            node.rising, node.falling = node.active, not node.active
            if self.use_entries:
                for old in adopted:
                    entry = nodes_mod.find_entry(old.definition, node.definition, variables) if old is not node else None
                    if entry:
                        node.entry_in, old.entry_out = entry, entry
        state["nodes"], state["state"] = adopted, state_name

    def root_nodes(self, state, state_name, variables, update):
        state["nodes"] = [n for n in state["nodes"] if not self.removable(n)]
        for node in state["nodes"]:
            node.active = False
        for definition in passing_state_nodes(self.states, state_name, variables, self.ignore) if state_name else []:
            live = next((n for n in state["nodes"] if not n.handed_over and n.definition is definition), None)
            if live:
                live.active = True
            else:
                live = LiveNode(definition, 0, update)
                live.active = True
                state["nodes"].append(live)

    def removable(self, node):
        if node.active or node.weight > REMOVE_BELOW:
            return False
        entry = node.entry_in
        return not (entry is not None and entry.clip and self.previous_clip_weights.get(entry.clip, 0.0) > REMOVE_BELOW)

    def listed_nodes(self, state, index, layer, anim, state_name, update):
        """Layers above the root: the nodes alive are those the log lists; a clip that starts again under the same name is a new node."""
        names = list(layer["nodes"])
        remaining = collections.Counter(names)
        kept = []
        for node in reversed(state["nodes"]):
            if remaining[node.definition.name] > 0:
                remaining[node.definition.name] -= 1
                kept.append(node)
        kept.reverse()
        times = collections.defaultdict(list)
        for track in anim.get("tracks", []):
            if track["layer"] == index:
                times[track["clip"]].append(track["time"])
        for position, node in enumerate(kept):
            clip_times = times.get(node.definition.clip, [])
            if names.count(node.definition.name) == 1 and len(clip_times) == 1:
                if node.last_clip_time is not None and clip_times[0] < node.last_clip_time - 1e-4:
                    node = LiveNode(node.definition, index, update)
                    node.active = True
                    kept[position] = node
                node.last_clip_time = clip_times[0]
        state["nodes"] = kept
        for name, count in remaining.items():
            definition = self.definition_for(state_name, name)
            for _ in range(count if definition is not None else 0):
                node = LiveNode(definition, index, update)
                node.active = True
                clip_times = times.get(definition.clip, [])
                node.last_clip_time = clip_times[0] if len(clip_times) == 1 else None
                state["nodes"].append(node)

    def transitions(self, variables):
        """AS30: the entries found for the nodes made in this update."""
        if not self.use_entries:
            return
        made, outgoing = [], []
        for index in sorted(self.layers):
            for node in self.layers[index]["nodes"]:
                if node.is_new and node.active and not node.was_active:
                    if not any(n.definition is node.definition for n in made):
                        made.append(node)
                elif (index == 0 and node.was_active and not node.active) or (index > 0 and node.handed_over):
                    if not any(n.definition is node.definition for n in outgoing):
                        outgoing.append(node)
        for new in made:
            for old in outgoing:
                if new.definition is not old.definition:
                    entry = nodes_mod.find_entry(old.definition, new.definition, variables)
                    if entry:
                        new.entry_in, old.entry_out = entry, entry

    def clip_state(self, node, clip_weights, update):
        """AS32: (the entry's clip is alive in this update, the node's own tracks play). Read from the logged clip weight."""
        entry = node.entry_in
        alive, main_active = False, not (node.adopted and node.created == update - 1)
        if entry is None or not entry.clip:
            return alive, main_active
        now, before = clip_weights.get(entry.clip), self.previous_clip_weights.get(entry.clip)
        if now is not None:
            earlier = 0.0 if before is None else before
            if now > earlier + 1e-6 or (abs(now - earlier) <= 1e-6 and now > 0):
                main_active = False
            return True, main_active
        return before is not None and before < CLIP_ZERO, main_active


def passing_state_nodes(states, state_name, variables, ignore):
    return nodes_mod.passing_nodes(states.get(state_name, []), variables, ignore)


# ----------------------------------------------------------------------------------------------------- the check
def read_run(path):
    lines = logs.read_lines(path)
    end = next((l for l in reversed(lines) if l.get("kind") == "end"), {})
    clean = end.get("hitches", 0) == 0 and end.get("complete", True)
    rows = [l for l in lines if l.get("kind") == "update" and "su" in l and (l.get("anim") or {}).get("layers") is not None]
    return rows, clean


def rises_of(history, adopted_ids):
    """Stretches of updates in which one instance's logged weight goes up: [(first update, [(update, rebuilt, logged)])]."""
    stretches = []
    for node_id, series in history.items():
        if node_id in adopted_ids:
            continue
        previous, current = 0.0, None
        for update, rebuilt, logged, kind in series:
            if logged is None or update < FIRST_UPDATES_SKIPPED:
                previous = logged or 0.0
                continue
            if logged > previous + RISE_STEP:
                current = current or []
                current.append((update, rebuilt, logged, kind))
            elif current:
                stretches.append(current)
                current = None
            previous = logged
        if current:
            stretches.append(current)
    return stretches


def near_obstacle(states_by_update, first, last):
    return any(states_by_update.get(u) not in LOCOMOTION_STATES and u in states_by_update
               for u in range(first - OBSTACLE_WINDOW, last + OBSTACLE_WINDOW + 1))


def check_run(path, states, use_entries):
    rows, clean = read_run(path)
    simulation = Simulation(states, use_entries)
    history, turn_history = collections.defaultdict(list), collections.defaultdict(list)
    names, state_of = {}, {}
    adopted_ids = set()
    name_mismatches = 0
    for row in rows:
        result = simulation.update(row)
        layers = row["anim"]["layers"]
        state_of[row["su"]] = (layers[0]["state"] or "").replace("player/", "").lower() if layers else None
        if sorted(n[0] for n in result["root"]) != sorted(result["logged_names"]) and row["su"] > 30:
            name_mismatches += 1
        for name, node_id, rebuilt, logged, _, adopted, kind in result["root"]:
            names[node_id] = name
            history[node_id].append((row["su"], rebuilt, logged, kind))
            if adopted:
                adopted_ids.add(node_id)
        for name, node_id, rebuilt, logged, _, _, _ in result["turn"]:
            turn_history[node_id].append((row["su"], rebuilt, logged, None))
    rises, updates = [], {"locomotion": [0, 0], "turn": [0, 0]}
    for stretch in rises_of({i: s for i, s in history.items() if names[i] in LOCOMOTION_NODES}, adopted_ids):
        first, last = stretch[0][0], stretch[-1][0]
        worst = max(abs(r - l) for _, r, l, _ in stretch)
        source, blend_time = stretch[0][3] or ("node blend time", None)
        rises.append({"first": first, "length": len(stretch), "worst": worst, "ok": worst <= TOLERANCE, "source": source, "time": blend_time,
                      "obstacle": near_obstacle(state_of, first, last)})
    for node_id, series in history.items():
        if names[node_id] in LOCOMOTION_NODES and node_id not in adopted_ids:
            for update, rebuilt, logged, _ in series:
                if logged is not None and update >= FIRST_UPDATES_SKIPPED and not near_obstacle(state_of, update, update):
                    updates["locomotion"][0] += 1
                    updates["locomotion"][1] += abs(rebuilt - logged) <= TOLERANCE
    for series in turn_history.values():
        for update, rebuilt, logged, _ in series:
            if logged is not None and not near_obstacle(state_of, update, update):
                updates["turn"][0] += 1
                updates["turn"][1] += abs(rebuilt - logged) <= TOLERANCE
    return {"clean": clean, "updates": len(rows), "rises": rises, "weights": updates, "name_mismatches": name_mismatches}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--golden", action="append", help="golden folders (default: adspam-a, -b, -c, circle-a, -b, owner2-a, mash-a)")
    parser.add_argument("--show", type=int, default=40, help="list the first N disagreeing rises")
    parser.add_argument("--json", type=Path)
    parser.add_argument("--no-entries", action="store_true", help="ignore the entries (every node on its own blend times)")
    parser.add_argument("--include-obstacles", action="store_true", help="count the rises near a fence climb or a vault")
    args = parser.parse_args()
    folders = [Path(g) for g in args.golden] if args.golden else [GOLDEN_ROOT / name for name in DEFAULT_GOLDEN]
    states = nodes_mod.nodes_by_state("player")
    total = collections.Counter()
    listed, excluded, per_folder, failures = [], [], {}, []
    by_source = collections.defaultdict(lambda: [0, 0])
    for folder in folders:
        counts = collections.Counter()
        for path in sorted(glob.glob(str(folder / "*.jsonl"))):
            result = check_run(path, states, not args.no_entries)
            quality = "clean" if result["clean"] else "hitch"
            counts["runs"] += 1
            counts["updates"] += result["updates"]
            for kind in ("locomotion", "turn"):
                counts[kind + "_weights"] += result["weights"][kind][0]
                counts[kind + "_weights_ok"] += result["weights"][kind][1]
            for rise in result["rises"]:
                if rise["obstacle"] and not args.include_obstacles:
                    counts["obstacle_rises"] += 1
                    excluded.append((Path(path).name, rise))
                    continue
                counts[quality + "_rises"] += 1
                counts[quality + "_rises_ok"] += rise["ok"]
                key = (rise["source"], rise["time"])
                by_source[key][0] += 1
                by_source[key][1] += rise["ok"]
                if not rise["ok"]:
                    failures.append((quality, Path(folder).name, Path(path).name, rise))
        per_folder[Path(folder).name] = counts
        total.update(counts)
    print(f"{'golden':12} {'runs':>5} {'updates':>8} {'rises (clean runs)':>20} {'rises (hitch runs)':>20} {'obstacle':>8} {'loco weights':>18} {'turn weights':>18}")
    for name, c in list(per_folder.items()) + [("all", total)]:
        print(f"{name:12} {c['runs']:5} {c['updates']:8} {c['clean_rises_ok']:>9} of {c['clean_rises']:<6} {c['hitch_rises_ok']:>9} of {c['hitch_rises']:<6} "
              f"{c['obstacle_rises']:8} {c['locomotion_weights_ok']:>8} of {c['locomotion_weights']:<6} {c['turn_weights_ok']:>8} of {c['turn_weights']:<6}")
    rises, ok = total["clean_rises"] + total["hitch_rises"], total["clean_rises_ok"] + total["hitch_rises_ok"]
    print(f"\nrises (locomotion nodes, each a stretch of updates with a growing weight) agreeing within {TOLERANCE}: {ok} of {rises}; "
          f"{total['obstacle_rises']} more near an obstacle state are left out")
    print("\nrises by what gave the first rise time of the stretch (rise time in seconds), agreeing of all:")
    for (source, blend_time), (count, agree) in sorted(by_source.items(), key=lambda kv: (kv[0][0], kv[0][1] or 0)):
        print(f"  {source:30} {blend_time if blend_time is None else format(blend_time, '.2f'):>5}  {agree:5} of {count}")
    print(f"disagreeing: {len(failures)} ({sum(1 for f in failures if f[0] == 'clean')} in runs without a frame-time hitch)")
    for quality, folder, name, rise in failures[: args.show]:
        print(f"  {folder}/{name} [{quality}] first update {rise['first']}, {rise['length']} updates, worst weight difference {rise['worst']:.3f}")
    if args.json:
        args.json.write_text(json.dumps({"total": dict(total), "per_folder": {k: dict(v) for k, v in per_folder.items()},
                                         "failures": [{"folder": f[1], "run": f[2], "quality": f[0], **f[3]} for f in failures]}, indent=1) + "\n")
    return 1 if any(f[0] == "clean" for f in failures) else 0


if __name__ == "__main__":
    sys.exit(main())
