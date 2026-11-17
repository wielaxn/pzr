#!/usr/bin/env python3
"""Resizes the window of `pz-client pzr` (the normal start) on a private hidden display and checks that the menu follows: the window half of the resize of the interface (step U5).

    python3 tools/parity/ui_options/window_resize.py [--out DIR] [--profile release|dev]

It starts the client through the helpers of `tools/parity/client_window/run_client.py` (a private Xvfb, no Wayland variable, a scratch home, the sound switched off with
`-nosound`, `PZR_AUDIO=nosound` from `silent_client_env`); nothing appears on any desktop. With `xdotool` it changes the size of the window from 1280 by 720 to 960 by 540 and then to 1600 by 900, taking a picture of the
window after each (`import`). It checks that every picture has the size of the window and that the main menu's buttons moved to the new layout (the picture is not the old one
stretched): the picture at the new size equals, to a small RMSE and but for the logo, which fades in with the clock, the picture the headless menu draws when it is resized to that size (`menu_input_probe --size`). Both draw the title's
background as its still picture (`doVideoEffects` off): the background video moves with the clock, so no two pictures of it agree. Exit status 0 when all checks hold. Run it with a built client (`cargo build --release -p pz-client`) and the example (`cargo build --release -p pz-client --example menu_input_probe`).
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

START = (1280, 720)
SCREEN = (1920, 1080)
SIZES = ((960, 540), (1600, 900))
SETTLE_SECONDS = 3.0
FRAMES = 1500
# The pictures of the window and of the headless menu at the same size agree where the interface is: the limit is in percent of the full range.
MAX_RMSE_PERCENT = 1.0
# The frame of the headless menu the picture is taken at: the logo and the version line have faded in by then, as they have in a window that ran a few seconds.
HEADLESS_SHOT_FRAME = 600
# The logo fades in with the clock, so it is brighter in a window that has run a few seconds than in the headless picture: the top left corner is left out (shares of the picture).
LOGO_WIDTH_SHARE = 0.4
LOGO_HEIGHT_SHARE = 0.5


def shot(env, window, path):
    subprocess.run(["import", "-window", hex(int(window)), str(path)], env=env, check=True, timeout=30)


def picture_size(path):
    from PIL import Image
    with Image.open(path) as image:
        return image.size


def headless_picture(size, out):
    """The menu started at 1280 by 720, resized through the same sizes the window went through up to `size`, and idle, drawn without a window (the example `menu_input_probe`).
    The Lua lays its screens out again at each change, so the layout can depend on the sizes it went through."""
    script = out / f"resize_{size[0]}x{size[1]}.jsonl"
    steps = [f'{{"frame": {at * 3}, "do": "resize", "width": {step[0]}, "height": {step[1]}}}' for at, step in enumerate(SIZES[: SIZES.index(size) + 1])]
    steps.append(f'{{"frame": {HEADLESS_SHOT_FRAME}, "do": "shot", "name": "idle"}}')
    script.write_text("\n".join(steps) + "\n")
    target = out / f"headless_{size[0]}x{size[1]}"
    cache = out / f"headless_cache_{size[0]}x{size[1]}"
    binary = rc.target_dir() / "release" / "examples" / "menu_input_probe"
    subprocess.run([str(binary), "--script", str(script), "--size", f"{START[0]}x{START[1]}", "--out", str(target), "--cache", str(cache), "--engine-background", "on", "--option", "doVideoEffects=false"],
                   cwd=rc.ROOT, check=True, capture_output=True, timeout=300)
    return target / "idle.png"


def rmse_percent(a_path, b_path):
    from PIL import Image
    import numpy as np
    a = np.asarray(Image.open(a_path).convert("RGB")).astype(int)
    b = np.asarray(Image.open(b_path).convert("RGB")).astype(int)
    if a.shape != b.shape:
        return None
    height, width = a.shape[:2]
    keep = np.ones((height, width), bool)
    keep[: int(height * LOGO_HEIGHT_SHARE), : int(width * LOGO_WIDTH_SHARE)] = False
    return float(np.sqrt(((a - b)[keep] ** 2).mean()) / 255 * 100)


def run(out, profile):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    subprocess.run(["cargo", "build", "--release", *rc.MANIFEST, "-p", rc.CLIENT_PACKAGE, "--example", "menu_input_probe"], cwd=rc.ROOT, check=True, capture_output=True)
    scratch = Path(tempfile.mkdtemp(prefix="ui_resize_window_"))
    display = rc.Display(scratch, SCREEN)
    problems = []
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "ui_options window resize")
        log = open(out / "client.log", "w")
        argv = [str(binary), "-nosound", "pzr", "--window", f"{START[0]}x{START[1]}", "--frames", str(FRAMES), "--set", "option.language=EN", "--set", "option.doVideoEffects=false"]
        client = subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        window = rc.wait_for_window(env, client)
        time.sleep(SETTLE_SECONDS)
        first = out / f"window_{START[0]}x{START[1]}.png"
        shot(env, window, first)
        if picture_size(first) != START:
            problems.append(f"the first picture is {picture_size(first)}, not {START}")
        for size in SIZES:
            rc.xdo(env, "windowsize", window, size[0], size[1])
            time.sleep(SETTLE_SECONDS)
            path = out / f"window_{size[0]}x{size[1]}.png"
            shot(env, window, path)
            if picture_size(path) != size:
                problems.append(f"after the resize to {size} the picture is {picture_size(path)}")
                continue
            reference = headless_picture(size, out)
            difference = rmse_percent(path, reference)
            print(f"{size[0]}x{size[1]}: RMSE {difference:.2f} percent against the headless menu resized to that size")
            if difference is None or difference > MAX_RMSE_PERCENT:
                problems.append(f"the window picture at {size} differs from the headless menu resized to that size: RMSE {difference}")
        client.terminate()
        try:
            client.wait(timeout=15)
        except subprocess.TimeoutExpired:
            client.kill()
        log.close()
    finally:
        display.stop()
    print((out / "client.log").read_text()[-600:])
    for problem in problems:
        print("PROBLEM:", problem)
    return 1 if problems else 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=rc.ROOT / ".local" / "scratch" / "ui_options_window_resize")
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    args = parser.parse_args(argv)
    code = run(args.out, args.profile)
    print("pictures in", args.out)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
