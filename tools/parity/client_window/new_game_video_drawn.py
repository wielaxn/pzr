#!/usr/bin/env python3
"""Window run of the new game screen's preview video (task NG-VIDEO): the picture of the real window must show a video that is not black and that changes.

    python3 tools/parity/client_window/new_game_video_drawn.py [--out DIR] [--profile release|dev] [--binary PATH]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with a
scratch cache folder and the driver tests/oracle/ui/new_game_video_driver.lua (PZR_MENU_DRIVER), which opens the new game screen when the harness writes `solo`.
The harness takes pictures of the window at the start of the screen and two seconds later.

Checks (each PASS or FAIL, written to result.json):
  preview_not_black   the preview region (its middle part) of the first picture is lighter than the screen's own dark panel (mean grey above MIN_MEAN);
  preview_changes     the preview region differs between the two pictures (mean absolute grey difference above MIN_CHANGE).
The pictures are written to OUT (first.png, second.png) for a look. Exit status 0: every check passed; 1: a check failed; 3: blocked.
"""
import argparse
import fcntl
import json
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "new_game_video_driver.lua"
MIN_MEAN = 8.0
MIN_CHANGE = 0.5
OPEN_WAIT_S = 2.0
STEPS = ["solo", "pick 2", "pick 3", "pick 4", "pick 1", "close", "solo"]
LATER_S = 2.0


def region_pixels(path):
    """The middle of the part of the window the preview covers: a tenth to nine tenths of the width, a tenth to a half of the height."""
    from PIL import Image
    import numpy as np
    picture = Image.open(path).convert("L")
    width, height = picture.size
    return np.asarray(picture.crop((width // 10, height // 10, width * 9 // 10, height // 2)), dtype=float)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "new_game_video_drawn"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--binary", default="")
    parser.add_argument("--size", default="1280x720", help="the window's size, WIDTHxHEIGHT (written to the cache's options.ini)")
    parser.add_argument("--click", action="store_true", help="open the screen with a real click on the survival button")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + lg.LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    binary = Path(args.binary) if args.binary else rc.build_client(args.profile)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-new-game-video-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    width, height = (int(value) for value in args.size.split("x"))
    (cache / "options.ini").write_text(f"width={width}\nheight={height}\nfullScreen=false\n")
    display = rc.Display(scratch, (width, height))
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "new_game_video.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    rc.require_silent_audio(env, "new_game_video_drawn")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}, "steps": {}}
    try:
        rc.wait_for_window(env, client)
        lg.wait_for(log_path, "menu", 1, "the menu", client)
        time.sleep(1.0)
        if args.click:
            (cache / "Lua" / "new_game_video_cmd.txt").write_text("where\n")
            x, y = (int(value) for value in lg.wait_for(log_path, "button", 1, "the survival button", client).split()[1:3])
            rc.xdo(env, "mousemove", x, y)
            time.sleep(0.5)
            rc.xdo(env, "mousedown", 1)
            time.sleep(0.1)
            rc.xdo(env, "mouseup", 1)
        seen = 0
        for step in STEPS:
            seen += 1
            if args.click and step == "solo":
                time.sleep(OPEN_WAIT_S)
                lg.screenshot(env, out / f"{seen:02d}_solo_a.png")
                time.sleep(LATER_S)
                lg.screenshot(env, out / f"{seen:02d}_solo_b.png")
                continue
            (cache / "Lua" / "new_game_video_cmd.txt").write_text(step + "\n")
            lg.wait_for(log_path, step, 1, step, client) if step == "solo" else time.sleep(0.5)
            time.sleep(OPEN_WAIT_S)
            lg.screenshot(env, out / f"{seen:02d}_{step.replace(' ', '_')}_a.png")
            time.sleep(LATER_S)
            lg.screenshot(env, out / f"{seen:02d}_{step.replace(' ', '_')}_b.png")
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
    if "error" not in result:
        seen = 0
        for step in STEPS:
            seen += 1
            stem = f"{seen:02d}_{step.replace(' ', '_')}"
            first, second = region_pixels(out / f"{stem}_a.png"), region_pixels(out / f"{stem}_b.png")
            result["steps"][step + f" ({seen})"] = {"mean": round(float(first.mean()), 1), "change": round(float(abs(first - second).mean()), 2)}
        for name, row in result["steps"].items():
            if "close" in name:
                continue
            result["checks"][name + " not black"] = row["mean"] > MIN_MEAN
            result["checks"][name + " changes"] = row["change"] > MIN_CHANGE
    (out / "result.json").write_text(json.dumps(result, indent=2))
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
    print(json.dumps(result["steps"]), result.get("error", ""), f"pictures in {out}")
    return 0 if result["checks"] and all(result["checks"].values()) and "error" not in result else 1


if __name__ == "__main__":
    sys.exit(main())
