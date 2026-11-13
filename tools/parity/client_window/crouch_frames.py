#!/usr/bin/env python3
"""Our client's pictures and states per presented frame on a paced display, for the crouch, the walk start and the zoom (owner report of 2026-11-11:
the crouching character looks laggy at 165 Hz, most when it faces the camera; zoom jitters).

Starts `pz-client -nosound pzr play --frame-trace --position-log` on a PACED private display (`paced_display.py`: headless gamescope at
`--hz`, nothing on any desktop) and plays a timed schedule of real key and wheel events with xdotool. The run's files go to `--out/<case>/`:
`trace.jsonl` (one line per pass), `position.jsonl` (one line per update, with the animation's nodes and clip times), `events.json` (what was sent
and when; every action is preceded by a pointer move to a place of its own, which the trace shows (the `mouse` of each pass) and so aligns the script's clock with the trace's) and
`client.log`, and with `--timing` `timing.jsonl` (the scene thread's laps of every answer). Use only an existing release build (`--binary`); this script never builds.

    python3 tools/parity/client_window/crouch_frames.py --hz 165 --cases crouch_down,crouch_left,zoom_stand,zoom_walk,walk_start --out .local/golden/frames/ours165-a
    python3 tools/parity/player_motion/frames_report.py --ours .local/golden/frames/ours165-a --stock .local/golden/frames/stock165-a

Screen names: `down` is the facing toward the camera. The real keys of the played game point a quarter turn from the replay's key letters (W up-left,
A down-left, S down-right, D up-right on the screen). A capture, not a timing benchmark: ratios and cadence count, not absolute times.
"""
import argparse
import fcntl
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

ROOT = run_client.ROOT
BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
SIZE = (1280, 720)
WORLD_SETTLE_S = 4.0       # after the window opens: the world and the first pictures
FACE_TAP_S = 0.25          # a short walk toward the facing, so the character stands facing it
AFTER_FACE_S = 1.75        # standing still before the first crouch
LOCK_WAIT_S = 900
MARKER_X0, MARKER_DX = 300, 7
SNEAK_KEY = "c"
# Screen direction -> the real keys that walk that way in the played game.
FACING_KEYS = {"down": ["a", "s"], "up": ["w", "d"], "right": ["s", "d"], "left": ["w", "a"],
               "downright": ["s"], "downleft": ["a"], "upright": ["d"], "upleft": ["w"]}


class Script:
    """A timed list of actions; each one is preceded by a pointer move that the trace shows, which aligns the clocks."""

    def __init__(self, env):
        self.env, self.log, self.t0, self.flip = env, [], time.time(), 0

    def mark(self):
        self.flip += 1
        run_client.xdo(self.env, "mousemove", MARKER_X0 + MARKER_DX * self.flip, 360)      # a place of its own for each action: the trace shows which one
        return time.time()

    def do(self, label, *xdo_args):
        marked = self.mark()
        sent = time.time()
        run_client.xdo(self.env, *xdo_args)
        self.log.append({"label": label, "marker_s": marked - self.t0, "sent_s": sent - self.t0, "done_s": time.time() - self.t0})

    def at(self, seconds):
        wait = self.t0 + seconds - time.time()
        if wait > 0:
            time.sleep(wait)


def keys_down(script, label, keys):
    for key in keys:
        script.do(f"{label}:down:{key}", "keydown", key)


def keys_up(script, label, keys):
    for key in keys:
        script.do(f"{label}:up:{key}", "keyup", key)


def tap(script, label, key):
    script.do(f"{label}:tap:{key}", "key", key)


def play_crouch(script, facing):
    """Face the way, stand, crouch, stand, crouch and walk (a toggle key, so each tap flips)."""
    keys = FACING_KEYS[facing]
    keys_down(script, "face", keys)
    script.at(FACE_TAP_S)
    keys_up(script, "face", keys)
    script.at(FACE_TAP_S + AFTER_FACE_S)
    tap(script, "crouch_on", SNEAK_KEY)
    script.at(FACE_TAP_S + AFTER_FACE_S + 1.5)
    tap(script, "crouch_off", SNEAK_KEY)
    script.at(FACE_TAP_S + AFTER_FACE_S + 3.0)
    tap(script, "crouch_on_walk", SNEAK_KEY)
    script.at(FACE_TAP_S + AFTER_FACE_S + 3.2)
    keys_down(script, "walk", keys)
    script.at(FACE_TAP_S + AFTER_FACE_S + 5.0)
    keys_up(script, "walk", keys)
    script.at(FACE_TAP_S + AFTER_FACE_S + 6.2)


def play_walk_start(script):
    script.at(1.0)
    keys_down(script, "walk", ["a"])
    script.at(3.5)
    keys_up(script, "walk", ["a"])
    script.at(4.5)


def wheel(script, label, up):
    script.do(f"{label}:wheel_{'in' if up else 'out'}", "click", "4" if up else "5")


def play_zoom_stand(script, keys_instead=False):
    steps = [(1.0, True), (2.5, True), (4.0, False), (5.5, False)]
    for seconds, zoom_in in steps:
        script.at(seconds)
        if keys_instead:
            tap(script, f"zoom_{'in' if zoom_in else 'out'}", "equal" if zoom_in else "minus")
        else:
            wheel(script, "zoom", zoom_in)
    script.at(7.0)


def play_zoom_walk(script):
    script.at(0.5)
    keys_down(script, "walk", ["a"])
    for seconds, zoom_in in [(2.0, True), (3.5, True), (5.0, False), (6.5, False)]:
        script.at(seconds)
        wheel(script, "zoom", zoom_in)
    script.at(8.0)
    keys_up(script, "walk", ["a"])
    script.at(9.0)


def play_wheel_probe(script):
    """Six wheel steps in, 1.5 s apart, then six out (the zoom must walk to the level each step names)."""
    for n in range(12):
        script.at(1.0 + 1.5 * n)
        wheel(script, "zoom", n < 6)
    script.at(21.0)


CASES = {f"crouch_{name}": (lambda script, name=name: play_crouch(script, name)) for name in FACING_KEYS}
CASES.update(walk_start=play_walk_start, zoom_stand=play_zoom_stand, zoom_keys_stand=lambda script: play_zoom_stand(script, True),
             zoom_walk=play_zoom_walk, zoom_wheel_probe=play_wheel_probe)


def run_case(case, binary, hz, out, scratch, timing):
    case_dir = out / case
    case_dir.mkdir(parents=True)
    display = paced_display.PacedDisplay(scratch, SIZE, hz)
    env = run_client.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"      # the client is silent whatever the options say (and `-nosound` below)
    run_client.require_silent_audio(env, "crouch_frames")
    argv = [str(binary), "-nosound", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--frame-trace", str(case_dir / "trace.jsonl"),
            "--position-log", str(case_dir / "position.jsonl"), "--report", str(case_dir / "report.json"), "play"]
    if timing:
        argv += ["--timing", str(case_dir / "timing.jsonl")]      # the scene thread's laps per answer (docs/dev/tool-formats.md)
    try:
        client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(case_dir / "client.log", "w"), stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(WORLD_SETTLE_S)
        script = Script(env)
        CASES[case](script)
        time.sleep(0.5)
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", case_dir)
        (case_dir / "events.json").write_text(json.dumps({"case": case, "hz": hz, "exit": code, "actions": script.log, "binary": str(binary)}, indent=1))
        return code
    finally:
        display.stop()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--hz", type=int, default=165)
    parser.add_argument("--cases", default="crouch_down,crouch_left,crouch_up,crouch_right,zoom_stand,zoom_walk,walk_start")
    parser.add_argument("--binary", default=str(BINARY), help="an existing release build of pz-client (this script never builds)")
    parser.add_argument("--variant", action="append", default=[], metavar="NAME=PATH",
                        help="repeatable: run every case with each build NAME=PATH in turn under one hold of the client lock, into --out/NAME (replaces --binary)")
    parser.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S, help="seconds to wait for the client lock")
    parser.add_argument("--timing", action="store_true", help="also write timing.jsonl per case: the client's timing log with the scene thread's laps of every answer")
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    for tool in ("xdotool", "gamescope"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    unknown = [c for c in args.cases.split(",") if c not in CASES]
    if unknown:
        print(f"unknown cases {unknown}; known: {sorted(CASES)}")
        return 2
    args.out.mkdir(parents=True, exist_ok=True)
    lock = open(ROOT / ".local" / "client.lock", "a")      # the clients' lock: one GPU client at a time on this machine (the stock capture holds it too)
    deadline = time.time() + args.lock_wait
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    status = 0
    builds = [(name, Path(path), args.out / name) for name, path in (v.split("=", 1) for v in args.variant)] or [("", Path(args.binary), args.out)]
    for name, binary, out in builds:
        out.mkdir(parents=True, exist_ok=True)
        for case in args.cases.split(","):
            scratch = Path(tempfile.mkdtemp(prefix="pzr-crouch-"))
            try:
                code = run_case(case, binary, args.hz, out, scratch, args.timing)
                print(f"{name} {case}: exit {code}".strip())
                status |= code != 0
            finally:
                shutil.rmtree(scratch, ignore_errors=True)
    return status


if __name__ == "__main__":
    sys.exit(main())
