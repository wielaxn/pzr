#!/usr/bin/env python3
"""Our side of the `armleft_*` scenarios with the camera: the live client (`pzr play`) on a private hidden display, real X events (xdotool) for the wheel,
the pointer, the right button and the keys, the script's timeline kept by the wall clock. The headless script run (`probe.py`) has no camera: no zoom,
no pan, the pointer read at zoom 1; this one has the real camera, so the aim point follows the pointer under the pan and the zoom.

    python3 tools/parity/player_motion/armleft_live.py --scenarios armleft_core --out .local/armleft/ours-live-a [--binary .local/armleft/pz-client-1849]

Per scenario `<out>/<name>.jsonl` (the position log, `pzr-position-log/1`), `<out>/<name>.trace.jsonl` (the frame trace), `<out>/<name>.events.json`
(what was sent, and when) and `<out>/<name>.shots/<update>.png` (a scenario whose head lists `shots`: the display's picture at the update by the wall clock, ImageMagick `import`). Holds the client lock for the whole call (one GPU client at a time on this machine). Silent: `-nosound`, PZR_AUDIO=nosound,
the helpers of `tools/parity/client_window/run_client.py` (private Xvfb, no WAYLAND_DISPLAY, scratch HOME). Never builds: `--binary` is an existing release build.
Not update-exact: the wall clock paces the events (the log's update counter tells the update each key really started at; `armleft.py` aligns on the
first key). Facing variants (`_f<dir>`) are not played: the start facing of a live game is the resting one.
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
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import run_client  # noqa: E402
import scripts as sc  # noqa: E402

BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
WINDOW = (1920, 1080)
WORLD_SETTLE_S = 5.0          # after the window opens: the world and the first updates
XKEY = {"W": "w", "A": "a", "S": "s", "D": "d", "R": "Shift_L", "P": "Alt_L", "C": "c"}
FEET_BELOW_CENTRE = 56.0      # world pixels: the camera puts the feet this far below the window's centre row (camera spec F1)
CHEST_RISE = 94.6             # world pixels: the aim origin above the feet (player-aiming AIM-F4)
LOCK_WAIT_S = 1800
# The stock's scratch profile has no `zoomLevels2x`, so its list is the ten built-in levels (0.25 to 2.5); a fresh install's profile (and ours by default)
# has 0.5 to 2.0, where three wheel steps in stop at 0.5. This list gives ours the stock harness's ten levels.
ZOOM_LEVELS = "25;50;75;100;125;150;175;200;225;250"


def timeline(lines):
    """(seconds from the first settle update, action) for every line of the script that needs an event, in order."""
    head = lines[0]
    settle = head["settle"]
    zoom = head.get("zoom", 1.0)
    out, keys_before, button_before = [], "", "none"
    for line in lines[1:]:
        at = (line["u"] + settle) / 60.0
        if "zoomscroll" in line:
            out.append((at, "wheel", -line["zoomscroll"] if line["zoomscroll"] < 0 else 0))
        if "mouse" in line:
            dx, dy = line["mouse"]
            x = WINDOW[0] / 2 + dx
            y = WINDOW[1] / 2 + (FEET_BELOW_CENTRE - CHEST_RISE) / zoom + dy
            out.append((at, "move", (round(x), round(y))))
        if "button" in line and line["button"] != button_before:
            out.append((at, "button", line["button"]))
            button_before = line["button"]
        if "keys" in line and line["keys"] != keys_before:
            out.append((at, "keys", line["keys"]))
            keys_before = line["keys"]
    for u in head.get("shots", []):
        out.append(((u + settle) / 60.0, "shot", u))
    out.sort(key=lambda row: row[0])
    return out


def send(env, kind, value, held, pan_key, log, now, shots=None):
    if kind == "shot":      # the picture of the hidden display's root window (the client's window fills it), taken without pausing: the wall clock decides the update
        path = shots / f"{value}.png"
        subprocess.Popen(["import", "-window", "root", str(path)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif kind == "wheel":
        for _ in range(value + (3 if value == 3 else 0)):      # three steps is the end of the list: clicks past it do nothing, so a lost click does not leave the zoom short
            run_client.xdo(env, "click", "4")
            time.sleep(0.12)
    elif kind == "move":
        run_client.xdo(env, "mousemove", value[0], value[1])
    elif kind == "button":
        if value == "right":
            run_client.xdo(env, "mousedown", "3")
        elif value == "pan":
            run_client.xdo(env, "keydown", pan_key)
        else:
            run_client.xdo(env, "mouseup", "3")
            run_client.xdo(env, "keyup", pan_key, check=False)
    elif kind == "keys":
        wanted = {XKEY[letter] for letter in value}
        for key in sorted(held - wanted):
            run_client.xdo(env, "keyup", key)
        for key in sorted(wanted - held):
            run_client.xdo(env, "keydown", key)
        held.clear()
        held.update(wanted)
    log.append({"kind": kind, "value": value, "sent_s": round(time.time() - now, 4)})


def play(lines, binary, out, scratch):
    name = lines[0]["name"]
    shots = out / f"{name}.shots"
    shots.mkdir(exist_ok=True)
    display = run_client.Display(scratch, WINDOW)
    env = run_client.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"
    run_client.require_silent_audio(env, "armleft_live")
    pan_key = "p"
    argv = [str(binary), "-nosound", "pzr", "--window", f"{WINDOW[0]}x{WINDOW[1]}", "--profile", "faithful",
            "--frame-trace", str(out / f"{name}.trace.jsonl"), "--position-log", str(out / f"{name}.jsonl"),
            "--set", f"key.pan-camera={pan_key.upper()}", "--zoom-levels", ZOOM_LEVELS, "play"]
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / f"{name}.client.log", "w"), stderr=subprocess.STDOUT)
    log, held = [], set()
    try:
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", WINDOW[0] // 2, WINDOW[1] // 2)
        time.sleep(WORLD_SETTLE_S)
        t0 = time.time()
        for at, kind, value in timeline(lines):
            wait = t0 + at - time.time()
            if wait > 0:
                time.sleep(wait)
            send(env, kind, value, held, pan_key, log, t0, shots)
        end = (lines[0]["settle"] + lines[0]["updates"]) / 60.0 + 0.5
        time.sleep(max(t0 + end - time.time(), 0))
        for key in sorted(held):
            run_client.xdo(env, "keyup", key)
        run_client.xdo(env, "mouseup", "3", check=False)
        run_client.press_escape(env)
        code = run_client.finish(client, "Escape", out)
        (out / f"{name}.events.json").write_text(json.dumps({"scenario": name, "exit": code, "actions": log, "binary": str(binary)}, indent=1))
        return code
    finally:
        if client.poll() is None:
            client.terminate()
        display.stop()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenarios", default="armleft_rest_b400_a_walk_z25")
    ap.add_argument("--binary", default=str(BINARY), help="an existing release build of pz-client (never built here)")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    args = ap.parse_args()
    for tool in ("xdotool", "Xvfb"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    names = [n for n in sc.select(args.scenarios) if "_f" not in n.split("_z")[-1]]
    args.out.mkdir(parents=True, exist_ok=True)
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + args.lock_wait
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except OSError:
            if time.time() > deadline:
                print("blocked: the client lock is held")
                return 3
            time.sleep(5)
    cat = sc.catalog()
    for name in names:
        scratch = Path(tempfile.mkdtemp(prefix="armleft-live-"))
        try:
            code = play(cat[name], Path(args.binary), args.out, scratch)
            print(f"{name}: exit {code}", flush=True)
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
