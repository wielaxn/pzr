#!/usr/bin/env python3
"""Window run of the live game: the world's right-click menu must open with real pointer input in the states a player meets (regression gate of 2026-11-16).

    python3 tools/parity/client_window/right_click_menus.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/right_click_driver.lua (PZR_MENU_DRIVER), stands the character
beside the door of the house at 10722, 10275 and, with real X input, right-clicks the door and the open ground in four states:
  fresh          nothing opened yet;
  health_open    after a real click on the equipment bar's health button opened the health panel (the panel left open);
  health_closed  after a second click on the button closed it again;
  ground         a right click on open ground: the menu holds `Walk to` and `Sit on ground` and no object entry.
`--debug` starts the client with the stock's `-debug` word (the debug entries and the debug-mode health panel).
Every state also right-clicks the first item row of the inventory page (`item`: the item menu holds entries) and, with the panel open, ground beside it.
Each right click is checked twice: the driver's note of the menu on the screen holds the expected entries (`Door[Open Door`, `Sit on ground`, `Walk to`), and the
picture differs from the one before the click in at least MIN_CHANGED_PIXELS pixels round the pointer. The menu is dismissed with a real left click on empty
ground between the steps. The Lua error lines of the client's log are counted (result.json, `lua_errors`) and listed.
Pictures and the driver's log are written to OUT. Exit status 0: every check passed; 1: a check failed; 3: blocked.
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
from world_menu_drawn import changed_pixels  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "right_click_driver.lua"
MIN_CHANGED_PIXELS = 800
STAND_WAIT_S = 3.0
SETTLE_S = 1.0
LATE_S = 2.0           # a second picture this long after the first: a menu that is drawn late is slow, one that is never drawn is broken
NOTE_WAIT_S = 20
LOCK_WAIT_S = 3600   # the lock is contended by the other window runs
DISMISS_AT = (1150, 560)   # open ground far from every menu the steps open (the debug item menu is tall)
DOOR_ENTRIES = ("Door[Open Door", "Sit on ground", "Walk to")
GROUND_ENTRIES = ("Sit on ground", "Walk to")
# The health panel opens at 300, 100 on the Health tab (281 by 389). Each tab changes the window's height and, when it is taller than the screen, its place, so the driver
# says where the window is (`panel_at`) before every click: the tab strip is PANEL_TAB_STRIP pixels below the window's top, the close button PANEL_CLOSE_AT from its corner.
# The tab buttons' x are read from the pictures of the 1280 by 720 window.
PANEL_TABS = (("skills", 351), ("health", 393), ("protection", 447), ("temperature", 519), ("info", 316))
PANEL_TAB_STRIP = 28
PANEL_BODY_AT = (140, 200)   # over the Health tab's body area, from the window's corner
PANEL_CLOSE_AT = (8, 8)   # the window's own close button, from its corner
ITEM_ENTRIES = ("",)   # any entry: the first row of the inventory page holds an item that has a menu


def command(cache, word):
    (cache / "Lua" / "right_click_cmd.txt").write_text(word + "\n")


def lines_with(log_path, prefix):
    return [line for line in lg.read_log(log_path) if line.startswith(prefix)]


def ask(cache, log_path, client, word, prefix):
    """Writes a command and waits for the one new note it gives, which starts with `prefix`."""
    before = len(lines_with(log_path, prefix))
    command(cache, word)
    deadline = time.time() + NOTE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for `{word}`")
        lines = lines_with(log_path, prefix)
        if len(lines) > before:
            return lines[-1]
        time.sleep(0.3)
    raise RuntimeError(f"timed out waiting for the note of `{word}`: {lg.read_log(log_path)}")


def panel_corner(cache, log_path, client):
    """The top left corner of the character window, as the driver reports it."""
    line = ask(cache, log_path, client, "panel_at", "panel")
    if line.startswith("panel_missing"):
        raise RuntimeError("the character window is not in the root list")
    return tuple(int(value) for value in line.split()[1:3])


def tab_x_of(name):
    return dict(PANEL_TABS)[name]


def pixel_of(line):
    return tuple(int(value) for value in line.split()[1:3])


def click(env, point, button):
    rc.xdo(env, "mousemove", *point)
    time.sleep(0.3)
    rc.xdo(env, "mousedown", button)
    time.sleep(0.1)
    rc.xdo(env, "mouseup", button)
    time.sleep(SETTLE_S)


def right_click_step(env, cache, log_path, client, out, name, point, wanted):
    """One right click: the picture before and after, the driver's note of the menu and the verdicts."""
    before, after = out / f"{name}_before.png", out / f"{name}_menu.png"
    lg.screenshot(env, before)
    click(env, point, 3)
    lg.screenshot(env, after)
    before_box = len(lines_with(log_path, "menu_box"))
    line = ask(cache, log_path, client, "menu_state", "menu ")
    box = lines_with(log_path, "menu_box")[before_box:]
    ui = ask(cache, log_path, client, "ui_state", "ui ")
    pixels = changed_pixels(before, after, point)
    time.sleep(LATE_S)
    late = out / f"{name}_late.png"
    lg.screenshot(env, late)
    late_pixels = changed_pixels(before, late, point)
    entries_ok = line != "menu none" and all(word in line for word in wanted)
    return {"point": list(point), "menu_box": box[-1] if box else None, "menu_line": line, "ui": ui, "changed_pixels": pixels, "changed_pixels_late": late_pixels,
            "menu_entries": entries_ok, "menu_drawn": late_pixels >= MIN_CHANGED_PIXELS}


def dismiss(env):
    click(env, DISMISS_AT, 1)


def boot(args, out):
    """Starts the client and plays the creation screens to the running world; returns what the steps need."""
    scratch = Path(tempfile.mkdtemp(prefix="pzr-right-click-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    argv = [str(rc.build_client(args.profile)), "-nosound", *(["-debug"] if args.debug else []), f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "right_click_menus")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    return scratch, cache, display, env, client


def take_the_lock():
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return lock
        except BlockingIOError:
            if time.time() > deadline:
                return None
            time.sleep(2)


def run_steps(env, cache, log_path, client, out, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    result["world_changed_pixels"] = lg.require_world_running(env, out)
    command(cache, "stand_door")
    door = pixel_of(lg.wait_for(log_path, "door_at", 1, "the door's pixel", client))
    time.sleep(STAND_WAIT_S)
    health = pixel_of(ask(cache, log_path, client, "health_at", "health_at"))
    ground = pixel_of(ask(cache, log_path, client, "ground_at", "ground_at"))
    result["pixels"] = {"door": list(door), "health_button": list(health), "ground": list(ground)}
    ask(cache, log_path, client, "open_inventory", "inventory_open")
    time.sleep(1.0)
    item = pixel_of(ask(cache, log_path, client, "item_at", "item_at"))
    result["pixels"]["item_row"] = list(item)
    steps = result["steps"] = {}

    def step(name, point, wanted):
        steps[name] = right_click_step(env, cache, log_path, client, out, name, point, wanted)
        dismiss(env)

    step("fresh", door, DOOR_ENTRIES)
    step("fresh_item", item, ITEM_ENTRIES)
    click(env, health, 1)
    step("health_open_ground", ground, GROUND_ENTRIES)
    step("health_open_item", item, ITEM_ENTRIES)
    # the panel's own tabs and body, clicked as a player does; the world's menu must open after each
    for tab_name, tab_x in PANEL_TABS:
        left, top = panel_corner(cache, log_path, client)
        click(env, (tab_x, top + PANEL_TAB_STRIP), 1)
        step(f"panel_{tab_name}_then_ground", ground, GROUND_ENTRIES)
    click(env, (tab_x_of("health"), panel_corner(cache, log_path, client)[1] + PANEL_TAB_STRIP), 1)
    left, top = panel_corner(cache, log_path, client)
    click(env, (left + PANEL_BODY_AT[0], top + PANEL_BODY_AT[1]), 3)
    lg.screenshot(env, out / "panel_body_right_click.png")
    dismiss(env)
    step("panel_body_then_ground", ground, GROUND_ENTRIES)
    left, top = panel_corner(cache, log_path, client)
    click(env, (left + PANEL_CLOSE_AT[0], top + PANEL_CLOSE_AT[1]), 1)
    step("health_closed", door, DOOR_ENTRIES)
    step("health_closed_item", item, ITEM_ENTRIES)
    step("ground", ground, GROUND_ENTRIES)
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def lua_errors(out):
    log = out / "client.log"
    if not log.exists():
        return []
    words = ("lua callback error", "raised an error", "Lua error", "stack traceback")
    return [line for line in log.read_text(errors="replace").splitlines() if any(word in line for word in words)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "right_click_menus"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--debug", action="store_true", help="start the client with the stock's -debug word (debug mode: the debug menus and options)")
    parser.add_argument("--no-lock", action="store_true", help="do not wait for the client lock (a stock capture holds it for an hour and the machine has spare cores)")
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
    scratch, cache, display, env, client = boot(args, out)
    log_path = cache / "Lua" / "right_click.log"
    result = {"steps": {}}
    try:
        run_steps(env, cache, log_path, client, out, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "right_click.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    status = 0 if "error" not in result else 1
    if result["lua_errors"]:
        print("FAIL  lua_errors: the interface raised Lua errors (a render error that opened a clip blanks the rest of the frame)")
        status = 1
    for name, step in result["steps"].items():
        for check in ("menu_entries", "menu_drawn"):
            print(f"{'PASS' if step[check] else 'FAIL'}  {name}.{check}")
            status |= not step[check]
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps(result, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
