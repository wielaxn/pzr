#!/usr/bin/env python3
"""Our live client plays a recorded run's script with real events: checks that the script's pointer track gives, in the real camera, what the recording had.

    python3 tools/parity/player_motion/owner_live.py --scenarios owner_arm --binary .local/owner-replay/pz-client-COPY --out .local/owner-replay/live-a [--lock-wait 14400]

The same as `armleft_live.py` for the scripts of `recording_script.py`: the live client (`pzr play`) on a private hidden display of the recording's window size (1280 by 720; nothing on
any desktop, `-nosound`, scratch home), real X events by xdotool for the wheel (a click 4 zooms in, 5 out), the pointer (`screen` lines: window pixels), the right button and the keys, the
script's timeline kept by the wall clock from the end of the settle, `--position-log` of the run. Not update-exact: the wall clock paces the events and the live loop's updates are not at 60 a
second; so the logs are compared by the camera's own numbers (`cam.pan`, `cam.zoom`) and the aim direction, not by the update: `python3 owner_live.py --compare LIVE.jsonl RECORDING.jsonl` prints, for
the two logs lined up on the first aim, the pan, the zoom and the aim direction at the same seconds of the run. Holds the client lock for the whole call. Never builds: `--binary` is a copy of a release build."""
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

WORLD_SETTLE_S = 5.0
XKEY = {"W": "w", "A": "a", "S": "s", "D": "d", "R": "Shift_L", "P": "Alt_L", "C": "c"}
LOCK_WAIT_S = 1800


def timeline(lines):
    """(seconds after the settle's start, action, value) of every line of the script that needs an event."""
    settle = lines[0]["settle"]
    out, keys_before, button_before = [], "", "none"
    for line in lines[1:]:
        at = (line["u"] + settle) / 60.0
        if "zoomscroll" in line:
            out.append((at, "wheel", line["zoomscroll"]))
        if "screen" in line:
            out.append((at, "move", tuple(line["screen"])))
        if "button" in line and line["button"] != button_before:
            out.append((at, "button", line["button"]))
            button_before = line["button"]
        if "keys" in line and line["keys"] != keys_before:
            out.append((at, "keys", line["keys"]))
            keys_before = line["keys"]
    out.sort(key=lambda row: row[0])
    return out


def send(env, kind, value, held, log, t0):
    if kind == "wheel":
        for _ in range(abs(value)):
            run_client.xdo(env, "click", "4" if value < 0 else "5")
            time.sleep(0.12)
    elif kind == "move":
        run_client.xdo(env, "mousemove", *value)
    elif kind == "button":
        run_client.xdo(env, "mousedown" if value == "right" else "mouseup", "3", check=False)
    elif kind == "keys":
        wanted = {XKEY[letter] for letter in value}
        for key in sorted(held - wanted):
            run_client.xdo(env, "keyup", key)
        for key in sorted(wanted - held):
            run_client.xdo(env, "keydown", key)
        held.clear()
        held.update(wanted)
    log.append({"kind": kind, "value": value, "sent_s": round(time.time() - t0, 4)})


def play(lines, binary, out, scratch):
    name = lines[0]["name"]
    window = tuple(lines[0].get("window") or (1280, 720))
    display = run_client.Display(scratch, window)
    env = run_client.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"
    run_client.require_silent_audio(env, "owner_live")
    argv = [str(binary), "-nosound", "pzr", "--window", f"{window[0]}x{window[1]}", "--profile", "faithful", "--position-log", str(out / f"{name}.jsonl"),
            "--set", "key.pan-camera=P", "play"]
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / f"{name}.client.log", "w"), stderr=subprocess.STDOUT)
    log, held = [], set()
    try:
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", window[0] // 2, window[1] // 2)
        time.sleep(WORLD_SETTLE_S)
        t0 = time.time()
        for at, kind, value in timeline(lines):
            wait = t0 + at - time.time()
            if wait > 0:
                time.sleep(wait)
            send(env, kind, value, held, log, t0)
        time.sleep(max(t0 + (lines[0]["settle"] + lines[0]["updates"]) / 60.0 + 0.5 - time.time(), 0))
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


def updates_of(path):
    return [r for r in (json.loads(l) for l in Path(path).read_text().splitlines() if l.strip()) if r.get("kind") == "update"]


def compare(live_path, recording_path, step=30):
    """The pan, zoom and aim direction of the two logs at the same seconds after the first aiming update, every `step` updates."""
    live, rec = updates_of(live_path), updates_of(recording_path)
    first = lambda rows: next(i for i, r in enumerate(rows) if r.get("aim"))
    a, b = first(live), first(rec)
    print(f"first aiming update: live {live[a]['n']}, recording {rec[b]['n']}; seconds after it, live | recording: zoom, pan, aim, facing")
    for k in range(0, min(len(live) - a, len(rec) - b), step):
        x, y = live[a + k], rec[b + k]
        print(f"{k:5d} z {x['cam']['zoom']:.3f} {y['cam']['zoom']:.3f}  pan {x['cam']['pan']} {y['cam']['pan']}  aim {x['aim']!s:5} {y['aim']!s:5}  facing {x['facing']:7.3f} {y['facing']:7.3f}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenarios", default="owner_arm")
    ap.add_argument("--binary", type=Path)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    ap.add_argument("--compare", nargs=2, metavar=("LIVE", "RECORDING"))
    args = ap.parse_args()
    if args.compare:
        compare(*args.compare)
        return 0
    for tool in ("xdotool", "Xvfb"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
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
    for name in sc.select(args.scenarios):
        scratch = Path(tempfile.mkdtemp(prefix="owner-live-"))
        try:
            print(f"{name}: exit {play(cat[name], args.binary.resolve(), args.out, scratch)}", flush=True)
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
