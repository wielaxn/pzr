#!/usr/bin/env python3
"""Window run of the live game behind the menu's Play (task S4b): a real right click on a door of the real map builds the world menu, and the picture of the real
window must show it.

    python3 tools/parity/client_window/world_menu_drawn.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with
a scratch cache folder and the driver tests/oracle/ui/world_menu_driver.lua (PZR_MENU_DRIVER), which plays the creation screens with the Lua's own calls and stands the
character beside the door of the house at 10722, 10275 when the harness writes `stand_door` into its command file. The harness then moves the pointer onto the door and
presses the right button with real X input (`xdotool`), and asks the driver which entries the menu on the screen holds.

Checks (each PASS or FAIL, written to result.json):
  menu_entries   the driver's note holds the door's entry `Door[Open Door` and the entries every menu ends with, `Sit on ground` and `Walk to`;
  menu_drawn     the window's picture after the click differs from the one before in at least MIN_CHANGED_PIXELS pixels round the pointer (the menu is drawn there).
The pictures are written to OUT (before.png, menu.png) for a look. Exit status 0: every check passed; 1: a check failed; 3: blocked.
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "world_menu_driver.lua"
CHANGE_LEVEL = 20       # grey levels two pixels must differ by to count
MIN_CHANGED_PIXELS = 800  # the menu is a box of text over the world
BOX = 160               # pixels round the pointer the comparison looks at
STAND_WAIT_S = 3.0
SETTLE_S = 1.0


def command(cache, word):
    (cache / "Lua" / "world_menu_cmd.txt").write_text(word + "\n")


def changed_pixels(first, second, centre):
    """How many pixels differ by more than CHANGE_LEVEL in the box round `centre`."""
    from PIL import Image, ImageChops
    box = (centre[0] - BOX // 2, centre[1] - BOX // 2, centre[0] + BOX * 2, centre[1] + BOX * 2)
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    return difference.crop(box).histogram()[255]


def lines_of(log_path, start):
    return [line for line in lg.read_log(log_path) if line.startswith(start)]


def wait_for_the_menu_line(log_path, client):
    """The driver's note of the menu on the screen: a line `menu NAME|NAME...` (the first line `menu` only names the stage of the menu screen)."""
    deadline = time.time() + lg.STAGE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for the menu's entries")
        lines = lines_of(log_path, "menu ")
        if lines:
            return lines[-1]
        time.sleep(0.3)
    raise RuntimeError(f"timed out waiting for the menu's entries: {lg.read_log(log_path)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "world_menu_drawn"))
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-world-menu-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "world_menu.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "world_menu_drawn")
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
        command(cache, "stand_door")
        door = lg.wait_for(log_path, "door_at", 1, "the door's pixel", client)
        x, y = (int(value) for value in door.split()[1:3])
        time.sleep(STAND_WAIT_S)
        lg.screenshot(env, out / "before.png")
        rc.xdo(env, "mousemove", x, y)
        time.sleep(0.3)
        rc.xdo(env, "mousedown", 3)
        time.sleep(0.1)
        rc.xdo(env, "mouseup", 3)
        time.sleep(SETTLE_S)
        lg.screenshot(env, out / "menu.png")
        command(cache, "menu_state")
        result["menu_line"] = wait_for_the_menu_line(log_path, client)
        result["door_pixel"] = [x, y]
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "world_menu.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    checks = result["checks"]
    if "error" not in result:
        line = result["menu_line"]
        checks["menu_entries"] = all(word in line for word in ("Door[Open Door", "Sit on ground", "Walk to"))
        result["changed_pixels"] = changed_pixels(out / "before.png", out / "menu.png", tuple(result["door_pixel"]))
        checks["menu_drawn"] = result["changed_pixels"] >= MIN_CHANGED_PIXELS
    status = 0
    for name in ("menu_entries", "menu_drawn"):
        ok = checks.get(name, False)
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
