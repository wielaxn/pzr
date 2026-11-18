#!/usr/bin/env python3
"""Window run of the live game: the camera zoom must not change when the wheel turns over an interface element (task WHEEL-UI-BLOCK, owner decision 2026-11-17).

    python3 tools/parity/client_window/wheel_over_panes.py [--out DIR] [--stock] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/pick_zoom_driver.lua (PZR_MENU_DRIVER), plays to the running world,
and turns the real X wheel two notches over each place in turn, reading the zoom the game reports before and after the camera has settled:
  character_window   the middle of the character window the game starts with;
  hud_sidebar        the health button of the equipped-item column;
  inventory_pane     the first row of the inventory page, pinned open;
  container_pane     the first row of the loot page, pinned open;
  context_menu       a world menu opened by a right click on open ground;
  escape_centre, escape_corner   the middle and the corner of the screen with the Escape menu open;
  bare_view          open ground with no element: this one must zoom.
By default (the player's profile, `extra-no-wheel-zoom-over-interface` on) every place but the bare view must leave the zoom as it was; with `--stock` the switch is off
and the places the stock's elements do not take (the character window, the sidebar, the Escape menu) zoom as the stock's (spec ui/escape-and-wheel.md EW1).
Exit status 0: every check passed; 1: a check failed; 3: blocked.
"""
import argparse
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
from pick_zoom_window import DISMISS_AT, DRIVER, ask, command, zoom_now  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
BARE_VIEW = (900, 560)       # open ground below the pinned panes (the panes reach down to about 400)
NOTCHES = 2
WIDEST_ZOOM = 2.5            # the widest level of the list the run sets
SETTLE_S = 2.5
SCREEN_CENTRE = (640, 360)
SCREEN_CORNER = (1268, 708)
MENU_OFFSET = (40, 24)        # from the pointer of the right click: inside the menu box
# What the stock does with the wheel over each place (EW1): True when the camera zoomed.
STOCK_ZOOMS = {"character_window": True, "hud_sidebar": True, "inventory_pane": False, "container_pane": False, "context_menu": False,
               "escape_centre": True, "escape_corner": True, "bare_view": True}


def pixel_of(line):
    return tuple(int(value) for value in line.split()[1:3])


def wheel_over(env, cache, log_path, client, point):
    """Turns the wheel NOTCHES notches down at `point`; returns the zoom before and after it has settled."""
    before, _ = zoom_now(cache, log_path, client)
    rc.xdo(env, "mousemove", *[str(v) for v in point])
    time.sleep(0.4)
    # down zooms out; at the widest level of the list the wheel goes the other way, so a case is never lost to the end of the list
    button = "4" if before >= WIDEST_ZOOM - 0.005 else "5"
    for _ in range(NOTCHES):
        rc.xdo(env, "click", button)
        time.sleep(0.15)
    time.sleep(SETTLE_S)
    after, _ = zoom_now(cache, log_path, client)
    return before, after


def run_steps(env, cache, log_path, client, out, args, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(2.0)
    checks, zooms = result["checks"], result["zooms"] = {}, {}

    def case(name, point):
        before, after = wheel_over(env, cache, log_path, client, point)
        zooms[name] = [before, after, list(point)]
        zoomed = abs(after - before) > 0.005
        wanted = STOCK_ZOOMS[name] if args.stock else name == "bare_view"
        checks[f"wheel_{name}"] = zoomed == wanted
        lg.screenshot(env, out / f"{name}.png")

    # the character window is open at the start
    panel = ask(cache, log_path, client, "panel_at", "panel").split()
    case("character_window", (int(panel[1]) + int(panel[3]) // 2, int(panel[2]) + int(panel[4]) // 2))
    command(cache, "stand_door")
    lg.wait_for(log_path, "door_at", 1, "the door's pixel", client)
    time.sleep(3.0)
    case("hud_sidebar", pixel_of(ask(cache, log_path, client, "health_at", "health_at")))
    ask(cache, log_path, client, "open_inventory", "inventory_open")
    time.sleep(1.0)
    case("inventory_pane", pixel_of(ask(cache, log_path, client, "item_at", "item_at")))
    case("container_pane", pixel_of(ask(cache, log_path, client, "open_loot", "loot_at")))
    ground = pixel_of(ask(cache, log_path, client, "ground_at", "ground_at"))
    rc.xdo(env, "mousemove", *[str(v) for v in ground])
    time.sleep(0.3)
    rc.xdo(env, "mousedown", "3")
    time.sleep(0.1)
    rc.xdo(env, "mouseup", "3")
    time.sleep(1.0)
    case("context_menu", (ground[0] + MENU_OFFSET[0], ground[1] + MENU_OFFSET[1]))
    rc.xdo(env, "mousemove", *[str(v) for v in DISMISS_AT])
    rc.xdo(env, "click", "1")
    time.sleep(0.8)
    case("bare_view", BARE_VIEW)
    for name, point in (("escape_centre", SCREEN_CENTRE), ("escape_corner", SCREEN_CORNER)):
        rc.xdo(env, "keydown", "Escape")
        time.sleep(0.2)
        rc.xdo(env, "keyup", "Escape")
        time.sleep(1.0)
        case(name, point)
        rc.xdo(env, "keydown", "Escape")
        time.sleep(0.2)
        rc.xdo(env, "keyup", "Escape")
        time.sleep(1.0)
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "wheel_over_panes"))
    parser.add_argument("--stock", action="store_true", help="turn the switch off: the stock's results are required")
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wheel-panes-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    pairs = [env.get("PZR_SET", ""), "option.zoomLevels2x=25;50;75;100;125;150;175;200;225;250"]
    if args.stock:
        pairs.append("extra-no-wheel-zoom-over-interface=false")
    env["PZR_SET"] = "\n".join(pair for pair in pairs if pair)
    argv = [str(rc.build_client(args.profile)), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "wheel_over_panes")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    log_path = cache / "Lua" / "pick_zoom.log"
    result = {"checks": {}}
    try:
        run_steps(env, cache, log_path, client, out, args, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "pick_zoom.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    status = 1 if "error" in result else 0
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({key: value for key, value in result.items() if key != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
