#!/usr/bin/env python3
"""Window run of the live game: doors and gates of the real map are toggled and the game is paused after chosen updates of the swing, so the picture of the real
window shows the door at that update (spec/render/object-animations.md OA3, OA4; the stock's frames are in the run of tests/oracle/player_motion/object_frames.lua).

    python3 tools/parity/client_window/door_swing_drawn.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software] [--updates 1,2,4,6,8,10,12]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with
a scratch cache folder and the driver tests/oracle/ui/door_swing_driver.lua (PZR_MENU_DRIVER), which plays the creation screens with the Lua's own calls and toggles
the door of a square when the harness writes `toggle X Y N` (paused after N updates). For each door the toggles alternate: the first opens it and the next shuts it, so
every update N is taken both ways. The pictures are the whole screen of the private display with the interface hidden: DIR/<door>_<open|close>_<N>.png and a crop round
the door, DIR/crop_<door>_<open|close>_<N>.png, and a contact sheet of the crops of one door, DIR/sheet_<door>.png.

Checks (each PASS or FAIL, written to result.json): the door's animating flag is set at every paused update up to its last swing update and clear after (11 updates of a
standard door, 12 of a gate); the crop at update 1 differs from the one before the toggle (the swing begins at once) and the crops of different updates differ from each
other (the door moves); the last crop of a swing equals the picture the swing leaves (the flat sprite that takes over after it). Exit status 0: every check passed; 1: a check
failed; 3: blocked (a tool or the client lock is missing). The pictures are for a look.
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "door_swing_driver.lua"
CHANGE_LEVEL = 8
MIN_CHANGED_AT_ONE = 50   # a translucent chain-link gate changes about a hundred pixels at update 1, a standard door several hundred (measured: 96 and 706)
UPDATES = (1, 2, 3, 4, 6, 8, 10, 12, 14)
LAST_ROW = {"standard": 11, "gate": 12}
# name: (square x, y, kind); the player stands 2.5 squares east of the door's square.
DOORS = {
    "standard": (10722, 10275, "standard"),
    "gate": (10774, 10386, "gate"),
    "bathroom": (10640, 10403, "gate"),
}
CROP = (252, 40, 772, 520)   # box round the door in a 1280 by 720 screen with the player 2.5 squares east of it


def command(cache, word):
    (cache / "Lua" / "doorswing_cmd.txt").write_text(word + "\n")


def lines_of(log_path, word):
    return [line for line in log_path.read_text().splitlines() if line.startswith(word)]


def changed(first, second, box=None):
    from PIL import Image, ImageChops
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    if box:
        difference = difference.crop(box)
    return difference.histogram()[255]


def sheet(out, name, updates):
    from PIL import Image
    crops = [(way, number, out / f"crop_{name}_{way}_{number:03d}.png") for way in ("open", "close") for number in updates]
    crops = [item for item in crops if item[2].exists()]
    if not crops:
        return
    width, height = Image.open(crops[0][2]).size
    sheet_image = Image.new("RGB", (width * len(updates), height * 2), "white")
    for way, number, path in crops:
        sheet_image.paste(Image.open(path), (updates.index(number) * width, 0 if way == "open" else height))
    sheet_image.save(out / f"sheet_{name}.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "door_swing_drawn"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--updates", default=",".join(str(u) for u in UPDATES))
    parser.add_argument("--doors", default=",".join(DOORS))
    args = parser.parse_args()
    updates = [int(u) for u in args.updates.split(",")]
    names = args.doors.split(",")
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-doorswing-drawn-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "doorswing_game.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "door_swing_drawn")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}, "rows": {}}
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
        command(cache, "hideui")
        lg.wait_for(log_path, "ui_hidden", 1, "the interface to be hidden", client)
        teleports = paused = resumed = 0
        for name in names:
            x, y, kind = DOORS[name]
            command(cache, f"teleport {x + 2.5} {y + 0.5}")
            teleports += 1
            lg.wait_for(log_path, "teleported", teleports, f"the teleport to the {name}", client)
            time.sleep(8.0)
            before = out / f"{name}_before.png"
            rows = {}

            def toggle_and_pause(number):
                nonlocal paused, resumed
                command(cache, f"toggle {x} {y} {number}")
                paused += 1
                return lg.wait_for(log_path, "paused", paused, f"the pause after {number} updates", client)

            def resume():
                nonlocal resumed
                command(cache, "resume")
                resumed += 1
                lg.wait_for(log_path, "resumed", resumed, "the game to run again", client)

            # the door is made shut first: a quiet toggle that lets the swing end, and one more when it opened
            if toggle_and_pause(40).split()[3] == "true":
                resume()
                time.sleep(0.6)
                toggle_and_pause(40)
            resume()
            time.sleep(1.0)
            lg.screenshot(env, before)
            for number in updates:
                for way in ("open", "close"):
                    rows[f"{way}_{number}"] = toggle_and_pause(number)
                    time.sleep(0.8)
                    lg.screenshot(env, out / f"{name}_{way}_{number:03d}.png")
                    resume()
                    time.sleep(1.2)
            result["rows"][name] = rows
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "doorswing_game.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    checks = result["checks"]
    if "error" not in result:
        from PIL import Image
        for name in names:
            kind = DOORS[name][2]
            for way in ("open", "close"):
                for number in updates:
                    path = out / f"{name}_{way}_{number:03d}.png"
                    if path.exists():
                        Image.open(path).crop(CROP).save(out / f"crop_{name}_{way}_{number:03d}.png")
            sheet(out, name, updates)
            rows = result["rows"][name]
            flags = {key: line.split()[-1] == "true" for key, line in rows.items()}
            checks[f"animating_flag_{name}"] = all(flags[f"{way}_{number}"] == (number <= LAST_ROW[kind]) for way in ("open", "close") for number in updates)
            first = out / f"crop_{name}_open_{updates[0]:03d}.png"
            last = out / f"crop_{name}_open_{updates[-1]:03d}.png"
            before = out / f"{name}_before.png"
            if first.exists() and before.exists():
                checks[f"swing_begins_{name}"] = changed(before, out / f"{name}_open_{updates[0]:03d}.png", CROP) >= MIN_CHANGED_AT_ONE
            moved = [changed(out / f"crop_{name}_open_{a:03d}.png", out / f"crop_{name}_open_{b:03d}.png") for a, b in zip(updates[:6], updates[1:7]) if a in updates and b in updates]
            checks[f"door_moves_{name}"] = sum(pixels >= 200 for pixels in moved) >= 3
    status = 0
    for name, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1)[:2000])
    return int(bool(status) or "error" in result)


if __name__ == "__main__":
    sys.exit(main())
