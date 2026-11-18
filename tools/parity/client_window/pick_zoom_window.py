#!/usr/bin/env python3
"""Window run of the live game: the object under the pointer at every zoom level (task CONTAINER-HITBOX, owner report 2026-11-17).

    python3 tools/parity/client_window/pick_zoom_window.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software] [--levels 25,50,...] [--keys]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/pick_zoom_driver.lua (PZR_MENU_DRIVER) and a zoom list with every
level (`option.zoomLevels2x`), stands the character beside the door of the house at 10722, 10275, and walks the zoom from the widest level to the narrowest with real
X wheel input over the bare view. At every level it computes, from the zoom the game reports and the character's place alone (the follow of camera.md F1 and the
projection of projection.md W1, written again here), the screen point of a container and a window, and clicks there with the real left button: the object event
the click raises must name that object; the door picker is asked at the door's point and must find it. A floor item is right clicked at its point (the menu must hold `Grab`) and 120 pixels away (it must not).

Checks (PASS or FAIL, written to result.json): `pick_<level>_container`, `_door`, `_window`, `_floor_item` for each level. Pictures with the pointer on the container
(`level_<level>.png`) are written to OUT for a look. Exit status 0: every check passed; 1: a check failed; 3: blocked.
"""
import argparse
import json
import math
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
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "pick_zoom_driver.lua"
CLIENT_LOG = None
DEFAULT_LEVELS = [25, 50, 75, 100, 125, 150, 175, 200, 225, 250]
BARE_VIEW = (640, 90)         # a point of the world no window covers once the character window is shut
DISMISS_AT = (1150, 560)
NOTE_WAIT_S = 20
SETTLE_S = 1.6                # the zoom walks to its level at 0.03 an update: a level apart takes under a second
WHEEL_NOTCHES_OUT = 12
GRAB_RADIUS_UNITS = 48        # the grab entry's radius round the pointer is this many pixels over the zoom (world-interaction WI34)
GRAB_MISS_MARGIN = 60         # pixels past the radius at which the grab entry must be gone
CONTAINER_HEIGHT = 0.3        # levels above the floor: the lower middle of a counter or a wardrobe, where no object of a neighbour square draws
WINDOW_WIDTH, WINDOW_HEIGHT = 1280, 720
HALF_TILE_WIDTH, HALF_TILE_HEIGHT, LEVEL_HEIGHT, FEET_BELOW_CENTRE = 64.0, 32.0, 192.0, 56.0


def command(cache, word):
    (cache / "Lua" / "pick_zoom_cmd.txt").write_text(word + "\n")


def lines_with(log_path, prefix):
    return [line for line in lg.read_log(log_path) if line.startswith(prefix)]


def ask(cache, log_path, client, word, prefix):
    """Writes a command and waits for the one new note it gives, which starts with `prefix`."""
    before = len(lines_with(log_path, prefix))
    command(cache, word)
    deadline = time.time() + NOTE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for `{word}`")
        lines = lines_with(log_path, prefix)
        if len(lines) > before:
            return lines[-1]
        time.sleep(0.3)
    raise RuntimeError(f"timed out waiting for the note of `{word}`: {lg.read_log(log_path)}")


def screen_point(player, zoom, target):
    """The window pixel the camera that follows `player` draws the map point `target` at (camera.md F1, projection.md W1); both are (x, y, level)."""
    picture = (int(WINDOW_WIDTH * zoom), int(WINDOW_HEIGHT * zoom))
    offset_x = int(HALF_TILE_WIDTH * (player[0] - player[1]) - picture[0] / 2.0)
    offset_y = int(HALF_TILE_HEIGHT * (player[0] + player[1]) - LEVEL_HEIGHT * player[2] - picture[1] / 2.0 - FEET_BELOW_CENTRE)
    across = HALF_TILE_WIDTH * (target[0] - target[1]) - offset_x
    down = HALF_TILE_HEIGHT * (target[0] + target[1]) - LEVEL_HEIGHT * target[2] - offset_y
    return round(across / zoom), round(down / zoom)


ERRORS_SEEN = []   # (what was done, the new Lua error lines) in order: the client's log is read after each click


def click(env, point, button, settle=0.7, what=""):
    rc.xdo(env, "mousemove", *[str(v) for v in point])
    time.sleep(0.3)
    rc.xdo(env, "mousedown", str(button))
    time.sleep(0.1)
    rc.xdo(env, "mouseup", str(button))
    time.sleep(settle)
    if what and CLIENT_LOG:
        errors = lua_errors(CLIENT_LOG.parent)
        if len(errors) > sum(len(lines) for _, lines in ERRORS_SEEN):
            ERRORS_SEEN.append((what, errors[sum(len(lines) for _, lines in ERRORS_SEEN):]))


def zoom_now(cache, log_path, client):
    values = ask(cache, log_path, client, "zoom_state", "zoom_state").split()[1:]
    zoom, x, y, z = (float(value) for value in values)
    return zoom, (x, y, z)


def go_to_level(env, cache, log_path, client, level, keys=False):
    """Wheels over the bare view (or presses the zoom keys, `=` in and `-` out) until the game's zoom is `level` percent; returns the zoom and the player's place."""
    wanted = level / 100.0
    for _ in range(WHEEL_NOTCHES_OUT + 2):
        zoom, place = zoom_now(cache, log_path, client)
        if abs(zoom - wanted) < 0.005:
            return zoom, place
        if keys:
            key = "equal" if zoom > wanted else "minus"
            rc.xdo(env, "keydown", key)
            time.sleep(0.15)
            rc.xdo(env, "keyup", key)
        else:
            rc.xdo(env, "mousemove", *[str(v) for v in BARE_VIEW])
            time.sleep(0.2)
            rc.xdo(env, "click", "4" if zoom > wanted else "5")
        time.sleep(SETTLE_S)
    raise RuntimeError(f"the zoom never reached level {level}: now {zoom_now(cache, log_path, client)[0]}")


def clicked_object(cache, log_path, client, env, point, button, name):
    """Clicks at `point` and returns the note of the object the click raised (kind and square), or `nothing`."""
    before = len(lines_with(log_path, "picked"))
    click(env, point, button, what=f"{name} click at {point}")
    notes = lines_with(log_path, "picked")[before:]
    return notes[-1] if notes else "nothing"


def menu_has_grab(cache, log_path, client):
    return "Grab" in ask(cache, log_path, client, "menu_state", "menu ")


def check_level(env, cache, log_path, client, out, level, probe, floor_square, result, keys=False):
    zoom, player = go_to_level(env, cache, log_path, client, level, keys)
    box, window, door = probe["box"], probe["window"], probe["door"]
    floor = player[2]
    checks = result["checks"]
    spots = {"container": (screen_point(player, zoom, (box[0] + 0.5, box[1] + 0.5, floor + CONTAINER_HEIGHT)), f"container {box[0]},{box[1]}")}
    window_edge = (window[0] + 0.5, window[1]) if probe["window_north"] else (window[0], window[1] + 0.5)
    spots["window"] = (screen_point(player, zoom, (*window_edge, floor + 0.5)), f"window {window[0]},{window[1]}")
    note = result["levels"][str(level)] = {"zoom": zoom, "player": list(player), "points": {}}
    for kind, (point, expected) in spots.items():
        if kind == "container":
            rc.xdo(env, "mousemove", *[str(v) for v in point])
            time.sleep(0.5)
            lg.screenshot(env, out / f"level_{level}.png")
        answer = clicked_object(cache, log_path, client, env, point, 1, kind)
        note["points"][kind] = {"pixel": list(point), "answer": answer}
        checks[f"pick_{level}_{kind}"] = expected in answer
        click(env, DISMISS_AT, 1, what=f"dismiss after {kind}")
    # the door: the door picker at the door's middle (the left click picks the best scored of the objects there, and a counter beside the door can win it)
    door_point = screen_point(player, zoom, (door[0] + 0.5, door[1], floor + 0.5))
    answer = ask(cache, log_path, client, f"pick_door {door_point[0]} {door_point[1]}", "door_pick")
    note["points"]["door"] = {"pixel": list(door_point), "answer": answer}
    checks[f"pick_{level}_door"] = answer == "door_pick door"
    floor_point = screen_point(player, zoom, (floor_square[0] + 0.5, floor_square[1] + 0.5, floor))
    for name, point, wanted in (("floor_item", floor_point, True), ("floor_item_far", (floor_point[0] + round(GRAB_RADIUS_UNITS / zoom) + GRAB_MISS_MARGIN, floor_point[1]), False)):
        click(env, point, 3, what=f"{name} right click at {point}")
        has = menu_has_grab(cache, log_path, client)
        note["points"][name] = {"pixel": list(point), "grab": has}
        checks[f"pick_{level}_{name}"] = has == wanted
        click(env, DISMISS_AT, 1, what=f"dismiss after {name}")


def parse_probe(line):
    words = line.split()
    return {
        "box": (int(words[2]), int(words[3])),
        "window": (int(words[5]), int(words[6])),
        "window_north": words[7] == "true",
        "door": (int(words[9]), int(words[10])),
        "player": tuple(float(value) for value in words[12:15]),
    }


def run_steps(env, cache, log_path, client, out, args, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    result["world_changed_pixels"] = lg.require_world_running(env, out)
    command(cache, "stand_door")
    lg.wait_for(log_path, "door_at", 1, "the door's pixel", client)
    time.sleep(3.0)
    probe = parse_probe(ask(cache, log_path, client, "probe", "probe"))
    floor_line = ask(cache, log_path, client, "floor_item", "floor_item").split()
    floor_square = (int(floor_line[1]), int(floor_line[2]))
    result["probe"] = {key: list(value) if isinstance(value, tuple) else value for key, value in probe.items()}
    result["levels"] = {}
    for level in sorted(args.levels, reverse=True):
        check_level(env, cache, log_path, client, out, level, probe, floor_square, result, args.keys)
    for level in sorted(args.levels):
        check_level(env, cache, log_path, client, out, level, probe, floor_square, result, args.keys)
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "pick_zoom_window"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--levels", type=lambda text: [int(v) for v in text.split(",")], default=DEFAULT_LEVELS, help="zoom levels in percent")
    parser.add_argument("--keys", action="store_true", help="move the zoom with the zoom keys instead of the wheel")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-pick-zoom-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    env["PZR_SET"] = "\n".join([env.get("PZR_SET", ""), "option.zoomLevels2x=" + ";".join(str(level) for level in sorted(set(args.levels + [100])))]).strip("\n")
    argv = [str(rc.build_client(args.profile)), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "pick_zoom_window")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    global CLIENT_LOG
    CLIENT_LOG = out / "client.log"
    log_path = cache / "Lua" / "pick_zoom.log"
    result = {"checks": {}}
    try:
        run_steps(env, cache, log_path, client, out, args, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "pick_zoom.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    result["errors_after"] = ERRORS_SEEN
    status = 1 if "error" in result else 0
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({key: value for key, value in result.items() if key != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
