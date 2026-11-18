#!/usr/bin/env python3
"""Window run of the videos after every route back to the main menu (task VIDEO-RETURN): the title screen's video and the new game screen's preview video must play in the
window as they do at the first start, after the tutorial button, a reset of the Lua world and the exit to the menu from a game.

    python3 tools/parity/client_window/menu_return_video_drawn.py [--out DIR] [--profile release|dev] [--binary PATH] [--routes tutorial,reset,game]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with a scratch
cache folder and the driver tests/oracle/ui/menu_return_driver.lua (PZR_MENU_DRIVER). At the first menu and after each route the harness takes two pictures of the title screen
two seconds apart, opens the new game screen and takes two pictures of it, and closes it. Routes: `tutorial` (the tutorial is not built: the menu is made again), `reset`
(`ResetLua`), `game` (play to the world, then exit to the menu: the stock's route after a game).

Checks (each PASS or FAIL, written to result.json), for the first menu and for each route:
  title_not_black / title_changes      the whole picture of the title screen is lighter than MIN_MEAN and differs between the two pictures by more than TITLE_MIN_CHANGE (the video plays behind the interface);
  preview_not_black / preview_changes  the middle of the new game screen's preview part is lighter than MIN_MEAN and differs between the two pictures.
The pictures are written to OUT for a look. Exit status 0: every check passed; 1: a check failed; 3: blocked.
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "menu_return_driver.lua"
LOCK_WAIT_S = 1800
MIN_MEAN = 8.0
MIN_CHANGE = 0.5
# The title screen is mostly the static interface: measured after a route back to the menu, a window that painted the old world's textures changed 0.8 to 1.5 between two pictures,
# a window that plays the video 3.4 to 3.95.
TITLE_MIN_CHANGE = 2.0
MENU_SETTLE_S = 6.0
SCREEN_SETTLE_S = 3.0
LATER_S = 2.0
ROUTES = ("tutorial", "reset", "game")


def grey(path):
    from PIL import Image
    import numpy as np
    return np.asarray(Image.open(path).convert("L"), dtype=float)


def preview_region(picture):
    """The middle of the part of the window the preview covers: a tenth to nine tenths of the width, a tenth to a half of the height."""
    height, width = picture.shape
    return picture[height // 10:height // 2, width // 10:width * 9 // 10]


def command(cache, word):
    (cache / "Lua" / "menu_return_cmd.txt").write_text(word + "\n")


def take_lock():
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return lock
        except BlockingIOError:
            if time.time() > deadline:
                return None
            time.sleep(2)


def pair(env, out, name):
    lg.screenshot(env, out / f"{name}_a.png")
    time.sleep(LATER_S)
    lg.screenshot(env, out / f"{name}_b.png")
    return grey(out / f"{name}_a.png"), grey(out / f"{name}_b.png")


def look(env, out, cache, log_path, client, stage, menus_seen):
    """The title screen and the new game screen of the menu now entered (the `menus_seen`-th menu of the process)."""
    lg.wait_for(log_path, "menu", menus_seen, f"the menu ({stage})", client)
    time.sleep(MENU_SETTLE_S)
    facts = {}
    first, second = pair(env, out, f"{stage}_title")
    facts["title"] = {"mean": round(float(first.mean()), 1), "change": round(float(abs(first - second).mean()), 2)}
    command(cache, "solo")
    lg.wait_for(log_path, "solo", menus_seen, f"the new game screen ({stage})", client)
    time.sleep(SCREEN_SETTLE_S)
    first, second = pair(env, out, f"{stage}_preview")
    first, second = preview_region(first), preview_region(second)
    facts["preview"] = {"mean": round(float(first.mean()), 1), "change": round(float(abs(first - second).mean()), 2)}
    command(cache, "close")
    lg.wait_for(log_path, "closed", menus_seen, f"the screen closed ({stage})", client)
    return facts


def route_tutorial(cache, log_path, client, env):
    command(cache, "tutorial")


def route_reset(cache, log_path, client, env):
    command(cache, "reset")


def route_game(cache, log_path, client, env):
    """Plays to the world and exits to the menu (the driver's `exit` is the shipped call of the Escape menu's exit to the menu)."""
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(3.0)
    command(cache, "exit")


ROUTE_STEPS = {"tutorial": route_tutorial, "reset": route_reset, "game": route_game}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "menu_return_video_drawn"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--binary", default="")
    parser.add_argument("--no-lock", action="store_true", help="do not take the client lock (a caller that holds it already)")
    parser.add_argument("--routes", default=",".join(ROUTES))
    args = parser.parse_args()
    routes = [route for route in args.routes.split(",") if route]
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool", "import"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    binary = Path(args.binary) if args.binary else rc.build_client(args.profile)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-menu-return-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "menu_return.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    rc.require_silent_audio(env, "menu_return_video_drawn")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"stages": {}, "checks": {}}
    try:
        rc.wait_for_window(env, client)
        menus_seen = 1
        result["stages"]["first start"] = look(env, out, cache, log_path, client, "first", menus_seen)
        for route in routes:
            ROUTE_STEPS[route](cache, log_path, client, env)
            menus_seen += 1
            result["stages"][f"after {route}"] = look(env, out, cache, log_path, client, route, menus_seen)
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        if log_path.exists():
            shutil.copy(log_path, out / "menu_return.log")
        shutil.rmtree(scratch, ignore_errors=True)
    for stage, facts in result["stages"].items():
        for screen, row in facts.items():
            result["checks"][f"{stage}: {screen} not black"] = row["mean"] > MIN_MEAN
            result["checks"][f"{stage}: {screen} changes"] = row["change"] > (TITLE_MIN_CHANGE if screen == "title" else MIN_CHANGE)
    (out / "result.json").write_text(json.dumps(result, indent=2))
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
    print(json.dumps(result["stages"]), result.get("error", ""), f"pictures in {out}")
    return 0 if result["checks"] and all(result["checks"].values()) and "error" not in result else 1


if __name__ == "__main__":
    sys.exit(main())
