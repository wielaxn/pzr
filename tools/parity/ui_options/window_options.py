#!/usr/bin/env python3
"""The window half of the options: `pz-client` (the normal start) on a private hidden display, the options screens opened with real X input, and the display options changed.

    python3 tools/parity/ui_options/window_options.py [--out DIR] [--stock-shots DIR] [--profile release|dev]

Starts the client through the helpers of `tools/parity/client_window/run_client.py` (a private Xvfb, no Wayland variable, a scratch home and cache folder, `-nosound`); nothing appears on any
desktop and the owner's screen is never touched, whatever size or mode the options ask for. A driver script (`tests/oracle/ui/options_window_driver.lua`, named by `PZR_MENU_DRIVER`)
runs the Lua's own calls the harness asks for in a command file. The checks:

1. the seven tabs of the options screen are opened with `xdotool` clicks and a picture of the window is taken of each: it has the window's size, the tab bar's words are drawn and no
   two tabs give the same picture. Each is also set against the stock's picture of the tab (`options_tabN.png` of the newest stock visit `options-*` under `.local/ui`, 1280 by 720) with
   `tools/imgdiff.py`, heatmaps and RMSE for the record in `OUT/imgdiff/` and the log (no limit: behind the interface the window paints the engine's own background and the stock its room
   picture, D184; the headless comparison with the stock's own background painted in is the harness `ui_options`, `compare.py`);
2. `setResolutionAndFullScreen(1024, 768, false)`: the X window becomes 1024 by 768 and the picture is of that size;
3. a borderless window and a full screen: the private display has no window manager to take a frame off or to grant a full screen, so the run's report says how the window ended;
4. the vertical sync and the frame rate lock change the loop's pacing: the client's report names the present mode when it ends (the private display has no window manager, so a
   full screen is checked by the mode the window was asked for, which the report names too);
5. an options file that names another window (`width`, `height`) opens the window at that size when `--window` names none.

Exit status 0 when every check holds. Needs a built client (`cargo build --release -p pz-client`), Xvfb, xdotool and ImageMagick's `import`.
"""
import argparse
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "client_window"))
import run_client as rc  # noqa: E402

SCREEN = (1920, 1080)
START = (1280, 720)
SETTLE_SECONDS = 3.0
COMMAND_SETTLE_SECONDS = 2.5
OPTIONS_BUTTON = (160, 523)
TAB_CENTRES = (297, 461, 574, 671, 787, 903, 1015)
TAB_ROW = 115
# The two combo boxes at the top of the first tab, in window pixels at 1280 by 720.
DISPLAY_MODE_COMBO = (766, 169)
RESOLUTION_COMBO = (766, 194)
DRIVER = rc.ROOT / "tests" / "oracle" / "ui" / "options_window_driver.lua"
# The box of the options screen's title and tab bar, where the words of a drawn screen are bright.
TITLE_BOX = (190, 80, 1090, 125)
BRIGHT = 200
MIN_BRIGHT_PIXELS = 200


def shot(env, window, path):
    subprocess.run(["import", "-window", hex(int(window)), str(path)], env=env, check=True, timeout=30)


def geometry(env, window):
    out = rc.xdo(env, "getwindowgeometry", "--shell", window).stdout
    values = dict(line.split("=") for line in out.split())
    return int(values["WIDTH"]), int(values["HEIGHT"]), int(values["X"]), int(values["Y"])


def click(env, window, x, y):
    rc.xdo(env, "mousemove", "--window", window, x, y)
    time.sleep(0.15)
    rc.xdo(env, "mousedown", 1)
    time.sleep(0.15)
    rc.xdo(env, "mouseup", 1)
    time.sleep(0.4)


def newest_stock_shots():
    runs = sorted((rc.ROOT / ".local" / "ui").glob("options-*"))
    for run in reversed(runs):
        if (run / "shots" / "options_tab1.png").is_file():
            return run / "shots"
    return None


def end_and_report(client, log, out):
    """Ends the client the way a window is closed and reads the report it wrote."""
    client.terminate()
    try:
        client.wait(timeout=30)
    except subprocess.TimeoutExpired:
        client.kill()
    log.close()
    path = out / "report.json"
    report = json.loads(path.read_text()) if path.is_file() else {}
    path.unlink(missing_ok=True)
    return report


def command(cache, text):
    lua = cache / "Lua"
    (lua / "options_window_cmd.txt").write_text(text + "\n")
    time.sleep(COMMAND_SETTLE_SECONDS)


def driver_log(cache):
    path = cache / "Lua" / "options_window.log"
    return path.read_text().splitlines() if path.is_file() else []


def imgdiff(stock, ours, out, name):
    """The RMSE percent of our picture against the stock's, with the heatmap in `OUT/imgdiff/NAME/` (report only)."""
    folder = out / "imgdiff"
    folder.mkdir(parents=True, exist_ok=True)
    subprocess.run([sys.executable, str(rc.ROOT / "tools" / "imgdiff.py"), str(stock), str(ours), "--id", name, "--out-root", str(folder), "--no-sidecar"], capture_output=True, text=True)
    verdict = folder / name / "verdict.json"
    return json.loads(verdict.read_text()).get("metrics", {}).get("rmse_percent") if verdict.is_file() else None


def bright_pixels(path):
    from PIL import Image
    import numpy as np
    picture = np.asarray(Image.open(path).convert("L"))
    x0, y0, x1, y1 = TITLE_BOX
    return int((picture[y0:y1, x0:x1] > BRIGHT).sum())


def picture_hash(path):
    import hashlib
    return hashlib.sha256(path.read_bytes()).hexdigest()


def start(binary, env, scratch, extra, out, log_name):
    log = open(out / log_name, "w")
    argv = [str(binary), "-nosound", f"-cachedir={scratch / 'cache'}", "pzr", *extra]
    return subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT), log


def run(out, profile, stock_shots):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    problems = []
    scratch = Path(tempfile.mkdtemp(prefix="ui_options_window_"))
    display = rc.Display(scratch, SCREEN)
    try:
        env = rc.client_env(display, scratch)
        env["PZR_MENU_DRIVER"] = str(DRIVER)
        rc.require_silent_audio(env, "ui_options window")
        cache = scratch / "cache"
        (cache / "Lua").mkdir(parents=True)
        (cache / "options.ini").write_text("version=8\nsoundVolume=0\nmusicVolume=0\nambientVolume=0\nvehicleEngineVolume=0\njumpScareVolume=0\nvoiceEnable=false\n"
                                          "termsOfServiceVersion=1\nshowSurvivalGuide=false\nwidth=1280\nheight=720\nfullScreen=false\nlanguage=EN\n")
        client, log = start(binary, env, scratch, ["--window", f"{START[0]}x{START[1]}", "--frames", "20000", "--report", str(out / "report.json")], out, "client.log")
        window = rc.wait_for_window(env, client)
        time.sleep(SETTLE_SECONDS)
        click(env, window, *OPTIONS_BUTTON)
        time.sleep(1.5)
        hashes = []
        for number, centre in enumerate(TAB_CENTRES, start=1):
            click(env, window, centre, TAB_ROW)
            time.sleep(1.0)
            path = out / f"window_tab{number}.png"
            shot(env, window, path)
            hashes.append(picture_hash(path))
            if bright_pixels(path) < MIN_BRIGHT_PIXELS:
                problems.append(f"tab {number}: the title and the tab bar are not drawn")
            if stock_shots:
                rmse = imgdiff(stock_shots / f"options_tab{number}.png", path, out, f"options_tab{number}")
                print(f"tab {number}: RMSE {rmse} percent against the stock's picture (report only)")
        # the choice lists of the display controls on the first tab, opened with the pointer (the resolution list is the display's modes)
        click(env, window, TAB_CENTRES[0], TAB_ROW)
        for name, at in (("display_mode", DISPLAY_MODE_COMBO), ("resolution", RESOLUTION_COMBO)):
            click(env, window, *at)
            time.sleep(0.8)
            shot(env, window, out / f"window_{name}_list.png")
            click(env, window, *at)
        if len(set(hashes)) != len(hashes):
            problems.append("two tabs of the options screen gave the same picture")
        command(cache, "window 1024 768 false")
        size = geometry(env, window)[:2]
        print("after setResolutionAndFullScreen(1024, 768, false): the X window is", size)
        if size != (1024, 768):
            problems.append(f"the window is {size} after the screens asked for 1024 by 768")
        shot(env, window, out / "window_1024x768.png")
        command(cache, "window 1280 720 false")
        back = geometry(env, window)[:2]
        print("a window of 1280 by 720 again:", back)
        if back != START:
            problems.append(f"the window is {back} after the screens asked for {START}")
        command(cache, "borderless true")
        command(cache, "window 1280 720 false")
        command(cache, "vsync true")
        command(cache, "framerate 30")
        command(cache, "state")
        print("\n".join(driver_log(cache)[-2:]))
        report = end_and_report(client, log, out)
        print("the run's report after a borderless window, the sync on and the cap at 30:", {key: report.get(key) for key in ("window_mode", "window_framed", "present_mode", "window_size")})
        if report.get("window_framed") is not False:
            problems.append("the borderless option did not take the window's frame off")
        if report.get("present_mode") != "Fifo":
            problems.append(f"the vertical sync was turned on and the present mode is {report.get('present_mode')}")
        # an options file that names another window, then a full screen (the private display has no window manager to grant it: the run's report says what the window was asked to be)
        (cache / "options.ini").write_text((cache / "options.ini").read_text().replace("width=1280", "width=960").replace("height=720", "height=540").replace("borderless=true", "borderless=false"))
        (cache / "Lua" / "options_window.log").unlink(missing_ok=True)
        client, log = start(binary, env, scratch, ["--frames", "20000", "--report", str(out / "report.json")], out, "client_file_window.log")
        window = rc.wait_for_window(env, client)
        time.sleep(SETTLE_SECONDS)
        size = geometry(env, window)[:2]
        print("the window the options file asks for:", size)
        if size != (960, 540):
            problems.append(f"the options file asked for 960 by 540 and the window is {size}")
        command(cache, "window 1280 720 true")
        report = end_and_report(client, log, out)
        print("the run's report after a full screen:", {key: report.get(key) for key in ("window_mode", "window_framed", "present_mode", "window_size")})
        if report.get("window_mode") != "Fullscreen":
            problems.append(f"the window was asked for a full screen and the run ended {report.get('window_mode')}")
    finally:
        display.stop()
    for problem in problems:
        print("PROBLEM:", problem)
    return 1 if problems else 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=rc.ROOT / ".local" / "scratch" / "ui_options_window")
    parser.add_argument("--stock-shots", type=Path, default=None)
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    args = parser.parse_args(argv)
    code = run(args.out, args.profile, args.stock_shots or newest_stock_shots())
    print("pictures in", args.out)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
