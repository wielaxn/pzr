#!/usr/bin/env python3
"""Window run of the live game: an option changed on the options screen in the game must leave the zoom where it was and the zoom must still work
(task BUG-FRAMERATE-ZOOM, owner report 2026-11-21: changing the frame rate in the Escape menu reset the zoom and then no zoom was possible).

    python3 tools/parity/client_window/options_zoom_window.py [--out DIR] [--profile release|dev] [--options-ini TEXT] [--only NAMES] [--no-lock]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/pick_zoom_driver.lua (PZR_MENU_DRIVER), plays to the running world and,
for each option in turn: brings the zoom to a level that is not the default (real X wheel over the bare view), opens the Escape menu, its Options screen, changes the
option with real X clicks on its control, presses APPLY and leaves the screens (Back, Escape), then reads the zoom the game reports, turns the wheel one notch and presses a
zoom key. `--options-ini` is the text of the profile's options.ini (default: none, a fresh install). A check passes when the zoom after the change is the zoom before
(`kept`) and a wheel notch and a key press each move it (`wheel_moves`, `key_moves`); the options that change the zoom list or the window size are reported and not gated.
Exit status 0: every gated check passed; 1: a check failed; 3: blocked.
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
from pick_zoom_window import BARE_VIEW, DRIVER, ask, command, zoom_now  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
SETTLE_S = 2.0
APPLY_SETTLE_S = 3.0
WANTED_LEVEL = 1.5          # a level of the fresh list and of the full list, away from the default 1.0
MOVE_EPSILON = 0.005

# The options tried, by the name the options screen gives them: how the control is changed. `gated` options must leave the zoom alone; the others change the world's
# window or its zoom list on purpose and are reported.
OPTIONS = [
    {"name": "framerate", "how": "combo", "gated": True},
    {"name": "vsync", "how": "tick", "gated": True},
    {"name": "framerate", "how": "combo", "gated": True, "label": "framerate_244", "row": 1},
    {"name": "framerate", "how": "combo", "gated": True, "label": "framerate_165", "row": 3},
    {"name": "framerate", "how": "combo", "gated": False, "label": "framerate_after_user_resize", "pre_resize": (1024, 576)},
    {"name": "zoomLevels", "how": "tick", "gated": False},
    {"name": "zoom", "how": "tick", "gated": False},
    {"name": "zoom", "how": "tick", "gated": False, "label": "zoom_back_on", "zoom_is_off": True},
    {"name": "resolution", "how": "combo", "gated": False, "row": 3},
    {"name": "displayMode", "how": "combo", "gated": False},
    {"name": "autoZoom", "how": "tick", "gated": False},
]


def note_pixel(line):
    return tuple(int(float(value)) for value in line.split()[1:3])


def click(env, point):
    rc.xdo(env, "mousemove", *[str(int(v)) for v in point])
    time.sleep(0.4)
    rc.xdo(env, "mousedown", "1")
    time.sleep(0.15)
    rc.xdo(env, "mouseup", "1")
    time.sleep(0.6)


def tap(env, key):
    rc.xdo(env, "keydown", key)
    time.sleep(0.2)
    rc.xdo(env, "keyup", key)
    time.sleep(0.8)


def buttons_now(cache, log_path, client):
    """The visible buttons of the interface: title to pixel."""
    text = ask(cache, log_path, client, "buttons", "buttons")[len("buttons "):]
    found = {}
    for item in text.split("|"):
        if "@" in item:
            title, _, at = item.rpartition("@")
            x, y = at.split(",")
            found.setdefault(title, (int(x), int(y)))
    return found


def core_state(cache, log_path, client):
    line = ask(cache, log_path, client, "core_state", "core_state")
    return dict(pair.split("=", 1) for pair in line.split()[1:])


def zoom_at(cache, log_path, client):
    return zoom_now(cache, log_path, client)[0]


def wheel_notch(env, button):
    rc.xdo(env, "mousemove", *[str(v) for v in BARE_VIEW])
    time.sleep(0.3)
    rc.xdo(env, "click", button)
    time.sleep(SETTLE_S)


def bring_zoom_to(env, cache, log_path, client, wanted):
    for _ in range(14):
        zoom = zoom_at(cache, log_path, client)
        if abs(zoom - wanted) < MOVE_EPSILON:
            return zoom
        wheel_notch(env, "4" if zoom > wanted else "5")
    raise RuntimeError(f"the zoom did not reach {wanted}: now {zoom_at(cache, log_path, client)}")


def open_options(env, cache, log_path, client):
    tap(env, "Escape")
    time.sleep(0.8)
    buttons = buttons_now(cache, log_path, client)
    title = next((t for t in buttons if t.strip().lower() == "options"), None)
    if title is None:
        raise RuntimeError(f"no Options button in the Escape menu: {sorted(buttons)}")
    click(env, buttons[title])
    time.sleep(1.5)


def change_option(env, cache, log_path, client, spec, out, label):
    """Changes the control of one option on the open options screen with the pointer; returns what was done."""
    name = spec["name"]
    tab_line = ask(cache, log_path, client, f"option_at {name}", "option_tab")
    if tab_line.startswith("option_tab"):
        _, _, tab_x, tab_y = tab_line.split()
        click(env, (int(tab_x), int(tab_y)))
        time.sleep(0.8)
        line = ask(cache, log_path, client, f"option_at {name}", "option_at")
    else:
        raise RuntimeError(f"the option {name} is not on the screens: {tab_line}")
    control = note_pixel(line)
    if spec["how"] == "tick":
        click(env, control)
        return f"tick at {control}"
    click(env, control)
    row = spec.get("row", 2)
    at = note_pixel(ask(cache, log_path, client, f"combo_row_at {name} {row}", "combo_row_at"))
    lg.screenshot(env, out / f"{label}_list.png")
    click(env, at)
    return f"combo row {row} at {at}"


def apply_and_leave(env, cache, log_path, client, out, label):
    buttons = buttons_now(cache, log_path, client)
    apply_title = next((t for t in buttons if t.strip().lower() in ("apply", "accept")), None)
    if apply_title is None:
        raise RuntimeError(f"no Apply button: {sorted(buttons)}")
    click(env, buttons[apply_title])
    time.sleep(APPLY_SETTLE_S)
    lg.screenshot(env, out / f"{label}_after_apply.png")
    answered = []
    for _ in range(3):
        buttons = buttons_now(cache, log_path, client)
        reply = next((t for t in buttons if t.strip().lower() in ("yes", "ok")), None)
        if reply is None:
            break
        answered.append(reply)
        click(env, buttons[reply])
        time.sleep(APPLY_SETTLE_S)
    return answered


def leave_options(env, cache, log_path, client):
    buttons = buttons_now(cache, log_path, client)
    back = next((t for t in buttons if t.strip().lower() in ("back", "close", "cancel")), None)
    if back is not None:
        click(env, buttons[back])
        time.sleep(1.0)
    buttons = buttons_now(cache, log_path, client)
    if any(t.strip().lower() == "options" for t in buttons):
        tap(env, "Escape")
        time.sleep(1.0)


def one_option(env, cache, log_path, client, out, spec, result):
    label = spec.get("label", spec["name"])
    row = result["options"][label] = {"gated": spec["gated"]}
    row["zoom_before"] = zoom_at(cache, log_path, client) if spec.get("zoom_is_off") else bring_zoom_to(env, cache, log_path, client, WANTED_LEVEL)
    if "pre_resize" in spec:
        rc.xdo(env, "windowsize", result["window_id"], *spec["pre_resize"])
        time.sleep(SETTLE_S)
        row["zoom_before"] = bring_zoom_to(env, cache, log_path, client, WANTED_LEVEL)
    row["core_before"] = core_state(cache, log_path, client)
    open_options(env, cache, log_path, client)
    lg.screenshot(env, out / f"{label}_options.png")
    row["did"] = change_option(env, cache, log_path, client, spec, out, label)
    row["answered"] = apply_and_leave(env, cache, log_path, client, out, label)
    row["core_after"] = core_state(cache, log_path, client)
    leave_options(env, cache, log_path, client)
    time.sleep(SETTLE_S)
    lg.screenshot(env, out / f"{label}_closed.png")
    row["zoom_after"] = zoom_at(cache, log_path, client)
    wheel_notch(env, "5")
    row["zoom_after_wheel_out"] = zoom_at(cache, log_path, client)
    wheel_notch(env, "4")
    row["zoom_after_wheel_in"] = zoom_at(cache, log_path, client)
    tap(env, "minus")
    time.sleep(SETTLE_S)
    row["zoom_after_key_out"] = zoom_at(cache, log_path, client)
    tap(env, "equal")
    time.sleep(SETTLE_S)
    row["zoom_after_key_in"] = zoom_at(cache, log_path, client)
    moves = lambda a, b: abs(a - b) > MOVE_EPSILON  # noqa: E731
    row["checks"] = {
        "kept": not moves(row["zoom_after"], row["zoom_before"]),
        "wheel_moves": moves(row["zoom_after"], row["zoom_after_wheel_out"]) or moves(row["zoom_after_wheel_out"], row["zoom_after_wheel_in"]),
        "key_moves": moves(row["zoom_after_wheel_in"], row["zoom_after_key_out"]) or moves(row["zoom_after_key_out"], row["zoom_after_key_in"]),
    }


def run_steps(env, cache, log_path, client, out, args, result):
    result["window_id"] = rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(2.0)
    command(cache, "stand_door")
    lg.wait_for(log_path, "door_at", 1, "the door's pixel", client)
    time.sleep(3.0)
    result["options"] = {}
    chosen = set(args.only.split(",")) if args.only else None
    for spec in OPTIONS:
        label = spec.get("label", spec["name"])
        if chosen and label not in chosen:
            continue
        try:
            one_option(env, cache, log_path, client, out, spec, result)
        except Exception as error:  # one option that cannot be driven does not end the run
            result["options"].setdefault(label, {})["error"] = str(error)
            lg.screenshot(env, out / f"{label}_error.png")
            leave_options(env, cache, log_path, client)
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "options_zoom"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--options-ini", default=None, help="the text of the profile's options.ini (default: a fresh install, no file)")
    parser.add_argument("--only", default="", help="labels of the options to try, separated by commas")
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-options-zoom-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    if args.options_ini is not None:
        (cache / "options.ini").write_text(args.options_ini.replace("\\n", "\n"))
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    argv = [str(rc.build_client(args.profile)), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    rc.require_silent_audio(env, "options_zoom_window")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    log_path = cache / "Lua" / "pick_zoom.log"
    result = {"options": {}}
    try:
        run_steps(env, cache, log_path, client, out, args, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "pick_zoom.log") if log_path.exists() else None
        if (cache / "options.ini").exists():
            shutil.copy(cache / "options.ini", out / "options.ini")
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    status = 1 if "error" in result else 0
    for label, row in result["options"].items():
        if "error" in row:
            print(f"ERROR {label}: {row['error']}")
            continue
        for check, ok in row["checks"].items():
            gated = row["gated"]
            print(f"{'PASS' if ok else ('FAIL' if gated else 'note')}  {label}.{check}")
            status |= gated and not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
