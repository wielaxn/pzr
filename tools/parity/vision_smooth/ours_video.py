#!/usr/bin/env python3
"""Our window client in real time, as a lossless video with the wall clock of every frame, for the same cases as the stock's capture (vision_smooth).

    python3 tools/parity/vision_smooth/ours_video.py --cases turn90,walk_e --out .local/golden/vision_smooth/<set>/ours_video [--hz 60] [--lock-wait 3000]

For each case: a paced private display (headless gamescope at --hz: tools/parity/client_window/paced_display.py), `pz-client -nosound pzr --profile faithful
--no-aim-pan --frame-trace --position-log play --scene SCENE` on it (a scene file written here: the start place of the scenario), ffmpeg recording the window
(x11grab, unix wall clock of every frame, UT Video (lossless, cheap enough not to fall behind real time): video.py), and real key, pointer and button events with xdotool at known wall-clock times. The case folder holds
`video.mkv`, `video.mkv.showinfo.log`, `trace.jsonl` (one line per pass: camera offsets, the place the picture was made for), `position.jsonl` (one line per update: place,
facing, body angle, twist), `events.json` (what was sent and when) and `client.log`. The client lock is taken first. Never builds. Python 3.11+, standard library only."""
import argparse
import fcntl
import json
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import paced_display  # noqa: E402
import run_client  # noqa: E402
import scenarios  # noqa: E402
import scripts as sc  # noqa: E402

BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
SIZE = (1280, 720)
WORLD_SETTLE_S = 6.0
AIM_ORIGIN = (640, 323)          # the aim is measured from the character's chest: 93 pixels above the feet at (640, 416)
POINTER_PIXELS = 250
KEYS = {"E": ["d"], "SE": ["s", "d"], "S": ["s"], "SW": ["s", "a"], "W": ["a"], "NW": ["w", "a"], "N": ["w"], "NE": ["w", "d"]}


class Timeline:
    def __init__(self, env):
        self.env, self.events, self.t0 = env, [], time.time()

    def at(self, seconds):
        wait = self.t0 + seconds - time.time()
        if wait > 0:
            time.sleep(wait)

    def do(self, label, *xdo_args):
        sent = time.time()
        run_client.xdo(self.env, *xdo_args)
        self.events.append({"label": label, "sent_unix": sent, "done_unix": time.time(), "xdo": list(map(str, xdo_args))})


def pointer_to(direction):
    dx, dy = sc.pointer_offset(direction, POINTER_PIXELS)
    return AIM_ORIGIN[0] + dx, AIM_ORIGIN[1] + dy


def case_turn90(tl):
    """Aim east, then the pointer to the south (a 90 degree turn on the screen compass), then let go."""
    x, y = pointer_to("E")
    tl.do("pointer_e", "mousemove", x, y)
    tl.at(1.0)
    tl.do("aim_down", "mousedown", 3)
    tl.at(4.0)
    x, y = pointer_to("S")
    tl.do("pointer_s", "mousemove", x, y)
    tl.at(8.0)
    tl.do("aim_up", "mouseup", 3)
    tl.at(9.5)


def case_turn180(tl):
    x, y = pointer_to("E")
    tl.do("pointer_e", "mousemove", x, y)
    tl.at(1.0)
    tl.do("aim_down", "mousedown", 3)
    tl.at(4.0)
    x, y = pointer_to("W")
    tl.do("pointer_w", "mousemove", x, y)
    tl.at(8.0)
    tl.do("aim_up", "mouseup", 3)
    tl.at(9.5)


def case_walk_e(tl):
    tl.at(1.0)
    tl.do("key_d_down", "keydown", "d")
    tl.at(3.5)
    tl.do("key_d_up", "keyup", "d")
    tl.at(5.5)


CASES = {"turn90": (case_turn90, "E"), "turn180": (case_turn180, "E"), "walk_e": (case_walk_e, "E")}


def write_scene(path, place):
    scene = {"x": int(place[0]), "y": int(place[1]), "z": 0, "ox": place[0] - int(place[0]), "oy": place[1] - int(place[1]), "zoom": 1.0, "hour": 12.0,
             "weather": "clear", "ui": False, "player": "visible", "objects": [], "probes": [], "settle_frames": 420, "description": "vision smoothing start place"}
    path.write_text(json.dumps(scene))


def run_case(case, place, binary, hz, out, scratch, display_kind="paced", tag=None):
    case_dir = out / (tag or case)
    case_dir.mkdir(parents=True, exist_ok=True)
    scene = case_dir / "scene.json"
    write_scene(scene, place)
    display = paced_display.PacedDisplay(scratch, SIZE, hz) if display_kind == "paced" else run_client.Display(scratch, SIZE)
    env = run_client.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"
    run_client.require_silent_audio(env, "vision_smooth")
    argv = [str(binary), "-nosound", "pzr", "--profile", "faithful", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size", "--no-aim-pan",
            "--frame-trace", str(case_dir / "trace.jsonl"), "--position-log", str(case_dir / "position.jsonl"), "--report", str(case_dir / "report.json"),
            "play", "--scene", str(scene)]
    ff = None
    try:
        client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(case_dir / "client.log", "w"), stderr=subprocess.STDOUT)
        window = run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(WORLD_SETTLE_S)
        grab_window = ["-window_id", window] if display_kind == "paced" else []         # on Xvfb the root shows the window
        cmd = ["ffmpeg", "-nostdin", "-y", "-hide_banner", "-loglevel", "info", "-f", "x11grab", "-use_wallclock_as_timestamps", "1", "-framerate", str(hz),
               "-video_size", f"{SIZE[0]}x{SIZE[1]}", *grab_window, "-i", env["DISPLAY"], "-copyts", "-vf", "showinfo", "-c:v", "utvideo", "-fps_mode", "passthrough", str(case_dir / "video.mkv")]
        err = open(case_dir / "video.mkv.showinfo.log", "w")
        ff = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=err, env=env)
        time.sleep(0.5)
        tl = Timeline(env)
        CASES[case][0](tl)
        time.sleep(0.3)
        ff.send_signal(signal.SIGINT)
        ff.wait(timeout=60)
        ff = None
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", case_dir)
        (case_dir / "events.json").write_text(json.dumps({"case": case, "hz": hz, "exit": code, "place": place, "actions": tl.events, "binary": str(binary),
                                                          "window": window}, indent=1))
        return code
    finally:
        if ff is not None:
            ff.kill()
        display.stop()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--cases", default="turn90,walk_e")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--hz", type=int, default=60)
    ap.add_argument("--binary", default=str(BINARY))
    ap.add_argument("--places", default="", help="start places x,y;x,y;... (default: the scenarios' places, one per case)")
    ap.add_argument("--repeat-tags", action="store_true", help="name the case folders <case>_r<index>, so that a case can be listed more than once (one place each)")
    ap.add_argument("--lock-wait", type=int, default=3000)
    ap.add_argument("--display", choices=("paced", "xvfb"), default="paced", help="paced: headless gamescope at --hz (the window's pixels are not readable by x11grab: black); xvfb: a private Xvfb (no vblank pacing)")
    args = ap.parse_args()
    unknown = [c for c in args.cases.split(",") if c not in CASES]
    if unknown:
        print(f"unknown cases {unknown}; known {sorted(CASES)}")
        return 2
    args.out.mkdir(parents=True, exist_ok=True)
    places = [tuple(float(v) for v in p.split(",")) for p in args.places.split(";") if p] or scenarios.PLACES
    lock = open(ROOT / ".local" / "client.lock", "a")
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
    try:
        for i, case in enumerate(args.cases.split(",")):
            scratch = Path(tempfile.mkdtemp(prefix="vsmooth-ovid-"))
            tag = f"{case}_r{i}" if args.repeat_tags else case
            print(f"{tag} at {places[i % len(places)]}: exit {run_case(case, places[i % len(places)], Path(args.binary), args.hz, args.out, scratch, args.display, tag)}", flush=True)
    finally:
        fcntl.flock(lock, fcntl.LOCK_UN)
    return 0


if __name__ == "__main__":
    sys.exit(main())
