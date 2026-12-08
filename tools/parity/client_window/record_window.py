#!/usr/bin/env python3
"""Window run of the input recorder (task BUG-CONTAINER-LIST-4, 2026-11-21): `pzr record` on a private hidden display, real X input, then `pzr replay` of what it wrote.

    python3 tools/parity/client_window/record_window.py [--out DIR] [--seconds N]

It starts `pz-client -nosound -cachedir=SCRATCH pzr record` on a private Xvfb (nothing appears on any desktop; the home folder and the cache folder are scratch folders),
moves the pointer, clicks and presses keys with `xdotool`, ends the client with SIGTERM (a clean exit writes the last frame), and checks the recording: the header, the start state,
frames with growing times, the events the input made (pointer, button, key). Then `pzr replay` plays it with no window and must observe what the session observed at every frame.
The binary already built is used (`cargo build --release -p pz-client` first). Exit status 0: all checks held; 1: one did not; 3: blocked (no Xvfb or xdotool).
"""
import argparse
import json
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
CLICKS = [(640, 360), (400, 300), (900, 500)]
KEYS = ["a", "b", "space"]


def input_session(env, window_name_wait_s=60):
    """Pointer moves, three clicks and three key presses with pauses between them."""
    for x, y in CLICKS:
        rc.xdo(env, "mousemove", x, y)
        time.sleep(0.4)
        rc.xdo(env, "mousedown", 1)
        time.sleep(0.15)
        rc.xdo(env, "mouseup", 1)
        time.sleep(0.6)
    for key in KEYS:
        rc.xdo(env, "keydown", key)
        time.sleep(0.15)
        rc.xdo(env, "keyup", key)
        time.sleep(0.4)


def check_recording(folder):
    problems = []
    lines = (folder / "events.jsonl").read_text().splitlines()
    header = json.loads(lines[0])
    frames = [json.loads(line) for line in lines[1:]]
    if header.get("format") != 1 or not header.get("window"):
        problems.append(f"the header: {header}")
    if not (folder / "start").is_dir():
        problems.append("no start folder")
    times = [frame["ms"] for frame in frames]
    if len(frames) < 50 or times != sorted(times):
        problems.append(f"{len(frames)} frames, times not growing")
    kinds = {event[0] for frame in frames for event in frame.get("ev", [])}
    for wanted in ("p", "bd", "bu", "kd", "ku"):
        if wanted not in kinds:
            problems.append(f"no event of kind {wanted}: kinds {sorted(kinds)}")
    return header, len(frames), sorted(kinds), problems


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default="")
    parser.add_argument("--seconds", type=float, default=6.0, help="how long the client is left to run after the input")
    args = parser.parse_args()
    if not shutil.which("Xvfb") or not shutil.which("xdotool"):
        print("blocked: Xvfb or xdotool is missing")
        return 3
    binary = rc.target_dir() / "release" / "pz-client"
    scratch = Path(args.out) if args.out else Path(tempfile.mkdtemp(prefix="pzr-record-window-"))
    scratch.mkdir(parents=True, exist_ok=True)
    cache = scratch / "cache"
    cache.mkdir(exist_ok=True)
    display = rc.Display(scratch)
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "record_window")
        log = open(scratch / "client.log", "w")
        client = subprocess.Popen([str(binary), "-nosound", f"-cachedir={cache}", "pzr", "record"], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            rc.wait_for_window(env, client)
            time.sleep(2.0)
            input_session(env)
            time.sleep(args.seconds)
        finally:
            client.send_signal(signal.SIGTERM)
            code = rc.finish(client, "SIGTERM", scratch)
    finally:
        display.stop()
    recordings = sorted((cache / "Recordings").glob("*"))
    if not recordings:
        print(f"no recording was written (client exit {code}); see {scratch / 'client.log'}")
        return 1
    folder = recordings[-1]
    header, frames, kinds, problems = check_recording(folder)
    replay = subprocess.run([str(binary), "pzr", "replay", str(folder), "--work", str(scratch / "work")], cwd=ROOT, capture_output=True, text=True)
    observed = "the replay observed what the session observed at every frame" in replay.stdout
    if not observed:
        problems.append(f"the replay did not find the session again: {replay.stdout[:400]}")
    print(f"client exit {code}; recording {folder}: window {header.get('window')}, {frames} frames, event kinds {kinds}; replay exit {replay.returncode}, observed again: {observed}")
    print("\n".join(problems) or "all checks held")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
