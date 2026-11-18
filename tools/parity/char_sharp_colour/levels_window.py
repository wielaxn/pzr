#!/usr/bin/env python3
"""Pictures of our played game at every zoom level in a real window of any size (the owner's is 2560 by 1440), the character standing on a given square, the camera still
and at a fraction of a square, with and without the body: the input of `levels.py` and `recording_metric.py`.

    python3 tools/parity/char_sharp_colour/levels_window.py --size 2560x1440 --scene r_charlook_levels_fence_lit --out DIR [--levels 2.5,2,...] [--binary PATH]

The window is a private Xvfb of the same size (nothing on any desktop; `-nosound`), under the client lock. One launch with the body drawn (`<scene>__zNNN[m]_visible.png`), one with
its drawing off (`..._hidden.png`). The player is put on the scene's square (the driver's `goto`) at its middle (still) or at the fractions (0.81, 0.67) of the stock's moving phases
(`m`), the zoom keys step to each level of the scene, `sizes.json` records the window and the picture of each shot. The stock's frames of the same scene are taken by
`python3 tools/oracle/screens.py --size WxH --scene NAME`.
"""
import argparse
import fcntl
import importlib.util
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402


def load_sibling(name):
    """capture_ours.py of this folder under another module name (the wear_stockpic tool it builds on is also called capture_ours)."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).resolve().parent / "capture_ours.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


co = load_sibling("char_sharp_colour_capture")

wear = co.wear
SCENE_DIR = co.SCENE_DIR
STILL_OFFSET = (0.5, 0.5)
MOVING_OFFSET = (0.81, 0.67)
GOTO_SETTLE_S = 1.5


def start_game(args, scratch, out, extra):
    """The menu to a new game in a window of `args.size` (what wear.start_game does at 1280 by 720), the interface hidden."""
    width, height = args.size
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch, screen=(width, height))
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(wear.DRIVER)
    log_path = cache / "Lua" / "wear_game.log"
    argv = [str(args.binary), "-nosound", f"-cachedir={cache}", "pzr", "--window", f"{width}x{height}", "--report", str(out / "report.json"), *extra]
    rc.require_silent_audio(env, "char_sharp_colour")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    wear.command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    lg.wait_for_the_world(env, out)
    time.sleep(1.0)
    wear.command(cache, "hideui")
    lg.wait_for(log_path, "ui_hidden", 1, "the hidden interface", client)
    time.sleep(2.0)
    return display, env, cache, log_path, client


def go_to(cache, log_path, client, square, offset, count):
    wear.command(cache, f"goto {square[0] + offset[0]} {square[1] + offset[1]} 0")
    lg.wait_for(log_path, "goto", count, "the move to the scene's square", client)
    time.sleep(GOTO_SETTLE_S)


def shoot(args, scene_name, scene, kind, sizes):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-levels-window-"))
    levels = args.levels
    hour = co.hour_setting(scene["hour"])
    body = [] if kind == "visible" else ["--set", "extra-3d-character=false", "--set", "extra-placeholder-character=false"]
    display, env, cache, log_path, client = start_game(args, scratch, Path(args.out), [*hour, *co.ZOOM_LEVELS, *body])
    square = (scene["x"], scene["y"])
    moves = 0
    try:
        if kind == "visible":
            wear.command(cache, wear.description_word(scene_name, scene))
            wear.done(log_path, 1, client)
            time.sleep(wear.SETTLE_S)
        if args.hold_desaturation is not None:
            wear.command(cache, f"desat {args.hold_desaturation}")
            lg.wait_for(log_path, "desat_set", 1, "the desaturation", client)
        at = 1.0
        for suffix, offset in (() if args.walk_only else (("", STILL_OFFSET), ("m", MOVING_OFFSET))):
            moves += 1
            go_to(cache, log_path, client, square, offset, moves)
            for zoom in (levels if suffix == "" else reversed(levels)):
                at = co.step_to(env, at, zoom)
                time.sleep(co.ZOOM_SETTLE_S)
                path = Path(args.out) / f"{scene_name}__{co.zoom_tag(zoom)}{suffix}_{kind}.png"
                lg.screenshot(env, path)
                sizes[path.name] = {"window": list(args.size), "picture": [round(args.size[0] * zoom), round(args.size[1] * zoom)], "zoom": zoom, "offset": list(offset)}
                print(path.name, flush=True)
        if kind == "visible" and (args.walk or args.walk_only):
            walk_shots(args, env, cache, log_path, client, scene_name, square, levels, at, moves + 1, sizes)
    finally:
        wear.stop(display, client, scratch, Path(args.out))


WALK_KEYS = ("d", "a")      # held in turn, so the character walks one way and back and stays near its square
WALK_SETTLE_S = 1.0         # a key held this long: the camera follows the walking character at its walking speed


def walk_shots(args, env, cache, log_path, client, scene_name, square, levels, at, move_count, sizes):
    """One picture per level while a movement key is held (the window draws the body over the canvas, the camera moves): `<scene>__zNNNw_visible.png`, two a level
    (`w` and `w2`, a quarter second apart) so the walk's own sub-pixel phases are two."""
    go_to(cache, log_path, client, square, STILL_OFFSET, move_count)
    for number, zoom in enumerate(levels):
        at = co.step_to(env, at, zoom)
        time.sleep(co.ZOOM_SETTLE_S)
        key = WALK_KEYS[number % 2]
        rc.xdo(env, "keydown", key)
        time.sleep(WALK_SETTLE_S)
        for tag in ("w", "w2"):
            path = Path(args.out) / f"{scene_name}__{co.zoom_tag(zoom)}{tag}_visible.png"
            lg.screenshot(env, path)
            sizes[path.name] = {"window": list(args.size), "zoom": zoom, "moving": key}
            print(path.name, flush=True)
            time.sleep(0.25)
        rc.xdo(env, "keyup", key)
        time.sleep(0.8)


def size_of(text):
    width, height = text.lower().split("x")
    return int(width), int(height)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", default="r_charlook_levels_fence_lit")
    parser.add_argument("--size", type=size_of, default=(2560, 1440))
    parser.add_argument("--out", required=True)
    parser.add_argument("--levels", default=",".join(f"{z:g}" for z in co.ALL_LEVELS), help="the zoom levels, comma separated, in the order of the zoom keys' walk (2.5 farthest out)")
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--hold-desaturation", type=float, default=None, help="hold the climate's desaturation (the stock's frames carry the value of their sidecars)")
    parser.add_argument("--walk", action="store_true", help="also a picture per level while a movement key is held (the visible launch only)")
    parser.add_argument("--walk-only", action="store_true", help="only the pictures taken while a key is held (the visible launch)")
    parser.add_argument("--hidden-only", action="store_true")
    parser.add_argument("--visible-only", action="store_true")
    args = parser.parse_args()
    args.levels = [float(z) for z in args.levels.split(",")]
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if shutil.which("Xvfb") is None or shutil.which("xdotool") is None or not Path(args.binary).exists():
        print("blocked: the client binary, Xvfb or xdotool is missing")
        return 3
    copy = out / "pz-client"
    shutil.copy2(args.binary, copy)
    args.binary = copy
    scene = json.loads((SCENE_DIR / f"{args.scene}.json").read_text())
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
    sizes_path = out / "sizes.json"
    sizes = json.loads(sizes_path.read_text()) if sizes_path.exists() else {}
    try:
        for kind in ("visible", "hidden"):
            if (kind == "hidden" and args.visible_only) or (kind == "visible" and args.hidden_only):
                continue
            shoot(args, args.scene, scene, kind, sizes)
    except Exception as error:
        print(f"failed: {error}")
        return 1
    finally:
        sizes_path.write_text(json.dumps(sizes, indent=1))
        fcntl.flock(lock, fcntl.LOCK_UN)
    return 0


if __name__ == "__main__":
    sys.exit(main())
