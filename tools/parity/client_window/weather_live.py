#!/usr/bin/env python3
"""Window run of the weather in the played game (task W5L, spec/render/weather-draw.md): one window, the menu, the world under the interface, the character put
on the grass east of its house, then the weather the driver sets (clear, rain, fog, snow) with a screenshot of the window after each settles, and the cost of a
pass of each.

    python3 tools/parity/client_window/weather_live.py [--out DIR] [--binary PATH] [--snow-ground] [--settle SECONDS] [--lock-wait SECONDS]

It starts `pz-client -nosound` on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock, with a scratch cache folder and
the driver tests/oracle/ui/live_game_driver.lua (PZR_MENU_DRIVER), whose `weather KIND` command sets the climate's admin values. Each phase waits `--settle`
seconds (the layers follow the climate by fixed steps: a rain of 0.8 is full about eight seconds after it starts) and takes the screenshot `wx_KIND.png`.
Then the cost: with the loop held at 60 passes a second (`--fps-limit 60`) the process's CPU time (all threads: the software renderer draws on them) is read
over six seconds in which the character walks east and west, so every pass composes a new picture, in clear weather, in each weather and in clear weather again.

`--snow-ground` plays the game with the sandbox's `ClimateCycle` at 5 (endless snow) so the ground carries snow, and takes the same screenshots.

Checks (each printed PASS or FAIL, written to result.json):
  rain, fog, snow        the screenshot differs from the clear one in at least MIN_CHANGED pixels and three times the pixels two pictures of the still
                         scene differ in; the pictures are looked at by eye afterwards;
  rain_has_light_streaks the rain makes at least MIN_LIGHTER pixels lighter (the cloud that comes with it darkens the rest of the picture);
  cpu_within_10_percent  the CPU time of the walk with rain, fog or snow is within 10 percent of the mean of the two walks in clear weather;
The picture `wx_clear_again.png` (the weather cleared and the layers faded out) is looked at by eye: two pictures of the still scene differ in tens of thousands of
pixels by themselves (the light of the day moves on), so no pixel check is made on it.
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
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
PHASES = ("rain", "fog", "snow")
MIN_LIGHTER = 5000           # pixels rain makes lighter (the streaks; the cloud that comes with it darkens the rest)
MIN_CHANGED = 5000           # pixels of 1280 by 720 that rain, fog or snow change against the clear picture, and at least three times what two pictures of the still scene differ by
FRAME_WINDOW_S = 6.0         # seconds the presented passes are counted over, at the end of a phase's settle time
PLACED_SETTLE_S = 10.0       # the squares the character sees round its new place are lit and drawn within a few seconds
OUTDOORS = (10704.5, 9383.5)  # the east side of the house the new game starts in: where the stock's scene r_wx_pre stands
CLEAR_AGAIN_SETTLE_S = 16.0  # the layers fade out by their steps: a rain of 0.8 takes about eight seconds, the fog and the cloud as long
STILL_NOISE_PAD = 12


def cpu_seconds(pid):
    """The CPU time the process and its threads have used so far, in seconds (user and system)."""
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def cpu_while_walking(env, pid, seconds):
    """The share of one core the process uses while the character walks east for half of `seconds` and west for the other half, so every pass composes a new
    picture, with the loop held at 60 passes a second: the cost of a pass of a game in motion (a picture that does not change is not composed at all)."""
    before = cpu_seconds(pid)
    for key in ("d", "a"):
        rc.xdo(env, "keydown", key)
        time.sleep(seconds / 2)
        rc.xdo(env, "keyup", key)
    return round((cpu_seconds(pid) - before) / seconds, 3)


def set_weather(cache, log_path, client, kind):
    """Has the driver set the climate to `kind` (clear, rain, fog or snow) and waits until it says it has."""
    sets = len([line for line in lg.read_log(log_path) if line.startswith("weather_set")])
    lg.command(cache, f"weather {kind}")
    lg.wait_for(log_path, "weather_set", sets + 1, f"the weather {kind}", client)


def lighter_share(first, second):
    """Of the pixels that differ between the screenshots, the share that is lighter in the second (a rain draws light streaks, a fog is paler)."""
    from PIL import Image, ImageChops
    a, b = Image.open(first).convert("L"), Image.open(second).convert("L")
    lighter = ImageChops.subtract(b, a).point(lambda v: 255 if v > 3 else 0).histogram()[255]
    darker = ImageChops.subtract(a, b).point(lambda v: 255 if v > 3 else 0).histogram()[255]
    return lighter, darker


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "weather_live"))
    parser.add_argument("--binary", default="", help="the client binary (default: built with the helper, release)")
    parser.add_argument("--settle", type=float, default=10.0)
    parser.add_argument("--snow-ground", action="store_true")
    parser.add_argument("--lock-wait", type=float, default=lg.LOCK_WAIT_S, help="seconds to wait for the client lock")
    parser.add_argument("--weather-off", action="store_true", help="the game does not draw the weather: set the option renderPrecipitation to 3 and the sandbox's fog to none")
    parser.add_argument("--client-arg", action="append", default=[], help="an argument added after `pzr` on the client's command line (repeatable)")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool", "import"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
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
    binary = Path(args.binary) if args.binary else rc.build_client("release")
    scratch = Path(tempfile.mkdtemp(prefix="pzr-weather-live-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(lg.DRIVER)
    log_path = cache / "Lua" / "live_game.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--no-vsync", "--fps-limit", "60"]
    if args.weather_off:
        argv += ["--set", "option.renderPrecipitation=3"]
    argv += args.client_arg
    rc.require_silent_audio(env, "weather_live")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    result = {"checks": {}, "phases": {}}
    try:
        rc.wait_for_window(env, client)
        lg.wait_for(log_path, "menu", 1, "the menu", client)
        time.sleep(1.0)
        lg.command(cache, "play ClimateCycle=5" if args.snow_ground else "play")
        lg.wait_for(log_path, "loading", 1, "the loading screen", client)
        lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
        lg.click_to_end_the_loading_screen(env, client, log_path, 1)
        time.sleep(1.5)
        result["world_shown"] = lg.wait_for_the_world(env, out)
        lg.command(cache, f"place {OUTDOORS[0]} {OUTDOORS[1]}")
        lg.wait_for(log_path, "placed", 1, "the character placed outdoors", client)
        time.sleep(PLACED_SETTLE_S)
        clear_first = out / "wx_clear.png"
        lg.screenshot(env, clear_first)
        time.sleep(0.7)
        lg.screenshot(env, out / "wx_clear_2.png")
        noise, noise_box = lg.differing_pixels(clear_first, out / "wx_clear_2.png")
        result["still_scene_noise_pixels"] = noise
        for kind in PHASES:
            set_weather(cache, log_path, client, kind)
            time.sleep(args.settle)
            lg.screenshot(env, out / f"wx_{kind}.png")
            changed, box = lg.differing_pixels(clear_first, out / f"wx_{kind}.png")
            lighter, darker = lighter_share(clear_first, out / f"wx_{kind}.png")
            result["phases"][kind] = {"changed_pixels": changed, "box": box, "lighter": lighter, "darker": darker}
        set_weather(cache, log_path, client, "clear")
        time.sleep(CLEAR_AGAIN_SETTLE_S)
        lg.screenshot(env, out / "wx_clear_again.png")
        again, _ = lg.differing_pixels(clear_first, out / "wx_clear_again.png")
        result["clear_again_changed_pixels"] = again
        # the cost of a pass of a game in motion: the same walk in clear weather, in each weather and in clear weather again
        cpu = {}
        for kind in ("clear",) + PHASES + ("clear",):
            set_weather(cache, log_path, client, kind)
            time.sleep(args.settle if kind != "clear" else CLEAR_AGAIN_SETTLE_S)
            cpu.setdefault(kind, []).append(cpu_while_walking(env, client.pid, FRAME_WINDOW_S))
        result["cpu"] = cpu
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
    phases = result["phases"]
    noise = result.get("still_scene_noise_pixels", 0)
    for kind in PHASES:
        checks[kind] = phases.get(kind, {}).get("changed_pixels", 0) >= max(MIN_CHANGED, 3 * noise)
    checks["rain_has_light_streaks"] = phases.get("rain", {}).get("lighter", 0) >= MIN_LIGHTER
    cpu = result.get("cpu", {})
    clear_cpu = cpu.get("clear", [])
    mean_clear = sum(clear_cpu) / len(clear_cpu) if clear_cpu else None
    result["cpu_ratio_to_clear"] = {kind: round(cpu[kind][0] / mean_clear, 3) for kind in PHASES if kind in cpu and mean_clear}
    checks["cpu_within_10_percent"] = bool(result["cpu_ratio_to_clear"]) and all(ratio <= 1.10 for ratio in result["cpu_ratio_to_clear"].values())
    status = 0
    for name, ok in checks.items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({k: v for k, v in result.items() if k != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
