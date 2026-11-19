#!/usr/bin/env python3
"""Window run of the live game: the container the loot window selects and the container button the pointer is on, in pictures (task OBJ-HIGHLIGHT-2, 2026-11-17).

    python3 tools/parity/client_window/loot_highlight_window.py --scene TX,TY,AX,AY[,BX,BY] [--zooms 100,50,25] [--window 2560x1440] [--out DIR] [--profile release|dev] [--build]

It starts `pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/loot_highlight_driver.lua (PZR_MENU_DRIVER), puts the character on the free square
AX,AY beside the container of the square TX,TY (the scene the stock probe tests/oracle/ui/probes/HL_pane.lua found: its `scene` row), opens the loot window, and takes with REAL pointer input the pictures
of that probe: `none` (floor selected), `sel` (container selected by a click on its button), `sel_no` (container-outline option off, selected again), `hover` (floor selected, the pointer on the container's
button), each twice (`a`, `b`), as `shots/hp_<round>_<case>_<a|b>.png` so that tools/parity/object_highlight_outline/measure.py reads them as it reads the stock's. Rounds: `A_z100` (character on the
square A), `B_z100` (on the square B when given), `A2_z100` and `B2_z100` (three quarters of the way from the container to A or B, the body over the outline's straight side), `A_z050`, `A_z025`... for `--zooms`.
The flags of the container are written after every case (`flags.jsonl`). It uses the binary already built (`--build` runs cargo first). Exit status 0: finished; 3: blocked.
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
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "loot_highlight_driver.lua"
COMMAND_FILE = "loot_highlight_cmd.txt"
LOG_FILE = "loot_highlight.log"
NOTE_WAIT_S = 25
SETTLE_S = 1.2
PARK = (1200, 600)
NEAR_FRACTION = 0.75
WHEEL_NOTCHES_OUT = 14
ZOOM_SETTLE_S = 1.6
HOUR = 12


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
        time.sleep(0.2)
    raise RuntimeError(f"timed out waiting for the note of `{word}`: {lg.read_log(log_path)[-6:]}")


def buttons(cache, log_path, client):
    """The container buttons of the loot window: [(type, x, y, selected, square of the object)]."""
    before = len(lines_with(log_path, "button "))
    note = ask(cache, log_path, client, "buttons", "buttons ")
    count = int(note.split()[1])
    deadline = time.time() + NOTE_WAIT_S
    while len(lines_with(log_path, "button ")) < before + count and time.time() < deadline:
        time.sleep(0.2)
    out = []
    for line in lines_with(log_path, "button ")[before:before + count]:
        _, _, kind, x, y, _, _, selected, square = line.split()
        out.append((kind, int(x), int(y), selected == "1", square))
    return out


class Run:
    def __init__(self, env, cache, log_path, client, out, container_square):
        self.env, self.cache, self.log_path, self.client, self.out = env, cache, log_path, client, out
        self.container_square = container_square
        self.flags = []

    def ask(self, word, prefix):
        return ask(self.cache, self.log_path, self.client, word, prefix)

    def point(self, p):
        rc.xdo(self.env, "mousemove", p[0], p[1])
        time.sleep(0.25)

    def park(self):
        self.point(PARK)
        time.sleep(0.4)

    def press(self, p):
        self.point(p)
        rc.xdo(self.env, "mousedown", 1)
        time.sleep(0.1)
        rc.xdo(self.env, "mouseup", 1)
        time.sleep(SETTLE_S)

    def choose(self, want_container):
        """Presses the container button (or the floor's) with a real click, up to three times, until the selection is the wanted one."""
        for _ in range(3):
            found = buttons(self.cache, self.log_path, self.client)
            wanted = [b for b in found if self.is_scene_container(b)] if want_container else [b for b in found if b[0] == "floor"]
            if wanted:
                self.press((wanted[0][1], wanted[0][2]))
            self.park()
            found = buttons(self.cache, self.log_path, self.client)
            selected = [b for b in found if b[3]]
            if selected and (self.is_scene_container(selected[0]) if want_container else selected[0][0] == "floor"):
                return True
        return False

    def is_scene_container(self, button):
        return button[4] == f"{self.container_square[0]},{self.container_square[1]}"

    def hover_container(self):
        found = [b for b in buttons(self.cache, self.log_path, self.client) if self.is_scene_container(b)]
        self.point((found[0][1], found[0][2]))
        time.sleep(0.8)

    def shot(self, tag, case):
        shots = self.out / "shots"
        shots.mkdir(exist_ok=True)
        time.sleep(0.6)
        flags = self.ask("flags", "flags ")
        self.flags.append({"round": tag, "case": case, "flags": flags})
        for copy in ("a", "b"):
            lg.screenshot(self.env, shots / f"hp_{tag}_{case}_{copy}.png")
            time.sleep(0.25)

    def round(self, tag):
        self.ask("outline_option 1", "outline_option")
        self.choose(False)
        self.shot(tag, "none")
        self.choose(True)
        self.shot(tag, "sel")
        self.ask("outline_option 0", "outline_option")
        self.choose(False)
        self.choose(True)
        self.shot(tag, "sel_no")
        self.ask("outline_option 1", "outline_option")
        self.choose(False)
        self.hover_container()
        self.shot(tag, "hover")
        self.park()
        self.choose(False)


def go_to_level(run, level):
    wanted = level / 100.0
    for _ in range(WHEEL_NOTCHES_OUT):
        zoom = float(run.ask("zoom_state", "zoom_state").split()[1])
        if abs(zoom - wanted) < 0.005:
            return zoom
        rc.xdo(run.env, "mousemove", *PARK)
        time.sleep(0.2)
        rc.xdo(run.env, "click", "4" if zoom > wanted else "5")
        time.sleep(ZOOM_SETTLE_S)
    raise RuntimeError(f"the zoom never reached level {level}")


def stand(run, x, y, wait=4.0):
    run.ask(f"stand_at {x} {y}", "stood")
    time.sleep(wait)
    run.ask("loot_open", "loot_open")
    time.sleep(1.5)


def near(scene, square):
    cx, cy = scene[0] + 0.5, scene[1] + 0.5
    return cx + NEAR_FRACTION * (square[0] + 0.5 - cx), cy + NEAR_FRACTION * (square[1] + 0.5 - cy)


def run_steps(env, cache, log_path, client, out, args, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    tx, ty, ax, ay, *rest = args.scene
    scene = (tx, ty)
    run = Run(env, cache, log_path, client, out, scene)
    run.ask(f"scene {tx} {ty} {ax} {ay}", "scene")           # the squares load; the container may be missing at the first look
    time.sleep(6.0)
    note = run.ask(f"scene {tx} {ty} {ax} {ay}", "scene")
    result["scene"] = note
    if "scene_missing" in note:
        raise RuntimeError("the container is not at the scene's square in this world")
    run.ask(f"time_of_day {HOUR}", "time_of_day")
    time.sleep(1.0)
    run.ask("loot_open", "loot_open")
    time.sleep(1.0)
    a = (ax, ay)
    b = (rest[0], rest[1]) if len(rest) >= 2 else None
    positions = [("A_z100", a[0] + 0.5, a[1] + 0.5)]
    if b:
        positions.append(("B_z100", b[0] + 0.5, b[1] + 0.5))
    positions.append(("A2_z100", *near(scene, a)))
    if b:
        positions.append(("B2_z100", *near(scene, b)))
    for tag, x, y in positions:
        stand(run, x, y)
        run.round(tag)
    zoom_at, zoom_tag = (b, "B") if b and args.zoom_from_b else (a, "A")
    stand(run, zoom_at[0] + 0.5, zoom_at[1] + 0.5)
    for level in args.zooms:
        if level == 100:
            continue
        result[f"zoom_{level}"] = go_to_level(run, level)
        time.sleep(1.0)
        run.round(f"{zoom_tag}_z{level:03d}")
    if args.hide:
        stand(run, a[0] + 0.5, a[1] + 0.5)
        run.ask("outline_option 1", "outline_option")
        run.choose(True)
        run.shot("hide_before", "sel")
        run.ask("loot_hide", "loot_hide")
        time.sleep(1.5)
        run.shot("hide_after", "hidden")
    (out / "flags.jsonl").write_text("\n".join(json.dumps(f) for f in run.flags) + "\n")
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "loot_highlight_window"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--build", action="store_true", help="run cargo build first (default: the binary already there)")
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--scene", required=True, type=lambda t: [int(v) for v in t.split(",")], help="TX,TY,AX,AY[,BX,BY]: the container's square, the free square beside it, one in front of it")
    parser.add_argument("--zooms", type=lambda t: [int(v) for v in t.split(",")], default=[100, 50, 25])
    parser.add_argument("--zoom-from-b", action="store_true", help="take the zoom rounds from the square B (the rounds at A can keep the container selected, as in the stock)")
    parser.add_argument("--hide", action="store_true", help="after the rounds: select the container, hide the loot window with setVisible(false) and take the flags and pictures (the stock leaves the highlight on)")
    parser.add_argument("--window", default="1280x720", type=lambda t: tuple(int(v) for v in t.lower().split("x")), help="WxH: the private display and the client's window (default 1280x720; the stock's pictures are 1280 by 720)")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool", "import"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-loot-highlight-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch, screen=args.window)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    levels = sorted(set(args.zooms + [100]))
    env["PZR_SET"] = "\n".join([env.get("PZR_SET", ""), "option.zoomLevels2x=" + ";".join(str(level) for level in levels)]).strip("\n")
    binary = rc.build_client(args.profile) if args.build else rc.target_dir() / ("release" if args.profile == "release" else "debug") / rc.CLIENT_BINARY
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--window", f"{args.window[0]}x{args.window[1]}", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "loot_highlight_window")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    log_path = cache / "Lua" / LOG_FILE
    result = {"binary": str(binary), "binary_mtime": time.ctime(Path(binary).stat().st_mtime)}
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
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps(result, indent=1))
    return 1 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main())
