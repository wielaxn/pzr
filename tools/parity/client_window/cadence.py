#!/usr/bin/env python3
"""How often the window shows a new exact picture while a pan key is held (roadmap step 8.4, performance).

Starts `pz-client pzr view --timing` on a private hidden display (the helpers of run_client.py: PZR_AUDIO=nosound through `silent_client_env`, checked with `require_silent_audio`, scratch home), holds `d` and then `s`
for a few seconds, and prints the interval between two newly composed pictures (median, 90th and 95th percentile), how long the scene thread took to answer a
camera (a check that held, or the failed check and the canvas drawn after it: median, 90th and 95th percentile), and the number of pictures
that needed a whole new canvas and the number that were confirmed on the held canvas. The interval is bounded below by the client's
60 Hz hold on a display that does not pace the loop (Xvfb); the answer time is what the scene thread costs. The same table the performance notes carry.

    python3 tools/parity/client_window/cadence.py [--scene r_ero_c] [--seconds 6] [--profile release|debug] [--sizes 1280x720,1920x1080]
                                                  [--speeds 600,1200] [--json FILE]
    python3 tools/parity/client_window/cadence.py --paced 60,72,144 [--check]      on a paced display (paced_display.py)

`--paced HZ[,HZ...]` runs the first size on a headless compositor with a vblank timer at each rate (Fifo present released by it) and prints the
series of pass intervals (every pass of the loop, from the timing log) next to the picture interval: with vertical sync every pass is one refresh
interval (sd below 0.1 ms, no pass over 1.5 intervals) and every pass shows a new picture of the held key's pan. `--check` exits 1 when not.
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import paced_display  # noqa: E402
import run_client  # noqa: E402

KEYS = ("d", "s")
LONGEST_PAUSE_MS = 1000.0  # an interval longer than this is the end of a key, not a gap between pictures


def percentile(sorted_values, fraction):
    return sorted_values[round((len(sorted_values) - 1) * fraction)]


def load_timing(path):
    lines = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    frames = [line for line in lines if line.get("kind") == "frame"]
    summary = next(line for line in lines if line.get("kind") == "summary")
    return frames, summary


def intervals_ms(frames):
    starts = [f["start_ns"] / 1e6 for f in frames if f["drew"]][1:]
    gaps = [b - a for a, b in zip(starts, starts[1:])]
    return sorted(gap for gap in gaps if gap < LONGEST_PAUSE_MS)


WARM_UP_MS = 2000.0
PACED_BOUNDS = {"pass_sd_ms_max": 0.1, "pass_over_intervals_max": 1.5, "new_picture_share_min": 0.98}


def pass_series(frames):
    """The intervals between the starts of the passes of the loop after the first seconds, and the share of passes that drew a new picture."""
    starts = [(f["start_ns"] / 1e6, f["drew"]) for f in frames]
    first = next((t for t, drew in starts if drew), 0.0)
    kept = [(t, drew) for t, drew in starts if t > first + WARM_UP_MS]
    gaps = [b[0] - a[0] for a, b in zip(kept, kept[1:]) if b[0] - a[0] < LONGEST_PAUSE_MS]
    return gaps, (sum(drew for _, drew in kept) / len(kept) if kept else float("nan"))


def paced_row(frames, hz):
    gaps, drew_share = pass_series(frames)
    interval = 1000.0 / hz
    mean = sum(gaps) / len(gaps)
    sd = (sum((g - mean) ** 2 for g in gaps) / len(gaps)) ** 0.5
    return {"hz": hz, "interval_ms": interval, "passes": len(gaps), "mean_ms": mean, "sd_ms": sd, "max_ms": max(gaps),
            "over_1_5": sum(g > 1.5 * interval for g in gaps), "new_picture_share": drew_share}


def check_paced_row(row):
    failures = []
    if row["sd_ms"] > PACED_BOUNDS["pass_sd_ms_max"]:
        failures.append(f"{row['hz']} Hz: the pass interval has sd {row['sd_ms']:.3f} ms, limit {PACED_BOUNDS['pass_sd_ms_max']}")
    if row["over_1_5"]:
        failures.append(f"{row['hz']} Hz: {row['over_1_5']} passes took over {PACED_BOUNDS['pass_over_intervals_max']} intervals (longest {row['max_ms']:.1f} ms)")
    if row["new_picture_share"] < PACED_BOUNDS["new_picture_share_min"]:
        failures.append(f"{row['hz']} Hz: only {row['new_picture_share'] * 100:.1f} % of the passes drew a new picture while the pan key was held")
    return failures


def run_case(binary, scene, size, speed, seconds, env, scratch, name, render_profile, extra, paced_hz=None):
    case_dir = scratch / name
    case_dir.mkdir()
    run_client.require_silent_audio(env, "cadence")
    argv = [str(binary), "-nosound", "pzr", "--profile", render_profile, "view", scene, "--window", size, "--pan-speed", str(speed),
            "--timing", str(case_dir / "timing.jsonl"), "--report", str(case_dir / "report.json"), *extra]
    client = subprocess.Popen(argv, cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"),
                              stderr=subprocess.STDOUT)
    run_client.wait_for_window(env, client)
    time.sleep(3.0)
    for key in KEYS:
        run_client.xdo(env, "keydown", key)
        time.sleep(seconds / len(KEYS))
        run_client.xdo(env, "keyup", key)
    time.sleep(1.0)
    run_client.press_escape(env)
    code = client.wait(timeout=600)
    frames, summary = load_timing(case_dir / "timing.jsonl")
    report = json.loads((case_dir / "report.json").read_text())
    gaps = intervals_ms(frames)
    builds = summary["canvas_builds"]["count"]
    checks = summary["canvas_checks_ms"].get("calls", 0)
    answers = summary["answers_ms"]
    row = {"size": size, "speed": speed, "exit": code, "pictures": len(gaps) + 1, "canvases": builds, "confirmed": checks,
           "check_ms_p50": summary["canvas_checks_ms"].get("p50"), "canvas_ms_p50": summary["canvas_builds"]["total_ms"].get("p50"),
           "answer_p50": answers.get("p50"), "answer_p90": answers.get("p90"), "answer_p95": answers.get("p95"),
           "check_steps": {step["name"]: step["mean"] for step in summary["check_steps"]},
           "presented": report["frames_presented"]}
    if paced_hz:
        row["paced"] = paced_row(frames, paced_hz)
    if gaps:
        row.update(median=percentile(gaps, 0.5), p90=percentile(gaps, 0.9), p95=percentile(gaps, 0.95), worst=gaps[-1])
    return row


def main_paced(args, binary):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-cadence-paced-"))
    size = args.sizes.split(",")[0]
    width, height = size.split("x")
    speed = int(args.speeds.split(",")[0])
    rows, failures = [], []
    try:
        for hz in map(int, args.paced.split(",")):
            display = paced_display.PacedDisplay(scratch, (int(width), int(height)), hz)
            env = run_client.client_env(display, scratch)
            try:
                rows.append(run_case(binary, args.scene, size, speed, args.seconds, env, scratch, f"case-{hz}hz", args.render_profile,
                                     args.client_args.split(), hz))
            finally:
                display.stop()
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"| refresh Hz | interval ms | passes | pass mean ms | sd | longest | over 1.5 intervals | passes with a new picture | answer median ms | p90 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        p = r["paced"]
        print(f"| {p['hz']} | {p['interval_ms']:.3f} | {p['passes']} | {p['mean_ms']:.3f} | {p['sd_ms']:.3f} | {p['max_ms']:.1f} | {p['over_1_5']} | "
              f"{p['new_picture_share'] * 100:.1f} % | {r['answer_p50']:.1f} | {r['answer_p90']:.1f} |")
        failures += check_paced_row(p)
    for line in failures:
        print(f"FAIL: {line}")
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 1 if args.check and failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", default="r_ero_c")
    parser.add_argument("--seconds", type=float, default=6.0)
    parser.add_argument("--profile", default="release", choices=("release", "debug"), help="the cargo profile of the client")
    parser.add_argument("--render-profile", default="faithful", help="the render profile: faithful (the stock picture) or faithful-cosmetic (the player's default)")
    parser.add_argument("--sizes", default="1280x720,1920x1080")
    parser.add_argument("--speeds", default="600,1200")
    parser.add_argument("--client-args", default="", help="more options for the client, e.g. --whole-canvases")
    parser.add_argument("--json", default=None)
    parser.add_argument("--paced", default=None, help="run the first size on a paced display at these refresh rates (e.g. 60,72,144) and read the pass-interval series")
    parser.add_argument("--binary", default=None, help="a client binary to run instead of the build")
    parser.add_argument("--check", action="store_true", help="with --paced: exit 1 when a rate fails PACED_BOUNDS")
    args = parser.parse_args()
    for tool in ("xdotool", "gamescope" if args.paced else "Xvfb"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = Path(args.binary) if args.binary else run_client.build_client(args.profile)
    if args.paced:
        return main_paced(args, binary)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-cadence-"))
    rows = []
    try:
        for size in args.sizes.split(","):
            width, height = size.split("x")
            display = run_client.Display(scratch, (int(width), int(height)))
            env = run_client.client_env(display, scratch)
            try:
                for speed in map(int, args.speeds.split(",")):
                    rows.append(run_case(binary, args.scene, size, speed, args.seconds, env, scratch, f"{size}-{speed}", args.render_profile, args.client_args.split()))
            finally:
                display.stop()
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"| size ({args.profile}, {args.render_profile}) | px/s | interval median ms | p90 | p95 | answer median ms | p90 | p95 | pictures | new canvases | held canvas |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        print(f"| {r['size']} | {r['speed']} | {r.get('median', float('nan')):.1f} | {r.get('p90', float('nan')):.1f} | "
              f"{r.get('p95', float('nan')):.1f} | {r['answer_p50']:.1f} | {r['answer_p90']:.1f} | {r['answer_p95']:.1f} | "
              f"{r['pictures']} | {r['canvases']} | {r['confirmed']} |")
    for r in rows:
        steps = ", ".join(f"{name} {mean:.2f}" for name, mean in r["check_steps"].items())
        print(f"check steps (mean ms) {r['size']} {r['speed']} px/s: {steps}")
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
