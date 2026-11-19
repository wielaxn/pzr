#!/usr/bin/env python3
"""Pictures of our played game for the held-item states of the stock (tests/oracle/player_motion/held_items.lua, run by held_pics_suite.lua): the same hands, attached and
worn items through the same Lua calls, the same zoom, in the real window of our client on a private display (nothing appears on any desktop; silent).

    python3 tools/parity/held_stockpic/capture_ours.py [--state NAME ...] [--out DIR] [--binary PATH] [--zoom-presses N] [--repeat]

What it does: starts `pz-client -nosound` (the stock's start) with the driver tests/oracle/ui/held_game_driver.lua, plays the creation screens to a new game, zooms in with
the `=` key N times (the stock's pictures are at zoom 0.5), hides the interface, and for each state of scenario.toml: `state NAME` (hands cleared, then the state's items put in),
a settle of SETTLE_S seconds, and a screenshot of the display (<out>/<state>_SE.png); then one tap of the north-west key turns the body and every state is taken again (<state>_NW.png). A state that is an action (`act_...`) queues the
shipped action and pauses the game 40 updates later, as the stock's picture is of that moment (one facing). The frame without the body (the mask of the body on any scenery) comes
from a second launch with the body's drawing off (`--set extra-3d-character=false`, `--set extra-placeholder-character=false`): <out>/nobody.png, the same camera and zoom, the
character standing still. `--repeat` takes the states of `[repeat]` a second time (files `<state>_<facing>_r2.png`): the noise of our own side. Both launches set the sky's light
to noon and pin the random seed. Under the client lock.
Exit status 0: every picture was taken; 3: blocked (a tool, the binary or the lock missing); 1: a step failed.
"""
import argparse
import fcntl
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

HERE = Path(__file__).resolve().parent
DRIVER = ROOT / "tests" / "oracle" / "ui" / "held_game_driver.lua"
LOG = "held_game.log"
SETTLE_S = 2.5          # after a change of the hands: the models are rebuilt on the next frame and the arm layer blends in within a few updates
TURN_KEY = "w"          # one tap of the north-west walking key turns the body to face north-west (a step of walking); the world behind it moves with the camera
TAP_S = 0.12            # seconds the turn key is held
TURN_S = 2.0            # after the turn: the body has turned and stands still
FIRST_FACING = "SE"     # the facing the new game's character starts in
ACT_WAIT_S = 6.0        # the pause 40 updates into an action
SAME_GAME = ["--set", rc.PINNED_RANDOM_SEED, "--set", "number.extra-fixed-hour-of-day=12"]
NO_BODY = ["--set", "extra-3d-character=false", "--set", "extra-placeholder-character=false", *SAME_GAME]


def command(cache, word):
    (cache / "Lua" / "held_cmd.txt").write_text(word + "\n")


def noted(log_path, prefix, client, seconds=30):
    """Waits for the driver's next note that starts with `prefix` after the ones already there; returns it."""
    deadline = time.time() + seconds
    before = len([line for line in lg.read_log(log_path) if line.startswith(prefix)])
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode}")
        lines = [line for line in lg.read_log(log_path) if line.startswith(prefix)]
        if len(lines) > before:
            return lines[before]
        time.sleep(0.2)
    raise RuntimeError(f"the driver did not note `{prefix}` in {seconds} s: {lg.read_log(log_path)[-5:]}")


def say(cache, log_path, client, word, prefix):
    command(cache, word)
    return noted(log_path, prefix, client)


def start_game(args, scratch, out, extra):
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / LOG
    argv = [str(args.binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json"), *extra]
    rc.require_silent_audio(env, "held_stockpic")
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
    for _ in range(args.zoom_presses):
        rc.xdo(env, "key", "equal")
        time.sleep(0.4)
    time.sleep(1.0)
    say(cache, log_path, client, "hideui", "ui_hidden")
    say(cache, log_path, client, "describe", "described")
    time.sleep(2.0)
    return display, env, cache, log_path, client


def stop(display, client, scratch, out, tag):
    log = scratch / "cache" / "Lua" / LOG
    if log.exists():
        shutil.copy(log, out / f"game_{tag}.log")
    client.send_signal(signal.SIGTERM)
    try:
        client.wait(timeout=30)
    except subprocess.TimeoutExpired:
        client.kill()
        client.wait()
    display.stop()
    shutil.rmtree(scratch, ignore_errors=True)


def take_state(env, cache, log_path, client, out, name, facing, suffix):
    """One picture of a state in the facing the character has now. The action states are taken in the first facing only."""
    if name.startswith("act_"):
        if facing != FIRST_FACING:
            return
        say(cache, log_path, client, f"act {name}", "act_ready")
        time.sleep(ACT_WAIT_S / 3)
        lg.screenshot(env, out / f"{name}_{facing}{suffix}.png")
        say(cache, log_path, client, "stand", "stood")
        return
    note = say(cache, log_path, client, f"state {name}", "state")
    if " ok" not in note:
        print(f"  {note}", flush=True)
    time.sleep(SETTLE_S)
    lg.screenshot(env, out / f"{name}_{facing}{suffix}.png")


def turn_to(env, facing):
    """The character starts facing south-east (the first facing); the others are reached by tapping a walking key once."""
    if facing == FIRST_FACING:
        return
    rc.xdo(env, "keydown", TURN_KEY)
    time.sleep(TAP_S)
    rc.xdo(env, "keyup", TURN_KEY)
    time.sleep(TURN_S)


def capture(args, table, out):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-held-stockpic-"))
    display, env, cache, log_path, client = start_game(args, scratch, out, SAME_GAME)
    try:
        passes = [("", args.state or table["states"]["list"])]
        if args.repeat:
            passes.append(("_r2", table["repeat"]["list"]))
        # all the states of one facing, then the turn: the second facing is reached once
        for facing in table["states"]["facings"]:
            turn_to(env, facing)
            for suffix, names in passes:
                for name in names:
                    take_state(env, cache, log_path, client, out, name, facing, suffix)
                    print(f"{name}_{facing}{suffix}", flush=True)
        say(cache, log_path, client, "stand", "stood")
    finally:
        stop(display, client, scratch, out, "1")


def capture_nobody(args, table, out):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-held-stockpic-"))
    display, env, cache, log_path, client = start_game(args, scratch, out, NO_BODY)
    try:
        for facing in table["states"]["facings"]:
            turn_to(env, facing)
            lg.screenshot(env, out / ("nobody.png" if facing == FIRST_FACING else f"nobody_{facing}.png"))
    finally:
        stop(display, client, scratch, out, "nobody")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--state", action="append")
    parser.add_argument("--out", default=str(ROOT / ".local" / "engine" / "held_stockpic"))
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--zoom-presses", type=int, default=2, help="presses of the zoom-in key (the stock's pictures are at zoom 0.5)")
    parser.add_argument("--repeat", action="store_true", help="the states of [repeat] a second time (suffix _r2)")
    parser.add_argument("--lock-wait", type=int, default=lg.LOCK_WAIT_S, help="seconds to wait for the client lock")
    parser.add_argument("--nobody-only", action="store_true")
    parser.add_argument("--no-nobody", action="store_true")
    args = parser.parse_args()
    args.binary = Path(args.binary)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if not args.binary.exists() or shutil.which("Xvfb") is None or shutil.which("xdotool") is None:
        print("blocked: the client binary, Xvfb or xdotool is missing")
        return 3
    copy = out / "pz-client"
    shutil.copy2(args.binary, copy)
    args.binary = copy
    table = tomllib.loads((HERE / "scenario.toml").read_text())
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
        if not args.nobody_only:
            capture(args, table, out)
        if not args.no_nobody:
            capture_nobody(args, table, out)
    except Exception as error:  # a harness that breaks says why
        print(f"failed: {error}")
        return 1
    finally:
        fcntl.flock(lock, fcntl.LOCK_UN)
    return 0


if __name__ == "__main__":
    sys.exit(main())
