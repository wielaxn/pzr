#!/usr/bin/env python3
"""Window run of the live game: the played character climbs through the open window of the stock's capture (the menu action `Climb through`), the game is paused
after chosen updates of the climb and the picture of the real window is kept, from the room and from outdoors.

    python3 tools/parity/client_window/window_climb_drawn.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software] [--updates 0,24,48,72,96]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with
a scratch cache folder and the driver tests/oracle/ui/window_climb_driver.lua (PZR_MENU_DRIVER), which plays the creation screens with the Lua's own calls and climbs
the character through the window when the harness writes `setup in|out`, `climb N` (paused after N updates), `resume`. The pictures are the whole screen of the private
display with the interface hidden: DIR/ours_<in|out>_<N>.png and a crop round the body, DIR/crop_<in|out>_<N>.png. The stock's pictures of the same climb are
made by tests/oracle/traversal/window_shots.lua (heat maps against them: tools/imgdiff.py).

Checks (each PASS or FAIL, written to result.json): the climb ran (the position at the last pause is past the window's line); the pictures of different updates differ
inside the body box (the pose moves) and the frame of the window is drawn (the body box holds more than one colour). Exit status 0: every check passed; 1: a check
failed; 3: blocked (a tool or the client lock is missing). The pictures are for a look.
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "window_climb_driver.lua"
BODY_HALF_WIDTH = 110   # pixels either side of the middle of the screen the body box reaches
BODY_ABOVE = 190        # pixels above the middle of the screen (the character's feet are below the middle: the camera follows the body)
BODY_BELOW = 110
CHANGE_LEVEL = 20       # grey levels two pixels must differ by to count
MIN_CHANGED_PIXELS = 300
PAUSE_WAIT_S = 30
SETTLE_S = 1.0
UPDATES = (0, 24, 48, 72, 96)
WINDOW_LINE_X = 10725.0


def command(cache, word):
    (cache / "Lua" / "winclimb_cmd.txt").write_text(word + "\n")


def body_box(path):
    from PIL import Image
    width, height = Image.open(path).size
    return (width // 2 - BODY_HALF_WIDTH, height // 2 - BODY_ABOVE, width // 2 + BODY_HALF_WIDTH, height // 2 + BODY_BELOW)


def changed_in_box(first, second):
    from PIL import Image, ImageChops
    box = body_box(first)
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    return difference.crop(box).histogram()[255]


def colours_in_box(path):
    from PIL import Image
    return len(set(Image.open(path).convert("RGB").crop(body_box(path)).getdata()))


def last_line(log_path, word):
    lines = [line for line in log_path.read_text().splitlines() if line.startswith(word)]
    return lines[-1] if lines else ""


def crops(out, sides, updates):
    from PIL import Image
    for side in sides:
        for number in updates:
            path = out / f"ours_{side}_{number:03d}.png"
            if path.exists():
                Image.open(path).crop(body_box(path)).resize((440, 600)).save(out / f"crop_{side}_{number:03d}.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "window_climb_drawn"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--updates", default=",".join(str(u) for u in UPDATES))
    args = parser.parse_args()
    updates = [int(u) for u in args.updates.split(",")]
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
    binary = rc.build_client(args.profile)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-winclimb-drawn-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "winclimb_game.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "window_climb_drawn")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}, "places": {}}
    try:
        rc.wait_for_window(env, client)
        lg.wait_for(log_path, "menu", 1, "the menu", client)
        time.sleep(1.0)
        command(cache, "play")
        lg.wait_for(log_path, "loading", 1, "the loading screen", client)
        lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
        result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
        time.sleep(1.5)
        result["world_changed_pixels"] = lg.require_world_running(env, out)
        command(cache, "hideui")
        lg.wait_for(log_path, "ui_hidden", 1, "the interface to be hidden", client)
        # the squares of the window are loaded once the player stands beside them
        command(cache, "teleport")
        lg.wait_for(log_path, "teleported", 1, "the teleport to the window", client)
        time.sleep(8.0)
        command(cache, "setup in")
        lg.wait_for(log_path, "setup", 1, "the first set-up", client)
        time.sleep(1.0)
        sets = 1
        for side in ("in", "out"):
            places = {}
            for number in updates:
                command(cache, f"setup {side}")
                sets += 1
                lg.wait_for(log_path, "setup", sets, f"the set-up at the {side} side", client)
                time.sleep(1.2)
                command(cache, f"climb {max(number, 1)}")
                lg.wait_for(log_path, "paused", len(places) + (len(updates) if side == "out" else 0) + 1, f"the pause after {number} updates", client)
                time.sleep(0.8)
                lg.screenshot(env, out / f"ours_{side}_{number:03d}.png")
                places[number] = last_line(log_path, "paused")
                command(cache, "resume")
                lg.wait_for(log_path, "resumed", len(places) + (len(updates) if side == "out" else 0), "the game to run again", client)
                time.sleep(2.5)
            result["places"][side] = places
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "winclimb_game.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    checks = result["checks"]
    if "error" not in result:
        crops(out, ("in", "out"), updates)
        for side in ("in", "out"):
            paths = [out / f"ours_{side}_{u:03d}.png" for u in updates]
            moved = [changed_in_box(a, b) for a, b in zip(paths, paths[1:])]
            result.setdefault("changed_pixels", {})[side] = moved
            checks[f"pose_moves_{side}"] = all(pixels >= MIN_CHANGED_PIXELS for pixels in moved)
            checks[f"drawn_{side}"] = all(colours_in_box(path) > 50 for path in paths)
            last = result["places"][side].get(updates[-1], "")
            parts = last.split()
            x = float(parts[2]) if len(parts) >= 4 else 0.0
            checks[f"through_{side}"] = (x > WINDOW_LINE_X) if side == "in" else (x < WINDOW_LINE_X)
    status = 0
    for name, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1))
    return int(bool(status) or "error" in result)


if __name__ == "__main__":
    sys.exit(main())
