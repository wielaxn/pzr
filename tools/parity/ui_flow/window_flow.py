#!/usr/bin/env python3
"""Drives `pz-client pzr` (the normal start) on a private hidden display with real X input through the whole solo start and writes what the window showed: the window half
of the harness `ui_flow` (spec/ui/boot-and-flow.md B3 to B17).

    python3 tools/parity/ui_flow/window_flow.py [--out DIR] [--profile release|dev] [--loading-wait SECONDS]

It starts the client through the helpers of `tools/parity/client_window/run_client.py` (a private Xvfb, no Wayland variable, a scratch home and cache
folder, `-nosound`). With `xdotool` it clicks SOLO, then NEXT on the four new-game screens, waits through the loading screen, clicks to start, presses
Escape in the game and takes a picture of the display after each step (`import`). The pictures, the client's log and the cache folder's listing go to DIR.
"""
import argparse
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "client_window"))
import run_client as rc  # noqa: E402

SIZE = (1280, 720)
SOLO_AT = (150, 381)
NEXT_AT = (1228, 698)   # the NEXT button of all four new-game screens (1280 by 720)
NEXT_SCREENS = 4
SCREEN_WAIT_S = 3.0
LOADING_SHOT_TIMES_S = (2, 10, 20)
# The options the stock's oracle starts from: the terms accepted, the volumes at zero.
PROFILE = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
           "voiceEnable=false", "fullScreen=false", "showSurvivalGuide=false", "termsOfServiceVersion=1", f"width={SIZE[0]}", f"height={SIZE[1]}"]


def shot(env, path):
    subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)


def click(env, window, at):
    rc.xdo(env, "mousemove", "--window", window, *at)
    time.sleep(0.4)
    rc.xdo(env, "mousedown", 1)
    time.sleep(0.15)
    rc.xdo(env, "mouseup", 1)


def run(out, profile, loading_wait):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    scratch = Path(tempfile.mkdtemp(prefix="ui_flow_window_"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    (cache / "options.ini").write_text("\n".join(PROFILE) + "\n")
    display = rc.Display(scratch, SIZE)
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "ui_flow window")
        log = open(out / "client.log", "w")
        argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size"]
        client = subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        window = rc.wait_for_window(env, client)
        time.sleep(2.5)
        shot(env, out / "01_menu.png")
        click(env, window, SOLO_AT)
        time.sleep(SCREEN_WAIT_S)
        shot(env, out / "02_new_game.png")
        for number in range(NEXT_SCREENS):
            click(env, window, NEXT_AT)
            time.sleep(SCREEN_WAIT_S)
            shot(env, out / f"03_after_next_{number + 1}.png")
        started = time.time()
        for after in LOADING_SHOT_TIMES_S:
            time.sleep(max(0.0, started + after - time.time()))
            shot(env, out / f"04_loading_{after:03d}.png")
        time.sleep(max(0.0, started + loading_wait - time.time()))
        shot(env, out / "05_loading_ready.png")
        click(env, window, (640, 360))
        time.sleep(3.0)
        shot(env, out / "06_game.png")
        rc.press_escape(env)
        time.sleep(1.5)
        shot(env, out / "07_game_escape.png")
        client.terminate()
        try:
            client.wait(timeout=15)
        except subprocess.TimeoutExpired:
            client.kill()
        log.close()
        listing = sorted(str(path.relative_to(cache)) for path in cache.rglob("*") if path.is_file() or path.is_dir())
        (out / "cache_files.txt").write_text("\n".join(listing) + "\n")
        latest = cache / "latestSave.ini"
        if latest.exists():
            (out / "latestSave.ini").write_text(latest.read_text())
    finally:
        display.stop()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", default=str(rc.engine_out() / "ui_flow_window"))
    parser.add_argument("--profile", default="release")
    parser.add_argument("--loading-wait", type=float, default=38.0, help="seconds after the start of loading before the click that ends it (a new game's prompt waits 33 s)")
    arguments = parser.parse_args()
    run(Path(arguments.out), arguments.profile, arguments.loading_wait)
