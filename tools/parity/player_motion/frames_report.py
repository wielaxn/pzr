#!/usr/bin/env python3
"""Per-drawn-frame comparison of the stock and our client for the crouch, the walk start and the zoom (owner report of 2026-11-11).

    python3 tools/parity/player_motion/frames_report.py --stock .local/motion/<run> [--stock ...] --ours .local/golden/frames/ours165-a [--json OUT]
    python3 tools/parity/player_motion/frames_report.py --stock .local/motion/<run> --list        # what the stock run holds

Stock input: the `.local/motion/<run>` folder of `tools/oracle/player_motion_stock.py --scenarios frames [--refresh HZ --option frameRate=HZ
--option vsync=true]` (its `mod_output.jsonl`: rows `pmf` per drawn frame, `pm` per update, `ev`). Our input: the folder of
`tools/parity/client_window/crouch_frames.py` (`<case>/trace.jsonl`, `position.jsonl`, `events.json`).

Both sides are reduced to the same per-frame series and the same numbers (see `docs/parity/oracle.md`, "Per-frame capture, crouch and zoom"):
the frame interval, how many frames repeat the previous pose (the clip times and weights unchanged), the step of the character's place and of a
fixed tile on the screen per frame (mean, sd, share unchanged, reversals), the length of the crouch transition in updates and in milliseconds,
and the zoom series. Ours also has the drawn bones' step per frame (the client's `pose_step` trace note: the pose is blended between updates above 60 Hz, which the simulation's clip time step does not show). What a side cannot give is printed as `n/a`, never filled in. Nothing here is a timing benchmark: ratios and cadence.
Python 3.11+, standard library only.
"""
import argparse
import json
import math
import statistics
import sys
from collections import Counter
from pathlib import Path

PIXELS_PER_SQUARE_X, PIXELS_PER_SQUARE_Y = 64.0, 32.0     # the isometric tile: screen x = 64 (x - y), screen y = 32 (x + y)
WEIGHT_NEW = 0.01          # a clip weight that moved by this much has started to change
WEIGHT_SETTLED = 0.95      # of the steady crouch weight
POSE_STEP_WINDOW = 3       # frames each side of a frame over which the bones' own pace (a weight ramp, a gait) is taken as the local mean step
POSE_STEP_NONE = 1e-6      # a drawn pose that moved by less than this (summed over the bones, in metres and radians) did not move
STILL_PX = 0.01            # a step under this many pixels is no step
TOLERANCE_NOTE = "ratios and cadence only; a capture on a shared machine"


# ---------------------------------------------------------------- shared reductions

def summary(values):
    values = list(values)
    if not values:
        return None
    return {"n": len(values), "mean": statistics.fmean(values), "sd": statistics.pstdev(values), "min": min(values), "max": max(values)}


def fmt(row, digits=3):
    if not row:
        return "n/a"
    return f"n={row['n']} mean {row['mean']:.{digits}f} sd {row['sd']:.{digits}f} min {row['min']:.{digits}f} max {row['max']:.{digits}f}"


def steps(points):
    return [math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(points, points[1:])]


def reversals(values):
    """How many times a series of signed steps changes direction (a back-and-forth jump); zero steps are skipped."""
    signs = [1 if v > 0 else -1 for v in values if v != 0]
    return sum(a != b for a, b in zip(signs, signs[1:]))


def step_stats(points):
    s = steps(points)
    moving = [v for v in s if v > STILL_PX]
    return {"steps": summary(s), "moving_steps": summary(moving), "unchanged": sum(v <= STILL_PX for v in s), "of": len(s),
            "cv_moving": (statistics.pstdev(moving) / statistics.fmean(moving)) if len(moving) > 1 and statistics.fmean(moving) else None}


def signature_changes(signatures):
    """Frames whose pose equals the previous frame's, and the longest run of equal poses."""
    same = sum(a == b for a, b in zip(signatures, signatures[1:]))
    longest = run = 1
    for a, b in zip(signatures, signatures[1:]):
        run = run + 1 if a == b else 1
        longest = max(longest, run)
    return {"repeated": same, "of": max(len(signatures) - 1, 0), "longest_run": longest}


def clip_weights(tracks):
    """{clip: weight} summed over a frame's or update's tracks, the weights as the side logs them."""
    out = {}
    for clip, weight in tracks:
        out[clip] = out.get(clip, 0.0) + weight
    return out


def weight_distance(a, b):
    return sum(abs(a.get(k, 0.0) - b.get(k, 0.0)) for k in set(a) | set(b))


def transition(series, flag_index):
    """The crouch transition from a per-update list of (flag, {clip: weight}, wall_ms): updates and ms from the flag to the first change of any
    weight, and to the steady crouch weight (the clips that carry the weight 20 updates after a second of crouching)."""
    if flag_index is None or flag_index < 1 or flag_index >= len(series):
        return None
    before = series[flag_index - 1][1]
    first_change = next((i for i in range(flag_index, len(series)) if weight_distance(series[i][1], before) > WEIGHT_NEW), None)
    steady_at = min(len(series) - 1, flag_index + 60)
    steady = {k: w for k, w in series[steady_at][1].items() if w > 0.5}
    carried = lambda i: sum(series[i][1].get(k, 0.0) for k in steady)
    settled = next((i for i in range(flag_index, len(series)) if carried(i) >= WEIGHT_SETTLED * sum(steady.values())), None)
    ms = lambda i: None if i is None else series[i][2] - series[flag_index][2]
    return {"flag_update": flag_index, "first_change_updates": None if first_change is None else first_change - flag_index,
            "settled_updates": None if settled is None else settled - flag_index, "first_change_ms": ms(first_change), "settled_ms": ms(settled),
            "steady_clips": sorted(steady), "weights_after": [round(carried(i) / max(sum(steady.values()), 1e-9), 3) for i in range(flag_index, min(flag_index + 24, len(series)))]}


ZOOM_GAP_FRAMES = 8        # frames without a zoom change that end one wheel step's change and start the next


def zoom_segments(zooms):
    """[(first, last)] frame indexes of each run of zoom changes; a gap of ZOOM_GAP_FRAMES unchanged frames splits two runs."""
    moved = [i for i, (a, b) in enumerate(zip(zooms, zooms[1:])) if abs(b - a) > 1e-6]
    segments = []
    for i in moved:
        if segments and i - segments[-1][1] <= ZOOM_GAP_FRAMES:
            segments[-1][1] = i
        else:
            segments.append([i, i])
    return [(a, b + 1) for a, b in segments]


def zoom_stats(zooms, places):
    """The zoom of drawn frames, by run of change (one wheel step each): frames in the run in which the zoom did not move (a zoom applied once per
    update shows as unchanged frames between steps), its steps, back-and-forth jumps, and the frames in which the fixed tile did not move."""
    segments = zoom_segments(zooms)
    if not segments:
        return {"zoom_runs": 0}
    deltas, unchanged, frames, tile_unchanged, run_frames, tile_dx, tile_steps = [], 0, 0, 0, [], [], []
    for first, last in segments:
        window = zooms[first:last + 1]
        d = [b - a for a, b in zip(window, window[1:])]
        deltas += d
        unchanged += sum(abs(v) <= 1e-6 for v in d)
        frames += len(d)
        run_frames.append(len(d))
        if places:
            run_places = places[first:last + 1]
            tile_unchanged += sum(v <= STILL_PX for v in steps(run_places))
            tile_steps += steps(run_places)
            tile_dx += [b[0] - a[0] for a, b in zip(run_places, run_places[1:])]
    return {"zoom_runs": len(segments), "frames_in_runs": frames, "run_frames": run_frames, "zoom_unchanged_in_runs": unchanged,
            "zoom_steps": summary([abs(d) for d in deltas if abs(d) > 1e-6]), "zoom_reversals": reversals(deltas),
            "zoom_values": len({round(z, 6) for z in zooms}), "tile_unchanged_in_runs": tile_unchanged,
            "tile_step_px": summary(tile_steps), "tile_step_cv": (statistics.pstdev(tile_steps) / statistics.fmean(tile_steps)) if tile_steps and statistics.fmean(tile_steps) else None,
            "tile_dx_reversals": reversals(tile_dx)}


FIRST_PASSES = 8           # the passes at the start of a zoom step that the report counts apart from the rest


def zoom_picture_report(trace):
    """The pictures composed inside each zoom step, from the frame trace (`drew`, `picture_age_passes`, `picture_source`): per step the pattern
    (`X` a new picture in that pass, `.` the picture repeated), the share of new pictures in the first FIRST_PASSES passes and in the rest, and
    the age of the new pictures in passes (0 for a moved canvas). With the trace's request numbers it also counts passes whose answered
    request is above the asked one (there must be none). Ours only: the stock draws every frame."""
    zooms = [row["zoom"] for row in trace]
    steps = []
    for first, last in zoom_segments(zooms):
        rows = trace[first + 1:last + 1]      # the passes whose zoom differs from the pass before (the pass before the first change is not in the step)
        composed = [bool(row["drew"]) for row in rows]
        ages = Counter(row.get("picture_age_passes") for row in rows if row["drew"])
        sources = Counter(row.get("picture_source") for row in rows if row["drew"])
        head, rest = composed[:FIRST_PASSES], composed[FIRST_PASSES:]
        steps.append({"zoom": [round(zooms[first], 3), round(zooms[last], 3)], "passes": len(rows),
                      "pattern": "".join("X" if drew else "." for drew in composed),
                      "first_share": round(sum(head) / max(len(head), 1), 3), "rest_share": round(sum(rest) / max(len(rest), 1), 3),
                      "share": round(sum(composed) / max(len(composed), 1), 3),
                      "ages": {str(k): v for k, v in sorted(ages.items(), key=lambda kv: (kv[0] is None, kv[0]))},
                      "sources": dict(sources),
                      "oldest_age": max((age for age in ages if age is not None), default=None)})
    inverted = sum(1 for row in trace if row.get("request_answered") is not None and row["request_answered"] > row.get("request_asked", 0))
    return {"steps": steps, "answered_above_asked": inverted if any("request_asked" in row for row in trace) else None}


# ---------------------------------------------------------------- the normalised frame list

CROUCH_PHASES = ("crouch_in", "stand_up", "crouch_walk")


def clip_step_summary(frames):
    steps_ = clip_time_steps(frames)
    if len(steps_) < 3 or not statistics.fmean(steps_):
        return None
    return {"n": len(steps_), "mean_s": statistics.fmean(steps_), "sd_s": statistics.pstdev(steps_), "cv": statistics.pstdev(steps_) / statistics.fmean(steps_),
            "zero": sum(v == 0 for v in steps_)}


def local_step_cv(steps_):
    """The spread of each step against the mean step of the frames around it (a window of 2 x POSE_STEP_WINDOW + 1). The bones' own pace changes
    over a crouch (the weight ramp is fast at first and slow at the end), which a plain cv counts as unevenness; the step against its neighbours is 1 when the
    frames move the bones evenly and spreads when some frames repeat or jump (the 60 a second pose drawn at 165 Hz: steps 0, 0, x)."""
    ratios = []
    for i in range(POSE_STEP_WINDOW, len(steps_) - POSE_STEP_WINDOW):
        local = statistics.fmean(steps_[i - POSE_STEP_WINDOW:i + POSE_STEP_WINDOW + 1])
        if local > POSE_STEP_NONE:
            ratios.append(steps_[i] / local)
    if len(ratios) < 3:
        return None
    return statistics.pstdev(ratios) / statistics.fmean(ratios)


def pose_step_summary(frames):
    """The distance the drawn bones moved since the frame before (our client's trace note `pose_step`: the summed move and turn of the bones of
    the pose the frame draws, which is the blended pose above 60 Hz): frames with no change at all, and the spread of the step. Needs the note, so it is
    `None` for the stock and for older traces. The clip time step above is the simulation's, which a render-side blend does not change."""
    steps_ = [f["pose_step"] for f in frames[1:] if f.get("pose_step") is not None]
    if len(steps_) < 3 or not statistics.fmean(steps_):
        return None
    return {"n": len(steps_), "mean": statistics.fmean(steps_), "sd": statistics.pstdev(steps_), "cv": statistics.pstdev(steps_) / statistics.fmean(steps_),
            "local_cv": local_step_cv(steps_), "zero": sum(v <= POSE_STEP_NONE for v in steps_)}


def phase_stats(frames):
    """The numbers of one phase of normalised frames {t, sig, update, place, tile}."""
    if len(frames) < 3:
        return None
    dts = [b["t"] - a["t"] for a, b in zip(frames, frames[1:])]
    return {"frames": len(frames), "dt_ms": summary(dts), "frames_same_update": sum(a["update"] == b["update"] for a, b in zip(frames, frames[1:])),
            "pose": signature_changes([f["sig"] for f in frames]), "place_px": step_stats([f["place"] for f in frames]),
            "tile_px": step_stats([f["tile"] for f in frames]), "clip_time_step": clip_step_summary(frames),
            "pose_step": pose_step_summary(frames)}


def main_time(signature):
    """The clip time of the track with the largest weight in a pose signature (clip, time, weight), None for an empty one."""
    return max(signature, key=lambda t: t[2])[1] if signature else None


def clip_time_steps(frames):
    """The change of the main clip's time from frame to frame, where it is the same clip (a loop wrap or a clip change is left out)."""
    out = []
    for a, b in zip(frames, frames[1:]):
        ta, tb = main_time(a["sig"]), main_time(b["sig"])
        if ta is not None and tb is not None and tb >= ta and max(a["sig"], key=lambda t: t[2])[0] == max(b["sig"], key=lambda t: t[2])[0]:
            out.append(tb - ta)
    return out


def split_phases(frames, bounds):
    """bounds: {phase: (t_start, t_end)} in the frames' clock."""
    return {name: phase_stats([f for f in frames if t0 <= f["t"] < t1]) for name, (t0, t1) in bounds.items()}


# ---------------------------------------------------------------- stock side

def read_stock_runs(folder):
    """[run dict] from a `.local/motion/<run>` folder: scenario, repeat, header, frames (pmf), updates (pm), events (ev)."""
    rows = [json.loads(line) for line in (Path(folder) / "mod_output.jsonl").read_text().splitlines() if line.strip()]
    runs, current, counts = [], None, {}
    for row in rows:
        kind = row.get("kind")
        if kind == "pmh":
            counts[row["scn"]] = counts.get(row["scn"], 0) + 1
            current = {"scn": row["scn"], "repeat": counts[row["scn"]], "header": row, "frames": [], "updates": [], "events": []}
            runs.append(current)
        elif current is None:
            continue
        elif kind == "pmf":
            current["frames"].append(row)
        elif kind == "pm":
            current["updates"].append(row)
        elif kind == "ev":
            current["events"].append(row)
        elif kind == "pme":
            current["end"] = row
            current = None
    return runs


def stock_signature(row):
    return tuple((t[1], round(t[2], 6), round(t[3], 4)) for t in row["tr"])


def stock_update_series(run):
    """Per update: (sneaking flag, clip weights, wall ms)."""
    out = []
    for row in run["updates"]:
        flag = (row.get("fl") or {}).get("isSneaking")
        tracks = [(t[2], t[4]) for t in row.get("tr", [])]
        out.append((bool(flag), clip_weights(tracks), row["ms"]))
    return out


def stock_frames(run):
    return [{"t": f["ms"], "sig": stock_signature(f), "update": f["n"], "place": (f["px"], f["py"]), "tile": ((f["tx"] - f["ox"]) / f["z"], (f["ty"] - f["oy"]) / f["z"]), "zoom": f["z"]}
            for f in run["frames"]]


def stock_phase_bounds(run):
    """Crouch scenario phases by the wall time of the updates at which the script changes its keys (updates 60, 150, 240, 390)."""
    by_su = {row["su"]: row["ms"] for row in run["updates"]}
    edges = [by_su.get(u) for u in (60, 150, 240, 390)]
    if None in edges:
        return {}
    return dict(zip(CROUCH_PHASES, zip(edges, edges[1:])))


def stock_case(run):
    frames = stock_frames(run)
    if len(frames) < 3:
        return {"scenario": run["scn"], "repeat": run["repeat"], "error": "no per-frame rows"}
    updates_run = run["frames"][-1]["n"] - run["frames"][0]["n"]
    series = stock_update_series(run)
    flag_index = next((i for i, row in enumerate(series) if row[0]), None)
    result = {"side": "stock", "scenario": run["scn"], "repeat": run["repeat"], "frames": len(frames), "updates": updates_run,
              "frames_per_update": len(frames) / max(updates_run, 1), "whole": phase_stats(frames)}
    if run["scn"].startswith("crouch_"):
        result["phases"] = split_phases(frames, stock_phase_bounds(run))
        result["transition"] = transition(series, flag_index)
    if run["scn"].startswith("keysmode_frame"):
        result["latency"] = stock_latencies(run, series)
    if run["scn"].startswith("zoomframes_"):
        result["zoom"] = zoom_stats([f["zoom"] for f in frames], [f["tile"] for f in frames])
        result["wheel_requests_ms"] = [e["ms"] for e in run["events"] if e.get("ev") == "wheel_req"]
    return result


def stock_frame_weights(row):
    return clip_weights([(t[1], t[3]) for t in row["tr"]])


def stock_latencies(run, series):
    """Real key events: from the script's request (the mod wrote it; the runner's polling and the key tool add tens of ms before the key reaches the
    window, so these are upper bounds the ours side does not carry) to the first update that holds the flag or the moving state, to the first
    update whose clip weights moved, and to the first frame that draws them (ms)."""
    out = []
    for event in [e for e in run["events"] if e.get("ev") == "key_req" and e.get("down")]:
        entry = {"action": f"{event['letter']}:down", "request_ms": event["ms"]}
        rows = run["updates"]
        if event["letter"] == "C":
            update = next((i for i, row in enumerate(series) if row[2] >= event["ms"] and row[0]), None)
        else:
            update = next((i for i, row in enumerate(rows) if row["ms"] >= event["ms"] and (row.get("fl") or {}).get("isPlayerMoving")), None)
        base = next((series[i][1] for i in range(len(series) - 1, -1, -1) if series[i][2] <= event["ms"]), series[0][1])
        change = next((i for i in range(len(series)) if series[i][2] >= event["ms"] and weight_distance(series[i][1], base) > WEIGHT_NEW), None)
        frame = next((f for f in run["frames"] if f["ms"] >= event["ms"] and weight_distance(stock_frame_weights(f), base) > WEIGHT_NEW), None)
        if update is not None:
            entry["flag_or_moving_ms"] = series[update][2] - event["ms"]
        if change is not None:
            entry["first_weight_change_update_ms"] = series[change][2] - event["ms"]
        if frame is not None:
            entry["first_frame_with_changed_weights_ms"] = frame["ms"] - event["ms"]
        out.append(entry)
    return out


# ---------------------------------------------------------------- our side

def read_lines(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def our_update_series(updates):
    """Per update: (sneaking flag, clip weights (node weight times track share), wall ms)."""
    out = []
    for row in updates:
        anim = row.get("anim") or {}
        weights = {}
        for layer in anim.get("layers") or []:
            for node in layer.get("nodes") or []:
                for track in node.get("tracks") or []:
                    weights[track["clip"]] = weights.get(track["clip"], 0.0) + node["weight"] * track["share"]
        out.append((bool(row.get("sneak")), weights, row["t"]))
    return out


def our_signature(update):
    anim = update.get("anim") or {}
    return tuple((track["clip"], round(track["time"], 6), round(node["weight"] * track["share"], 4))
                 for layer in anim.get("layers") or [] for node in layer.get("nodes") or [] for track in node.get("tracks") or [])


ALIGN_TOLERANCE_MS = 15.0


def clock_offset(trace, actions, updates):
    """The trace time minus the script time (ms). With a pointer place of its own per action (crouch_frames.py: x = 300 + 7 k) action k is matched to
    the pass that first shows that place: the offset is the median over the actions, and `matched` counts those within ALIGN_TOLERANCE_MS of it.
    A run made with alternating places falls back to the first held key: the update that first holds it is within one update of the send.
    Returns (offset, matched, of, how)."""
    first_seen = {}
    for frame in trace:
        first_seen.setdefault(round(frame["mouse"][0]), frame["at_ms"])
    offsets = []
    for k, action in enumerate(actions, 1):
        seen = first_seen.get(300 + 7 * k)
        if seen is not None:
            offsets.append((seen - action["marker_s"] * 1000.0, k))
    if len(offsets) >= max(3, len(actions) // 2):
        offset = statistics.median(o for o, _ in offsets)
        return offset, sum(abs(o - offset) <= ALIGN_TOLERANCE_MS for o, _ in offsets), len(actions), "pointer places"
    held = next((row for row in updates if row.get("keys")), None)
    key_action = next((a for a in actions if a["label"].split(":")[1] == "down"), None)
    if held is None or key_action is None:
        return None, 0, len(actions), "none"
    return held["t"] - key_action["sent_s"] * 1000.0, 1, len(actions), "first held key (one update of resolution)"


def note_value(note, key):
    """The number after `key=` in a trace note (`a=1 pose_step=0.02`), None when the note has none."""
    for part in (note or "").split():
        name, _, value = part.partition("=")
        if name == key:
            return float(value)
    return None


def our_frames(trace, updates):
    """The presented passes as normalised frames: the pose is the one of the last update that ran in or before the pass; the place is the camera
    place of the picture (the camera follows the drawn player) in screen pixels (a zoom below 1 magnifies: the picture is the world divided by the zoom, as the stock's camera offsets show); the tile is a fixed square on the screen."""
    ran_in = {row["frame"]: i for i, row in enumerate(updates)}
    current, out = None, []
    tile_square = (10693.5, 9378.5)
    for frame in trace:
        if frame["index"] in ran_in:
            current = ran_in[frame["index"]]
        if not (frame["presented"] and frame.get("picture")) or current is None:
            continue
        cx, cy, zoom = frame["picture"][0], frame["picture"][1], frame["zoom"]
        out.append({"t": frame["at_ms"], "sig": our_signature(updates[current]), "update": current, "zoom": zoom, "pose_step": note_value(frame.get("note"), "pose_step"),
                    "place": (PIXELS_PER_SQUARE_X * (cx - cy) / zoom, PIXELS_PER_SQUARE_Y * (cx + cy) / zoom),
                    "tile": (PIXELS_PER_SQUARE_X * ((tile_square[0] - tile_square[1]) - (cx - cy)) / zoom,
                             PIXELS_PER_SQUARE_Y * ((tile_square[0] + tile_square[1]) - (cx + cy)) / zoom)})
    return out


def action_times(events, offset):
    """{label: trace ms} of each action's send (marker and send are within a few ms)."""
    return {a["label"]: offset + a["sent_s"] * 1000.0 for a in events["actions"]}


def our_phase_bounds(times):
    keys = list(times)
    on = next((k for k in keys if k.startswith("crouch_on:")), None)
    off = next((k for k in keys if k.startswith("crouch_off:")), None)
    on_walk = next((k for k in keys if k.startswith("crouch_on_walk:")), None)
    walk_up = next((k for k in keys if k.startswith("walk:up:")), None)
    if None in (on, off, on_walk, walk_up):
        return {}
    walk_start = min(t for k, t in times.items() if k.startswith("walk:down:"))
    return {"crouch_in": (times[on], times[off]), "stand_up": (times[off], times[on_walk]), "crouch_walk": (walk_start, times[walk_up])}


def our_case(case_dir):
    case_dir = Path(case_dir)
    trace = [r for r in read_lines(case_dir / "trace.jsonl") if r.get("kind") == "frame"]
    updates = [r for r in read_lines(case_dir / "position.jsonl") if r.get("kind") == "update"]
    at = {f["index"]: f["at_ms"] for f in trace}
    updates = [row for row in updates if row["frame"] in at]      # (the last passes of a run may have no trace line)
    for row in updates:      # the position log's clock is not the trace's: an update has the time of the pass it ran in
        row["t"] = at[row["frame"]]
    events = json.loads((case_dir / "events.json").read_text())
    if len(trace) < 10 or not updates:
        return {"side": "ours", "case": case_dir.name, "error": "no frames or updates"}
    offset, matched, of, how = clock_offset(trace, events["actions"], updates)
    if offset is None:
        return {"side": "ours", "case": case_dir.name, "error": "clock alignment failed"}
    times = action_times(events, offset)
    frames = our_frames(trace, updates)
    series = our_update_series(updates)
    first_action, last_action = min(times.values()), max(times.values())
    window = [f for f in frames if first_action - 500 <= f["t"] <= last_action + 1000]
    result = {"side": "ours", "case": case_dir.name, "hz": events.get("hz"), "passes": len(trace), "presented": len(frames), "updates": len(updates),
              "clock_alignment": {"matched": matched, "of": of, "how": how}, "whole": phase_stats(window),
              "ticks_due": {str(k): sum(f["ticks_due"] == k for f in trace) for k in sorted({f["ticks_due"] for f in trace})}}
    if case_dir.name.startswith("crouch_"):
        result["phases"] = split_phases(frames, our_phase_bounds(times))
        on_time = next(t for k, t in times.items() if k.startswith("crouch_on:"))
        flag_index = next((i for i, row in enumerate(series) if row[0] and row[2] >= on_time - 50), None)
        result["transition"] = transition(series, flag_index)
    if case_dir.name.startswith("zoom"):
        result["zoom"] = zoom_stats([f["zoom"] for f in window], [f["tile"] for f in window])
        result["zoom_pictures"] = zoom_picture_report(trace)
    result["latency"] = our_latencies(trace, updates, events, times, series)
    return result


def our_latencies(trace, updates, events, times, series):
    """Key or wheel to the first change, in ms from the script's send (the clock alignment has one pass of resolution)."""
    out = []
    for label, sent in times.items():
        entry = {"action": label, "event_ms": round(sent, 1)}
        if label.startswith(("crouch_on", "crouch_off")):
            want = label.startswith("crouch_on")
            update = next((i for i, row in enumerate(updates) if row["t"] >= sent - 10 and bool(row.get("sneak")) == want), None)
            if update is not None:
                entry["flag_ms"] = round(updates[update]["t"] - sent, 1)
                base = series[max(update - 1, 0)][1]
                change = next((i for i in range(update, len(series)) if weight_distance(series[i][1], base) > WEIGHT_NEW), None)
                if change is not None:
                    entry["first_weight_change_ms"] = round(updates[change]["t"] - sent, 1)
                    frame = next((f for f in trace if f["index"] >= updates[change]["frame"] and f["drew"] and f["presented"]), None)
                    if frame is not None:
                        entry["first_composed_and_presented_pass_ms"] = round(frame["at_ms"] - sent, 1)
        elif label.startswith("walk:down"):
            update = next((row for row in updates if row["t"] >= sent - 10 and row.get("keys")), None)
            if update is not None:
                entry["keys_seen_by_update_ms"] = round(update["t"] - sent, 1)
                start = update["pos"]
                moved = next((row for row in updates if row["t"] >= update["t"] and math.hypot(row["pos"][0] - start[0], row["pos"][1] - start[1]) > 0.002), None)
                changed = next((f for f in trace if moved is not None and f["index"] >= moved["frame"] and f["drew"] and f["presented"]), None)
                if moved is not None:
                    entry["place_moved_update_ms"] = round(moved["t"] - sent, 1)
                if changed is not None:
                    entry["first_composed_pass_after_move_ms"] = round(changed["at_ms"] - sent, 1)
        elif label.startswith("zoom"):
            for f in trace:
                if f["at_ms"] >= sent and abs(f["zoom"] - trace[max(f["index"] - 1, 0)]["zoom"]) > 1e-6:
                    entry["first_zoom_change_ms"] = round(f["at_ms"] - sent, 1)
                    break
        out.append(entry)
    return out


# ---------------------------------------------------------------- output

def show_phase(name, stats, indent="   "):
    if not stats:
        print(f"{indent}{name}: n/a")
        return
    p, pl, ti = stats["pose"], stats["place_px"], stats["tile_px"]
    cv = lambda s: "n/a" if s["cv_moving"] is None else f"{s['cv_moving']:.3f}"
    print(f"{indent}{name}: {stats['frames']} frames, interval {fmt(stats['dt_ms'], 2)}")
    print(f"{indent}   pose equal to the previous frame's {p['repeated']} of {p['of']} (longest run {p['longest_run']}); no new update since the previous frame {stats['frames_same_update']}")
    cs = stats.get("clip_time_step")
    if cs:
        print(f"{indent}   clip time step per frame: mean {cs['mean_s'] * 1000:.2f} ms sd {cs['sd_s'] * 1000:.2f} ms cv {cs['cv']:.3f}; zero steps {cs['zero']} of {cs['n']}")
    ps = stats.get("pose_step")
    if ps:
        print(f"{indent}   drawn bone step per frame: mean {ps['mean']:.5f} sd {ps['sd']:.5f} cv {ps['cv']:.3f}, against its neighbours cv {ps['local_cv']:.3f}; frames with no bone change {ps['zero']} of {ps['n']}")
    print(f"{indent}   place step px: moving {fmt(pl['moving_steps'], 3)} cv {cv(pl)}; unchanged {pl['unchanged']} of {pl['of']}")
    print(f"{indent}   fixed tile step px: moving {fmt(ti['moving_steps'], 3)} cv {cv(ti)}; unchanged {ti['unchanged']} of {ti['of']}")


def show_zoom_pictures(report):
    for step in report["steps"]:
        print(f"   zoom step {step['zoom'][0]} to {step['zoom'][1]}: {step['pattern']}  new {step['share']:.0%} (first {FIRST_PASSES} {step['first_share']:.0%}, rest {step['rest_share']:.0%}); ages {step['ages']}; {step['sources']}")
    if report["answered_above_asked"] is not None:
        print(f"   passes whose answered request is above the asked one: {report['answered_above_asked']}")


def show(case):
    name = case.get("scenario") or case.get("case")
    print(f"== {case['side']} {name}{' #' + str(case['repeat']) if 'repeat' in case else ''}")
    if "error" in case:
        print("   ", case["error"])
        return
    print(f"   frames {case.get('frames', case.get('presented'))}, updates {case['updates']}" +
          (f", frames per update {case['frames_per_update']:.3f}" if "frames_per_update" in case else "") +
          (f", clock alignment by {case['clock_alignment']['how']}: {case['clock_alignment']['matched']} of {case['clock_alignment']['of']}" if "clock_alignment" in case else ""))
    if "ticks_due" in case:
        print(f"   updates due per pass: {case['ticks_due']}")
    if case.get("phases"):
        for phase, stats in case["phases"].items():
            show_phase(phase, stats)
    else:
        show_phase("whole run", case.get("whole"))
    if case.get("transition"):
        t = case["transition"]
        print(f"   crouch transition: flag at update {t['flag_update']}; first weight change {t['first_change_updates']} updates ({t['first_change_ms']} ms), settled 95 % {t['settled_updates']} updates ({t['settled_ms']} ms); clips {t['steady_clips']}")
    if case.get("zoom"):
        print("   zoom:", json.dumps(case["zoom"], separators=(",", ":")))
    if case.get("zoom_pictures"):
        show_zoom_pictures(case["zoom_pictures"])
    for entry in case.get("latency") or []:
        if len(entry) > 2:
            print("   latency", json.dumps(entry))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--stock", action="append", default=[], type=Path, help="a .local/motion/<run> folder (repeatable)")
    parser.add_argument("--ours", type=Path, help="the folder of crouch_frames.py")
    parser.add_argument("--only", default="", help="substring filter on the case name")
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    report = {"note": TOLERANCE_NOTE, "stock": [], "ours": []}
    for folder in args.stock:
        for run in read_stock_runs(folder):
            if args.only in run["scn"]:
                case = stock_case(run)
                case["run"] = folder.name
                report["stock"].append(case)
                show(case)
    if args.ours:
        for case_dir in sorted(p for p in args.ours.iterdir() if p.is_dir() and args.only in p.name):
            case = our_case(case_dir)
            report["ours"].append(case)
            show(case)
    if args.json:
        args.json.write_text(json.dumps(report, indent=1, default=str))
    return 0


if __name__ == "__main__":
    sys.exit(main())
