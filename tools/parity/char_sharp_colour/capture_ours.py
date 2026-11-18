#!/usr/bin/env python3
"""Pictures of our played game for the character look scenes of the stock (tools/oracle/screen_scenes/r_charlook_*.json): the same description, the same worn list, the same
zooms, in the real window of our client on a private display (nothing on any desktop; silent), 1280 by 720 like the stock's window.

    python3 tools/parity/char_sharp_colour/capture_ours.py [--scene r_charlook_bare_off ...] [--out DIR] [--binary PATH] [--hour H]

What it does: one launch with the body drawn: the character is described (`describe`), the interface hidden, and for each zoom of the scene (1.0, 0.75, 0.5, 0.25 by the zoom-in key,
the levels list `25;50;75`) a screenshot `<scene>__zNNN_visible.png`; one launch with the body's drawing off: `<scene>__zNNN_hidden.png` (the frame without the body). The
window size and the picture's size (window times zoom) of every shot go to `sizes.json`. The sky's light is set to the scene's hour. Under the client lock.
Exit status 0: every picture was taken; 3: blocked; 1: a step failed.
"""
import argparse
import fcntl
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "wear_stockpic"))
import capture_ours as wear  # noqa: E402
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

SCENE_DIR = ROOT / "tools" / "oracle" / "screen_scenes"
ALL_LEVELS = [2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25]     # the stock's ten built-in levels, from the farthest out to the farthest in
ZOOM_LEVELS = ["--set", "option.zoomLevels2x=25;50;75;125;150;175;200;225;250"]
ZOOM_SETTLE_S = 3.0      # the zoom walks to its target at 1.44 levels a second
WINDOW = (1280, 720)


def hour_setting(hour):
    return ["--set", rc.PINNED_RANDOM_SEED, "--set", f"number.extra-fixed-hour-of-day={hour:g}"]


def zoom_phases(scene):
    """The zooms of the scene in the order its phases take them, each once."""
    seen = []
    for phase in scene["phases"]:
        zoom = phase.get("zoom", scene["zoom"])
        if zoom not in seen:
            seen.append(zoom)
    return seen


def zoom_tag(zoom):
    return f"z{round(zoom * 100):03d}"


def step_to(env, at, target):
    """Presses the zoom keys from the level `at` to the level `target` of ALL_LEVELS (`=` zooms in: the next smaller factor) and returns `target`."""
    here, there = ALL_LEVELS.index(at), ALL_LEVELS.index(target)
    for _ in range(abs(there - here)):
        rc.xdo(env, "key", "equal" if there > here else "minus")
        time.sleep(0.4)
    return target


def shoot_zooms(env, out, name, scene, kind, sizes):
    """Takes the picture of each zoom of the scene, stepping from the level the game starts at (1.0) to each next level of the scene by the zoom keys."""
    at = 1.0
    for zoom in zoom_phases(scene):
        at = step_to(env, at, zoom)
        time.sleep(ZOOM_SETTLE_S)
        path = out / f"{name}__{zoom_tag(zoom)}_{kind}.png"
        lg.screenshot(env, path)
        sizes[path.name] = {"window": list(WINDOW), "picture": [round(WINDOW[0] * zoom), round(WINDOW[1] * zoom)], "zoom": zoom}
        print(path.name, flush=True)
    if kind != "visible":
        return
    # the moving pictures come after every still one, level by level back (the character walks, so a still picture after them would stand somewhere else)
    for zoom in reversed(zoom_phases(scene)):
        if any(phase["name"] == f"{zoom_tag(zoom)}m_visible" for phase in scene["phases"]):
            at = step_to(env, at, zoom)
            time.sleep(ZOOM_SETTLE_S)
            shoot_moving(env, out, name, zoom, sizes)


MOVING_KEYS = ["d", "a"]      # held in turn: the character walks one way and back, so it stays near where the scene started


def shoot_moving(env, out, name, zoom, sizes):
    """A picture while a movement key is held: the camera follows the walking character, so the picture is a moving camera's (the body is left to the window, the canvas moves)."""
    key = MOVING_KEYS[len(sizes) % 2]
    rc.xdo(env, "keydown", key)
    time.sleep(1.0)
    path = out / f"{name}__{zoom_tag(zoom)}m_visible.png"
    lg.screenshot(env, path)
    rc.xdo(env, "keyup", key)
    sizes[path.name] = {"window": list(WINDOW), "zoom": zoom, "moving": key}
    print(path.name, flush=True)
    time.sleep(1.5)


def climate_phases(scene):
    """The phases of a scene that hold the climate's desaturation: (phase name without its hidden or visible word, value)."""
    seen = []
    for phase in scene["phases"]:
        value = phase.get("climate", {}).get("FLOAT_DESATURATION")
        tag = phase["name"].rsplit("_", 1)[0]
        if value is not None and (tag, value) not in seen:
            seen.append((tag, value))
    return seen


def shoot_climates(env, cache, log_path, client, out, name, scene, kind, sizes):
    """One picture per held desaturation of the scene, at the scene's first zoom (the zoom is stepped to by the zoom-in key)."""
    zoom = scene["zoom"]
    step_to(env, 1.0, zoom)
    time.sleep(ZOOM_SETTLE_S)
    for tag, value in climate_phases(scene):
        wear.command(cache, f"desat {value}")
        lg.wait_for(log_path, "desat_set", 1 + [v for _, v in climate_phases(scene)].index(value), "the desaturation", client)
        time.sleep(wear.SETTLE_S)
        path = out / f"{name}__{tag}_{kind}.png"
        lg.screenshot(env, path)
        sizes[path.name] = {"window": list(WINDOW), "picture": [round(WINDOW[0] * zoom), round(WINDOW[1] * zoom)], "zoom": zoom, "desaturation": value}
        print(path.name, flush=True)


def hold_desaturation(args, cache, log_path, client):
    """Holds the climate's desaturation at the value asked for (the stock's lighting-off pictures were taken with 0.587 held by its debug option)."""
    if args.desaturation is None:
        return
    wear.command(cache, f"desat {args.desaturation}")
    lg.wait_for(log_path, "desat_set", 1, "the desaturation", client)
    time.sleep(wear.SETTLE_S)


def capture_visible(args, scene_items, out, sizes):
    for name, scene in scene_items:
        scratch = Path(tempfile.mkdtemp(prefix="pzr-char-look-"))
        display, env, cache, log_path, client = wear.start_game(args, scratch, out, [*hour_setting(scene["hour"]), *ZOOM_LEVELS], 0)
        try:
            hold_desaturation(args, cache, log_path, client)
            wear.command(cache, wear.description_word(name, scene))
            wear.done(log_path, 1, client)
            time.sleep(wear.SETTLE_S)
            if climate_phases(scene):
                shoot_climates(env, cache, log_path, client, out, name, scene, "visible", sizes)
            else:
                shoot_zooms(env, out, name, scene, "visible", sizes)
        finally:
            wear.stop(display, client, scratch, out)


def capture_hidden(args, scene_items, out, sizes):
    for name, scene in scene_items:
        scratch = Path(tempfile.mkdtemp(prefix="pzr-char-look-"))
        no_body = ["--set", "extra-3d-character=false", "--set", "extra-placeholder-character=false", *hour_setting(scene["hour"]), *ZOOM_LEVELS]
        display, env, cache, log_path, client = wear.start_game(args, scratch, out, no_body, 0)
        try:
            hold_desaturation(args, cache, log_path, client)
            if climate_phases(scene):
                shoot_climates(env, cache, log_path, client, out, name, scene, "hidden", sizes)
            else:
                shoot_zooms(env, out, name, scene, "hidden", sizes)
        finally:
            wear.stop(display, client, scratch, out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", action="append", required=True)
    parser.add_argument("--out", default=str(ROOT / ".local" / "engine" / "char_sharp_colour"))
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--desaturation", type=float, help="hold the climate's desaturation at this value (0.5872 is what the stock's lighting-off scenes read)")
    parser.add_argument("--hidden-only", action="store_true")
    parser.add_argument("--visible-only", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if shutil.which("Xvfb") is None or shutil.which("xdotool") is None or not Path(args.binary).exists():
        print("blocked: the client binary, Xvfb or xdotool is missing")
        return 3
    copy = out / "pz-client"
    shutil.copy2(args.binary, copy)
    args.binary = copy
    args.zoom_presses = 0
    scene_items = [(n, json.loads((SCENE_DIR / f"{n}.json").read_text())) for n in args.scene]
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
        if not args.hidden_only:
            capture_visible(args, scene_items, out, sizes)
        if not args.visible_only:
            capture_hidden(args, scene_items, out, sizes)
    except Exception as error:
        print(f"failed: {error}")
        return 1
    finally:
        sizes_path.write_text(json.dumps(sizes, indent=1))
        fcntl.flock(lock, fcntl.LOCK_UN)
    return 0


if __name__ == "__main__":
    sys.exit(main())
