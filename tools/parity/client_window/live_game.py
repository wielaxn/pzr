#!/usr/bin/env python3
"""Window run of the live game behind the menu's Play (slice S0.4, spec/sim/live-start.md LS21 to LS25): one window, the menu, then the world under the interface,
a walk with real X keys, the exit to the menu and a second game, and the picture of the second world.

    python3 tools/parity/client_window/live_game.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the
client lock, with a scratch cache folder and the driver tests/oracle/ui/live_game_driver.lua (PZR_MENU_DRIVER), which plays the creation screens with the
Lua's own calls and notes the stages in live_game.log. The harness sends the real input the Lua has no hand for: the click that ends the loading screen
(after its 33 second intro) and the move keys, and it writes the commands `play` and `exit` into the cache's Lua folder. `--position-log` records
every update: the player must have moved and the camera with it.

Timing: `--timing` writes the scene thread's answer times of the first game (timing.json, written when that game ends).

Memory: the client's resident and proportional set at the menu, after the build, in the game and after the walk (result.json, memory_mb) and the build's wall time.

Checks (each printed PASS or FAIL, written to result.json):
  walk     the logged player moved at least MIN_WALK squares while the keys were held, and the camera centre moved with it;
  exit     after the exit command the menu is back and the window is the same process (no second window), and a second game reaches the world again;
  item_drawn  the harness has the character drop six newspapers on the floor with the shipped transfer action (the driver's `drop` command); when the action queue is
           empty the next picture differs from the one before outside the body's own box: the items lie in the scene and are drawn (spec/render/items-on-surfaces.md);
  door_drawn_open  the harness asks the game to open the doors near the player (a file the game watches, PZR_GAME_DOOR_FILE); the simulation applies it and the
           next picture differs from the one before outside the box where two pictures of the still scene differ: the change the simulation made is drawn;
  sky      the harness runs the game at the fastest speed to 12, 18, 22, 3 and 7 o'clock (the driver's `until H` command: 40 times the clock, about 5.6 seconds a game
           hour) and takes a picture at 09:00 and at each (sky_HH.png): the world follows the time of day: the picture at 03:00 is much darker than the one at noon,
           the picture at 09:00 is as light as noon's;
  picture  the last presented picture of the second game is not blank (at least MIN_COLOURS distinct colours): looked at by eye afterwards (picture.png).
Exit status 0: every check passed; 1: a check failed; 3: blocked (a tool, the install or the client lock is missing).
"""
import argparse
import fcntl
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "live_game_driver.lua"
LOCK_WAIT_S = 600
STAGE_WAIT_S = 120
INTRO_S = 4             # seconds after the world is built before the click: the default profile shows the prompt at once (Q348); under --profile faithful it needs 36
KEY_HOLD_S = 1.2
MIN_WALK = 1.0
MIN_COLOURS = 200
DOOR_WAIT_S = 10
MIN_ITEM_PIXELS = 150   # six newspapers cover about 1,500 pixels; part of them may lie under the body's own box, which is left out
ITEMS_DROPPED = ",".join(["Base.Newspaper_New"] * 6)
MIN_DOOR_PIXELS = 300   # a drawn-open door (or the sight through it) changes hundreds of pixels outside the body's breathing; a still scene changes none there
NOISE_PAD = 12          # pixels added round the box the still scene's own changes sit in
WORLD_WAIT_TRIES = 60   # half a second each: the first picture of the world is shown within thirty seconds of the click
RUN_HOLD_S = 1.0        # the walk key of require_world_running is held this long
MIN_RUN_CHANGE_PIXELS = 5000   # a second of walking scrolls the whole picture: far more than the breathing body's few hundred pixels
WORLD_SHOWN_MEAN = 20   # the loading screen's mean grey is under 1; the world's is about 70
SKY_HOURS = (12.0, 18.0, 22.0, 3.0, 7.0)   # the hours the sky check runs to, in the order the clock reaches them from the start hour 09:00
START_HOUR = 9
REACH_WAIT_S = 90       # one game hour takes 5.6 seconds at the fastest speed: the longest run, from 22:00 to 03:00, takes about 30
SKY_SETTLE_S = 2.0      # the climate follows the clock within a tick and the light grids renew at lightFPS: two seconds show the new light
NIGHT_SHARE_OF_NOON = 0.6   # the world at 03:00 is at most this share of the light of noon (the measured sky: 47 against 255 on open ground)
DAY_LIKENESS = 0.08     # the world at 09:00 is within this share of noon's light (the day's sky is one light from 07:00 to 21:00)


def memory_of(pid):
    """The client's memory now, in MB: the resident set and the proportional set size (what the process owns, shared pages split)."""
    facts = {}
    for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines():
        name, _, rest = line.partition(":")
        if name in ("Rss", "Pss", "Private_Dirty"):
            facts[name.lower()] = round(int(rest.split()[0]) / 1024, 1)
    return facts


def read_log(path):
    return path.read_text().splitlines() if path.exists() else []


def wait_for(log_path, count_of, wanted, what, client):
    """Waits until the driver's log has `wanted` lines that start with `count_of`."""
    deadline = time.time() + STAGE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for {what}")
        lines = [line for line in read_log(log_path) if line.split(" ")[0] == count_of]
        if len(lines) >= wanted:
            return lines[wanted - 1]
        time.sleep(0.3)
    raise RuntimeError(f"timed out waiting for {what}: {read_log(log_path)}")


def command(cache, word):
    (cache / "Lua" / "live_cmd.txt").write_text(word + "\n")


def click_to_end_the_loading_screen(env, client, log_path, game):
    """A left click on the loading screen once its prompt shows enters the game (at once after the build in the default profile, after the intro's 33 seconds under --profile faithful). Tries again if the first click came too early."""
    time.sleep(INTRO_S)
    for _ in range(4):
        rc.xdo(env, "mousemove", 640, 360)
        time.sleep(0.2)
        rc.xdo(env, "mousedown", 1)
        time.sleep(0.15)
        rc.xdo(env, "mouseup", 1)
        try:
            return poll_in_game(log_path, game, client, 6)
        except RuntimeError:
            continue
    raise RuntimeError("the click did not enter the game")


def poll_in_game(log_path, game, client, seconds):
    deadline = time.time() + seconds
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode}")
        lines = [line for line in read_log(log_path) if line.startswith("in_game")]
        if len(lines) >= game:
            return lines[game - 1]
        time.sleep(0.3)
    raise RuntimeError("not in the game yet")


def walk(env):
    """Holds each way key for a while, the way a player walks round a room."""
    for key in ("w", "d", "s", "a", "w", "d"):
        rc.xdo(env, "keydown", key)
        time.sleep(KEY_HOLD_S)
        rc.xdo(env, "keyup", key)
        time.sleep(0.1)


def update_lines(path):
    rows = []
    for line in path.read_text().splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("kind") == "update":
            rows.append(row)
    return rows


def walk_facts(path):
    rows = update_lines(path)
    if len(rows) < 10:
        return {"updates": len(rows)}
    first, last = rows[0], rows[-1]
    path_length = sum(((b["pos"][0] - a["pos"][0]) ** 2 + (b["pos"][1] - a["pos"][1]) ** 2) ** 0.5 for a, b in zip(rows, rows[1:]))
    camera = [row["cam"]["centre"] for row in rows]
    camera_path = sum(((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2) ** 0.5 for a, b in zip(camera, camera[1:]))
    gap = max(((row["drawn"][0] - row["cam"]["centre"][0]) ** 2 + (row["drawn"][1] - row["cam"]["centre"][1]) ** 2) ** 0.5
              for row in rows if row.get("drawn"))
    return {"updates": len(rows), "from": first["pos"], "to": last["pos"], "path_squares": round(path_length, 3),
            "camera_path_squares": round(camera_path, 3), "largest_gap_player_camera_squares": round(gap, 3)}


def screenshot(env, path):
    """The whole screen of the private display, as the window shows it now."""
    subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)


def differing_pixels(first, second, ignore=None):
    """How many pixels differ between two screenshots, and the box (left, top, right, bottom) round them. Pixels inside the box `ignore` do not count."""
    from PIL import Image, ImageChops, ImageDraw
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v else 0)
    if ignore:
        ImageDraw.Draw(difference).rectangle(ignore, fill=0)
    return difference.histogram()[255], difference.getbbox()


def door_check(env, out):
    """The harness asks the game to open the doors near the player (a file the game watches); the simulation opens them, and the next picture must differ
    from the one before beyond what two pictures of the same still scene differ by (the breathing body): the doors are drawn open. The pictures stay in `out`."""
    request = Path(env["PZR_GAME_DOOR_FILE"])
    screenshot(env, out / "door_before_1.png")
    time.sleep(0.7)
    screenshot(env, out / "door_before_2.png")
    noise, noise_box = differing_pixels(out / "door_before_1.png", out / "door_before_2.png")
    request.write_text("open\n")
    deadline = time.time() + DOOR_WAIT_S
    while request.exists() and time.time() < deadline:
        time.sleep(0.1)
    time.sleep(1.0)
    screenshot(env, out / "door_after.png")
    ignore = None if noise_box is None else tuple(v + d * NOISE_PAD for v, d in zip(noise_box, (-1, -1, 1, 1)))
    changed, changed_box = differing_pixels(out / "door_before_2.png", out / "door_after.png", ignore)
    return {"request_taken": not request.exists(), "still_scene_noise_pixels": noise, "still_scene_noise_box": noise_box,
            "changed_pixels_outside_noise": changed, "changed_box": changed_box}


def item_check(env, cache, log_path, out, client):
    """The character puts items on the floor of its square through the shipped transfer action (the driver's `drop`); when its queue is empty again the picture
    must differ from the one before outside the box where two pictures of the still scene differ: the items are in the scene and drawn."""
    screenshot(env, out / "item_before_1.png")
    time.sleep(0.7)
    screenshot(env, out / "item_before_2.png")
    noise, noise_box = differing_pixels(out / "item_before_1.png", out / "item_before_2.png")
    command(cache, "drop " + ITEMS_DROPPED)
    wait_for(log_path, "drop_done", 1, "the items dropped", client)
    time.sleep(1.0)
    screenshot(env, out / "item_after.png")
    ignore = None if noise_box is None else tuple(v + d * NOISE_PAD for v, d in zip(noise_box, (-1, -1, 1, 1)))
    changed, changed_box = differing_pixels(out / "item_before_2.png", out / "item_after.png", ignore)
    return {"still_scene_noise_pixels": noise, "still_scene_noise_box": noise_box, "changed_pixels_outside_noise": changed, "changed_box": changed_box}


def wait_for_the_world(env, out):
    """After the click the loading screen stays up until the scene thread has drawn the first picture of the world (a few seconds on a busy machine): waits until the
    screen shows more than the loading screen's black and its line of text."""
    for _ in range(WORLD_WAIT_TRIES):
        screenshot(env, out / "world_wait.png")
        if mean_light(out / "world_wait.png") >= WORLD_SHOWN_MEAN:
            return True
        time.sleep(0.5)
    return False


def require_world_running(env, out):
    """The gate on the click that enters the game: the window must show the world (not the loading screen's black and its line of text) and must go on answering:
    a real key held for a second moves the camera, so the picture changes. A window that froze after the click (the interface thread stuck on a lock) shows
    one picture for ever, and the screen is the only place the owner sees it. Raises with the reason; the pictures world_wait.png, run_before.png and run_after.png
    stay in `out`."""
    if not wait_for_the_world(env, out):
        raise RuntimeError("the window still shows the loading screen after the click: the first picture of the world never came (a frozen interface thread?)")
    screenshot(env, out / "run_before.png")
    rc.xdo(env, "keydown", "d")
    time.sleep(RUN_HOLD_S)
    rc.xdo(env, "keyup", "d")
    time.sleep(0.5)
    screenshot(env, out / "run_after.png")
    changed, _ = differing_pixels(out / "run_before.png", out / "run_after.png")
    if changed < MIN_RUN_CHANGE_PIXELS:
        raise RuntimeError(f"the picture did not change while the walk key was held ({changed} pixels differ): the window is not presenting new pictures")
    return changed


def mean_light(path):
    """The mean grey of a screenshot's middle part (the world, not the interface bars), 0 to 255."""
    from PIL import Image, ImageStat
    image = Image.open(path).convert("L")
    width, height = image.size
    middle = image.crop((width // 4, height // 4, width * 3 // 4, height * 3 // 4))
    return ImageStat.Stat(middle).mean[0]


def sky_check(env, cache, log_path, out):
    """Takes a picture at the start hour, then runs the game fast to each of SKY_HOURS through the driver and takes a picture of each: the light of the world
    follows the time of day. The mean light of each picture is returned by hour."""
    lights = {}
    shot = out / f"sky_{START_HOUR:02d}.png"
    screenshot(env, shot)
    lights[f"{START_HOUR:02d}"] = round(mean_light(shot), 1)
    for hour in SKY_HOURS:
        reached = len([line for line in read_log(log_path) if line.startswith("hour_reached")])
        command(cache, f"until {hour}")
        deadline = time.time() + REACH_WAIT_S
        while time.time() < deadline and len([line for line in read_log(log_path) if line.startswith("hour_reached")]) == reached:
            time.sleep(0.2)
        time.sleep(SKY_SETTLE_S)
        shot = out / f"sky_{int(hour):02d}.png"
        screenshot(env, shot)
        lights[f"{int(hour):02d}"] = round(mean_light(shot), 1)
    return lights


def picture_facts(path):
    from PIL import Image
    image = Image.open(path).convert("RGB")
    small = image.resize((320, 180))
    colours = len(set(small.get_flattened_data() if hasattr(small, 'get_flattened_data') else small.getdata()))
    return {"size": list(image.size), "colours": colours}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "live_game"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default=os.environ.get("PZR_CLIENT_ADAPTER", ""))
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--client-arg", action="append", default=[], help="an argument added after `pzr` on the client's command line (repeatable)")
    parser.add_argument("--games", type=int, default=2, help="how many games to play (the exit to the menu and back is checked from 2)")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + LOCK_WAIT_S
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-live-game-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    env["PZR_GAME_DOOR_FILE"] = str(scratch / "door_request.txt")
    log_path = cache / "Lua" / "live_game.log"
    position_log = out / "position.jsonl"
    picture = out / "picture.png"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--position-log", str(position_log), "--capture", str(picture),
            "--report", str(out / "report.json"), "--timing", str(out / "timing.json")]
    argv += args.client_arg
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "live_game")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}}
    status = 0
    try:
        window = rc.wait_for_window(env, client)
        windows_at_start = rc.xdo(env, "search", "--name", rc.WINDOW_NAME).stdout.split()
        memory = result.setdefault("memory_mb", {})
        for game in range(1, args.games + 1):
            wait_for(log_path, "menu", game, f"the menu ({game})", client)
            time.sleep(1.0)
            memory[f"game_{game}_menu"] = memory_of(client.pid)
            command(cache, "play")
            wait_for(log_path, "loading", game, f"the loading screen ({game})", client)
            loading_seen = time.time()
            wait_for(log_path, "build_done", game, f"the end of the build ({game})", client)
            result[f"game_{game}_build_seconds"] = round(time.time() - loading_seen, 1)
            memory[f"game_{game}_built"] = memory_of(client.pid)
            line = click_to_end_the_loading_screen(env, client, log_path, game)
            result[f"game_{game}_start"] = line
            time.sleep(1.5)
            memory[f"game_{game}_in_game"] = memory_of(client.pid)
            if game == 1:
                result["world_shown"] = wait_for_the_world(env, out)
                result["door"] = door_check(env, out)
                result["items"] = item_check(env, cache, log_path, out, client)
                result["sky_mean_light"] = sky_check(env, cache, log_path, out)
            walk(env)
            memory[f"game_{game}_after_walk"] = memory_of(client.pid)
            if game < args.games:
                shutil.copy(position_log, out / "position_game1.jsonl")
                result.setdefault("walk", walk_facts(out / "position_game1.jsonl"))
                command(cache, "exit")
        windows_after = rc.xdo(env, "search", "--name", rc.WINDOW_NAME).stdout.split()
        result["windows"] = {"start": windows_at_start, "after_second_game": windows_after}
        client.send_signal(signal.SIGTERM)
        result["exit_code"] = rc.finish(client, "SIGTERM", out)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "live_game.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    checks = result["checks"]
    if args.games < 2 and position_log.exists():
        result["walk"] = walk_facts(position_log)
    walked = result.get("walk", {})
    checks["walk"] = walked.get("path_squares", 0) >= MIN_WALK and walked.get("camera_path_squares", 0) >= 0.5 * walked.get("path_squares", 1)
    windows = result.get("windows", {})
    checks["exit_and_back"] = "error" not in result and (args.games < 2 or len(windows.get("after_second_game", [])) == len(windows.get("start", [1])))
    door = result.get("door", {})
    checks["door_drawn_open"] = bool(door.get("request_taken")) and door.get("changed_pixels_outside_noise", 0) >= MIN_DOOR_PIXELS
    checks["item_drawn"] = result.get("items", {}).get("changed_pixels_outside_noise", 0) >= MIN_ITEM_PIXELS
    lights = result.get("sky_mean_light", {})
    checks["sky"] = len(lights) > len(SKY_HOURS) and lights["03"] <= NIGHT_SHARE_OF_NOON * lights["12"] and abs(lights["09"] - lights["12"]) <= DAY_LIKENESS * lights["12"]
    if picture.exists():
        result["picture"] = picture_facts(picture)
        checks["picture"] = result["picture"]["colours"] >= MIN_COLOURS
    else:
        checks["picture"] = False
    for name, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
