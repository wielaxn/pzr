#!/usr/bin/env python3
"""Window run of the live game: the highlight tint of objects (task OBJ-HIGHLIGHT, 2026-11-17), at zoom 1 and 0.5.

    python3 tools/parity/client_window/object_highlight_window.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software] [--stand X,Y] [--stock-shots DIR]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/object_highlight_driver.lua (PZR_MENU_DRIVER), stands the character
beside the door of the square `--stand` (default 10771,10269), and for the door, the nearest window, the nearest container and a floor item lays a picture with the object's
highlight flag set (the colour the Lua gives: the default 0.9, 1.0, 0.0, and the option colour 0.98, 0.56, 0.11) beside the picture with none, at zoom 1 and 0.5. The flag the Lua reads
back is checked, a tint must change pixels, and the mean colour of the changed pixels (more than 3 of 255 in a channel) as a ratio to the picture without the tint is written down. When the
stock's pictures of the same scene are given (`--stock-shots`: the shots `hs_<zoom>_<kind>_<off|default|option>` of the probe tests/oracle/ui/probes/HL_scene.lua, which stands beside the
nearest door of the stock's random start: give `--stand` that door's square) the ratio is compared with the stock's ratio of the same object (reported; a check, within 0.02 a channel, with `--strict-stock`, which holds only when the stock's scene is lit as ours:
the stock's start hour and weather are its own), and a heat map of ours against the
stock's picture (tools/imgdiff.py) is written. Pictures and `result.json` are written to OUT. Exit status 0: every check passed; 1: a check failed; 3: blocked.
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

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "object_highlight_driver.lua"
COMMAND_FILE = "object_highlight_cmd.txt"
LOG_FILE = "object_highlight.log"
NOTE_WAIT_S = 25
SETTLE_S = 1.2
CHANGED = 3                       # a channel differs by more than this (of 255): the pixel is changed
HUD_TOP, HUD_BOTTOM = 40, 690      # the rows of the picture the interface does not cover
KINDS = ("door", "window", "box", "item")
COLOURS = {"white": (1.0, 1.0, 1.0, 1.0), "default": (0.9, 1.0, 0.0, 1.0), "option": (0.98, 0.56, 0.11, 1.0)}
DIRECTION_KINDS = ("box",)      # objects of opaque sprites: the colour of the tint shows in the picture
DIRECTION_TOLERANCE = 0.15
DIRECTION_MIN_PIXELS = 1000     # the object must show enough of itself
RATIO_TOLERANCE = 0.02
BARE_VIEW = (640, 90)
WHEEL_NOTCHES_OUT = 12


def command(cache, word):
    (cache / "Lua" / COMMAND_FILE).write_text(word + "\n")


def lines_with(log_path, prefix):
    return [line for line in lg.read_log(log_path) if line.startswith(prefix)]


def ask(cache, log_path, client, word, prefix):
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


def zoom_now(cache, log_path, client):
    values = ask(cache, log_path, client, "zoom_state", "zoom_state").split()[1:]
    return float(values[0])


def go_to_level(env, cache, log_path, client, level):
    wanted = level / 100.0
    for _ in range(WHEEL_NOTCHES_OUT + 2):
        zoom = zoom_now(cache, log_path, client)
        if abs(zoom - wanted) < 0.005:
            return zoom
        rc.xdo(env, "mousemove", *[str(v) for v in BARE_VIEW])
        time.sleep(0.2)
        rc.xdo(env, "click", "4" if zoom > wanted else "5")
        time.sleep(SETTLE_S)
    raise RuntimeError(f"the zoom never reached level {level}")


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(float)


def changed_region(off, on):
    mask = np.abs(on - off).max(axis=2) > CHANGED
    mask[:HUD_TOP, :] = False
    mask[HUD_BOTTOM:, :] = False
    return mask


def ratio_of(off, on, mask):
    if not mask.any():
        return None
    return [float(x) for x in on[mask].sum(0) / np.maximum(off[mask].sum(0), 1)]


def box_of(mask):
    ys, xs = np.nonzero(mask)
    return [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())] if len(xs) else None


def colour_direction_check(result, zoom_tag, kind, colour):
    """The tint's colour reaches the shader: for an object of opaque sprites the mean colour ratio of the changed pixels under the colour, over the ratio under the white tint (which shows
    the sprite as it is), is the highlight colour's own channel within DIRECTION_TOLERANCE (the formula of spec OH4 is within 0.1 of it for a bright sprite)."""
    white, entry = result["kinds"][f"{zoom_tag}_{kind}_white"], result["kinds"][f"{zoom_tag}_{kind}_{colour}"]
    if not (white["ratio"] and entry["ratio"] and entry["changed_pixels"] >= DIRECTION_MIN_PIXELS):
        return
    wanted = COLOURS[colour][:3]
    relative = [ours / base for ours, base in zip(entry["ratio"], white["ratio"])]
    entry["relative_to_white"] = relative
    result["checks"][f"{zoom_tag}_{kind}_{colour}_has_the_colours_channels"] = all(abs(r - w) <= DIRECTION_TOLERANCE for r, w in zip(relative, wanted))


def stock_ratio(stock_shots, zoom_tag, kind, colour):
    """The stock's mean colour ratio of the object's changed pixels, from its pictures of the same scene, or None when they are not there."""
    if stock_shots is None:
        return None
    off, on = stock_shots / f"hs_{zoom_tag}_{kind}_off.png", stock_shots / f"hs_{zoom_tag}_{kind}_{colour}.png"
    if not (off.exists() and on.exists()):
        return None
    off, on = load(off), load(on)
    return ratio_of(off, on, changed_region(off, on))


def measure_kind(env, cache, log_path, client, out, zoom_tag, kind, colour, result, stock_shots, strict_stock):
    name = f"{zoom_tag}_{kind}_{colour}"
    off_path, on_path = out / f"{zoom_tag}_{kind}_off.png", out / f"{name}.png"
    ask(cache, log_path, client, "unhighlight", "unhighlighted")
    time.sleep(0.8)
    lg.screenshot(env, off_path)
    rgba = COLOURS[colour]
    word = f"highlight {kind} " + " ".join(str(v) for v in rgba)
    ask(cache, log_path, client, word, "highlighted " + kind)
    flags = ask(cache, log_path, client, f"flags {kind}", "flags " + kind).split()
    time.sleep(0.8)
    lg.screenshot(env, on_path)
    off, on = load(off_path), load(on_path)
    mask = changed_region(off, on)
    entry = {"flags": flags[2:], "changed_pixels": int(mask.sum()), "box": box_of(mask), "ratio": ratio_of(off, on, mask)}
    result["kinds"][name] = entry
    checks = result["checks"]
    checks[f"{name}_flag_read_back"] = flags[2:] == ["true", "true"]
    checks[f"{name}_draws_a_tint"] = entry["changed_pixels"] > 20
    wanted = stock_ratio(stock_shots, zoom_tag, kind, colour)
    if wanted is not None and entry["ratio"]:
        entry["stock_ratio"] = wanted
        close = all(abs(r - w) <= RATIO_TOLERANCE for r, w in zip(entry["ratio"], wanted))
        entry["stock_ratio_close"] = close
        if strict_stock:
            checks[f"{name}_ratio_within_{RATIO_TOLERANCE}_of_the_stocks"] = close
    return mask


def run_steps(env, cache, log_path, client, out, args, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    result["world_changed_pixels"] = lg.require_world_running(env, out)
    stand_x, stand_y = args.stand
    command(cache, f"stand {stand_x} {stand_y}")
    lg.wait_for(log_path, "stood", 1, "the stand place", client)
    time.sleep(3.0)
    result["targets"] = ask(cache, log_path, client, "targets", "targets")
    time.sleep(1.0)
    result["kinds"] = {}
    for level, tag in ((100, "z100"), (50, "z050")):
        result[f"zoom_{tag}"] = go_to_level(env, cache, log_path, client, level)
        time.sleep(1.0)
        for kind in KINDS:
            if f"{kind} -" in result["targets"]:
                continue
            for colour in COLOURS:
                measure_kind(env, cache, log_path, client, out, tag, kind, colour, result, args.stock_shots, args.strict_stock)
            if kind in DIRECTION_KINDS:
                for colour in ("default", "option"):
                    colour_direction_check(result, tag, kind, colour)
        ask(cache, log_path, client, "unhighlight", "unhighlighted")
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def heat_maps(out, result, stock_shots):
    """The heat map of our picture with the tint against the stock's picture with the tint, for the door and the window at zoom 1 and 0.5."""
    if stock_shots is None:
        return
    for tag in ("z100", "z050"):
        for kind in KINDS:
            stock, ours = stock_shots / f"hs_{tag}_{kind}_default.png", out / f"{tag}_{kind}_default.png"
            if stock.exists() and ours.exists():
                done = subprocess.run([sys.executable, str(ROOT / "tools" / "imgdiff.py"), str(stock), str(ours), "--no-sidecar", "--id", f"object_highlight_{tag}_{kind}", "--out-root", str(out / "imgdiff")],
                                      capture_output=True, text=True)
                result.setdefault("heat_maps", {})[f"{tag}_{kind}"] = done.stdout.strip().splitlines()[-3:]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "object_highlight_window"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--stand", type=lambda text: tuple(int(v) for v in text.split(",")), default=(10771, 10269), help="the square of the door the character stands beside")
    parser.add_argument("--stock-shots", type=Path, default=None, help="the folder of the stock's shots of the probe HL_scene.lua (`.local/ui/hl_scene-*/shots`)")
    parser.add_argument("--strict-stock", action="store_true", help="count the ratio against the stock's as a check: only meaningful when the stock's scene is lit as ours (same hour and weather)")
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-object-highlight-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    env["PZR_SET"] = "\n".join([env.get("PZR_SET", ""), "option.zoomLevels2x=50;100;200"]).strip("\n")
    argv = [str(rc.build_client(args.profile)), "-nosound", f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "object_highlight_window")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    log_path = cache / "Lua" / LOG_FILE
    result = {"checks": {}}
    try:
        run_steps(env, cache, log_path, client, out, args, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / LOG_FILE) if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    heat_maps(out, result, args.stock_shots)
    status = 1 if "error" in result else 0
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({key: value for key, value in result.items() if key != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
