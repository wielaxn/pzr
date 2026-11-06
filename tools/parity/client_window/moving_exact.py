#!/usr/bin/env python3
"""While the camera pans, every picture the window shows is the exact picture of its camera (roadmap step 8.4, performance).

Starts `pz-client --check-exact` on a private hidden display (the helpers of run_client.py: PZR_AUDIO=nosound through `silent_client_env`, checked with `require_silent_audio`, scratch home), holds a pan key
for a few seconds at walking and at sprinting speed, at two window sizes, in a built-up scene. With `--check-exact` the scene thread
compares every picture it answers with the exact picture of that camera, drawn afresh, and the report counts the pictures checked and the
pictures with any differing pixel; the picture shown is always one of the answered ones. The run fails when a picture differed, or when
nothing was checked. It also prints the presented frames per second of the run.

    python3 tools/parity/client_window/moving_exact.py [--scene r_ero_c] [--seconds 6] [--render-profile faithful|faithful-cosmetic] [--canvas-memory auto|full|reduced]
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
import run_client  # noqa: E402

SIZES = ("1280x720", "1920x1080")
# Screen pixels a second: the free camera's walking pace and twice that for a sprint.
SPEEDS = (("walking", 600), ("sprinting", 1200))
KEYS = ("d", "s")


def run_case(binary, scene, size, speed, seconds, env, scratch, name, render_profile, canvas_memory):
    case_dir = scratch / name
    case_dir.mkdir()
    run_client.require_silent_audio(env, "moving_exact")
    argv = [str(binary), "--profile", render_profile, "--scene", scene, "--size", size, "--pan-speed", str(speed),
            "--check-exact", "--canvas-memory", canvas_memory, "--report", str(case_dir / "report.json")]
    client = subprocess.Popen(argv, cwd=run_client.ROOT, env=env, stdout=open(case_dir / "client.log", "w"),
                              stderr=subprocess.STDOUT)
    run_client.wait_for_window(env, client)
    time.sleep(3.0)
    started = time.time()
    for key in KEYS:
        run_client.xdo(env, "keydown", key)
        time.sleep(seconds / len(KEYS))
        run_client.xdo(env, "keyup", key)
    elapsed = time.time() - started
    time.sleep(1.0)
    run_client.xdo(env, "key", "Escape")
    code = client.wait(timeout=600)
    report = json.loads((case_dir / "report.json").read_text())
    return code, report, elapsed


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", default="r_ero_c")
    parser.add_argument("--seconds", type=float, default=6.0)
    parser.add_argument("--render-profile", default="faithful", help="faithful (the stock picture) or faithful-cosmetic (the player's default look)")
    parser.add_argument("--canvas-memory", default="auto", choices=("auto", "full", "reduced"),
                        help="the sizes of the atlas and canvases: from the GPU (auto), 8192 atlas (full) or 4096 atlas (reduced); the pictures must be exact in each")
    args = parser.parse_args()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = run_client.target_dir() / "release" / "pz-client"
    subprocess.run(["cargo", "build", "--release", "-p", "pz-client"], cwd=run_client.ROOT, check=True, capture_output=True)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-moving-exact-"))
    failures = 0
    try:
        for size in SIZES:
            width, height = size.split("x")
            display = run_client.Display(scratch, (int(width), int(height)))
            env = run_client.client_env(display, scratch)
            try:
                for label, speed in SPEEDS:
                    code, report, elapsed = run_case(binary, args.scene, size, speed, args.seconds, env, scratch,
                                                     f"{size}-{label}", args.render_profile, args.canvas_memory)
                    checked, inexact = report["frames_checked"], report["frames_inexact"]
                    bad = code != 0 or checked == 0 or inexact != 0
                    failures += bad
                    print(f"{'FAIL' if bad else 'ok  '} {size} {label} ({speed} px/s): {checked} pictures checked, "
                          f"{inexact} inexact, {report['frames_presented']} presented, {report['canvases_drawn']} canvases, {report['whole_canvases_drawn']} of them whole")
            finally:
                display.stop()
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
