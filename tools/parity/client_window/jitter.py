#!/usr/bin/env python3
"""How smoothly the camera follows a walking player (roadmap, camera jitter report of 2026-11-07).

Starts `pz-client --frame-trace` on a private hidden display (the helpers of run_client.py: PZR_AUDIO=nosound, scratch home, no sound
socket), holds `d` for a few seconds and reads the trace: the time between passes of the loop, and the step of the camera from one
pass to the next in squares and in screen pixels, for the place the picture was made at (`shown`) and the place the camera was given
afterwards (`followed`). Modes: `single-player` (a world of the client's own) and `connect` (a `pz-server` of this script on a free
port of 127.0.0.1, a scratch folder, no save). A client of the owner is never touched: only the processes this script starts are stopped.

    python3 tools/parity/client_window/jitter.py [--modes single-player,connect] [--seconds 8] [--size 1280x720] [--keys d] [--json FILE]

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
import run_client  # noqa: E402

SETTLE_S = 3.0           # after the window opens and before the key goes down (the world and the first picture)
TRIM_S = 1.0             # the first and last seconds of the held key are left out (start-up of the walk, the stop)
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


def start_server(scratch, port, env):
    cargo_target = run_client.target_dir() / "release" / "pz-server"
    log = open(scratch / "server.log", "w")
    proc = subprocess.Popen([str(cargo_target), "--bind", "127.0.0.1", "--port", str(port)], cwd=run_client.ROOT, env=env,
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


def run_mode(mode, binary, size, seconds, keys, scratch, client_args, profile="faithful"):
    case_dir = scratch / mode
    case_dir.mkdir()
    width, height = size.split("x")
    display = run_client.Display(scratch, (int(width), int(height)))
    env = run_client.client_env(display, scratch)
    server = None
    try:
        extra = ["--size", size, "--profile", profile, "--frame-trace", str(case_dir / "trace.jsonl"), "--timing", str(case_dir / "timing.jsonl"), "--report", str(case_dir / "report.json")]
        extra += client_args
        if mode == "single-player":
            extra.append("--single-player")
        else:
            port = free_port()
            server = start_server(scratch, port, env)
            extra += ["--connect", f"127.0.0.1:{port}", "--user", "ann", "--password", "secret"]
        run_client.require_silent_audio(env, "jitter")
        client = subprocess.Popen([str(binary), *extra], cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"),
                                  stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(SETTLE_S)
        for key in keys:
            run_client.xdo(env, "keydown", key)
        time.sleep(seconds)
        for key in keys:
            run_client.xdo(env, "keyup", key)
        time.sleep(0.5)
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", case_dir)
        if not (case_dir / "trace.jsonl").exists():
            raise RuntimeError(f"{mode}: the client (exit {code}) wrote no trace; its log:\n{(case_dir / 'client.log').read_text()[-1500:]}")
        row = analyse(read_trace(case_dir / "trace.jsonl"))
        row["exit"] = code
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
    parser.add_argument("--check", action="store_true", help="exit 1 when the step of the shown place varies more than BOUNDS allows")
    args = parser.parse_args()
    global GRID_HZ, GRID_MS
    GRID_HZ, GRID_MS = args.grid_hz, 1000.0 / args.grid_hz
    if args.from_trace:
        show(args.from_trace, analyse(read_trace(args.from_trace)) | {"exit": "-"})
        return 0
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = Path(args.binary) if args.binary else run_client.build_client("release")
    subprocess.run(["cargo", "build", "--release", *run_client.MANIFEST, "-p", "pz-server@0.1.0"], cwd=run_client.ROOT, check=True,
                   capture_output=True)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-jitter-"))
    rows, failed = {}, False
    try:
        for mode in args.modes.split(","):
            keys = args.keys or DEFAULT_KEYS[mode]
            rows[mode] = run_mode(mode, binary, args.size, args.seconds, keys.split(","), scratch, args.client_args.split(), args.profile)
            if args.keep:
                shutil.copytree(scratch / mode, Path(args.keep) / mode, dirs_exist_ok=True)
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
