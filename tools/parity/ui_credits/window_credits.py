#!/usr/bin/env python3
"""Drives `pz-client pzr` (the normal start) on a private hidden display with real X input and checks that the credits screen scrolls: the window half of the ui_credits harness.

    python3 tools/parity/ui_credits/window_credits.py [--out DIR] [--profile release|dev]

It starts the client through the helpers of `tools/parity/client_window/run_client.py`: a private Xvfb, no Wayland variable, a scratch home, the sound
switched off (`-nosound`, `PZR_AUDIO=nosound`). Nothing appears on any desktop. With `xdotool` it moves the pointer onto CREDITS, clicks, and takes pictures
of the display after the fade, then about 4 and 8 seconds later; then it clicks Pause and takes two more. The script measures how far the text moved between two
pictures (the vertical shift that makes the middle of the picture match) and prints it next to the time between the pictures. The stock's text moves one
pixel a frame while the screen is not paused. Run it with a built client (`cargo build --release -p pz-client`). Exit status 0 when the text moved and the paused
text did not.
"""
import argparse
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "client_window"))
import run_client as rc  # noqa: E402

SIZE = (1280, 720)
CREDITS_AT = (200, 607)                  # the CREDITS entry of the menu at 1280 by 720
PAUSE_AT = (1194, 701)                   # the Pause button at the bottom right
FRAMES = 3000
FADE_SECONDS = 3.0                       # the fade takes 95 frames; the scroll starts after it
TEXT_BOX = (300, 80, 980, 640)           # the middle of the picture, where the text is
MOST_SHIFT = 400
MOVED_AT_LEAST = 20                      # pixels between the pictures 4 seconds apart (240 expected at 60 frames a second)


def shot(env, path):
    subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)


def text_shift(earlier, later):
    """How many pixels the text moved up between two pictures: the shift with the smallest difference in the middle."""
    a, b = Image.open(earlier).convert("L").crop(TEXT_BOX), Image.open(later).convert("L").crop(TEXT_BOX)
    height = a.height
    best = (None, None)
    for shift in range(0, MOST_SHIFT):
        overlap = height - shift
        if overlap < 50:
            break
        difference = ImageChops.difference(a.crop((0, shift, a.width, height)), b.crop((0, 0, b.width, overlap)))
        score = sum(difference.getdata()) / (a.width * overlap)
        if best[0] is None or score < best[0]:
            best = (score, shift)
    return best[1]


def run(out, profile):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    scratch = Path(tempfile.mkdtemp(prefix="ui_credits_window_"))
    display = rc.Display(scratch, SIZE)
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "ui_credits window")
        log = open(out / "client.log", "w")
        argv = [str(binary), "-nosound", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size", "--frames", str(FRAMES), "--set", "option.language=EN"]
        client = subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        window = rc.wait_for_window(env, client)
        time.sleep(1.5)
        shot(env, out / "01_menu.png")
        rc.xdo(env, "mousemove", "--window", window, *CREDITS_AT)
        time.sleep(0.4)
        rc.xdo(env, "mousedown", 1)
        time.sleep(0.12)
        rc.xdo(env, "mouseup", 1)
        time.sleep(FADE_SECONDS + 0.5)
        shot(env, out / "02_credits_after_fade.png")
        stamps = [time.time()]
        time.sleep(4.0)
        shot(env, out / "03_credits_4s_later.png")
        stamps.append(time.time())
        time.sleep(4.0)
        shot(env, out / "04_credits_8s_later.png")
        stamps.append(time.time())
        rc.xdo(env, "mousemove", "--window", window, *PAUSE_AT)
        time.sleep(0.4)
        rc.xdo(env, "mousedown", 1)
        time.sleep(0.12)
        rc.xdo(env, "mouseup", 1)
        time.sleep(0.6)
        shot(env, out / "05_paused.png")
        time.sleep(3.0)
        shot(env, out / "06_paused_3s_later.png")
        client.terminate()
        try:
            client.wait(timeout=15)
        except subprocess.TimeoutExpired:
            client.kill()
        log.close()
    finally:
        display.stop()
    moved = text_shift(out / "02_credits_after_fade.png", out / "03_credits_4s_later.png")
    paused = text_shift(out / "05_paused.png", out / "06_paused_3s_later.png")
    print(f"text moved {moved} pixels in about {stamps[1] - stamps[0]:.1f} seconds while running; {paused} pixels in 3 seconds while paused")
    return moved is not None and moved >= MOVED_AT_LEAST and paused == 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=rc.ROOT / ".local" / "scratch" / "ui_credits_window")
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    args = parser.parse_args(argv)
    ok = run(args.out, args.profile)
    print("pictures in", args.out)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
