#!/usr/bin/env python3
"""How smoothly the camera follows a walking player (roadmap, camera jitter report of 2026-11-07).

Starts `pz-client --frame-trace` on a private hidden display (the helpers of run_client.py: PZR_AUDIO=nosound, scratch home, no sound
socket), holds `d` for a few seconds and reads the trace: the time between passes of the loop, and the step of the camera from one
pass to the next in squares and in screen pixels, for the place the picture was made at (`shown`) and the place the camera was given
afterwards (`followed`). Modes: `single-player` (a world of the client's own) and `connect` (a `pz-server` of this script on a free
port of 127.0.0.1, a scratch folder, no save). A client of the owner is never touched: only the processes this script starts are stopped.

    python3 tools/parity/client_window/jitter.py [--modes single-player,connect] [--seconds 8] [--size 1280x720] [--keys d] [--json FILE]

`--paced HZ[,HZ...]` runs on a PACED display instead of Xvfb: a headless compositor with a vblank timer at that refresh rate
(`paced_display.py`; the client's Fifo present is released by it), and reads the pass-interval series and the picture series per rate. With
vertical sync every pass must be one refresh interval; `--check` with `--paced` gates on PACED_BOUNDS. `--shuttle S` alternates the held key
between the first key and `d` every S seconds so a long run (`--seconds 600`) stays inside the free ground of the scene.

`--check` exits 1 when the speed the camera shows varies more than the bounds in BOUNDS allow (connect mode), so a harness can gate on it.
"""
import argparse
import json
import math
import os
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import paced_display  # noqa: E402
import run_client  # noqa: E402

SETTLE_S = 3.0           # after the window opens and before the key goes down (the world and the first picture)
TRIM_S = 2.0             # the first and last two seconds of the held key are left out (the start-up curve, which overshoots for 1.3 s at a run, and the stop)
SERVER_WAIT_S = 120
# The picture of a followed player must move at the walking speed of the player plugin's shod player (2.168 squares a second, spec movement-combat M4) on every pass: the speed of
# the place the picture was made at, step over the real time of the pass, varies by at most a tenth of its mean and its mean is within a
# tenth of the walking speed. (Before the fix of 2026-11-07 the held keys also panned the camera, so the mean was far above it.)
WALK_SPEED = 2.168
BOUNDS = {"speed_cv_max": 0.10, "speed_mean_error_max": 0.10}
CHECKED_MODES = ("connect",)  # the picture's smoothness is gated for the connected game only (the single-player one is drawn between whole updates)
# The held keys of each mode: the single-player game has walls (the scene start has one 3.5 tiles north-east), so it walks south-west, which is
# free for 20 tiles; the connected game has no collision.
DEFAULT_KEYS = {"single-player": "a", "connect": "d"}
# The single-player player moves at its gait's steady speed, 2.168 squares a second walking (client-rates G2), once the start-up curve (client-rates
# G4, under a second) is over; the trace leaves out the first and the last second. The mean of the shown speed must be within this share of it.
STEADY_SPEED_TOLERANCE = 0.01
# On a paced display (vertical sync) the loop is paced by the refresh: every pass is one interval, so the series is flat; the picture on the window moves
# in proportion to the time (the scene thread must answer inside the interval). The bounds are the owner's rule of 2026-11-11.
# The picture may be as far off the straight walk as the stock's own whole-pixel offsets are (oracle camsuite3 walking legs: rms up to 0.6, largest up to 3.3).
WARM_UP_MS = 2000.0
# The picture is made for the camera of its pass (age 0) or for one a constant number of passes before it; the swapchain never asks to be configured again
# while the player moves (Suboptimal, Outdated); the parts of the scene thread's answer (mailbox wait, preparing, one lap per stage, finishing) add up to
# the answer within 5 percent.
PACED_BOUNDS = {"dt_sd_ms_max": 0.1, "dt_over_intervals_max": 1.5, "unchanged_share_max": 0.0, "picture_residual_rms_px_max": 0.7, "picture_residual_max_px_max": 3.3,
                "picture_age_range_max": 1, "acquire_not_success_max": 0, "answer_unaccounted_share_max": 0.05}
DT_EDGES_MS = (8, 12, 15, 17.5, 20, 25, 33, 50, 100)


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def read_trace(path):
    lines = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    return [line for line in lines if line.get("kind") == "frame"]


def pixels(place):
    return (64.0 * (place[0] - place[1]), 32.0 * (place[0] + place[1]))


WALK_STEP_MAX_SQUARES = 0.1   # a step of the followed place larger than this is a jump (the spawn), not walking


def moving_window(frames):
    """The passes from the first to the last step of the followed place that is a walking step, trimmed at both ends."""
    walking = [f["index"] for a, f in zip(frames, frames[1:])
               if 0 < math.hypot(f["followed"][0] - a["followed"][0], f["followed"][1] - a["followed"][1]) < WALK_STEP_MAX_SQUARES]
    if len(walking) < 10:
        return []
    first, last = frames[walking[0]]["at_ms"] + TRIM_S * 1000, frames[walking[-1]]["at_ms"] - TRIM_S * 1000
    return [f for f in frames if first <= f["at_ms"] <= last]


def spread(values):
    if not values:
        return {}
    mean = statistics.fmean(values)
    sd = statistics.pstdev(values)
    return {"n": len(values), "mean": mean, "sd": sd, "cv": sd / mean if mean else float("nan"), "min": min(values), "max": max(values)}


def steps(frames, key, to_pixels=False):
    places = [(pixels(f[key]) if to_pixels else (f[key][0], f[key][1])) for f in frames]
    return [math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(places, places[1:])]


def histogram(values):
    counts = [0] * (len(DT_EDGES_MS) + 1)
    for value in values:
        counts[sum(value >= edge for edge in DT_EDGES_MS)] += 1
    labels = [f"<{DT_EDGES_MS[0]}"] + [f"{a}-{b}" for a, b in zip(DT_EDGES_MS, DT_EDGES_MS[1:])] + [f">={DT_EDGES_MS[-1]}"]
    return dict(zip(labels, counts))


GRID_HZ = 60.0            # the display the screen is read as (--grid-hz): what is on the screen is looked at once per refresh
GRID_MS = 1000.0 / GRID_HZ


def on_screen_places(window):
    """The picture's camera as a display of GRID_HZ shows it: at each refresh, the picture of the latest pass that put one on the window."""
    shown = [(f["at_ms"], f["picture"]) for f in window if f["presented"] and f.get("picture")]
    if len(shown) < 2:
        return []
    places, index, t = [], 0, shown[0][0]
    while t <= shown[-1][0]:
        while index + 1 < len(shown) and shown[index + 1][0] <= t:
            index += 1
        places.append(shown[index][1])
        t += GRID_MS
    return places


def grid_steps(places, to_pixels=False):
    points = [(pixels(p) if to_pixels else (p[0], p[1])) for p in places]
    return [math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(points, points[1:])]


def analyse(frames):
    window = moving_window(frames)
    drawn = [f for f in window if f["drew"]]
    result = {"frames": len(frames), "moving_frames": len(window), "drawn_frames": len(drawn)}
    if len(window) < 10:
        return result
    result["dt_ms"] = spread([f["dt_ms"] for f in window])
    result["dt_histogram"] = histogram([f["dt_ms"] for f in window])
    result["ticks_due"] = {str(n): sum(f["ticks_due"] == n for f in window) for n in sorted({f["ticks_due"] for f in window})}
    for key in ("shown", "followed"):
        result[f"{key}_step_squares"] = spread(steps(window, key))
        result[f"{key}_step_pixels"] = spread(steps(window, key, True))
    refreshes = on_screen_places(window)
    result["screen_refreshes"] = len(refreshes)
    result["screen_step_squares"] = spread(grid_steps(refreshes))
    result["screen_step_pixels"] = spread(grid_steps(refreshes, True))
    result["screen_stalled_refreshes"] = sum(step == 0 for step in grid_steps(refreshes))
    result["presented_passes"] = sum(f["presented"] for f in window)
    # On a display that shows every pass (vertical sync, or a limit set to the display's rate) each presented pass is one refresh: the
    # picture of one refresh against the picture of the one before it.
    shown = [f for f in window if f["presented"] and f.get("picture")]
    pairs = list(zip(shown, shown[1:]))
    moved = [math.hypot(*(b - a for a, b in zip(pixels(x["picture"]), pixels(y["picture"])))) for x, y in pairs]
    result["refresh_step_pixels"] = spread(moved)
    result["refresh_unchanged"] = sum(step == 0 for step in moved)
    result["refresh_speed_px_per_s"] = spread([m / ((y["at_ms"] - x["at_ms"]) / 1000) for m, (x, y) in zip(moved, pairs) if y["at_ms"] > x["at_ms"]])
    # The speed the camera shows on each pass: step over the real time of the pass, in squares per second.
    speeds = [s / (f["dt_ms"] / 1000) for s, f in zip(steps(window, "shown"), window[1:]) if f["dt_ms"] > 0]
    result["shown_speed_squares_per_s"] = spread(speeds)
    return result


def line_residuals(times_s, values):
    """The distances of `values` from the straight line through them against `times_s` (a walk at a steady speed is one: whatever is off it
    is judder, a pass that stood still or ran ahead)."""
    if len(values) < 3:
        return []
    slope, intercept = statistics.linear_regression(times_s, values)
    return [v - (slope * t + intercept) for t, v in zip(times_s, values)]


def residual_summary(frames, key):
    """Rms and largest distance, in screen pixels, of the place of `key` of each presented pass from the straight line of the walk (the
    two screen axes separately)."""
    shown = [f for f in frames if f["presented"] and f.get(key)]
    if len(shown) < 10:
        return {}
    times = [f["at_ms"] / 1000 for f in shown]
    axes = list(zip(*[pixels(f[key]) for f in shown]))
    per_axis = [line_residuals(times, list(axis)) for axis in axes]
    distances = [math.hypot(*pair) for pair in zip(*per_axis)]
    return {"rms": math.sqrt(statistics.fmean(d * d for d in distances)), "max": max(distances)}


def offsets_residual(frames):
    """Rms and largest distance, in pixels, of the camera's whole-pixel offsets of each pass from the straight line of the walk: what the stock's
    own offsets show (walking, oracle camsuite3 `f_walk_n` and `f_walk_e`: rms 0.4 to 0.6, largest 0.6 to 3.1)."""
    seen = [f for f in frames if f.get("offsets")]
    if len(seen) < 10:
        return {}
    times = [f["at_ms"] / 1000 for f in seen]
    per_axis = [line_residuals(times, [f["offsets"][axis] for f in seen]) for axis in (0, 1)]
    distances = [math.hypot(*pair) for pair in zip(*per_axis)]
    return {"rms": math.sqrt(statistics.fmean(d * d for d in distances)), "max": max(distances)}


def in_motion_dts(frames):
    """The intervals between passes while the player is moving, over the whole run (every leg of a shuttle): a pass counts when the place the
    camera follows differs from the one before it and the same held for the pass before. An idle window on the paced display is not trusted: the
    compositor skips its pacing for frames that do not change (see spec/render/window-pacing.md, question render.window.pacing.control.001)."""
    moving = [a["followed"] != b["followed"] for a, b in zip(frames, frames[1:])]
    first_drawn = next((f["at_ms"] for f in frames if f["drew"]), 0.0)
    return [f["dt_ms"] for f, now, before in zip(frames[2:], moving[1:], moving) if now and before and f["at_ms"] > first_drawn + WARM_UP_MS]


def analyse_paced(frames, hz, first_leg_s=None):
    """What a paced display (vertical sync at `hz`) shows: the series of pass intervals, and how the picture moves from refresh to refresh.

    Every pass of a paced loop is one refresh interval, so `dt_ms` is flat; a presented pass whose picture is the one before (`unchanged`)
    is a refresh that shows no motion, and the distance of the picture's place from the straight line of the walk is the judder in pixels."""
    interval = 1000.0 / hz
    window = moving_window(frames)
    if first_leg_s and window:
        window = [f for f in window if f["at_ms"] <= window[0]["at_ms"] + first_leg_s * 1000]
    row = {"hz": hz, "interval_ms": interval, "passes": len(frames), "moving_passes": len(window)}
    # The first seconds after the first picture fill the swapchain's queue (passes of 2 ms) and are left out.
    first_drawn = next((f["at_ms"] for f in frames if f["drew"]), 0.0)
    dts = [f["dt_ms"] for f in frames if f["at_ms"] > first_drawn + WARM_UP_MS and f["dt_ms"] < 1000]
    if dts:
        row["dt_all"] = spread(dts) | {"over_1_5": sum(d > 1.5 * interval for d in dts), "over_1_1": sum(d > 1.1 * interval for d in dts)}
        row["dt_all_ordered"] = sorted(dts)[-5:]
    motion = in_motion_dts(frames)
    if motion:
        row["dt_motion"] = spread(motion) | {"over_1_5": sum(d > 1.5 * interval for d in motion), "over_1_1": sum(d > 1.1 * interval for d in motion),
                                             "longest_five": sorted(motion)[-5:]}
    if len(window) < 10:
        return row
    wdts = [f["dt_ms"] for f in window[1:]]
    row["dt_moving"] = spread(wdts) | {"over_1_5": sum(d > 1.5 * interval for d in wdts)}
    shown = [f for f in window if f["presented"] and f.get("picture")]
    pairs = list(zip(shown, shown[1:]))
    moved = [math.hypot(*(b - a for a, b in zip(pixels(x["picture"]), pixels(y["picture"])))) for x, y in pairs]
    row["presented"] = len(shown)
    row["drew_share"] = sum(f["drew"] for f in window) / len(window)
    row["picture_unchanged"] = sum(step == 0 for step in moved)
    row["unchanged_share"] = row["picture_unchanged"] / len(moved) if moved else float("nan")
    row["picture_step_px"] = spread(moved)
    row["picture_speed_px_per_s"] = spread([m / ((y["at_ms"] - x["at_ms"]) / 1000) for m, (x, y) in zip(moved, pairs) if y["at_ms"] > x["at_ms"]])
    row["picture_residual_px"] = residual_summary(window, "picture")
    row["shown_residual_px"] = residual_summary(window, "shown")
    row["offsets_residual_px"] = offsets_residual(window)
    lag = [math.hypot(*(a - b for a, b in zip(pixels(f["shown"]), pixels(f["picture"])))) for f in shown]
    row["picture_lag_px"] = spread(lag)
    ages = [f["picture_age_passes"] for f in shown if f.get("picture_age_passes") is not None]
    if ages:
        row["picture_age_passes"] = spread(ages) | {"range": max(ages) - min(ages)}
        row["canvas_age_passes"] = spread([f["canvas_age_passes"] for f in shown if f.get("canvas_age_passes") is not None])
        row["picture_source"] = {name: sum(f.get("picture_source") == name for f in shown) for name in sorted({f.get("picture_source") for f in shown}, key=str)}
    row["acquire"] = {name: sum(f.get("acquire") == name for f in window) for name in sorted({f.get("acquire") for f in window}, key=str)}
    for name in ("acquire_ms", "blit_ms", "present_ms"):
        values = [f[name] for f in window if f.get(name) is not None]
        if values:
            row[name] = spread(values)
    row["ticks_due"] = {str(n): sum(f["ticks_due"] == n for f in window) for n in sorted({f["ticks_due"] for f in window})}
    return row


def answer_parts(timing_path):
    """The parts of the scene thread's answers from the timing log's summary: name -> mean ms, the whole, and the share no part covers."""
    for line in Path(timing_path).read_text().splitlines():
        if '"kind":"summary"' in line:
            parts = json.loads(line).get("answer_parts_ms")
            if parts:
                return {"means": {p["name"]: p.get("mean") for p in parts["parts"]}, "unaccounted_share_mean": parts["unaccounted_share_mean"]}
    return None


def show_paced(mode, row):
    print(f"== {mode} paced at {row['hz']} Hz (interval {row['interval_ms']:.3f} ms): {row['passes']} passes, {row.get('moving_passes', 0)} while moving")
    d = row.get("dt_motion")
    if d:
        print(f"   pass interval (player moving, every leg): {d['n']} passes, mean {d['mean']:.3f} sd {d['sd']:.3f} min {d['min']:.3f} max {d['max']:.3f} ms; over 1.1 intervals {d['over_1_1']}, over 1.5 {d['over_1_5']}")
    d = row.get("dt_all")
    if d:
        print(f"   pass interval (all): mean {d['mean']:.3f} sd {d['sd']:.3f} min {d['min']:.3f} max {d['max']:.3f} ms; over 1.1 intervals {d['over_1_1']}, over 1.5 {d['over_1_5']}; longest five {[round(v, 1) for v in row['dt_all_ordered']]}")
    if "dt_moving" not in row:
        print("   no walking seen in the trace")
        return
    d = row["dt_moving"]
    print(f"   pass interval (moving): mean {d['mean']:.3f} sd {d['sd']:.3f} min {d['min']:.3f} max {d['max']:.3f} ms; over 1.5 intervals {d['over_1_5']}; passes that drew a new picture {row['drew_share'] * 100:.1f} %")
    p, v = row["picture_step_px"], row["picture_speed_px_per_s"]
    print(f"   picture per presented pass ({row['presented']}): step mean {p['mean']:.2f} px sd {p['sd']:.2f} min {p['min']:.2f} max {p['max']:.2f}; unchanged {row['picture_unchanged']} ({row['unchanged_share'] * 100:.1f} %); speed cv {v['cv']:.3f}")
    r, q, g = row["picture_residual_px"], row["shown_residual_px"], row["picture_lag_px"]
    print(f"   distance from the straight walk: picture rms {r['rms']:.2f} max {r['max']:.2f} px, camera of the pass rms {q['rms']:.2f} max {q['max']:.2f} px; the pass's whole-pixel offsets rms {row['offsets_residual_px']['rms']:.2f} max {row['offsets_residual_px']['max']:.2f} px (the stock's own: rms 0.4 to 0.6, max 0.6 to 3.1); picture behind the camera of its pass by {g['mean']:.1f} px (max {g['max']:.1f}); updates due per pass {row['ticks_due']}")


def show_paced_extras(row):
    if "picture_age_passes" in row:
        a, c = row["picture_age_passes"], row["canvas_age_passes"]
        print(f"   picture age {a['mean']:.2f} passes (range {a['range']}); canvas age mean {c['mean']:.1f} max {c['max']:.0f}; pictures from {row['picture_source']}")
    print(f"   swapchain answers while moving {row['acquire']}; acquire mean {row['acquire_ms']['mean']:.3f} max {row['acquire_ms']['max']:.2f} ms, blit {row['blit_ms']['mean']:.3f}, present {row['present_ms']['mean']:.3f} ms" if "acquire_ms" in row else "")
    parts = row.get("answer_parts")
    if parts:
        means = ", ".join(f"{name} {mean:.2f}" for name, mean in parts["means"].items())
        print(f"   scene answer (mean ms): {means}; no part covers {parts['unaccounted_share_mean'] * 100:.2f} % of it")


def check_paced(row):
    """The failures of a paced row against PACED_BOUNDS, as text lines."""
    failures = []
    age = row.get("picture_age_passes")
    if age and age["range"] > PACED_BOUNDS["picture_age_range_max"]:
        failures.append(f"the picture age varies over {age['range']} passes, limit {PACED_BOUNDS['picture_age_range_max']}")
    bad_acquire = sum(count for name, count in row.get("acquire", {}).items() if name not in ("success", "None"))
    if bad_acquire > PACED_BOUNDS["acquire_not_success_max"]:
        failures.append(f"{bad_acquire} presents did not get a plain success from the swapchain: {row['acquire']}")
    parts = row.get("answer_parts")
    if parts and parts["unaccounted_share_mean"] > PACED_BOUNDS["answer_unaccounted_share_max"]:
        failures.append(f"the parts of the scene answer leave {parts['unaccounted_share_mean'] * 100:.1f} % of it uncovered")
    d = row.get("dt_motion", {})
    if not d or d["sd"] > PACED_BOUNDS["dt_sd_ms_max"]:
        failures.append(f"the pass interval has sd {d.get('sd')} ms, limit {PACED_BOUNDS['dt_sd_ms_max']}")
    if d and d["over_1_5"] > 0:
        failures.append(f"{d['over_1_5']} passes took over {PACED_BOUNDS['dt_over_intervals_max']} intervals")
    if row.get("unchanged_share", 1) > PACED_BOUNDS["unchanged_share_max"]:
        failures.append(f"{row.get('unchanged_share', 1) * 100:.1f} % of the presented pictures show no motion")
    r = row.get("picture_residual_px", {})
    if not r or r["rms"] > PACED_BOUNDS["picture_residual_rms_px_max"] or r["max"] > PACED_BOUNDS["picture_residual_max_px_max"]:
        failures.append(f"the picture is off the straight walk by rms {r.get('rms')} and up to {r.get('max')} px (limits {PACED_BOUNDS['picture_residual_rms_px_max']} and {PACED_BOUNDS['picture_residual_max_px_max']}, the stock's own rounding)")
    return failures


def start_server(scratch, port, env):
    cargo_target = run_client.target_dir() / "release" / "pz-server"
    log = open(scratch / "server.log", "w")
    proc = subprocess.Popen([str(cargo_target), "-ip", "127.0.0.1", "-port", str(port)], cwd=run_client.ROOT, env=env,
                            stdout=log, stderr=subprocess.STDOUT)
    deadline = time.time() + SERVER_WAIT_S
    while time.time() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(f"pz-server exited with {proc.returncode}; see {scratch / 'server.log'}")
        if "listening" in (scratch / "server.log").read_text():
            return proc
        time.sleep(0.2)
    proc.kill()
    raise RuntimeError("pz-server did not report listening")


def hold_keys(env, keys, seconds, shuttle):
    """Holds `keys` for `seconds`; with `shuttle` the direction key (the first) and `d` take turns every `shuttle` seconds (the modifiers stay held)."""
    if not shuttle:
        for key in keys:
            run_client.xdo(env, "keydown", key)
        time.sleep(seconds)
        for key in keys:
            run_client.xdo(env, "keyup", key)
        return
    direction, modifiers = keys[0], keys[1:]
    for key in modifiers:
        run_client.xdo(env, "keydown", key)
    end, current, turn = time.time() + seconds, direction, 0
    while time.time() < end:
        run_client.xdo(env, "keydown", current)
        time.sleep(min(shuttle, max(0.0, end - time.time())))
        run_client.xdo(env, "keyup", current)
        turn += 1
        current = "d" if turn % 2 else direction
    for key in modifiers:
        run_client.xdo(env, "keyup", key)


def run_mode(mode, binary, size, seconds, keys, scratch, client_args, profile="faithful", paced_hz=None, shuttle=None):
    case_dir = scratch / (f"{mode}-{paced_hz}hz" if paced_hz else mode)
    case_dir.mkdir()
    width, height = size.split("x")
    display = (paced_display.PacedDisplay(scratch, (int(width), int(height)), paced_hz) if paced_hz
               else run_client.Display(scratch, (int(width), int(height))))
    env = run_client.client_env(display, scratch)
    server = None
    try:
        extra = ["-nosound", "pzr", "--window", size, "--profile", profile, "--frame-trace", str(case_dir / "trace.jsonl"), "--timing", str(case_dir / "timing.jsonl"), "--report", str(case_dir / "report.json")]
        if mode == "single-player":
            extra.append("play")
        else:
            port = free_port()
            server = start_server(scratch, port, env)
            extra += ["connect", f"127.0.0.1:{port}", "--user", "ann", "--password", "secret"]
        extra += client_args
        run_client.require_silent_audio(env, "jitter")
        client = subprocess.Popen([str(binary), *extra], cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"),
                                  stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(SETTLE_S)
        hold_keys(env, keys, seconds, shuttle)
        time.sleep(0.5)
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", case_dir)
        if not (case_dir / "trace.jsonl").exists():
            raise RuntimeError(f"{mode}: the client (exit {code}) wrote no trace; its log:\n{(case_dir / 'client.log').read_text()[-1500:]}")
        frames = read_trace(case_dir / "trace.jsonl")
        row = analyse(frames)
        row["exit"] = code
        if paced_hz:
            row["paced"] = analyse_paced(frames, paced_hz, shuttle - 2 if shuttle else None)
            row["paced"]["answer_parts"] = answer_parts(case_dir / "timing.jsonl")
        return row
    finally:
        if server is not None:
            server.send_signal(signal.SIGTERM)
            try:
                server.wait(timeout=15)
            except subprocess.TimeoutExpired:
                server.kill()
        display.stop()


def show(mode, row):
    print(f"== {mode} (exit {row.get('exit')}): {row['moving_frames']} passes while walking, {row['drawn_frames']} drew")
    if "dt_ms" not in row:
        print("   no walking seen in the trace")
        return
    d = row["dt_ms"]
    print(f"   dt ms: mean {d['mean']:.2f} sd {d['sd']:.2f} min {d['min']:.2f} max {d['max']:.2f}; histogram {row['dt_histogram']}; updates due per pass {row['ticks_due']}")
    for key in ("shown", "followed"):
        s, p = row[f"{key}_step_squares"], row[f"{key}_step_pixels"]
        print(f"   {key:8} step: mean {s['mean']:.5f} sq sd {s['sd']:.5f} cv {s['cv']:.3f} min {s['min']:.5f} max {s['max']:.5f}"
              f" | {p['mean']:.2f} px sd {p['sd']:.2f} min {p['min']:.2f} max {p['max']:.2f}")
    p, q = row["screen_step_squares"], row["screen_step_pixels"]
    print(f"   ON SCREEN per {GRID_HZ:g} Hz refresh ({row['screen_refreshes']}; ideal {WALK_SPEED * 64 * math.sqrt(2) / GRID_HZ:.2f} px): mean {p['mean']:.5f} sq sd {p['sd']:.5f} cv {p['cv']:.3f} min {p['min']:.5f} max {p['max']:.5f}"
          f" | {q['mean']:.2f} px sd {q['sd']:.2f} min {q['min']:.2f} max {q['max']:.2f}; stalled refreshes {row['screen_stalled_refreshes']}; presented passes {row['presented_passes']}")
    r, rv = row["refresh_step_pixels"], row["refresh_speed_px_per_s"]
    print(f"   PER PRESENTED PASS ({row['presented_passes']}): picture step mean {r['mean']:.2f} px sd {r['sd']:.2f} min {r['min']:.2f} max {r['max']:.2f}; unchanged {row['refresh_unchanged']};"
          f" speed {rv['mean']:.1f} px/s sd {rv['sd']:.1f} cv {rv['cv']:.3f} (ideal {WALK_SPEED * 64 * math.sqrt(2):.1f})")
    v = row["shown_speed_squares_per_s"]
    print(f"   shown speed: mean {v['mean']:.3f} sq/s sd {v['sd']:.3f} min {v['min']:.3f} max {v['max']:.3f}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--modes", default="single-player,connect")
    parser.add_argument("--seconds", type=float, default=8.0)
    parser.add_argument("--size", default="1280x720")
    parser.add_argument("--keys", default=None, help="X key names held together, e.g. a,Shift_L (default: a for single-player, which is free of walls from the scene start, and d for connect)")
    parser.add_argument("--steady-speed", type=float, default=WALK_SPEED, help="the speed the held keys make after the start-up curve, for --check (default: the walk; run 4.219 with Shift_L, sprint 5.2734 with Alt_L)")
    parser.add_argument("--profile", default="faithful", help="the render profile (faithful-cosmetic is the player default: the 3D body is drawn)")
    parser.add_argument("--json", default=None)
    parser.add_argument("--keep", default=None, help="copy the traces and logs of each mode to this folder")
    parser.add_argument("--client-args", default="", help="more options for the client, e.g. --idle-rest")
    parser.add_argument("--from-trace", default=None, help="only analyse this trace file (no run)")
    parser.add_argument("--binary", default=None, help="a client binary to run instead of the release build (to compare two builds)")
    parser.add_argument("--grid-hz", type=float, default=60.0, help="read the screen as a display of this refresh rate (default 60)")
    parser.add_argument("--paced", default=None, help="run on a paced display (paced_display.py) at these refresh rates, e.g. 60,72,144, and read the pass-interval and picture series")
    parser.add_argument("--shuttle", type=float, default=None, help="alternate the direction key and d every this many seconds (long runs)")
    parser.add_argument("--check", action="store_true", help="exit 1 when the step of the shown place varies more than BOUNDS allows (with --paced: than PACED_BOUNDS allows)")
    args = parser.parse_args()
    global GRID_HZ, GRID_MS
    GRID_HZ, GRID_MS = args.grid_hz, 1000.0 / args.grid_hz
    paced_rates = [int(hz) for hz in args.paced.split(",")] if args.paced else [None]
    if args.from_trace:
        frames = read_trace(args.from_trace)
        show(args.from_trace, analyse(frames) | {"exit": "-"})
        if args.paced:
            show_paced(args.from_trace, analyse_paced(frames, paced_rates[0], args.shuttle - 2 if args.shuttle else None))
        return 0
    for tool in ("xdotool", "gamescope" if args.paced else "Xvfb"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = Path(args.binary) if args.binary else run_client.build_client("release")
    if "connect" in args.modes:
        subprocess.run(["cargo", "build", "--release", *run_client.MANIFEST, "-p", "pz-server@0.1.0"], cwd=run_client.ROOT, check=True,
                       capture_output=True)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-jitter-"))
    rows, failed = {}, False
    try:
        for mode, paced_hz in [(m, hz) for m in args.modes.split(",") for hz in paced_rates]:
            keys = args.keys or DEFAULT_KEYS[mode]
            name = f"{mode}@{paced_hz}Hz" if paced_hz else mode
            case = f"{mode}-{paced_hz}hz" if paced_hz else mode
            rows[name] = run_mode(mode, binary, args.size, args.seconds, keys.split(","), scratch, args.client_args.split(), args.profile,
                                  paced_hz, args.shuttle)
            if args.keep:
                shutil.copytree(scratch / case, Path(args.keep) / case, dirs_exist_ok=True)
            if paced_hz:
                show_paced(name, rows[name]["paced"])
                show_paced_extras(rows[name]["paced"])
                if args.check:
                    for line in check_paced(rows[name]["paced"]):
                        print(f"   FAIL: {line}")
                        failed = True
                continue
            show(mode, rows[mode])
            speed = rows[mode].get("shown_speed_squares_per_s", {})
            if args.check and mode == "single-player":
                mean = speed.get("mean")
                if mean is None or abs(mean - args.steady_speed) > STEADY_SPEED_TOLERANCE * args.steady_speed:
                    print(f"   FAIL: the shown speed is {mean} squares a second, the keys make {args.steady_speed} after the start-up curve")
                    failed = True
            if args.check and mode in CHECKED_MODES:
                cv, mean = speed.get("cv"), speed.get("mean")
                if cv is None or not cv <= BOUNDS["speed_cv_max"]:
                    print(f"   FAIL: the shown speed varies by {cv} of its mean, limit {BOUNDS['speed_cv_max']}")
                    failed = True
                if mean is None or abs(mean - WALK_SPEED) > BOUNDS["speed_mean_error_max"] * WALK_SPEED:
                    print(f"   FAIL: the shown speed is {mean} squares a second, the walk is {WALK_SPEED}")
                    failed = True
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
