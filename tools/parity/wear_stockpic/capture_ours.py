#!/usr/bin/env python3
"""Pictures of our played game for the worn-change scenes of the stock (tools/oracle/screen_scenes/r_wear_*.json): the same description, the same worn changes through
the same Lua calls, the same zoom, in the real window of our client on a private display (nothing appears on any desktop; silent).

    python3 tools/parity/wear_stockpic/capture_ours.py [--scene r_wear_jacket ...] [--out DIR] [--binary PATH] [--zoom-presses N]

What it does: starts `pz-client -nosound` (the stock's start) with the driver tests/oracle/ui/wear_game_driver.lua, plays the creation screens to a new game, zooms in with
the `=` key N times, hides the interface, then for each scene: `describe` (the scene's `dress` and `worn` keys), and for each phase of the scene (the first, `nobody`, has no body: left out
here, see below) the phase's `takeoff` and `wear` as `off TYPE` and `put TYPE`, a settle of SETTLE_S seconds, a screenshot of the display (<out>/<scene>__<phase>.png).
A scene with `ours_keys` (a facing the character does not start in) first taps those keys (one step of walking turns the body): its pictures have another world behind them, so the
compare uses only the change of each wear and take-off there. The frame without the body (the mask of the body on any scenery) comes from a second launch with the body's drawing off
(`--set extra-3d-character=false`, `--set extra-placeholder-character=false`): <out>/nobody.png, the same camera and zoom as the first launch, the character standing still, so it
fits the scenes without keys. Both launches set the sky's light to noon and pin the random seed. Under the client lock.
Exit status 0: every picture was taken; 3: blocked (a tool, the binary or the lock missing); 1: a step failed.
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

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

DRIVER = ROOT / "tests" / "oracle" / "ui" / "wear_game_driver.lua"
SCENE_DIR = ROOT / "tools" / "oracle" / "screen_scenes"
SETTLE_S = 2.5          # after a change: the body is dressed again within a few updates; the stock holds 2 s after its settle
# a `--set` on the command line replaces the pair list of PZR_SET, which carries the pinned random seed: the seed goes in again, or the new game starts somewhere else
# the light of the sky is made for noon, as the stock's scenes (hour 12); the world is lit by it (the stock's scenes have the lighting switched off, which the played game cannot do)
SAME_GAME = ["--set", rc.PINNED_RANDOM_SEED, "--set", "number.extra-fixed-hour-of-day=12"]
NO_BODY = ["--set", "extra-3d-character=false", "--set", "extra-placeholder-character=false", *SAME_GAME]
# the scenes without keys first: a key turns the body by walking one step, so the picture without the body (nobody.png) fits only the scenes before the first key
# the overlap scenes (BUG-CLOTHING-OVERLAP-STOCK; no zombie scene: our zombie place command takes no worn list yet), the ones with keys last; `--layers` takes them
LAYER_SCENES = ["r_wear_layers_" + n for n in ("shirt_jacket", "jumper_jacket", "jumper_jacket_f", "jumper_round_jacket", "hoodie_jacket", "pants_jacket", "shorts_jacket", "tshirt_shirt_jacket",
                                               "hat", "hat_jacket", "fanny", "gloves", "holster_ankle", "holster_shoulder", "bag", "bag_NW")]
DEFAULT_SCENES = ["r_wear_jacket", "r_wear_trousers", "r_wear_shirt", "r_wear_hat", "r_wear_stack", "r_wear_jacket_NW", "r_wear_jacket_SW", "r_wear_jacket_NE"]


def command(cache, word):
    (cache / "Lua" / "wear_cmd.txt").write_text(word + "\n")


def done(log_path, count, client):
    """Waits for the driver's `count`th note of a finished dress call."""
    deadline = time.time() + 30
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode}")
        lines = [line for line in lg.read_log(log_path) if line.startswith(("dressed", "dress_failed"))]
        if len(lines) >= count:
            if lines[count - 1].startswith("dress_failed"):
                raise RuntimeError(lines[count - 1])
            return lines[count - 1]
        time.sleep(0.2)
    raise RuntimeError("the dress call did not answer")


def description_word(name, scene):
    pairs = [f"name={name}"] + [f"{key}={value}" for key, value in scene["dress"].items()]
    pairs.append("worn=" + ",".join(scene.get("worn", [])))
    return "describe " + ";".join(pairs)


def start_game(args, scratch, out, extra, zoom_presses):
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "wear_game.log"
    argv = [str(args.binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json"), *extra]
    rc.require_silent_audio(env, "wear_stockpic")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    lg.wait_for_the_world(env, out)
    for _ in range(zoom_presses):
        rc.xdo(env, "key", "equal")
        time.sleep(0.4)
    time.sleep(1.0)
    command(cache, "hideui")
    lg.wait_for(log_path, "ui_hidden", 1, "the hidden interface", client)
    time.sleep(2.0)
    return display, env, cache, log_path, client


def stop(display, client, scratch, out):
    log = scratch / "cache" / "Lua" / "wear_game.log"
    if log.exists():
        shutil.copy(log, out / f"game_{len(list(out.glob('game_*.log'))) + 1}.log")      # the driver's notes: the description and the worn list as our game read them back
    client.send_signal(signal.SIGTERM)
    try:
        client.wait(timeout=30)
    except subprocess.TimeoutExpired:
        client.kill()
        client.wait()
    display.stop()
    shutil.rmtree(scratch, ignore_errors=True)


def capture_scenes(args, scenes, out):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wear-stockpic-"))
    display, env, cache, log_path, client = start_game(args, scratch, out, SAME_GAME, args.zoom_presses)
    taken = 0
    try:
        for name, scene in scenes:
            if scene.get("ours_keys"):
                tap(env, scene["ours_keys"], args.tap_s)
                time.sleep(1.0)
            command(cache, description_word(name, scene))
            taken += 1
            done(log_path, taken, client)
            for phase in scene["phases"]:
                if phase.get("player") == "hidden" or repeat_of(phase) > args.repeats:
                    continue
                for item in phase.get("takeoff", []):
                    command(cache, f"off {item}")
                    taken += 1
                    done(log_path, taken, client)
                for item in phase.get("wear", []):
                    command(cache, f"put {item}")
                    taken += 1
                    done(log_path, taken, client)
                for act in phase.get("acts", []):
                    if act["kind"] in ("attach", "detach"):
                        command(cache, f"attach {act['arg'].replace(' ', '_')}" if act["kind"] == "attach" else "detach")
                        taken += 1
                        done(log_path, taken, client)
                time.sleep(SETTLE_S)
                lg.screenshot(env, out / f"{name}__{phase['name']}.png")
                print(f"{name}__{phase['name']}", flush=True)
    finally:
        stop(display, client, scratch, out)


def repeat_of(phase):
    """The number of the repeat a phase belongs to (`label_2` is the second): 1 for a phase without one."""
    tail = phase["name"].rsplit("_", 1)[-1]
    return int(tail) if tail.isdigit() else 1


def tap(env, keys, hold_s):
    """Holds each key of a combination (xdotool names, joined by +) for hold_s seconds together, then lets go."""
    keys = keys.split("+")
    for key in keys:
        rc.xdo(env, "keydown", key)
    time.sleep(hold_s)
    for key in keys:
        rc.xdo(env, "keyup", key)


def facing_probe(args, out):
    """For choosing the keys that turn the body: a bare character after each key combination of --facing-probe, one picture each (facing_<keys>.png)."""
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wear-stockpic-"))
    display, env, cache, log_path, client = start_game(args, scratch, out, SAME_GAME, args.zoom_presses)
    try:
        command(cache, "describe female=0;hair=Short;haircolor=0.25,0.17,0.1;beard=;skin=0;bodyhair=0;worn=")
        done(log_path, 1, client)
        for keys in args.facing_probe.split(","):
            tap(env, keys, args.tap_s)
            time.sleep(SETTLE_S + 1.0)
            lg.screenshot(env, out / f"facing_{keys.replace('+', '_')}.png")
            print(keys, flush=True)
    finally:
        stop(display, client, scratch, out)


def capture_nobody(args, out):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wear-stockpic-"))
    display, env, cache, log_path, client = start_game(args, scratch, out, NO_BODY, args.zoom_presses)
    try:
        lg.screenshot(env, out / "nobody.png")
    finally:
        stop(display, client, scratch, out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--scene", action="append")
    parser.add_argument("--repeats", type=int, default=3, help="the repeats of a scene's cycle to take (the stock scenes repeat each three times; two give a state two shots, which the leak tool needs)")
    parser.add_argument("--layers", action="store_true", help="the r_wear_layers_* scenes (the stock's pictures of overlapping clothes) instead of the default scenes")
    parser.add_argument("--out", default=str(ROOT / ".local" / "engine" / "wear_stockpic"))
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--zoom-presses", type=int, default=2, help="presses of the zoom-in key (the stock scenes are at zoom 0.5)")
    parser.add_argument("--facing-probe", default="", help="comma list of key combinations (w, d+s, ...): only take a picture of the bare body after each, to choose --facing-keys")
    parser.add_argument("--nobody-only", action="store_true", help="only the picture without the body (nobody.png): the first launch's pictures are there already")
    parser.add_argument("--tap-s", type=float, default=0.12, help="seconds a facing key is held")
    args = parser.parse_args()
    args.binary = Path(args.binary)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if not args.binary.exists() or shutil.which("Xvfb") is None or shutil.which("xdotool") is None:
        print("blocked: the client binary, Xvfb or xdotool is missing")
        return 3
    # other work rebuilds the client's binary at any time: both launches run one copy of it
    copy = out / "pz-client"
    shutil.copy2(args.binary, copy)
    args.binary = copy
    scenes = [(n, json.loads((SCENE_DIR / f"{n}.json").read_text())) for n in (args.scene or (LAYER_SCENES if args.layers else DEFAULT_SCENES))]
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
    try:
        if args.facing_probe:
            facing_probe(args, out)
            return 0
        if not args.nobody_only:
            capture_scenes(args, scenes, out)
        capture_nobody(args, out)
    except Exception as error:  # a harness that breaks says why
        print(f"failed: {error}")
        return 1
    finally:
        fcntl.flock(lock, fcntl.LOCK_UN)
    return 0


if __name__ == "__main__":
    sys.exit(main())
