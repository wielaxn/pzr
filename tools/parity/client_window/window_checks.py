#!/usr/bin/env python3
"""Window checks of our client that the implementers could not run (harness author, 2026-11-17): outlines over fog and the unseen black, the loot page's close and collapse buttons, the key
tooltip's doors, the shipped cursors and windows of the highlight callers, the Equip menus and the hands after a break, and a crowd of active zombies.

    python3 tools/parity/client_window/window_checks.py MODE [--out DIR] [--window WxH] [--scene TX,TY,AX,AY] [--counts 5,20,50] [--build]

MODE is one of
  fog     the stock's probe HL_outline_fog.lua in ours: an outline by hand on every container, door and window within 12 squares, pictures at zoom 1 and 0.5 with the fog off and on, with
          and without the outlines (`fg_<zoom>_<clear|fog>_<off|on>.png`, the stock's names); `result.json` has the solid outline colour in each picture over the plain picture and over black
  foglook the stock's probe FOG_shadow.lua in ours (task FOG-SHADOW-LOOK): the kitchen of the counter scene at fog 0, 0.5 and 1.0, zoom 1 and 0.5, three pictures each, `fs_<zoom>_<fog>_<a|b|c>.png`
  cabdot  the dot on the upper wall cabinets (task BUG-CABINET-DOT): the stock's scenes `r_cabdot_own_*` (tools/oracle/screen_scenes/make_cabdot_scenes.py) in ours: the kitchen with the three
          green upper cabinets on 10906,10031 to 10906,10033, the character on 10907.5,10032.5 (`--fog-stand X,Y` for another place, 10906.5,9998.5 is the second kitchen), hour 12, fog 0, the
          zoom levels 100 and 50 (`--zooms 100,50`), three pictures each, `cd_<level>_<a|b|c>.png`
  pane    the loot page's close and collapse buttons pressed with a real click while the container is selected: the flags of the container, the page's state and a picture after each press
  key     `Key.setHighlightDoors`: a key to the nearest door in the character's inventory, the pointer on its row (tooltip showing) and off it: the doors' flags and the pictures
  ui2     the cursors over a tree, a bush, grass and a fire, the scrap action started by hand, the world menu's disassemble entry hovered, the build window
  ui      the shipped cursors (chop tree, remove plant, extinguish), the scrap action and the build window of the highlight callers, called as the shipped Lua calls them; the flags and
          the Lua errors of the log
  equip   the inventory and loot panes with a weapon equipped, the Equip menus of a broken weapon alone and of a bag (in the inventory, in a hand, worn), the hands after a bat's break
          and with the aim key held on a broken weapon
  order   one inert zombie placed 0.8 square south of the standing player (nearer the camera: it must draw over the player) and one 0.8 north (the player draws over it), at zoom 1 and 0.5, `order_*` pictures and a sheet of them;
  unseen  the character stands in the kitchen of the counter scene; 20 inert zombies on a ring of 3 to 7 squares round it (most on squares it cannot see) and then one in the kitchen in view: the pictures `unseen_*`, to look at (a zombie on an unseen square is not drawn, one on a seen square is);
  crowd   `place ... active` zombies, 5 then 20 then 50 (`--counts`), chasing and attacking at once in the open: pictures, the frame time of each count from the client's own frame trace,
          the bodies' distances from the cell's zombie list
  population  the zombies of the sandbox option's own population (the default count, 4; no `Zombies=6`), seen in the window (task DROP-D350): the start listing (count, nearest, stacking), the
          character put 8 squares from the nearest zombie, a picture every second of it wandering, noticing, chasing and attacking (`pop_NN_*`), then a bat swing at it with the aim input
          held (`pop_swing_*`) until it dies, the frame times of the population on (`--debug` starts the game with `-debug`, the second run of the task)
It starts `pz-client -nosound` (with `-debug` for `crowd` and `ui`) on a private Xvfb under the client lock, with the driver tests/oracle/ui/window_checks_driver.lua, a scratch cache folder and
real X input. Exit status 0: finished; 1: an error; 3: blocked. Pictures, `result.json` and the driver's log are written to OUT (`.local/ui/ours_today/MODE`).
"""
import argparse
import json
import math
import shutil
import signal
import statistics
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "window_checks_driver.lua"
COMMAND_FILE = "window_checks_cmd.txt"
LOG_FILE = "window_checks.log"
NOTE_WAIT_S = 25
SETTLE_S = 1.2
PARK = (1200, 600)
ZOOM_SETTLE_S = 1.6
WHEEL_NOTCHES_OUT = 14
HOUR = 12
COUNTER_SCENE = (10715, 9988, 10714, 9988)
OUTLINE_ORANGE = (255, 152, 33)
OUTLINE_RADIUS = 12
CLOSE_COLOUR = 4            # a channel within this of the outline's solid colour is the solid colour
BLACK_BELOW = 8
CHARACTER_WINDOW_CLOSE = (308, 108)
SPEEDS = ("shambler", "fast", "sprinter")


class Session:
    """One client on a private display with the driver and the helpers every mode uses."""

    def __init__(self, args, out, debug, zombie_file=None, extra_argv=(), population=False):
        self.args, self.out, self.shots = args, out, out / "shots"
        self.shots.mkdir(exist_ok=True)
        self.scratch = Path(tempfile.mkdtemp(prefix="pzr-window-checks-"))
        self.cache = self.scratch / "cache"
        (self.cache / "Lua").mkdir(parents=True)
        self.display = rc.Display(self.scratch, screen=args.window)
        self.env = rc.client_env(self.display, self.scratch, population)
        self.env["PZR_MENU_DRIVER"] = str(DRIVER)
        if zombie_file:
            self.env["PZR_GAME_ZOMBIE_FILE"] = str(zombie_file)
        levels = ";".join(str(level) for level in sorted(set(args.zooms + [100])))
        self.env["PZR_SET"] = "\n".join([self.env.get("PZR_SET", ""), "option.zoomLevels2x=" + levels]).strip("\n")
        binary = rc.build_client("release") if args.build else rc.target_dir() / "release" / rc.CLIENT_BINARY
        self.binary = binary
        argv = [str(binary), "-nosound"] + (["-debug"] if debug else []) + [f"-cachedir={self.cache}", "pzr", "--window", f"{args.window[0]}x{args.window[1]}",
                                                                              "--report", str(out / "report.json"), *extra_argv]
        rc.require_silent_audio(self.env, "window_checks")
        self.client = subprocess.Popen(argv, cwd=ROOT, env=self.env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
        self.log_path = self.cache / "Lua" / LOG_FILE
        self.started = time.time()

    def stop(self):
        self.display.stop()
        if self.log_path.exists():
            shutil.copy(self.log_path, self.out / LOG_FILE)
        shutil.rmtree(self.scratch, ignore_errors=True)

    # the driver's commands
    def lines(self):
        return lg.read_log(self.log_path)

    def ask_lines(self, word, prefix, more_wait=0.7):
        """Writes a command; waits for the first new note that starts with `prefix`; returns every note written since the command."""
        mark = len(self.lines())
        (self.cache / "Lua" / COMMAND_FILE).write_text(word + "\n")
        deadline = time.time() + NOTE_WAIT_S
        while time.time() < deadline:
            if self.client.poll() is not None:
                raise RuntimeError(f"the client exited with {self.client.returncode} while waiting for `{word}`")
            new = self.lines()[mark:]
            if any(line.startswith(prefix) for line in new):
                time.sleep(more_wait)
                return self.lines()[mark:]
            time.sleep(0.2)
        raise RuntimeError(f"timed out waiting for the note of `{word}`: {self.lines()[-6:]}")

    def ask(self, word, prefix):
        return [line for line in self.ask_lines(word, prefix, 0.0) if line.startswith(prefix)][-1]

    def exec(self, code):
        line = self.ask(f"exec {code}", "exec")
        return line

    # the boot
    def boot(self):
        rc.wait_for_window(self.env, self.client)
        lg.wait_for(self.log_path, "menu", 1, "the menu", self.client)
        time.sleep(1.0)
        (self.cache / "Lua" / COMMAND_FILE).write_text("play\n")
        lg.wait_for(self.log_path, "loading", 1, "the loading screen", self.client)
        lg.wait_for(self.log_path, "build_done", 1, "the end of the build", self.client)
        start = lg.click_to_end_the_loading_screen(self.env, self.client, self.log_path, 1)
        time.sleep(1.5)
        return start

    def scene(self):
        tx, ty, ax, ay = self.args.scene
        self.ask(f"scene {tx} {ty} {ax} {ay}", "scene")
        time.sleep(6.0)
        note = self.ask(f"scene {tx} {ty} {ax} {ay}", "scene")
        if "scene_missing" in note:
            raise RuntimeError("the container is not at the scene's square in this world")
        self.ask(f"time_of_day {HOUR}", "time_of_day")
        time.sleep(1.0)
        return note

    # real input
    def move(self, point, wait=0.25):
        rc.xdo(self.env, "mousemove", int(point[0]), int(point[1]))
        time.sleep(wait)

    def click(self, point, button=1, settle=SETTLE_S):
        self.move(point)
        rc.xdo(self.env, "mousedown", button)
        time.sleep(0.1)
        rc.xdo(self.env, "mouseup", button)
        time.sleep(settle)

    def park(self):
        self.move(PARK, 0.5)

    def shot(self, name):
        path = self.shots / f"{name}.png"
        lg.screenshot(self.env, path)
        return path

    def go_to_level(self, level):
        wanted = level / 100.0
        for _ in range(WHEEL_NOTCHES_OUT):
            zoom = float(self.ask("zoom_state", "zoom_state").split()[1])
            if abs(zoom - wanted) < 0.005:
                return zoom
            self.move(PARK, 0.2)
            rc.xdo(self.env, "click", "4" if zoom > wanted else "5")
            time.sleep(ZOOM_SETTLE_S)
        raise RuntimeError(f"the zoom never reached level {level}")

    def buttons(self):
        lines = self.ask_lines("buttons", "buttons ")
        return [(p[2], int(p[3]), int(p[4]), p[7] == "1", p[8]) for p in (line.split() for line in lines if line.startswith("button "))]

    def choose_container(self, want_container=True):
        tx, ty = self.args.scene[:2]
        for _ in range(3):
            found = self.buttons()
            wanted = [b for b in found if (b[4] == f"{tx},{ty}")] if want_container else [b for b in found if b[0] == "floor"]
            if wanted:
                self.click((wanted[0][1], wanted[0][2]))
            self.park()
            selected = [b for b in self.buttons() if b[3]]
            if selected and ((selected[0][4] == f"{tx},{ty}") if want_container else selected[0][0] == "floor"):
                return True
        return False


def load(path):
    import numpy as np
    from PIL import Image
    return np.asarray(Image.open(path).convert("RGB")).astype(int)


# ---------------------------------------------------------------- fog
def solid_outline_pixels(off, on):
    """The pixels that the outlines changed, how many of them are the solid outline colour, and how many of those lie over black (the unseen) in the picture without outlines."""
    import numpy as np
    changed = np.abs(on - off).max(axis=2) > 3
    solid = (np.abs(on - np.array(OUTLINE_ORANGE)).max(axis=2) <= CLOSE_COLOUR) & changed
    black = off.max(axis=2) < BLACK_BELOW
    return {"changed": int(changed.sum()), "solid": int(solid.sum()), "solid_over_black": int((solid & black).sum()), "changed_over_black": int((changed & black).sum()),
            "black_pixels": int(black.sum())}


def fog_mode(session, result):
    session.scene()
    result["fog"] = {}
    for level, tag in ((100, "100"), (50, "050")):
        session.go_to_level(level)
        time.sleep(1.0)
        for fog in (0, 1):
            result["fog"].setdefault("notes", []).append(session.ask(f"fog {fog}", "fog"))
            time.sleep(9.0 if fog else 4.0)
            session.ask("outlines 12 0", "outlines")
            time.sleep(0.8)
            state = "fog" if fog else "clear"
            off = session.shot(f"fg_{tag}_{state}_off")
            count = session.ask("outlines 12 1", "outlines")
            time.sleep(0.8)
            on = session.shot(f"fg_{tag}_{state}_on")
            entry = solid_outline_pixels(load(off), load(on))
            entry["outlines_set"] = count
            entry["fog_changes_the_plain_picture"] = None
            result["fog"][f"{tag}_{state}"] = entry
            session.ask("outlines 12 0", "outlines")
        session.ask("fog 0", "fog")
        time.sleep(2.0)
    stock = sorted((ROOT / ".local" / "ui").glob("hl_fog-*"))
    if stock:
        result["stock_dir"] = str(stock[-1])
        result["stock"] = {}
        for tag in ("100", "050"):
            for state in ("clear", "fog"):
                off, on = stock[-1] / "shots" / f"fg_{tag}_{state}_off.png", stock[-1] / "shots" / f"fg_{tag}_{state}_on.png"
                if off.exists() and on.exists():
                    result["stock"][f"{tag}_{state}"] = solid_outline_pixels(load(off), load(on))


FOG_LOOK_VALUES = (0.0, 0.5, 1.0)
FOG_LOOK_SETTLE_S = 9.0


def foglook_mode(session, result):
    """The stock's FOG_shadow.lua: the character on the counter scene's square A, hour 12, fog 0, 0.5, 1.0 at zoom 1 and 0.5, three pictures each, 20 frames (about 0.4 s) apart."""
    if session.args.fog_stand:
        x, y = session.args.fog_stand
        session.ask(f"stand_at {x} {y}", "stood")
        time.sleep(6.0)
        session.ask(f"stand_at {x} {y}", "stood")
        session.ask(f"time_of_day {HOUR}", "time_of_day")
        result["foglook"] = {"notes": [session.exec("getSpecificPlayer(0):setDir(IsoDirections.SE)")]}
        time.sleep(6.0)
    else:
        session.scene()
        result["foglook"] = {"notes": []}
    for level in (100, 50):
        result["foglook"][f"zoom_{level}"] = session.go_to_level(level)
        time.sleep(1.0)
        for value in FOG_LOOK_VALUES:
            result["foglook"]["notes"].append(session.ask(f"fog {value}", "fog"))
            time.sleep(FOG_LOOK_SETTLE_S)
            for rep in ("a", "b", "c"):
                session.shot(f"fs_{level:03d}_{int(value * 100 + 0.5):03d}_{rep}")
                time.sleep(0.4)
    session.ask("fog 0", "fog")


CAB_DOT_STAND = (10907.5, 10032.5)
CAB_DOT_LEVELS = (100, 50)


def cabdot_mode(session, result):
    """The stock's `r_cabdot_own_*` scenes: the character in the kitchen of the three green upper cabinets, hour 12, fog 0, zoom levels 100 and 50, three pictures each, about 0.4 s apart."""
    x, y = session.args.fog_stand or CAB_DOT_STAND
    session.ask(f"stand_at {x} {y}", "stood")
    time.sleep(6.0)
    session.ask(f"stand_at {x} {y}", "stood")
    session.ask(f"time_of_day {HOUR}", "time_of_day")
    session.ask("fog 0", "fog")
    time.sleep(6.0)
    result["cabdot"] = {}
    for level in CAB_DOT_LEVELS:
        result["cabdot"][f"zoom_{level}"] = session.go_to_level(level)
        time.sleep(FOG_LOOK_SETTLE_S)
        for rep in ("a", "b", "c"):
            session.shot(f"cd_{level:03d}_{rep}")
            time.sleep(0.4)


# ---------------------------------------------------------------- pane
def pane_buttons(session):
    out = {}
    for line in session.ask_lines("page_buttons", "page "):
        parts = line.split()
        if parts[0] == "pbtn" and parts[2] != "none":
            out[parts[1]] = (int(parts[2]), int(parts[3]), parts[-1] == "true")
        elif parts[0] == "page":
            out["page"] = line
    return out


def pane_mode(session, result):
    session.scene()
    session.ask("outline_option 1", "outline_option")
    session.ask("loot_open", "loot_open")
    time.sleep(1.0)
    result["pane"] = {}
    for name in ("closeButton", "collapseButton"):
        session.ask("loot_open", "loot_open")
        time.sleep(1.0)
        session.choose_container(False)
        session.choose_container(True)
        entry = result["pane"][name] = {"before": session.ask("flags", "flags "), "buttons": pane_buttons(session)}
        session.shot(f"pane_{name}_before")
        button = entry["buttons"].get(name)
        if not button:
            entry["error"] = "the page has no such button"
            continue
        session.click((button[0], button[1]))
        session.park()
        time.sleep(1.0)
        entry["after_press"] = session.ask("flags", "flags ")
        entry["page_after_press"] = pane_buttons(session).get("page")
        session.shot(f"pane_{name}_after")
        time.sleep(2.0)
        entry["flags_2s"] = session.ask("flags", "flags ")
        session.shot(f"pane_{name}_after_2s")
        if name == "collapseButton":
            time.sleep(6.0)
            entry["page_after_8s"] = pane_buttons(session).get("page")
            entry["flags_8s"] = session.ask("flags", "flags ")
            session.shot(f"pane_{name}_after_8s")
        again = pane_buttons(session).get(name)
        if again and name == "collapseButton":
            session.click((again[0], again[1]))
            session.park()
            time.sleep(1.0)
            entry["flags_after_second_press"] = session.ask("flags", "flags ")
            entry["page_after_second_press"] = pane_buttons(session).get("page")
            session.shot(f"pane_{name}_after_second")


# ---------------------------------------------------------------- key
def changed_near(first, second, centre, half=90):
    import numpy as np
    a, b = load(first), load(second)
    x0, y0 = max(centre[0] - half, 0), max(centre[1] - half, 0)
    return int((np.abs(a[y0:centre[1] + half, x0:centre[0] + half] - b[y0:centre[1] + half, x0:centre[0] + half]).max(axis=2) > 3).sum())


def row_point(session, wanted):
    lines = session.ask_lines("rows", "pane ")
    x = None
    for line in lines:
        if line.startswith("pane "):
            x = int(float(line.split()[1])) + 60
    rows = [line.split(" ", 4) for line in lines if line.startswith("row ")]
    for row in rows:
        if wanted.lower() in row[4].lower():
            return (x, int(row[2])), [r[4] for r in rows]
    return None, [r[4] for r in rows]


def parse_doors(lines):
    doors = []
    for line in lines:
        parts = line.split()
        if parts[0] == "door_flag":
            doors.append({"x": int(parts[1]), "y": int(parts[2]), "key_id": parts[3], "highlighted": parts[4] == "true", "colour": " ".join(parts[5:-2]),
                          "pixel": (int(parts[-2]), int(parts[-1]))})
    return doors


def changed_box(first, second, box):
    import numpy as np
    a, b = load(first), load(second)
    x0, y0, x1, y1 = box
    region = np.abs(a[y0:y1, x0:x1] - b[y0:y1, x0:x1]).max(axis=2) > 3
    return int(region.sum())


def key_mode(session, result):
    stand = session.args.stand
    session.ask(f"stand_at {stand[0] + 0.5} {stand[1] + 0.5}", "stood")
    time.sleep(6.0)
    session.ask(f"time_of_day {HOUR}", "time_of_day")
    session.ask("inventory_open", "inventory_open")
    time.sleep(1.5)
    doors = parse_doors(session.ask_lines("door_flags 12", "door_flags"))
    result["doors"] = [{k: v for k, v in d.items() if k != "colour"} for d in doors]
    candidates = [d for d in doors if 150 < d["pixel"][0] < 1150 and 300 < d["pixel"][1] < 640][:6]
    result["tested"] = []
    for index, door in enumerate(candidates):
        key_id = 5000 + index
        note = session.ask(f"door_key_for {door['x']} {door['y']} {key_id}", "door_")
        item = note.split("id=")[1]
        session.ask("inventory_open", "inventory_open")
        time.sleep(1.0)
        session.park()
        time.sleep(1.2)
        base = session.shot(f"key_{index}_before")
        point, names = row_point(session, "key")
        if not point:
            result["tested"].append({"door": [door["x"], door["y"]], "error": f"no key row: {names}"})
            continue
        session.move(point, 1.5)
        time.sleep(1.5)
        hover = session.shot(f"key_{index}_hover")
        during = parse_doors(session.ask_lines("door_flags 12", "door_flags"))
        session.park()
        time.sleep(1.5)
        after = session.shot(f"key_{index}_after")
        later = parse_doors(session.ask_lines("door_flags 12", "door_flags"))
        pixel = door["pixel"]
        box = (max(pixel[0] - 70, 0), max(pixel[1] - 130, 260), min(pixel[0] + 70, session.args.window[0]), min(pixel[1] + 40, session.args.window[1]))
        mine = lambda rows: next(r for r in rows if (r["x"], r["y"]) == (door["x"], door["y"]))
        result["tested"].append({
            "door": [door["x"], door["y"]], "pixel": list(pixel), "box": list(box), "key_id": key_id,
            "flag_during": mine(during)["highlighted"], "colour_during": mine(during)["colour"], "flag_after": mine(later)["highlighted"],
            "other_doors_highlighted_during": sorted((d["x"], d["y"]) for d in during if d["highlighted"] and (d["x"], d["y"]) != (door["x"], door["y"])),
            "pixels_changed_hover_box": changed_box(base, hover, box), "pixels_changed_after_box": changed_box(base, after, box)})
        session.exec(f"getSpecificPlayer(0):getInventory():Remove(ITEMS[{item}]) return 'removed'")


# ---------------------------------------------------------------- ui
UI_ATTEMPTS = [
    ("cursor_chop", "local p = getSpecificPlayer(0) local c = ISChopTreeCursor:new('', '', p) getCell():setDrag(c, 0) return tostring(c)"),
    ("cursor_chop_clear", "getCell():setDrag(nil, 0) return 'cleared'"),
    ("cursor_plant", "local p = getSpecificPlayer(0) local c = ISRemovePlantCursor:new(p, 'bush') getCell():setDrag(c, 0) return tostring(c)"),
    ("cursor_plant_clear", "getCell():setDrag(nil, 0) return 'cleared'"),
    ("cursor_plant_grass", "local p = getSpecificPlayer(0) local c = ISRemovePlantCursor:new(p, 'grass') getCell():setDrag(c, 0) return tostring(c)"),
    ("cursor_plant_grass_clear", "getCell():setDrag(nil, 0) return 'cleared'"),
    ("cursor_extinguish", "local p = getSpecificPlayer(0) local e = p:getInventory():AddItem('Base.Extinguisher') local c = ISExtinguishCursor:new(p, e) getCell():setDrag(c, 0) return tostring(c)"),
    ("cursor_extinguish_clear", "getCell():setDrag(nil, 0) return 'cleared'"),
    ("build_window", "ISEntityUI.OpenBuildWindow(getSpecificPlayer(0)) return 'opened ' .. tostring(ISBuildWindow and ISBuildWindow.instance)"),
]


def tree_cursor_run(session, result):
    note = session.ask("tree", "tree")
    result["tree"] = note
    if note.startswith("tree_missing"):
        return
    parts = note.split()
    tx, ty, sx, sy = int(parts[1]), int(parts[2]), int(parts[3]), int(parts[4])
    session.ask(f"stand_at {tx - 3.5} {ty + 0.5}", "stood")
    time.sleep(4.0)
    result["cursor_chop_set"] = session.exec("local p = getSpecificPlayer(0) getCell():setDrag(ISChopTreeCursor:new('', '', p), 0) return 'set'")
    screen = session.ask(f"screen {tx + 0.5} {ty + 0.5} 0", "screen").split()
    point = (int(screen[1]), int(screen[2]) - 60)
    session.move((PARK[0], PARK[1]), 0.5)
    session.shot("cursor_chop_away")
    session.move(point, 1.0)
    time.sleep(0.8)
    session.shot("cursor_chop_over_tree")
    result["tree_flags_over"] = session.exec(
        f"local sq = getCell():getGridSquare({tx}, {ty}, 0) local o = sq:getObjects() local out = '' for i = 0, o:size() - 1 do local t = o:get(i) if instanceof(t, 'IsoTree') then out = out .. tostring(t:isHighlighted(0)) .. ' ' .. tostring(t:getHighlightColor(0)) end end return out")
    session.move(PARK, 0.8)
    time.sleep(0.5)
    result["tree_flags_away"] = session.exec(
        f"local sq = getCell():getGridSquare({tx}, {ty}, 0) local o = sq:getObjects() local out = '' for i = 0, o:size() - 1 do local t = o:get(i) if instanceof(t, 'IsoTree') then out = out .. tostring(t:isHighlighted(0)) end end return out")
    session.exec("getCell():setDrag(nil, 0) return 'cleared'")


def ui_mode(session, result):
    session.scene()
    result["attempts"] = {}
    for label, code in UI_ATTEMPTS:
        result["attempts"][label] = session.exec(code)
        time.sleep(1.0)
        session.shot(f"ui_{label}")
    tree_cursor_run(session, result)
    session.ask(f"scene {session.args.scene[0]} {session.args.scene[1]} {session.args.scene[2]} {session.args.scene[3]}", "scene")
    time.sleep(3.0)
    result["scrap"] = {}
    result["scrap"]["tools"] = session.exec(
        "local inv = getSpecificPlayer(0):getInventory() inv:AddItem('Base.Hammer') inv:AddItem('Base.Screwdriver') inv:AddItem('Base.Saw') inv:AddItem('Base.Crowbar') return 'tools'")
    result["scrap"]["action"] = session.exec(
        "local p = getSpecificPlayer(0) local sq = getCell():getGridSquare(" + f"{session.args.scene[0]}, {session.args.scene[1]}" + ", 0) local o = sq:getObjects() local obj = nil "
        "for i = 0, o:size() - 1 do if o:get(i):getContainerCount() > 0 then obj = o:get(i) end end "
        "if not obj then return 'no object' end "
        "local a = ISMoveablesAction:new(p, sq, 'scrap', nil, obj, nil, nil, nil) ISTimedActionQueue.add(a) return 'queued ' .. tostring(a)")
    time.sleep(1.5)
    result["scrap"]["flags_during"] = session.exec(
        "local sq = getCell():getGridSquare(" + f"{session.args.scene[0]}, {session.args.scene[1]}" + ", 0) local o = sq:getObjects() local out = '' "
        "for i = 0, o:size() - 1 do local t = o:get(i) if t:getContainerCount() > 0 then out = out .. tostring(t:isHighlighted(0)) .. ' ' .. tostring(t:getHighlightColor(0)) end end return out")
    session.shot("ui_scrap_during")
    time.sleep(4.0)
    result["scrap"]["queue"] = session.exec("return tostring(ISTimedActionQueue.isPlayerDoingAction(getSpecificPlayer(0)))")


FIND_OBJECT = ("local p = getSpecificPlayer(0) local px, py = math.floor(p:getX()), math.floor(p:getY()) "
               "for r = 0, 45 do for dx = -r, r do for dy = -r, r do if math.max(math.abs(dx), math.abs(dy)) == r then "
               "local sq = getCell():getGridSquare(px + dx, py + dy, 0) if sq then local o = sq:getObjects() "
               "for i = 0, o:size() - 1 do local t = o:get(i) local n = tostring(t:getSpriteName()) "
               "if n:find('@PATTERN@', 1, true) then return string.format('%d %d %s %s', px + dx, py + dy, tostring(t:getObjectName()), n) end end end end end end end return 'none'")
SQUARE_FLAGS = ("local sq = getCell():getGridSquare(@X@, @Y@, 0) local out = {} local o = sq:getObjects() "
                "for i = 0, o:size() - 1 do local t = o:get(i) out[#out + 1] = string.format('%s:%s:%s:%s', tostring(t:getSpriteName()), tostring(t:isHighlighted(0)), "
                "tostring(t:getHighlightColor(0)), tostring(t:isOutlineHighlight(0))) end return table.concat(out, ' ')")


def flags_of_square(session, x, y):
    return session.exec(SQUARE_FLAGS.replace("@X@", str(x)).replace("@Y@", str(y)))


def cursor_over(session, result, label, pattern, make_cursor, prepare=None, lift=40):
    """A shipped cursor set as the game's drag, the pointer on the object whose sprite has `pattern` in its name: the flags of the square's objects away, over and away again, and a picture over."""
    entry = result["cursors"][label] = {}
    found = session.exec(FIND_OBJECT.replace("@PATTERN@", pattern))
    entry["found"] = found
    parts = found.split()
    if parts[1] == "none":
        return
    x, y = int(parts[1]), int(parts[2])
    entry["square"] = [x, y]
    session.ask(f"stand_at {x - 2.5} {y + 0.5}", "stood")
    time.sleep(5.0)
    if prepare:
        entry["prepare"] = session.exec(prepare.replace("@X@", str(x)).replace("@Y@", str(y)))
    pixel = session.ask(f"pixel {x + 0.5} {y + 0.5} 0", "pixel").split()
    point = (int(pixel[1]), int(pixel[2]) - lift)
    entry["pixel"] = list(point)
    entry["set"] = session.exec(make_cursor)
    session.move(PARK, 0.8)
    time.sleep(0.6)
    entry["flags_away_before"] = flags_of_square(session, x, y)
    session.shot(f"cursor_{label}_away")
    session.move(point, 1.2)
    time.sleep(0.8)
    entry["flags_over"] = flags_of_square(session, x, y)
    session.shot(f"cursor_{label}_over")
    session.move(PARK, 0.8)
    time.sleep(0.8)
    entry["flags_away_after"] = flags_of_square(session, x, y)
    session.exec("getCell():setDrag(nil, 0) return 'cleared'")


def ui2_mode(session, result):
    session.scene()
    session.ask("loot_hide", "loot_hide")
    result["cursors"] = {}
    result["sprites_near"] = session.exec(
        "local p = getSpecificPlayer(0) local px, py = math.floor(p:getX()), math.floor(p:getY()) local seen, out = {}, {} "
        "for dx = -25, 25 do for dy = -25, 25 do local sq = getCell():getGridSquare(px + dx, py + dy, 0) if sq then local o = sq:getObjects() "
        "for i = 1, o:size() - 1 do local t = o:get(i) local n = tostring(t:getSpriteName()):gsub('_%d+$', '') .. ' ' .. tostring(t:getObjectName()) "
        "if not seen[n] then seen[n] = true out[#out + 1] = n end end end end end return table.concat(out, ' | ')")
    session.exec("local inv = getSpecificPlayer(0):getInventory() local axe = inv:AddItem('Base.Axe') getSpecificPlayer(0):setPrimaryHandItem(axe) getSpecificPlayer(0):setSecondaryHandItem(axe) return 'axe'")
    cursor_over(session, result, "chop_tree", "JUMBO", "local p = getSpecificPlayer(0) getCell():setDrag(ISChopTreeCursor:new('', '', p), 0) return 'set'")
    cursor_over(session, result, "remove_bush", "f_bushes", "local p = getSpecificPlayer(0) getCell():setDrag(ISRemovePlantCursor:new(p, 'bush'), 0) return 'set'")
    cursor_over(session, result, "remove_grass", "grass", "local p = getSpecificPlayer(0) getCell():setDrag(ISRemovePlantCursor:new(p, 'grass'), 0) return 'set'")
    cursor_over(session, result, "extinguish", "blends_natural",
                "local p = getSpecificPlayer(0) local e = p:getInventory():AddItem('Base.Extinguisher') getCell():setDrag(ISExtinguishCursor:new(p, e), 0) return 'set'",
                prepare="local sq = getCell():getGridSquare(@X@, @Y@, 0) IsoFireManager.StartFire(getCell(), sq, true, 100) return 'fire started'")
    # the scrap action and the disassemble entries on a table
    session.exec("local inv = getSpecificPlayer(0):getInventory() inv:AddItem('Base.Hammer') inv:AddItem('Base.Screwdriver') inv:AddItem('Base.Saw') inv:AddItem('Base.Crowbar') inv:AddItem('Base.Wrench') return 'tools'")
    found = session.exec(FIND_OBJECT.replace("@PATTERN@", "furniture_tables")).split()
    result["furniture"] = " ".join(found)
    if found[1] != "none":
        fx, fy = int(found[1]), int(found[2])
        session.ask(f"stand_at {fx - 1.5} {fy + 0.5}", "stood")
        time.sleep(5.0)
        base = (f"local p = getSpecificPlayer(0) local sq = getCell():getGridSquare({fx}, {fy}, 0) local o = sq:getObjects() local obj = nil "
                "for i = 0, o:size() - 1 do if tostring(o:get(i):getSpriteName()):find('furniture_tables', 1, true) then obj = o:get(i) end end ")
        result["scrap"] = {
            "start": session.exec(base + "ISSCRAP = ISMoveablesAction:new(p, sq, 'scrap', obj:getSpriteName(), obj, nil, nil, nil) ISSCRAP:start() return 'started'"),
            "flags_during": session.exec(base + "return string.format('%s %s outline=%s', tostring(obj:isHighlighted(0)), tostring(obj:getHighlightColor(0)), tostring(obj:isOutlineHighlight(0)))"),
        }
        session.shot("scrap_during")
        result["scrap"]["stop"] = session.exec("ISSCRAP:stop() return 'stopped'")
        result["scrap"]["flags_after_stop"] = session.exec(base + "return string.format('%s %s', tostring(obj:isHighlighted(0)), tostring(obj:getHighlightColor(0)))")
        pixel = session.ask(f"pixel {fx + 0.5} {fy + 0.5} 0", "pixel").split()
        result["world_menu"] = {"tries": []}
        for lift in (30, 10, 50, 0):
            point = (int(pixel[1]), int(pixel[2]) - lift)
            session.park()
            session.click(point, 3, 1.0)
            lines = session.ask_lines("menu_state", "menu")
            tries = {"point": list(point), "menu": [line for line in lines if line.startswith("menu ")], "options": [line for line in lines if line.startswith("menu_opt")]}
            result["world_menu"]["tries"].append(tries)
            session.shot(f"world_menu_on_table_{lift}")
            entry = next((line for line in tries["options"] if "isassemble" in line), None)
            if entry:
                parts = entry.split()
                session.move((int(parts[-2]), int(parts[-1])), 1.2)
                session.shot("world_menu_disassemble_hover")
                result["world_menu"]["submenu_open"] = [line for line in session.ask_lines("menu_state", "menu") if line.startswith("menu ")]
                result["world_menu"]["flags_on_entry"] = session.exec(base + "return string.format('%s %s outline=%s attached=%s', tostring(obj:isHighlighted(0)), tostring(obj:getHighlightColor(0)), tostring(obj:isOutlineHighlight(0)), tostring(obj:isOutlineHlAttached(0)))")
                session.click(PARK, 1, 1.0)
                result["world_menu"]["flags_after_close"] = session.exec(base + "return string.format('%s outline=%s', tostring(obj:isHighlighted(0)), tostring(obj:isOutlineHighlight(0)))")
                break
            session.click(PARK, 1, 1.0)
        tx, ty = fx, fy
        base_obj = base
    else:
        base_obj = "local p = getSpecificPlayer(0) local obj = nil "
    result["build_window"] = {
        "no_entity": session.exec("ISEntityUI.OpenBuildWindow(getSpecificPlayer(0)) return 'opened'"),
        "with_object": session.exec(base_obj + "ISEntityUI.OpenBuildWindow(p, obj) return 'opened'"),
    }
    session.shot("build_window")


def ui3_mode(session, result):
    """Diagnostics for what ui2 could not reach: is the shipped cursor's render called by the engine at all, and what the moveable properties of a table say."""
    session.scene()
    session.ask("loot_hide", "loot_hide")
    found = session.exec(FIND_OBJECT.replace("@PATTERN@", "JUMBO")).split()
    x, y = int(found[1]), int(found[2])
    session.ask(f"stand_at {x - 2.5} {y + 0.5}", "stood")
    time.sleep(5.0)
    result["drag"] = {
        "setDrag_type": session.exec("return type(getCell().setDrag) .. ' ' .. tostring(getCell().getDrag)"),
        "instrument": session.exec(
            "COUNTS = {} for _, name in ipairs({'render', 'update', 'isValid', 'getAPrompt', 'tick', 'mouseMove', 'onTick'}) do local old = ISChopTreeCursor[name] "
            "if old then ISChopTreeCursor[name] = function(...) COUNTS[name] = (COUNTS[name] or 0) + 1 return old(...) end end end "
            "local fn = {} for k, v in pairs(ISChopTreeCursor) do if type(v) == 'function' then fn[#fn + 1] = k end end table.sort(fn) return table.concat(fn, ',')"),
        "set": session.exec("local p = getSpecificPlayer(0) CUR = ISChopTreeCursor:new('', '', p) getCell():setDrag(CUR, 0) return 'set ' .. tostring(CUR)"),
    }
    pixel = session.ask(f"pixel {x + 0.5} {y + 0.5} 0", "pixel").split()
    session.move((int(pixel[1]), int(pixel[2]) - 40), 1.0)
    time.sleep(3.0)
    result["drag"]["counts_after_3s"] = session.exec("local out = {} for k, v in pairs(COUNTS) do out[#out + 1] = k .. '=' .. v end return table.concat(out, ' ')")
    result["drag"]["drag_back"] = session.exec("return tostring(getCell():getDrag(0))")
    session.exec("getCell():setDrag(nil, 0) return 'cleared'")
    found = session.exec(FIND_OBJECT.replace("@PATTERN@", "furniture_tables")).split()
    fx, fy = int(found[1]), int(found[2])
    result["table"] = session.exec(
        f"local sq = getCell():getGridSquare({fx}, {fy}, 0) local o = sq:getObjects() local obj = nil "
        "for i = 0, o:size() - 1 do if tostring(o:get(i):getSpriteName()):find('furniture_tables', 1, true) then obj = o:get(i) end end "
        "local sp = obj:getSprite() local props = sp and sp:getProperties() local m = ISMoveableSpriteProps.new(sp) "
        "return string.format('sprite=%s props=%s moveProps.sprite=%s spriteProps=%s canScrap=%s isMoveable=%s object=%s', tostring(sp), tostring(props), tostring(m.sprite), tostring(m.spriteProps), tostring(m.canScrap), tostring(m.isMoveable), tostring(ISMoveableSpriteProps.fromObject(obj).object))")


# ---------------------------------------------------------------- equip
def right_click_row(session, wanted, name):
    point, names = row_point(session, wanted)
    if not point:
        return {"error": f"no row {wanted}", "rows": names}
    session.park()
    session.click(point, 3, 1.0)
    lines = session.ask_lines("menu_state", "menu")
    session.shot(name)
    return {"rows": names, "menu": [line for line in lines if line.startswith("menu ")], "options": [line for line in lines if line.startswith("menu_opt")]}


def choose_entry(session, entry, wanted):
    for line in entry.get("options", []):
        parts = line.split()
        if wanted.lower() in " ".join(parts[2:-2]).lower():
            session.click((int(parts[-2]), int(parts[-1])), 1, 3.5)
            return True
    return False


def equip_mode(session, result):
    session.scene()
    session.ask("loot_open", "loot_open")
    session.ask("inventory_open", "inventory_open")
    session.exec("getSpecificPlayer(0):getInventory():clear() return 'cleared'")
    time.sleep(1.0)
    session.ask("inventory_open", "inventory_open")
    result["cases"] = {}

    def case(label):
        result["cases"][label] = {}
        return result["cases"][label]

    def hands():
        return session.ask("hands", "hands")

    # a good bat equipped through the menu
    bat = session.ask("give Base.BaseballBat 10", "gave").split()[1]
    session.ask("inventory_open", "inventory_open")
    time.sleep(1.0)
    entry = case("bat_menu")
    entry.update(right_click_row(session, "bat", "equip_bat_menu"))
    entry["chose"] = choose_entry(session, entry, "primary")
    time.sleep(1.0)
    entry["hands_after_equip"] = hands()
    session.park()
    session.shot("equip_bat_equipped")
    session.ask("loot_open", "loot_open")
    time.sleep(0.5)
    session.shot("equip_bat_equipped_with_loot")
    entry["rows_equipped"] = row_point(session, "bat")[1]
    # the equipped bat's own menu
    entry2 = case("bat_in_hand_menu")
    entry2.update(right_click_row(session, "bat", "equip_bat_in_hand_menu"))
    session.click(PARK, 1, 0.8)
    # a broken weapon alone
    session.ask(f"hold - none", "hands")
    session.exec("getSpecificPlayer(0):getInventory():clear() return 'cleared'")
    session.ask("give Base.Hammer 0", "gave")
    session.ask("inventory_open", "inventory_open")
    time.sleep(1.0)
    entry = case("broken_hammer_alone_menu")
    entry.update(right_click_row(session, "hammer", "equip_broken_hammer_menu"))
    session.click(PARK, 1, 0.8)
    # a good and a broken hammer
    session.ask("give Base.Hammer 10", "gave")
    session.ask("inventory_open", "inventory_open")
    time.sleep(1.0)
    entry = case("broken_and_good_hammer_menu")
    entry.update(right_click_row(session, "hammer", "equip_broken_and_good_hammer_menu"))
    session.click(PARK, 1, 0.8)
    # a bag: in the inventory, in the primary hand, worn on the back
    session.exec("getSpecificPlayer(0):getInventory():clear() return 'cleared'")
    bag = session.ask("give Base.Bag_DuffelBag", "gave").split()[1]
    session.ask("inventory_open", "inventory_open")
    time.sleep(1.0)
    entry = case("bag_in_inventory_menu")
    entry.update(right_click_row(session, "bag", "equip_bag_in_inventory_menu"))
    session.click(PARK, 1, 0.8)
    session.ask(f"hold {bag} primary", "hands")
    time.sleep(1.0)
    session.ask("inventory_open", "inventory_open")
    entry = case("bag_in_primary_menu")
    entry.update(right_click_row(session, "bag", "equip_bag_in_primary_menu"))
    result["cases"]["bag_in_primary_menu"]["hands"] = hands()
    session.click(PARK, 1, 0.8)
    session.ask(f"hold - none", "hands")
    session.ask(f"wear_back {bag}", "worn_back")
    time.sleep(1.5)
    session.ask("inventory_open", "inventory_open")
    entry = case("bag_worn_menu")
    entry.update(right_click_row(session, "bag", "equip_bag_worn_menu"))
    session.click(PARK, 1, 0.8)
    session.shot("equip_bag_worn")
    # a bat's break
    session.ask(f"wear_back -", "worn_back") if False else None
    session.exec("local p = getSpecificPlayer(0) p:setClothingItem_Back(nil) triggerEvent('OnClothingUpdated', p) p:getInventory():clear() return 'cleared'")
    bat = session.ask("give Base.BaseballBat 1", "gave").split()[1]
    session.ask(f"hold {bat} both", "hands")
    time.sleep(1.5)
    session.ask("inventory_open", "inventory_open")
    result["cases"]["bat_break"] = {"hands_before": hands()}
    session.park()
    session.shot("equip_bat_break_before")
    result["cases"]["bat_break"]["break_call"] = session.exec(f"local i = ITEMS[{bat}] i:setCondition(0) OnBreak.BaseballBat(i, getSpecificPlayer(0)) return 'called'")
    time.sleep(1.5)
    result["cases"]["bat_break"]["hands_after"] = hands()
    session.ask("inventory_open", "inventory_open")
    time.sleep(0.5)
    session.shot("equip_bat_break_after")
    result["cases"]["bat_break"]["rows_after"] = row_point(session, "bat")[1]
    # a broken primary weapon and the aim key
    session.exec("local p = getSpecificPlayer(0) p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():clear() return 'cleared'")
    hammer = session.ask("give Base.Hammer 5", "gave").split()[1]
    session.ask(f"hold {hammer} primary", "hands")
    time.sleep(1.0)
    session.exec(f"ITEMS[{hammer}]:setCondition(0) return 'broken'")
    result["cases"]["aim_release"] = {"hands_before_aim": hands()}
    session.shot("equip_aim_before")
    rc.xdo(session.env, "keydown", "Control_L")
    time.sleep(1.2)
    result["cases"]["aim_release"]["hands_aim_held"] = hands()
    session.shot("equip_aim_held")
    rc.xdo(session.env, "keyup", "Control_L")
    time.sleep(0.5)
    result["cases"]["aim_release"]["hands_after"] = hands()
    result["cases"]["aim_release"]["rows_after"] = row_point(session, "hammer")[1]


# ---------------------------------------------------------------- crowd
def ring_places(count, near=3.0, far=7.0):
    """DX, DY offsets of `count` places on spiral arms round the player (the golden angle, radii `near` to `far`), so that no two start within a square of each other."""
    places = []
    for i in range(count):
        radius = near + (far - near) * math.sqrt((i + 0.5) / count)
        angle = i * 2.399963
        places.append((round(radius * math.cos(angle), 2), round(radius * math.sin(angle), 2)))
    return places


def zombie_command(path, text):
    Path(path).write_text(text + "\n")


def pair_distances(points):
    near = []
    for i in range(len(points)):
        for j in range(i + 1, len(points)):
            near.append(math.dist(points[i], points[j]))
    return near


def zombie_positions(session):
    lines = session.ask_lines("zombies", "zombies ")
    out = []
    states = {}
    player = None
    for line in lines:
        parts = line.split()
        if parts[0] == "zombies":
            player = (float(parts[2]), float(parts[3]))
        if parts[0] == "zombie":
            out.append((float(parts[2]), float(parts[3])))
            states[parts[5]] = states.get(parts[5], 0) + 1
    return out, states, player


def crowd_mode(session, result, zombie_file):
    session.ask(f"stand_at {session.args.scene[2] + 0.5} {session.args.scene[3] + 0.5}", "stood")
    time.sleep(4.0)
    ground = session.ask("ground", "ground").split()
    result["ground"] = ground
    if ground[0] == "ground_missing":
        raise RuntimeError("no open ground near the start")
    if ground[0] == "ground_best":
        result["ground_warning"] = "no block of open grass was all free: the best one is used"
    gx, gy = int(ground[1]), int(ground[2])
    session.ask(f"stand_at {gx + 0.5} {gy + 0.5}", "stood")
    time.sleep(5.0)
    session.go_to_level(100)
    time.sleep(1.5)
    # the stock's crowd runs had the character in god mode (a debug client only); a bitten character would be wounded and die within the run
    result["god_mode"] = session.exec("getSpecificPlayer(0):setGodMod(true) return tostring(getSpecificPlayer(0):isGodMod())")
    result["phases"] = []
    result["stand"] = [gx + 0.5, gy + 0.5]

    def phase(label, count, picture_times, active=True):
        zombie_command(zombie_file, "clear")
        time.sleep(3.0)
        session.ask(f"stand_at {gx + 0.5} {gy + 0.5}", "stood")
        time.sleep(2.0)
        row = {"label": label, "count": count, "pictures": [], "separation": [], "active": active}
        if count:
            lines = [f"place {dx} {dy} health=3 speed={SPEEDS[i % 3]}" + (" active" if active else "") for i, (dx, dy) in enumerate(ring_places(count))]
            zombie_command(zombie_file, "\n".join(lines))
        session.ask("frames_reset", "frames_reset")
        row["start"] = time.time()
        t0 = row["start"]
        for at in picture_times:
            while time.time() - t0 < at:
                time.sleep(0.05)
            session.shot(f"crowd_{label}_t{int(at):02d}")
            row["pictures"].append(f"crowd_{label}_t{int(at):02d}")
            if count:
                points, states, player = zombie_positions(session)
                player = player or (gx + 0.5, gy + 0.5)
                row["separation"].append({"at": at, "listed": len(points), "states": states,
                                          "pairs_within_0.3": sum(d < 0.3 for d in pair_distances(points)), "pairs_within_0.6": sum(d < 0.6 for d in pair_distances(points)),
                                          "min_pair": round(min(pair_distances(points)), 3) if len(points) > 1 else None,
                                          "player": list(player), "player_moved": round(math.dist(player, (gx + 0.5, gy + 0.5)), 2),
                                          "from_player": sorted(round(math.dist(p, player), 2) for p in points)[:8],
                                          "points": [list(p) for p in points]})
        while time.time() - t0 < max(picture_times) + 2:
            time.sleep(0.05)
        row["end"] = time.time()
        row["frames"] = [line for line in session.ask_lines("frames_report", "frames_done", 0.0) if line.startswith("frames ")]
        result["phases"].append(row)

    phase("n0", 0, (3, 8))
    for count in session.args.counts:
        phase(f"n{count}", count, (2, 5, 9, 14, 20))
    phase(f"n{session.args.counts[-1]}_inert", session.args.counts[-1], (3, 8), active=False)
    session.go_to_level(50)
    time.sleep(1.5)
    zombie_command(zombie_file, "clear")
    time.sleep(2.0)
    lines = [f"place {dx} {dy} health=3 active speed={SPEEDS[i % 3]}" for i, (dx, dy) in enumerate(ring_places(session.args.counts[-1]))]
    zombie_command(zombie_file, "\n".join(lines))
    time.sleep(12.0)
    session.shot("crowd_zoom50_last_count")
    zombie_command(zombie_file, "clear")
    result["ended_at"] = time.time()


POPULATION_STAND_OFFSETS = ((8.0, 0.0), (0.0, 8.0), (-8.0, 0.0), (0.0, -8.0))   # where the character stands relative to the zombie it is put beside: it is then in a corner of the picture
POPULATION_WATCH_S = 25        # seconds after the character is put beside the zombie that a picture a second is taken, or until contact
POPULATION_FOLLOW = 8.0        # squares a chasing zombie may cover between two looks
POPULATION_ENGAGE = 3.5        # squares: the watch ends and the swings begin, so that a swing's hit point meets the zombie 1 to 1.4 squares away (a bat shoves nearer)
POPULATION_SWINGS = 12
POPULATION_SWING_GAP_S = 0.8
POPULATION_DEATH_PICTURES_S = (0.3, 0.7, 2.0)   # seconds between the kill call and each picture of the body
POPULATION_MID_SWING_S = 0.25  # the picture of a swing under way is taken this long after the press
POPULATION_SCREEN_MARGIN = (100, 90)
POPULATION_NEAR = 6.0          # squares: the zombies this close to the character are listed with their states
POPULATION_BODY_ABOVE = 55     # pixels above the zombie's feet that the swing's pointer aims
POPULATION_STACK_DISTANCE = 0.3


def listing(session):
    """The zombies of the cell as `(index, x, y, dead, state)` and the character's place."""
    rows, player = [], None
    for line in session.ask_lines("zombies", "zombies "):
        parts = line.split()
        if parts[0] == "zombies":
            player = (float(parts[2]), float(parts[3]))
        elif parts[0] == "zombie":
            rows.append((int(parts[1]), float(parts[2]), float(parts[3]), parts[4] == "true", " ".join(parts[5:])))
    return rows, player


def stacking(rows):
    """How many pairs of living zombies are closer than POPULATION_STACK_DISTANCE and the most zombies on one square."""
    living = [(x, y) for _, x, y, dead, _ in rows if not dead]
    close = sum(1 for d in pair_distances(living) if d < POPULATION_STACK_DISTANCE)
    squares = {}
    for x, y in living:
        squares[(math.floor(x), math.floor(y))] = squares.get((math.floor(x), math.floor(y)), 0) + 1
    return {"pairs_within_0.3": close, "most_on_one_square": max(squares.values(), default=0)}


def chebyshev(a, b):
    return max(abs(a[0] - b[0]), abs(a[1] - b[1]))


def start_facts(rows, player):
    living = [row for row in rows if not row[3]]
    states = {}
    for row in living:
        states[row[4]] = states.get(row[4], 0) + 1
    near = sorted(round(chebyshev((row[1], row[2]), player), 1) for row in living)
    return {"zombies": len(rows), "living": len(living), "states": states, "nearest": near[:6], "within_15": sum(d <= 15 for d in near),
            "within_30": sum(d <= 30 for d in near), **stacking(rows)}


def screen_point(session, x, y):
    parts = session.ask(f"screen {x} {y} 0", "screen ").split()
    return int(float(parts[1])), int(float(parts[2]))


def on_screen(point, window):
    return POPULATION_SCREEN_MARGIN[0] < point[0] < window[0] - POPULATION_SCREEN_MARGIN[0] and POPULATION_SCREEN_MARGIN[1] < point[1] < window[1] - POPULATION_SCREEN_MARGIN[1]


def square_is_free(session, x, y):
    note = session.ask(f"square {math.floor(x)} {math.floor(y)}", "square")
    return " free=true" in note and " outside=true" in note


def stand_beside(session, target):
    """Puts the character on a free outdoor square eight squares from the zombie where the zombie is in the picture; answers where, or None."""
    for dx, dy in POPULATION_STAND_OFFSETS:
        x, y = target[1] + dx, target[2] + dy
        if not square_is_free(session, x, y):
            continue
        session.ask(f"stand_at {math.floor(x) + 0.5} {math.floor(y) + 0.5}", "stood")
        time.sleep(0.3)
        if on_screen(screen_point(session, target[1], target[2]), session.args.window):
            return (math.floor(x) + 0.5, math.floor(y) + 0.5)
    return None


def near_the_character(rows, player):
    """Every zombie within POPULATION_NEAR squares of the character: distance, state, whether dead and where."""
    near = [(round(chebyshev((row[1], row[2]), player), 2), row[4], row[3], [round(row[1], 2), round(row[2], 2)]) for row in rows]
    return sorted(entry for entry in near if entry[0] <= POPULATION_NEAR)


def target_of(rows, place):
    """The zombie nearest to `place` (the list's numbering shifts as zombies come and go), if one is within POPULATION_FOLLOW squares."""
    near = min(rows, key=lambda row: chebyshev((row[1], row[2]), place), default=None)
    return near if near and chebyshev((near[1], near[2]), place) < POPULATION_FOLLOW else None


def watch_the_zombie(session, result, place):
    """A picture a second of the zombie that stands at `place` with its distance and state, until contact or POPULATION_WATCH_S."""
    result["watch"] = []
    t0 = time.time()
    shots = 0
    while time.time() - t0 < POPULATION_WATCH_S:
        rows, player = listing(session)
        row = target_of(rows, place)
        if row is None:
            break
        place = (row[1], row[2])
        distance = round(chebyshev((row[1], row[2]), player), 2)
        name = f"pop_{shots:02d}_{distance:04.1f}_{row[4].replace(' ', '_')}"
        session.shot(name)
        result["watch"].append({"t": round(time.time() - t0, 2), "picture": name, "distance": distance, "state": row[4], "place": [row[1], row[2]], "dead": row[3], "near": near_the_character(rows, player), **stacking(rows)})
        shots += 1
        if distance <= POPULATION_ENGAGE and shots >= 2:
            break
        time.sleep(1.0)
    return shots


def the_bat_in_hand(session, result):
    result["god_mode"] = session.exec("getSpecificPlayer(0):setGodMod(true) return tostring(getSpecificPlayer(0):isGodMod())")
    bat = session.ask("give Base.BaseballBat 10", "gave").split()[1]
    result["hands"] = session.ask(f"hold {bat} both", "hands")
    session.exec("PZR_EVENTS = {} for _, name in ipairs({'OnWeaponSwing', 'OnWeaponSwingHitPoint', 'OnPlayerAttackFinished'}) do Events[name].Add(function() PZR_EVENTS[name] = (PZR_EVENTS[name] or 0) + 1 end) end return 'ok'")
    session.exec("PZR_HITS = {} Events.OnWeaponHitXp.Add(function(a, w, t, d, c) PZR_HITS[#PZR_HITS + 1] = string.format('%.2f', d) end) return 'ok'")


def swing_at(session, result, place):
    """Aim input held and the pointer on the zombie, an attack press, a picture after each, until the character has a kill or POPULATION_SWINGS swings."""
    result["swings"] = []
    rc.xdo(session.env, "mousedown", 3)
    for swing in range(POPULATION_SWINGS):
        rows, player = listing(session)
        row = target_of(rows, place)
        if row is None or row[3]:
            break
        place = (row[1], row[2])
        point = screen_point(session, row[1], row[2])
        session.move((point[0], point[1] - POPULATION_BODY_ABOVE), 0.35)
        rc.xdo(session.env, "mousedown", 1)
        time.sleep(0.1)
        rc.xdo(session.env, "mouseup", 1)
        time.sleep(POPULATION_MID_SWING_S)
        session.shot(f"pop_swing_{swing:02d}_mid")
        time.sleep(POPULATION_SWING_GAP_S - POPULATION_MID_SWING_S)
        after, _ = listing(session)
        row = target_of(after, place)
        name = f"pop_swing_{swing:02d}"
        session.shot(name)
        kills = session.exec("return tostring(getSpecificPlayer(0):getZombieKills()) .. ' dead=' .. tostring(getSpecificPlayer(0):isDead())")
        result["swings"].append({"swing": swing, "picture": name, "distance": round(chebyshev((row[1], row[2]), player), 2) if row else None, "state": row[4] if row else None,
                                 "dead": row[3] if row else None, "kills": kills, "health": zombie_health(session, row[0]) if row else None,
                                 "near": near_the_character(after, player)})
        if "dead=true" in kills or not kills.startswith("exec 0 "):
            break
    rc.xdo(session.env, "mouseup", 3)
    result["hit_damages"] = session.exec("return table.concat(PZR_HITS, ' ')")
    result["attack_events"] = session.exec("return (PZR_EVENTS.OnWeaponSwing or 0) .. ' swings, ' .. (PZR_EVENTS.OnWeaponSwingHitPoint or 0) .. ' hit points, ' .. (PZR_EVENTS.OnPlayerAttackFinished or 0) .. ' finished'")
    time.sleep(2.0)
    session.shot("pop_after_the_fight")


def zombie_health(session, index):
    """The Lua's own health answer of the zombie at `index` of the cell's list, as text."""
    code = f"local ok, v = pcall(function() return getCell():getZombieList():get({index}):getHealth() end) return tostring(ok) .. ':' .. tostring(v)"
    return session.exec(code)


def kill_it(session, result, place):
    """When the swings did not kill the zombie, the Lua's own kill call does, and the body lying there is looked at."""
    rows, player = listing(session)
    row = target_of(rows, place)
    if row is None or row[3]:
        return
    result["kill_call"] = session.exec(f"local z = getCell():getZombieList():get({row[0]}) local ok, e = pcall(function() z:Kill(getSpecificPlayer(0)) end) return tostring(ok) .. ':' .. tostring(e)")
    for at in POPULATION_DEATH_PICTURES_S:
        time.sleep(at)
        after, _ = listing(session)
        name = f"pop_kill_{at:03.1f}"
        session.shot(name)
        near = target_of(after, (row[1], row[2]))
        result.setdefault("death", []).append({"picture": name, "state": near[4] if near else None, "dead": near[3] if near else None})


def population_frame_times(session, result, label):
    session.ask("frames_reset", "frames_reset")
    time.sleep(6.0)
    result[f"frames_{label}"] = [line for line in session.ask_lines("frames_report", "frames_done", 0.0) if line.startswith("frames ")]


def population_mode(session, result):
    """The population of a new game in the window: the start, one zombie wandering, noticing, chasing, attacking, and the character's bat swings (DROP-D350)."""
    session.go_to_level(100)
    rows, player = listing(session)
    result["start"] = start_facts(rows, player)
    session.shot("pop_start")
    population_frame_times(session, result, "start")
    living = sorted((row for row in rows if not row[3]), key=lambda row: chebyshev((row[1], row[2]), player))
    if not living:
        raise RuntimeError("the start has no living zombie")
    for target in living[:12]:
        spot = stand_beside(session, target)
        if spot:
            break
    else:
        raise RuntimeError("no zombie of the nearest twelve has a free outdoor square eight squares away that shows it")
    result["target"] = {"index": target[0], "place": [target[1], target[2]], "stand": list(spot)}
    the_bat_in_hand(session, result)
    watch_the_zombie(session, result, (target[1], target[2]))
    place = result["watch"][-1]["place"] if result["watch"] else (target[1], target[2])
    swing_at(session, result, place)
    kill_it(session, result, result["swings"][-1]["near"][0][3] if result["swings"] and result["swings"][-1]["near"] else place)
    rows, player = listing(session)
    result["end"] = {"zombies": len(rows), "living": sum(1 for row in rows if not row[3]), **stacking(rows)}
    population_frame_times(session, result, "end")


ORDER_CASES = (("none", None), ("south", (0.0, 0.8)), ("north", (0.0, -0.8)), ("south_east", (0.6, 0.6)), ("north_west", (-0.6, -0.6)))


def order_mode(session, result, zombie_file):
    """A zombie nearer the camera than the played body draws over it and one farther draws under it (BUG-PLAYER-OVER-ZOMBIE)."""
    session.ask(f"stand_at {session.args.scene[2] + 0.5} {session.args.scene[3] + 0.5}", "stood")
    time.sleep(4.0)
    ground = session.ask("ground", "ground").split()
    result["ground"] = ground
    if ground[0] == "ground_missing":
        raise RuntimeError("no open ground near the start")
    gx, gy = int(ground[1]), int(ground[2])
    session.ask(f"stand_at {gx + 0.5} {gy + 0.5}", "stood")
    time.sleep(5.0)
    result["pictures"] = []
    for level in (100, 50):
        session.go_to_level(level)
        time.sleep(1.5)
        for label, offset in ORDER_CASES:
            zombie_command(zombie_file, "clear")
            time.sleep(2.0)
            session.ask(f"stand_at {gx + 0.5} {gy + 0.5}", "stood")
            time.sleep(1.5)
            if offset:
                zombie_command(zombie_file, f"place {offset[0]} {offset[1]} health=3 speed=shambler outfit=Police")
            time.sleep(2.5)
            name = f"order_{label}_z{level}"
            session.shot(name)
            result["pictures"].append(name)
    zombie_command(zombie_file, "clear")


def unseen_mode(session, result, zombie_file):
    """Zombies on squares the character cannot see are not drawn, one on a seen square is (ZOMBIE-DRAW-UNSEEN)."""
    stand = session.args.scene[2] + 0.5, session.args.scene[3] + 0.5
    session.ask(f"stand_at {stand[0]} {stand[1]}", "stood")
    time.sleep(4.0)
    session.go_to_level(100)
    time.sleep(1.5)
    result["pictures"] = []
    for label, lines in (("empty", []),
                         ("ring", [f"place {dx} {dy} health=3 speed=shambler" for dx, dy in ring_places(20)]),
                         ("ring_and_kitchen", [f"place {dx} {dy} health=3 speed=shambler" for dx, dy in ring_places(20)] + ["place 1.2 0.4 health=3 speed=shambler outfit=Police"])):
        zombie_command(zombie_file, "clear")
        time.sleep(2.0)
        session.ask(f"stand_at {stand[0]} {stand[1]}", "stood")
        time.sleep(1.5)
        if lines:
            zombie_command(zombie_file, "\n".join(lines))
        time.sleep(3.5)
        session.shot(f"unseen_{label}")
        result["pictures"].append(f"unseen_{label}")
    zombie_command(zombie_file, "clear")
    time.sleep(2.0)
    ground = session.ask("ground", "ground").split()
    result["ground"] = ground
    if ground[0] == "ground_missing":
        return
    gx, gy = int(ground[1]), int(ground[2])
    session.ask(f"stand_at {gx + 0.5} {gy + 0.5}", "stood")
    time.sleep(5.0)
    spokes = [f"place {round(6 * math.cos(a), 2)} {round(6 * math.sin(a), 2)} health=3 speed=shambler" for a in (i * math.pi / 4 for i in range(8))]
    zombie_command(zombie_file, "\n".join(spokes))
    time.sleep(3.5)
    session.shot("unseen_open_ground_eight_spokes")
    result["pictures"].append("unseen_open_ground_eight_spokes")
    zombie_command(zombie_file, "clear")


def frame_stats(trace_path, phases, ended_at):
    """Frame times in each phase from the client's frame trace: the trace's last pass is anchored at the end of the run."""
    rows = [json.loads(line) for line in Path(trace_path).read_text().splitlines() if line.startswith("{")]
    rows = [r for r in rows if "at_ms" in r and "dt_ms" in r]
    if not rows:
        return {}
    last = rows[-1]["at_ms"]
    out = {}
    for phase in phases:
        lo, hi = (phase["start"] - ended_at) * 1000 + last, (phase["end"] - ended_at) * 1000 + last
        window = [r for r in rows if lo <= r["at_ms"] <= hi and r["dt_ms"] < 2000]
        if not window:
            continue
        dts = sorted(r["dt_ms"] for r in window)
        presented = [r for r in window if r.get("presented", True)]
        out[phase["label"]] = {"passes": len(window), "mean_ms": round(statistics.mean(dts), 2), "median_ms": round(statistics.median(dts), 2), "p95_ms": round(dts[int(0.95 * (len(dts) - 1))], 2),
                               "max_ms": round(dts[-1], 2), "over_33_ms": sum(d > 33.4 for d in dts), "keys": sorted(window[0].keys())[:30] if phase is phases[0] else None}
    return out


def contact_sheet(out, names, path, crop):
    from PIL import Image, ImageDraw
    images = [Image.open(out / "shots" / f"{n}.png").convert("RGB").crop(crop) for n in names]
    if not images:
        return
    columns = min(len(images), 5)
    rows = (len(images) + columns - 1) // columns
    w, h = images[0].size
    sheet = Image.new("RGB", (columns * w, rows * h), (0, 0, 0))
    draw = ImageDraw.Draw(sheet)
    for index, (name, image) in enumerate(zip(names, images)):
        x, y = (index % columns) * w, (index // columns) * h
        sheet.paste(image, (x, y))
        draw.text((x + 6, y + 4), name, fill=(255, 255, 0))
    sheet.save(path)


# ---------------------------------------------------------------- main
def run_steps(session, args, result, zombie_file):
    result["start"] = session.boot()
    ui = {"fog": fog_mode, "foglook": foglook_mode, "cabdot": cabdot_mode, "pane": pane_mode, "key": key_mode, "ui": ui_mode, "ui2": ui2_mode, "ui3": ui3_mode, "equip": equip_mode}
    if args.mode == "crowd":
        crowd_mode(session, result, zombie_file)
    elif args.mode == "unseen":
        unseen_mode(session, result, zombie_file)
    elif args.mode == "order":
        order_mode(session, result, zombie_file)
    elif args.mode == "population":
        population_mode(session, result)
    else:
        ui[args.mode](session, result)
    session.client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(session.client, "SIGTERM", session.out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["fog", "foglook", "cabdot", "pane", "key", "ui", "ui2", "ui3", "equip", "crowd", "order", "unseen", "population"])
    parser.add_argument("--out", default=None)
    parser.add_argument("--window", default="1280x720", type=lambda t: tuple(int(v) for v in t.lower().split("x")))
    parser.add_argument("--scene", default=",".join(str(v) for v in COUNTER_SCENE), type=lambda t: [int(v) for v in t.split(",")], help="TX,TY,AX,AY (the counter scene)")
    parser.add_argument("--fog-stand", default=None, type=lambda t: [float(v) for v in t.split(",")], help="foglook: X,Y the character stands at (the stock probe's start place, e.g. 10770.5,10271.5) instead of the counter scene")
    parser.add_argument("--stand", default="10771,10269", type=lambda t: [int(v) for v in t.split(",")], help="X,Y: where `key` stands the character (beside a door, outdoors)")
    parser.add_argument("--zooms", default=[100, 50], type=lambda t: [int(v) for v in t.split(",")])
    parser.add_argument("--counts", default=[5, 20, 50], type=lambda t: [int(v) for v in t.split(",")])
    parser.add_argument("--debug", action="store_true", help="population: start the game with -debug")
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    out = Path(args.out or ROOT / ".local" / "ui" / "ours_today" / args.mode)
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
    scratch_zombies = Path(tempfile.mkdtemp(prefix="pzr-window-checks-zombies-")) / "zombie_commands.txt"
    extra = []
    if args.mode == "crowd":
        extra = ["--timing", str(out / "timing.jsonl")]
    debug = args.mode in ("crowd", "order", "unseen", "ui", "ui2", "ui3") or (args.mode == "population" and args.debug)
    session = Session(args, out, debug, scratch_zombies if args.mode in ("crowd", "order", "unseen") else None, extra, population=args.mode == "population")
    result = {"mode": args.mode, "binary": str(session.binary), "binary_mtime": time.ctime(session.binary.stat().st_mtime), "window": list(args.window)}
    try:
        run_steps(session, args, result, scratch_zombies)
    except Exception as error:  # a harness that breaks says why
        result["error"] = repr(error)
        session.client.kill()
        session.client.wait()
    finally:
        session.stop()
    result["lua_errors"] = lua_errors(out)
    if args.mode == "crowd" and "phases" in result:
        names = [n for p in result["phases"] for n in p["pictures"]]
        contact_sheet(out, names, out / "crowd_sheet.png", (240, 100, 1040, 620))
    if args.mode == "unseen" and "pictures" in result:
        contact_sheet(out, result["pictures"], out / "unseen_sheet.png", (0, 0, 1280, 720))
    if args.mode == "order" and "pictures" in result:
        contact_sheet(out, result["pictures"], out / "order_sheet.png", (440, 160, 840, 560))
    (out / "result.json").write_text(json.dumps(result, indent=1, default=str))
    print(json.dumps({k: v for k, v in result.items() if k != "phases"}, indent=1, default=str)[:6000])
    return 1 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main())
