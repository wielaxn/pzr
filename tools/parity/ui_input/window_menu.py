#!/usr/bin/env python3
"""Drives `pz-client pzr` (the normal start) on a private hidden display with real X input and writes what the menu showed: the window half of the input step.

    python3 tools/parity/ui_input/window_menu.py [--out DIR] [--profile release|dev]

It starts the client through the helpers of `tools/parity/client_window/run_client.py`: a private Xvfb, no Wayland variable, a scratch home, the
sound switched off (`-nosound`, `PZR_AUDIO=nosound`). Nothing appears on any desktop. With `xdotool` it moves the pointer onto the OPTIONS
button, clicks it, presses Escape, and takes a picture of the display after each step (`import`). The pictures and the client's log go to DIR; the
script prints what the log held. Run it with a built client (`cargo build --release -p pz-client`).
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
# The OPTIONS button's words, in window pixels (the picture of the menu at 1280 by 720).
OPTIONS_AT = (160, 523)
FRAMES = 900


def shot(env, path):
    subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)


def run(out, profile):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    scratch = Path(tempfile.mkdtemp(prefix="ui_input_window_"))
    display = rc.Display(scratch, SIZE)
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "ui_input window")
        log = open(out / "client.log", "w")
        argv = [str(binary), "-nosound", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size", "--frames", str(FRAMES),
                "--set", "option.language=EN"]
        client = subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        window = rc.wait_for_window(env, client)
        time.sleep(1.5)
        shot(env, out / "01_menu.png")
        rc.xdo(env, "mousemove", "--window", window, *OPTIONS_AT)
        time.sleep(0.6)
        shot(env, out / "02_hover_options.png")
        rc.xdo(env, "mousedown", 1)
        time.sleep(0.15)
        rc.xdo(env, "mouseup", 1)
        time.sleep(1.2)
        shot(env, out / "03_options_open.png")
        rc.press_escape(env)
        time.sleep(1.0)
        shot(env, out / "04_after_escape.png")
        client.terminate()
        try:
            client.wait(timeout=15)
        except subprocess.TimeoutExpired:
            client.kill()
        log.close()
    finally:
        display.stop()
    print((out / "client.log").read_text()[-1500:])


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=rc.ROOT / ".local" / "scratch" / "ui_input_window")
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    args = parser.parse_args(argv)
    run(args.out, args.profile)
    print("pictures in", args.out)


if __name__ == "__main__":
    main(sys.argv[1:])
