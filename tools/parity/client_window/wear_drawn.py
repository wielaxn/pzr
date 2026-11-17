#!/usr/bin/env python3
"""Window run of the live game behind the menu's Play (task WEAR-LIVE): the played character puts a jacket on and takes its trousers off through the shipped wear and
take-off actions, and the picture of the real window must show it.

    python3 tools/parity/client_window/wear_drawn.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with
a scratch cache folder and the driver tests/oracle/ui/wear_game_driver.lua (PZR_MENU_DRIVER), which plays the creation screens with the Lua's own calls and
puts clothes on and off when the harness writes `wear TYPE` or `takeoff LOCATION` into its command file. The character stands still at the middle of the screen; the
pictures are the window's own (screenshots of the private display), cropped to the box round the body.

Checks (each PASS or FAIL, written to result.json):
  still      two pictures of the still character differ by more than CHANGE_LEVEL grey levels in at most MAX_STILL_PIXELS pixels of the body box (the idle animation);
  jacket     after the jacket is worn the picture of the body box differs from the one before in at least MIN_CHANGED_PIXELS pixels, and the worn list holds it;
  trousers   after the trousers are taken off the body box differs again, and the worn list lacks them;
  outside    the world outside the body box is the same before and after (at most MAX_OUTSIDE_PIXELS differ): the change is on the body.
The pictures are written to OUT (body_before.png, body_jacket.png, body_no_trousers.png) for a look. Exit status 0: every check passed; 1: a check failed; 3: blocked.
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "wear_game_driver.lua"
BODY_HALF_WIDTH = 70    # pixels either side of the middle of the screen the body box reaches
BODY_ABOVE = 150        # pixels above the middle of the screen (the character's feet are below the middle: the camera follows the body)
BODY_BELOW = 90
CHANGE_LEVEL = 20       # grey levels two pixels must differ by to count (the idle animation moves edges by a few levels: 98 pixels of 33,600 in a still run, a jacket changes 1,028)
MIN_CHANGED_PIXELS = 400
MAX_STILL_PIXELS = 200
MAX_OUTSIDE_PIXELS = 300
ACTION_WAIT_S = 30
SETTLE_S = 1.0
JACKET = "Base.Jacket_Black"
TROUSERS_LOCATION = "base:pants"


def command(cache, word):
    (cache / "Lua" / "wear_cmd.txt").write_text(word + "\n")


def body_box(path):
    from PIL import Image
    width, height = Image.open(path).size
    return (width // 2 - BODY_HALF_WIDTH, height // 2 - BODY_ABOVE, width // 2 + BODY_HALF_WIDTH, height // 2 + BODY_BELOW)


def inside_and_outside(first, second):
    """How many pixels differ inside the body box and outside it."""
    from PIL import Image, ImageChops, ImageDraw
    box = body_box(first)
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    inside = difference.crop(box).histogram()[255]
    ImageDraw.Draw(difference).rectangle(box, fill=0)
    return inside, difference.histogram()[255]


def act(env, cache, log_path, client, word, out, name, actions_done):
    command(cache, word)
    line = lg.wait_for(log_path, "action_done", actions_done, f"the action `{word}`", client)
    time.sleep(SETTLE_S)
    lg.screenshot(env, out / f"{name}.png")
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "wear_drawn"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    args = parser.parse_args()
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wear-drawn-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "wear_game.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "wear_drawn")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}}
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
        result["world_shown"] = True
        time.sleep(SETTLE_S)
        lg.screenshot(env, out / "body_before.png")
        time.sleep(0.7)
        lg.screenshot(env, out / "body_before_2.png")
        result["jacket_line"] = act(env, cache, log_path, client, f"wear {JACKET}", out, "body_jacket", 1)
        result["trousers_line"] = act(env, cache, log_path, client, f"takeoff {TROUSERS_LOCATION}", out, "body_no_trousers", 2)
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "wear_game.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    checks = result["checks"]
    if "error" not in result:
        still, _ = inside_and_outside(out / "body_before.png", out / "body_before_2.png")
        jacket_in, jacket_out = inside_and_outside(out / "body_before_2.png", out / "body_jacket.png")
        legs_in, legs_out = inside_and_outside(out / "body_jacket.png", out / "body_no_trousers.png")
        result["pixels"] = {"still_inside": still, "jacket_inside": jacket_in, "jacket_outside": jacket_out, "trousers_inside": legs_in, "trousers_outside": legs_out}
        checks["still"] = still <= MAX_STILL_PIXELS
        checks["jacket"] = jacket_in >= MIN_CHANGED_PIXELS and f"base:jacket={JACKET}" in result["jacket_line"]
        checks["trousers"] = legs_in >= MIN_CHANGED_PIXELS and TROUSERS_LOCATION + "=" in result["jacket_line"] and TROUSERS_LOCATION + "=" not in result["trousers_line"]
        checks["outside"] = jacket_out <= MAX_OUTSIDE_PIXELS and legs_out <= MAX_OUTSIDE_PIXELS
    status = 0
    for name in ("still", "jacket", "trousers", "outside"):
        ok = checks.get(name, False)
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
