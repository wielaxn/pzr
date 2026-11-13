#!/usr/bin/env python3
"""Frame time of a still and of a moving camera at every zoom level (roadmap, zoom-out lag report of 2026-11-07).

For each zoom factor the script starts `pz-client pzr view --timing --frame-trace` on a private hidden display (the helpers of run_client.py:
PZR_AUDIO=nosound, scratch home, no sound socket), steps the wheel to the level, waits for the picture to settle, lets the camera stand
for a few seconds, then holds `d` (the free camera pans) and prints, for the still part and for the moving part, the interval between
passes of the loop (mean, 95th percentile, maximum, passes over 25 ms), and from the timing log how many canvases the scene thread
drew (and how many whole), the time it took to answer a camera (median, 95th percentile, maximum) and to draw a canvas.

    python3 tools/parity/client_window/zoom_spikes.py [--scene r_ero_c] [--size 1920x1080] [--client-args "--idle-rest"] [--levels 0-8] [--json FILE]
"""
import argparse
import json
import math
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_client  # noqa: E402

FACTORS = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5]
START_LEVEL = 3          # zoom 1.0
SETTLE_S = 4.0           # after the last wheel step
STILL_S = 3.0
MOVE_S = 5.0
SPIKE_MS = 25.0          # a pass longer than this is a visible hitch at 60 Hz (more than a frame and a half)
TRIM_S = 0.5


def percentile(values, fraction):
    ordered = sorted(values)
    return ordered[round((len(ordered) - 1) * fraction)] if ordered else float("nan")


def read_jsonl(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]


def pass_stats(frames):
    gaps = [f["dt_ms"] for f in frames]
    if not gaps:
        return {}
    return {"passes": len(gaps), "mean": statistics.fmean(gaps), "p95": percentile(gaps, 0.95), "max": max(gaps),
            "spikes": sum(g > SPIKE_MS for g in gaps)}


def split_phases(frames):
    """The passes before the first camera change after the settle are the still part; the passes from the first to the last camera change are the moving part."""
    changes = [i for i in range(1, len(frames)) if frames[i]["followed"][:2] != frames[i - 1]["followed"][:2]]
    if len(changes) < 10:
        return [], []
    first, last = changes[0], changes[-1]
    start_still = frames[first]["at_ms"] - STILL_S * 1000
    still = [f for f in frames[:first] if f["at_ms"] >= start_still + TRIM_S * 1000]
    moving = [f for f in frames[first:last + 1] if f["at_ms"] >= frames[first]["at_ms"] + TRIM_S * 1000]
    return still, moving


def run_level(binary, level, scene, size, extra, scratch):
    case_dir = scratch / f"z{level}"
    case_dir.mkdir()
    width, height = size.split("x")
    display = run_client.Display(scratch, (int(width), int(height)))
    env = run_client.client_env(display, scratch)
    try:
        argv = [str(binary), "-nosound", "pzr", "--profile", "faithful", "view", scene, "--window", size, "--timing", str(case_dir / "timing.jsonl"),
                "--frame-trace", str(case_dir / "trace.jsonl"), "--report", str(case_dir / "report.json"), *extra]
        run_client.require_silent_audio(env, "zoom_spikes")
        client = subprocess.Popen(argv, cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"), stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", int(width) // 2, int(height) // 2)
        time.sleep(3.0)
        for _ in range(abs(level - START_LEVEL)):
            run_client.xdo(env, "click", 4 if level < START_LEVEL else 5)
            time.sleep(0.3)
        time.sleep(SETTLE_S)
        time.sleep(STILL_S)
        run_client.xdo(env, "keydown", "d")
        time.sleep(MOVE_S)
        run_client.xdo(env, "keyup", "d")
        time.sleep(0.5)
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", case_dir)
        frames = [f for f in read_jsonl(case_dir / "trace.jsonl") if f.get("kind") == "frame"]
        still, moving = split_phases(frames)
        timing = read_jsonl(case_dir / "timing.jsonl")
        summary = next(line for line in timing if line.get("kind") == "summary")
        report = json.loads((case_dir / "report.json").read_text())
        row = {"zoom": FACTORS[level], "exit": code, "still": pass_stats(still), "moving": pass_stats(moving),
               "canvases": report.get("canvases_drawn"), "whole_canvases": report.get("whole_canvases_drawn"),
               "answers_ms": summary["answers_ms"], "canvas_total_ms": summary["canvas_builds"]["total_ms"],
               "canvas_count": summary["canvas_builds"]["count"], "presented": report.get("frames_presented")}
        return row
    finally:
        display.stop()


def fmt(stats):
    if not stats:
        return "     -"
    return f"{stats['mean']:5.1f}/{stats['p95']:5.1f}/{stats['max']:6.1f} ({stats['spikes']:3d})"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", default="r_ero_c")
    parser.add_argument("--size", default="1920x1080")
    parser.add_argument("--client-args", default="")
    parser.add_argument("--levels", default="0-8")
    parser.add_argument("--json", default=None)
    parser.add_argument("--binary", default=None, help="a client binary to run instead of building the release one")
    args = parser.parse_args()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    low, high = (int(x) for x in args.levels.split("-")) if "-" in args.levels else (int(args.levels),) * 2
    binary = Path(args.binary) if args.binary else run_client.build_client("release")
    scratch = Path(tempfile.mkdtemp(prefix="pzr-zoom-"))
    rows = []
    try:
        for level in range(low, high + 1):
            rows.append(run_level(binary, level, args.scene, args.size, args.client_args.split(), scratch))
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print(f"scene {args.scene} {args.size} client args {args.client_args!r}; pass interval ms mean/p95/max (passes over {SPIKE_MS:.0f} ms)")
    print(f"{'zoom':>5} | {'still':>30} | {'moving':>30} | canvases (whole) | answer ms p50/p95/max | canvas ms p50/p95/max")
    for r in rows:
        a, c = r["answers_ms"], r["canvas_total_ms"]
        print(f"{r['zoom']:>5} | {fmt(r['still']):>30} | {fmt(r['moving']):>30} | {r['canvases']:>5} ({r['whole_canvases']:>4}) | "
              f"{a.get('p50', float('nan')):6.1f}/{a.get('p95', float('nan')):6.1f}/{a.get('max', float('nan')):7.1f} | "
              f"{c.get('p50', float('nan')):6.1f}/{c.get('p95', float('nan')):6.1f}/{c.get('max', float('nan')):7.1f}")
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
