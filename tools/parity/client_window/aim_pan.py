#!/usr/bin/env python3
"""The aim pan of the LIVE client against the stock's (camera spec P1 to P5, P8; ledger rows camera.pan.*).

Starts `pz-client pzr play --frame-trace` on a private hidden display (the helpers of run_client.py: PZR_AUDIO=nosound, scratch home), sets the zoom with the zoom keys, then holds the right
mouse button with the pointer at known offsets (xdotool), releases it and waits for the pan to glide back. The frame trace holds, for
every pass of the loop, the pan, the offsets, the zoom, the pointer and the button the camera had (`CameraFrame`). Each run is read
against the stock's model of the pan (tests/oracle/camera/common.py `aim_pan_target` with the approach `0.6875 * zoom * dt` and the return
`6.875 * dt`, dt the wall clock in whole milliseconds), the model that reproduces the stock trace `camsuite3` to 0.2 to 0.4 units a frame
(tests/oracle/camera/check_pan.py, crates/plugins/runtime/camera/tests/oracle_replay.rs).

    python3 tools/parity/client_window/aim_pan.py [--zooms 0.5,1,2] [--rates 60,144] [--check] [--json FILE]

Per run it prints: the model's difference from the live pan per pass (max and mean, units of the zoomed picture), the measured approach
rate over `0.6875 zoom dt` and return rate over `6.875 dt` (the stock: 0.686 to 0.688 and 6.88 to 6.92), the offsets the picture was asked
for against the offsets the camera published, the time the picture on the screen is behind the camera, and the same for a held walk key.
`--check` exits 1 when a bound of BOUNDS is exceeded.
"""
import argparse
import json
import math
import statistics
import subprocess
import sys
import tempfile
import time
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[2] / "tests" / "oracle" / "camera"))
import run_client  # noqa: E402
from common import aim_pan_target  # noqa: E402

SETTLE_S = 4.0
HOLD_S = 3.5
GLIDE_S = 2.5
ZOOM_SETTLE_S = 2.0
# Pointer positions as fractions of the window: past the dead zone to the right, to the top, diagonal, and inside the dead zone (the
# dead zone reaches a third of the width from the centre along the long axis).
POINTERS = ((0.97, 0.5), (0.5, 0.03), (0.85, 0.9), (0.75, 0.5), (0.8, 0.5), (0.86, 0.5), (0.92, 0.5))
ZOOM_KEYS = {0.5: ["equal", "equal"], 1.0: [], 2.0: ["minus"] * 4}
SIZES = {60: (1280, 720), 144: (640, 360)}
# The stock trace against the same model: worst frame 17 units, mean 0.4 (replay bounds 20 and 1.0). The live pan differs from the model
# by the clock's millisecond at a pass boundary and the one-frame flag lag at press and release, so the bounds are the replay's, scaled to
# the pan of the run: a share of the largest pan.
BOUNDS = {"worst_share": 0.05, "mean_share": 0.002, "rate_error": 0.05, "offset_unit": 1, "picture_behind_ms": 80}
PLAYER_WALK_KEY = "d"


def read_trace(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if '"frame"' in line]


def viewport_of(size):
    return {"width": size[0], "height": size[1]}


def model_pan(frames, size, lag):
    """The stock's pan model over the passes: the pan after each pass. `lag` passes old button state, as the oracle's data show."""
    width, height = size
    pan = [0.0, 0.0]
    out, last_ms = [], None
    for i, f in enumerate(frames):
        ms = int(f["at_ms"])
        dt = 1 / 110 if last_ms is None else (ms - last_ms) / 1000.0
        last_ms = ms
        aim = frames[max(0, i - lag)]["aim_input"]
        mx, my = f["mouse"]
        if aim:
            tx, ty = aim_pan_target(mx, my, width, height)
            k = min(1.0, 0.6875 * f["zoom"] * dt)
            pan = [pan[0] + (tx - pan[0]) * k, pan[1] + (ty - pan[1]) * k]
        else:
            k = min(1.0, 6.875 * dt)
            pan = [0.0 if abs(v - v * k) < 0.001 else v - v * k for v in pan]
        out.append((int(pan[0]), int(pan[1])))
    return out


def compare_to_model(frames, size, lag):
    model = model_pan(frames, size, lag)
    diffs = [max(abs(m[0] - f["pan"][0]), abs(m[1] - f["pan"][1])) for m, f in zip(model, frames)]
    return {"worst": max(diffs), "mean": statistics.fmean(diffs), "largest_pan": max(max(abs(f["pan"][0]), abs(f["pan"][1])) for f in frames)}


def rates(frames, size):
    """Measured approach fraction over (0.6875 zoom dt) and return fraction over (6.875 dt), the way check_pan.py measures them."""
    width, height = size
    approach, back = [], []
    last_ms = None
    for a, b in zip(frames, frames[1:]):
        dt = (int(b["at_ms"]) - int(a["at_ms"])) / 1000.0
        if dt <= 0:
            continue
        if b["aim_input"] and a["aim_input"]:
            tx, ty = aim_pan_target(*b["mouse"], width, height)
            target = tx if abs(tx) >= abs(ty) else ty
            axis = 0 if abs(tx) >= abs(ty) else 1
            if abs(target) > 200 and 50 < abs(a["pan"][axis]) < 0.7 * abs(target) and abs(target - a["pan"][axis]) > 1:
                approach.append((b["pan"][axis] - a["pan"][axis]) / (target - a["pan"][axis]) / (0.6875 * b["zoom"] * dt))
        elif not b["aim_input"] and not a["aim_input"]:
            axis = 0 if abs(a["pan"][0]) >= abs(a["pan"][1]) else 1
            if abs(a["pan"][axis]) > 30:
                back.append(abs((b["pan"][axis] - a["pan"][axis]) / a["pan"][axis]) / (6.875 * dt))
    return (statistics.fmean(approach) if approach else None, statistics.fmean(back) if back else None)


def drawn_offsets(place, zoom, size):
    x, y, level = place
    wx = 64.0 * (x - y)
    wy = 32.0 * (x + y) - 192.0 * level
    return (math.trunc(wx - size[0] * zoom / 2), math.trunc(wy - size[1] * zoom / 2 - 56))


def offset_difference(frames, size):
    """The camera asks the picture for a place; the picture's offsets are cut from it again. They must be the offsets the camera published."""
    worst, count_off = 0, 0
    for f in frames:
        o = drawn_offsets(f["shown"], f["zoom"], size)
        d = max(abs(o[0] - f["offsets"][0]), abs(o[1] - f["offsets"][1]))
        worst = max(worst, d)
        count_off += d > 0
    return worst, count_off


def pixels(place):
    return (64.0 * (place[0] - place[1]), 32.0 * (place[0] + place[1]))


def picture_behind(frames):
    """How far behind the camera the picture on the screen is while the camera moves, over the presented passes in which the asked place
    changed: the smallest number of passes back whose asked place the picture was made for (in milliseconds), and the distance in pixels
    between the picture's place and the place asked in the same pass."""
    lags, gaps = [], []
    for i, f in enumerate(frames):
        if i == 0 or not f["presented"] or not f.get("picture") or pixels(f["shown"]) == pixels(frames[i - 1]["shown"]):
            continue
        pic = pixels(f["picture"])
        back = next((d for d in range(0, min(i, 60) + 1) if math.dist(pic, pixels(frames[i - d]["shown"])) < 0.5), None)
        if back is not None:
            lags.append(f["at_ms"] - frames[i - back]["at_ms"])
        gaps.append(math.dist(pic, pixels(f["shown"])))
    return lags, gaps


def summarise(values):
    if not values:
        return {"n": 0}
    ordered = sorted(values)
    quantile = lambda q: ordered[min(len(ordered) - 1, int(q * len(ordered)))]
    return {"n": len(values), "mean": round(statistics.fmean(values), 2), "p50": round(quantile(0.5), 2), "p95": round(quantile(0.95), 2),
            "p99": round(quantile(0.99), 2), "max": round(max(values), 2)}


def run_one(binary, zoom, rate, walk, scratch, keep=None):
    size = SIZES[rate]
    case_dir = scratch / f"z{zoom}_{rate}{'_walk' if walk else ''}"
    case_dir.mkdir()
    display = run_client.Display(scratch, size)
    env = run_client.client_env(display, scratch)
    extra = ["--window", f"{size[0]}x{size[1]}", "--fixed-size", "--profile", "faithful", "--no-vsync", "--fps-limit", str(rate),
             "--frame-trace", str(case_dir / "trace.jsonl"), "--report", str(case_dir / "report.json"), "play"]
    try:
        env["PZR_AUDIO"] = "nosound"
        run_client.require_silent_audio(env, "aim_pan")
        client = subprocess.Popen([str(binary), "-nosound", "pzr", *extra], cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"), stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", size[0] // 2, size[1] // 2)
        time.sleep(SETTLE_S)
        for key in ZOOM_KEYS[zoom]:
            run_client.xdo(env, "key", key)
            time.sleep(0.15)
        time.sleep(ZOOM_SETTLE_S)
        pointers = POINTERS[:1] if walk else POINTERS
        for fx, fy in pointers:
            run_client.xdo(env, "mousemove", round(fx * size[0]), round(fy * size[1]))
            time.sleep(0.3)
            if walk:
                run_client.xdo(env, "keydown", PLAYER_WALK_KEY)
            run_client.xdo(env, "mousedown", 3)
            time.sleep(HOLD_S)
            run_client.xdo(env, "mouseup", 3)
            if walk:
                run_client.xdo(env, "keyup", PLAYER_WALK_KEY)
            time.sleep(GLIDE_S)
        run_client.press_escape(env)
        run_client.finish(client, "Escape", case_dir)
        if keep:
            shutil.copytree(case_dir, Path(keep) / case_dir.name, dirs_exist_ok=True)
        return size, read_trace(case_dir / "trace.jsonl")
    finally:
        display.stop()


STOCK_TRACE = HERE.parents[2] / ".local" / "golden" / "camera" / "camsuite3" / "mod_output.jsonl"
# The stock runs that hold the aim input at (1240, 359) on 1280 by 720: tag, zoom, rate.
STOCK_RUNS = (("ar_z025", 0.5, 60), ("a_right600", 1.0, 60), ("ar_z250", 2.0, 60), ("ar_cap144", 1.0, 144), ("ar_cap30", 1.0, 30))


def stock_frames(tag):
    """The stock's post-render rows of a run, in the shape of the live frame trace (no picture, no asked place)."""
    frames = []
    for line in STOCK_TRACE.read_text().splitlines():
        if f'"tag": "{tag}"' not in line or '"post"' not in line:
            continue
        r = json.loads(line)
        if r.get("kind") != "cam" or r["src"] != "post":
            continue
        frames.append({"at_ms": r["ms"] - 1794115000000.0, "dt_ms": 0.0, "mouse": [r["mx"], r["my"]], "aim_input": bool(r["aim"]),
                       "pan": [r["rx"], r["ry"]], "zoom": r["zoom"], "offsets": [r["ox"], r["oy"]], "presented": False})
    for a, b in zip(frames, frames[1:]):
        b["dt_ms"] = b["at_ms"] - a["at_ms"]
    return frames


def per_pointer(frames, size):
    """For each pointer position held with the button: the target the stock's rule gives, the pan at the end of the hold, and the share of
    the target an exponential approach at `0.6875 zoom` reaches in the time the button was held."""
    rows, seen = [], []
    for i, f in enumerate(frames):
        if f["aim_input"] and f["mouse"] not in seen:
            seen.append(f["mouse"])
    for mouse in seen:
        held = [f for f in frames if f["aim_input"] and f["mouse"] == mouse]
        target = aim_pan_target(*mouse, *size)
        end = held[-1]["pan"]
        seconds = (held[-1]["at_ms"] - held[0]["at_ms"]) / 1000.0
        reach = 1 - math.exp(-0.6875 * held[-1]["zoom"] * seconds)
        rows.append({"pointer": mouse, "target": [round(target[0], 1), round(target[1], 1)], "pan_at_release": end, "expected": [round(target[0] * reach), round(target[1] * reach)]})
    return rows


def analyse(size, frames):
    first = next(i for i, f in enumerate(frames) if f["aim_input"]) - 5
    frames = frames[max(first, 0):]
    row = {"passes": len(frames), "dt_ms": summarise([f["dt_ms"] for f in frames[1:]])}
    for lag in (0, 1):
        row[f"model_lag{lag}"] = compare_to_model(frames, size, lag)
    approach, back = rates(frames, size)
    row["approach_rate_over_model"] = approach
    row["return_rate_over_model"] = back
    if "shown" in frames[0]:
        worst, count = offset_difference(frames, size)
        row["offsets_asked_vs_published"] = {"worst": worst, "passes_off": count}
        lags, gaps = picture_behind(frames)
        row["picture_behind_ms"] = summarise(lags)
        row["picture_gap_px"] = summarise(gaps)
    row["pointers"] = per_pointer(frames, size)
    row["largest_pan"] = max(max(abs(f["pan"][0]), abs(f["pan"][1])) for f in frames)
    return row


def show_pointers(row):
    for p in row.get("pointers", []):
        print(f"   pointer {p['pointer']}: target {p['target']}, pan at release {p['pan_at_release']}, expected after the hold {p['expected']}")


def show(name, row):
    d = row["dt_ms"]
    print(f"== {name}: {row['passes']} passes, dt mean {d['mean']:.2f} max {d['max']:.1f} ms, largest pan {row['largest_pan']}")
    for lag in (0, 1):
        m = row[f"model_lag{lag}"]
        print(f"   against the stock model, button state {lag} pass old: worst {m['worst']} mean {m['mean']:.2f} units")
    print(f"   approach rate / (0.6875 zoom dt): {row['approach_rate_over_model']}; return rate / (6.875 dt): {row['return_rate_over_model']}")
    show_pointers(row)
    if "offsets_asked_vs_published" in row:
        o = row["offsets_asked_vs_published"]
        print(f"   offsets the picture was asked for against the published: worst {o['worst']}, passes differing {o['passes_off']}")
        print(f"   picture behind the camera (ms): {row['picture_behind_ms']}; gap {row['picture_gap_px']} px")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--zooms", default="0.5,1,2")
    ap.add_argument("--rates", default="60,144")
    ap.add_argument("--walk", action="store_true", help="also hold the walk key d together with the right button")
    ap.add_argument("--stock", action="store_true", help="first print the same numbers for the stock's runs of camsuite3")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--json")
    ap.add_argument("--keep", help="copy each run's frame trace and logs into this folder")
    args = ap.parse_args()
    binary = run_client.target_dir() / "release" / "pz-client"
    scratch = Path(tempfile.mkdtemp(prefix="pzr-aimpan-"))
    results, failed = {}, False
    if args.stock and STOCK_TRACE.is_file():
        for tag, zoom, rate in STOCK_RUNS:
            row = analyse((1280, 720), stock_frames(tag))
            results[f"STOCK {tag}"] = row
            show(f"STOCK {tag} (zoom {zoom}, {rate} Hz)", row)
    try:
        for rate in map(int, args.rates.split(",")):
            for zoom in map(float, args.zooms.split(",")):
                for walk in ([False, True] if args.walk else [False]):
                    size, frames = run_one(binary, zoom, rate, walk, scratch, args.keep)
                    row = analyse(size, frames)
                    name = f"zoom {zoom} at {rate} Hz{' walking' if walk else ''}"
                    results[name] = row
                    show(name, row)
                    key = "model_lag1" if row["model_lag1"]["mean"] <= row["model_lag0"]["mean"] else "model_lag0"
                    m = row[key]
                    problems = []
                    if m["worst"] > BOUNDS["worst_share"] * row["largest_pan"] or m["mean"] > max(1.0, BOUNDS["mean_share"] * row["largest_pan"]):
                        problems.append(f"the pan differs from the model by {m['worst']} / {m['mean']:.2f}")
                    for label in ("approach_rate_over_model", "return_rate_over_model"):
                        v = row[label]
                        if v is not None and abs(v - 1.0) > (BOUNDS["rate_error"] if label[0] == "a" else 0.1):
                            problems.append(f"{label} {v:.3f}")
                    if row["offsets_asked_vs_published"]["worst"] > BOUNDS["offset_unit"]:
                        problems.append("the picture's offsets differ from the published by more than a unit")
                    for p in problems:
                        print("   FAIL:", p)
                    failed |= bool(problems)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    if args.json:
        Path(args.json).write_text(json.dumps(results, indent=1))
    return 1 if (failed and args.check) else 0


if __name__ == "__main__":
    sys.exit(main())
