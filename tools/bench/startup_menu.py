#!/usr/bin/env python3
"""Start-up time to the main menu: the stock client against our `pz-client pzr` (the normal start), cold and hot boot.

    python3 tools/oracle/resource_guard.py run --role startup -- python3 tools/bench/startup_menu.py run --rounds 5
    python3 tools/bench/startup_menu.py report .local/bench/startup/<run-id>
    python3 tools/bench/startup_menu.py self-test

Definitions (owner, 2026-11-11). COLD boot: the boot that shows the terms screen (a fresh scratch home whose options file has no accepted
terms version); the script accepts the terms like a player would. HOT boot: a later boot from the state the cold boot left (terms accepted, files
and the graphics cache of the home settled). One round is: stock cold, ours cold, stock hot, ours hot (A B A B), `--rounds` rounds, every
client in a scratch home of its own, never the real ~/Zomboid, always silent (stock: `silent_audio_env`, zero volumes; ours: `-nosound` and
`PZR_AUDIO=nosound`).

What is measured, per boot, in seconds from the moment just before the process is started (`t0`):
  window       the first moment a window of the client exists on its display (polled every 10 ms)
  first_frame  the first captured frame that is not black (stock: the start of its logo screen; ours: its first picture)
  terms        the first captured frame that shows the terms dialog (cold only)
  menu         the first captured frame whose menu column matches the settled menu (the main menu fully drawn)
  hover        the first captured frame that shows the hover highlight of OPTIONS after the script moved the pointer onto it
  click        the first captured frame that shows the options screen after the script clicked OPTIONS
plus resident memory of the process (at the menu, and the peak: the largest sample, and the kernel's own high-water mark of the process
at the end), and the cpu time (user plus system) of the process, up to the menu and at the end.
Both sides use the same picture route: a window on a private headless compositor or X server, grabbed by `ffmpeg x11grab` at 60 frames a
second into 320x180 grey frames. The stock draws with OpenGL: it runs in a headless gamescope (GPU, 60 Hz, `paced_display.py`; the root window
of that display stays black, so ffmpeg grabs the game's window and is restarted when the game resizes it). Ours draws with Vulkan, which the
gamescope window system integration hides from X, so ours runs on a private Xvfb with the real GPU (as `run_client.py` does) and ffmpeg grabs
the root. The frame times are the time the harness read the frame (60 Hz grid, a few ms of pipe delay); `README` of this folder lists what each
side includes.

Python 3.11+, numpy and ffmpeg, xdotool, Xvfb, gamescope on the machine. Never builds: ours is the release binary named by `--binary` (copied
into the run folder first, so a build running meanwhile cannot change it).
"""
import argparse
import fcntl
import json
import os
import re
import shutil
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
sys.path.insert(0, str(ROOT / "tools" / "audio"))
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
RESULT_DIR = ROOT / ".local" / "bench" / "startup"
LOCK_PATH = ROOT / ".local" / "client.lock"
MOD_ID = "pzr_boot"

SIZE = (1280, 720)
FRAME_W, FRAME_H = 320, 180                  # captured frames: grey, a quarter of the window in each direction
SCALE = SIZE[0] // FRAME_W
CAPTURE_FPS = 60
TICK_S = 0.005                               # the main loop's step

# Places in window pixels (1280x720); both clients draw the same shipped interface, so the same places hold.
ACCEPT_AT = (610, 506)                       # the ACCEPT button of the terms dialog
OPTIONS_AT = (160, 523)                      # the OPTIONS item of the main menu
POINTER_AWAY = (900, 150)                    # blank wall of the menu picture
TERMS_PANDA = (360, 250, 545, 490)           # the picture on the terms dialog (the only large bright area there; the warning, logos and menu have none)
MENU_QUIT = (100, 640, 300, 704)             # the QUIT item, the last of the menu's item column: nothing before the menu draws here
OPTIONS_ROW = (126, 512, 324, 548)           # where the highlight of OPTIONS is drawn
BESIDE_ROW = (330, 512, 530, 548)            # the same height to the right of it: the room's own brightness, which a flash or a fade changes too

# Thresholds of the picture rules, in grey levels of the 320x180 frames. Calibrated on the stock's own frames (README, "Picture rules").
NONBLACK_LEVEL, NONBLACK_PIXELS = 24, 20     # a frame is not black when this many pixels are above this level
TERMS_LEVEL, TERMS_SHARE = 50, 0.5           # the dialog's picture: at least this share of its box above this level (0.67 measured; at most 0.28 elsewhere)
MENU_BRIGHT_LEVEL, MENU_BRIGHT_PIXELS = 60, 15
HOVER_LEVEL = 19.0                           # grey levels the OPTIONS row is brighter than the strip beside it: 14 at most before the highlight (the item's own fade-in), 21 or more with it
STABLE_FRAMES = 3                            # a rule must hold this many frames in a row
REACTION_S = 0.30                            # the script waits this long after it sees the terms dialog before it clicks ACCEPT (a quick player)
JIGGLE_MOVES, JIGGLE_STEP_S = 16, 0.08       # pointer moves between OPTIONS and the wall, after the menu is first seen
CLICK_DELAY_S = 0.6                          # after the jiggle, before the click on OPTIONS
PRESS_HOLD_S = 0.08
EFFECT_WAIT_S = 4.0
TAIL_S = 1.0                                 # the run goes on this long after the click effect (memory and cpu of the settled menu)
SAMPLE_S = 0.05                              # process sampler period
QUIET_LOAD = 6.0                             # 1-minute load average under which the machine counts as quiet for the batch
QUIET_WAIT_S = 600
HEAVY_COMMS = ("rustc", "cargo")
CLK_TCK = os.sysconf("SC_CLK_TCK")


# ------------------------------------------------------------------ small helpers

def say(text):
    print(f"[startup] {text}", flush=True)


def load_module(name, path):
    import importlib.util
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def run_env_without_display(extra=None):
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE", "LIBGL_ALWAYS_SOFTWARE")}
    env.update(extra or {})
    return env


def median_range(values):
    values = [v for v in values if v is not None]
    if not values:
        return None
    return {"n": len(values), "median": statistics.median(values), "min": min(values), "max": max(values)}


def heavy_processes():
    """Names of compiler or cargo processes running right now (not ours)."""
    found = []
    for p in Path("/proc").iterdir():
        if p.name.isdigit():
            try:
                comm = (p / "comm").read_text().strip()
            except OSError:
                continue
            if comm in HEAVY_COMMS:
                found.append(comm)
    return sorted(set(found))


def loadavg():
    return [float(x) for x in Path("/proc/loadavg").read_text().split()[:3]]


def wait_for_quiet(say_fn):
    """Waits up to QUIET_WAIT_S for no cargo/rustc and a low load; returns the state it ran in."""
    deadline = time.time() + QUIET_WAIT_S
    while True:
        heavy, load = heavy_processes(), loadavg()
        if not heavy and load[0] < QUIET_LOAD:
            return {"quiet": True, "load": load, "heavy": heavy}
        if time.time() >= deadline:
            say_fn(f"no quiet moment in {QUIET_WAIT_S} s (load {load}, running {heavy}); running anyway")
            return {"quiet": False, "load": load, "heavy": heavy}
        time.sleep(5)


def take_client_lock(wait_s):
    LOCK_PATH.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(LOCK_PATH, os.O_RDWR | os.O_CREAT, 0o644)
    deadline, announced = time.time() + wait_s, 0.0
    while True:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() >= deadline:
                raise SystemExit(f"client lock {LOCK_PATH} is held; waited {wait_s} s")
            if time.time() - announced > 60:
                say(f"waiting for the client lock ({os.pread(fd, 200, 0).decode(errors='replace').strip() or 'holder unknown'})")
                announced = time.time()
            time.sleep(2)
    os.ftruncate(fd, 0)
    os.pwrite(fd, f"startup_menu.py pid {os.getpid()} since {datetime.now(timezone.utc).isoformat()}\n".encode(), 0)
    return fd


def release_client_lock(fd):
    os.ftruncate(fd, 0)
    fcntl.flock(fd, fcntl.LOCK_UN)
    os.close(fd)


# ------------------------------------------------------------------ process sampler

def children_of(pid):
    kids = {pid}
    todo = [pid]
    while todo:
        cur = todo.pop()
        try:
            for task in Path(f"/proc/{cur}/task").iterdir():
                for c in (task / "children").read_text().split():
                    if int(c) not in kids:
                        kids.add(int(c))
                        todo.append(int(c))
        except OSError:
            pass
    return kids


def read_proc(pid):
    """(rss_kb, hwm_kb, cpu_ticks) of one process, or None when it is gone."""
    try:
        status = Path(f"/proc/{pid}/status").read_text()
        stat = Path(f"/proc/{pid}/stat").read_text()
    except OSError:
        return None
    rss = re.search(r"^VmRSS:\s+(\d+)", status, re.M)
    hwm = re.search(r"^VmHWM:\s+(\d+)", status, re.M)
    fields = stat[stat.rindex(")") + 2:].split()
    return int(rss.group(1)) if rss else 0, int(hwm.group(1)) if hwm else 0, int(fields[11]) + int(fields[12])


class Sampler(threading.Thread):
    """Every SAMPLE_S: resident memory and cpu ticks of the process tree of `pid`, with the time."""

    def __init__(self, pid):
        super().__init__(daemon=True)
        self.pid, self.rows, self.stop_flag = pid, [], threading.Event()
        self.last_hwm_kb = 0
        self.cpu_seen = {}

    def run(self):
        while not self.stop_flag.is_set():
            self.rows.append(self.sample())
            self.stop_flag.wait(SAMPLE_S)

    def sample(self):
        now = time.time()
        rss = hwm = 0
        for pid in children_of(self.pid):
            got = read_proc(pid)
            if got:
                rss += got[0]
                hwm += got[1]
                self.cpu_seen[pid] = got[2]       # a finished child keeps its last count
        self.last_hwm_kb = max(self.last_hwm_kb, hwm)
        return (now, rss, sum(self.cpu_seen.values()) / CLK_TCK)

    def stop(self):
        self.stop_flag.set()
        self.join(2)
        self.rows.append(self.sample())


def tree_cpu_s(pid):
    total = 0
    for p in children_of(pid):
        got = read_proc(p)
        if got:
            total += got[2]
    return total / CLK_TCK


# ------------------------------------------------------------------ frame rules (pure functions of one frame; tested by self-test)

def box_of(region):
    x0, y0, x1, y1 = (v // SCALE for v in region)
    return slice(y0, y1), slice(x0, x1)


TERMS_SLICES = box_of(TERMS_PANDA)
MENU_SLICES = box_of(MENU_QUIT)
OPTIONS_SLICES = box_of(OPTIONS_ROW)
BESIDE_SLICES = box_of(BESIDE_ROW)


def is_nonblack(frame):
    return int((frame > NONBLACK_LEVEL).sum()) >= NONBLACK_PIXELS


def looks_like_terms(frame):
    """The terms dialog: its picture fills its box (the stock shows it on a black screen, ours over the menu)."""
    return float((frame[TERMS_SLICES] > TERMS_LEVEL).mean()) >= TERMS_SHARE


def looks_like_menu(frame):
    """The main menu: its QUIT item is drawn (the photosensitivity warning, the logos and the terms dialog never draw there)."""
    return int((frame[MENU_SLICES] > MENU_BRIGHT_LEVEL).sum()) >= MENU_BRIGHT_PIXELS


def hover_signal(frame):
    """How much brighter the OPTIONS row is than the strip beside it (the highlight is a light box behind the item)."""
    return float(frame[OPTIONS_SLICES].mean()) - float(frame[BESIDE_SLICES].mean())


def first_run(flags, times, start_index, length=STABLE_FRAMES):
    """Time of the first of `length` frames in a row that are True, from `start_index` on, else None."""
    run = 0
    for i in range(start_index, len(flags)):
        run = run + 1 if flags[i] else 0
        if run >= length:
            return times[i - length + 1], i - length + 1
    return None, None


# ------------------------------------------------------------------ capture

class Capture:
    """ffmpeg x11grab into 320x180 grey frames, each with the time the harness read it.

    mode "root": the root window of the display (Xvfb), started before the client. mode "window": the client's own window (gamescope's root stays
    black); it is started when the window exists and restarted when the window changes size (the stock opens at 640x480 and switches to the
    window size of its options a few seconds in)."""

    def __init__(self, env, display, mode, window_name, keep_frames=False):
        self.env, self.display, self.mode, self.window_name = env, display, mode, window_name
        self.frames, self.times, self.segments = [], [], []
        self.lock = threading.Lock()
        self.stop_flag = threading.Event()
        self.proc, self.geometry, self.window_id = None, None, None
        self.window_seen_at = None
        self.threads = []

    def ffmpeg_argv(self, size, window_id):
        src = ["-f", "x11grab", "-draw_mouse", "0", "-framerate", str(CAPTURE_FPS), "-video_size", f"{size[0]}x{size[1]}"]
        if window_id:
            src += ["-window_id", window_id]
        return ["ffmpeg", "-loglevel", "error", "-nostdin", *src, "-i", self.display, "-vf", f"scale={FRAME_W}:{FRAME_H}:flags=area,format=gray",
                "-f", "rawvideo", "pipe:1"]

    def start_ffmpeg(self, size, window_id=None):
        self.stop_ffmpeg()
        self.proc = subprocess.Popen(self.ffmpeg_argv(size, window_id), env=self.env, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, bufsize=0)
        self.geometry = size
        self.segments.append({"t": time.time(), "size": list(size)})
        t = threading.Thread(target=self.read_loop, args=(self.proc,), daemon=True)
        t.start()
        self.threads.append(t)

    def stop_ffmpeg(self):
        if self.proc is not None:
            self.proc.kill()
            self.proc.wait()
            self.proc = None

    def read_loop(self, proc):
        size = FRAME_W * FRAME_H
        while True:
            buf = bytearray()
            while len(buf) < size:
                chunk = proc.stdout.read(size - len(buf))
                if not chunk:
                    return
                buf += chunk
            now = time.time()
            with self.lock:
                self.frames.append(np.frombuffer(bytes(buf), np.uint8).reshape(FRAME_H, FRAME_W))
                self.times.append(now)

    def window_geometry(self):
        """(window id, width, height) of the client's window, or None; the first time one is seen is kept."""
        found = subprocess.run(["xdotool", "search", "--name", self.window_name], env=self.env, capture_output=True, text=True).stdout.split()
        if not found:
            return None
        if self.window_seen_at is None:
            self.window_seen_at = time.time()
        wid = found[-1] if self.mode == "window" else found[0]
        geo = subprocess.run(["xdotool", "getwindowgeometry", wid], env=self.env, capture_output=True, text=True).stdout
        m = re.search(r"Geometry: (\d+)x(\d+)", geo)
        return (wid, int(m.group(1)), int(m.group(2))) if m else None

    def watch_window(self):
        """Window mode: follow the window; root mode: only note when the window first exists."""
        while not self.stop_flag.is_set():
            got = self.window_geometry()
            if got and self.mode == "window":
                wid, w, h = got
                if (w, h) != self.geometry or wid != self.window_id or (self.proc is not None and self.proc.poll() is not None):
                    self.window_id = wid
                    self.start_ffmpeg((w, h), wid)
            self.stop_flag.wait(0.01)

    def start(self):
        if self.mode == "root":
            self.start_ffmpeg(SIZE)
            deadline = time.time() + 10
            while not self.frames and time.time() < deadline:
                time.sleep(0.02)
        t = threading.Thread(target=self.watch_window, daemon=True)
        t.start()
        self.threads.append(t)

    def stop(self):
        self.stop_flag.set()
        self.stop_ffmpeg()

    def snapshot(self):
        with self.lock:
            return list(self.frames), list(self.times)

    def count(self):
        with self.lock:
            return len(self.frames)

    def recent(self, n):
        with self.lock:
            return list(self.frames[-n:]), list(self.times[-n:])


# ------------------------------------------------------------------ the two sides

class Side:
    """What differs between the stock and ours: how a boot's files are made, what is started and how, and what the log says."""
    name = ""
    window_name = ""
    capture_mode = ""

    def display(self, scratch):
        raise NotImplementedError

    def display_env(self, display, home):
        raise NotImplementedError

    def prepare(self, home, cold):
        raise NotImplementedError

    def argv(self, home):
        raise NotImplementedError

    def cwd(self):
        return ROOT

    def options_file(self, home):
        raise NotImplementedError

    def stamps(self, log_text, t0):
        return {}


def option_lines(stock):
    lines = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
             "voiceVolumePlayers=0", "voiceVolumeMic=0", "voiceEnable=false", f"width={SIZE[0]}", f"height={SIZE[1]}", "fullScreen=false",
             "showSurvivalGuide=false"]
    return lines


class StockSide(Side):
    name, window_name, capture_mode = "stock", "Zomboid", "window"

    def __init__(self, install, screens):
        self.install, self.scr = install, screens

    def display(self, scratch):
        import paced_display
        return paced_display.PacedDisplay(scratch, hz=60)

    def display_env(self, display, home):
        cap = self.scr.cap
        env = run_env_without_display({"HOME": str(home / "home"),
                                       "LD_LIBRARY_PATH": f"{self.install}/natives:{self.install}/jre64/lib/amd64:" + os.environ.get("LD_LIBRARY_PATH", "")})
        audio_dir = Path(tempfile.mkdtemp(prefix="pzr-au-", dir="/tmp"))
        env.update(cap.silent_audio_env(audio_dir))
        env["DISPLAY"] = display.name
        env["_AUDIO_DIR"] = str(audio_dir)
        return env

    def prepare(self, home, cold):
        cli = home / "client"
        for d in ("Lua", "home", "tmp"):
            (cli / d).mkdir(parents=True, exist_ok=True)
        if not cold:
            return                                    # the files the cold boot left are the hot boot's state
        self.scr.install_mod(cli / "mods", MOD_ID)
        (cli / "mods" / "reset-mods-42_00.txt").write_text("keep default.txt (pzr startup harness)\n")
        (cli / "mods" / "default.txt").write_text(f"VERSION = 1,\n\nmods\n{{\n    mod = {MOD_ID},\n}}\n\nmaps\n{{\n}}\n")
        (cli / "options.ini").write_text("\n".join(option_lines(True)) + "\n")      # no termsOfServiceVersion: the terms dialog shows

    def argv(self, home):
        return self.scr.client_argv(self.install, home / "client")

    def cwd(self):
        return self.install

    def options_file(self, home):
        return home / "client" / "options.ini"

    def stamps(self, log_text, t0):
        out = {}
        for m in re.finditer(r"\[pzr_boot\] (\d+) (\w+)", log_text):
            out.setdefault(m.group(2), int(m.group(1)) / 1000.0 - t0)
        return out


class OursSide(Side):
    name, window_name, capture_mode = "ours", "^pzr", "root"

    def __init__(self, binary, fresh_options):
        self.binary, self.fresh_options = binary, fresh_options

    def display(self, scratch):
        import run_client as rc
        return rc.Display(scratch, SIZE)

    def display_env(self, display, home):
        import run_client as rc
        env = rc.client_env(display, home)
        env["HOME"] = str(home / "home")
        (home / "home").mkdir(exist_ok=True)
        return env

    def prepare(self, home, cold):
        (home / "cache").mkdir(parents=True, exist_ok=True)
        if cold and not self.fresh_options:
            (home / "cache" / "options.ini").write_text("\n".join(option_lines(False)) + "\n")

    def argv(self, home):
        return [str(self.binary), "-nosound", f"-cachedir={home / 'cache'}", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size", "--no-vsync"]

    def options_file(self, home):
        return home / "cache" / "options.ini"


# ------------------------------------------------------------------ one boot

class Script:
    """The scripted pointer: accepts the terms (cold), wiggles over OPTIONS, clicks it. Every call is stamped."""

    def __init__(self, env):
        self.env, self.sent = env, []

    def xdo(self, *args):
        subprocess.run(["xdotool", *map(str, args)], env=self.env, capture_output=True, timeout=10)

    def move(self, label, at):
        self.xdo("mousemove", *at)
        self.sent.append({"t": time.time(), "act": "move", "label": label, "at": list(at)})

    def press(self, label):
        self.xdo("mousedown", 1)
        self.sent.append({"t": time.time(), "act": "down", "label": label})
        time.sleep(PRESS_HOLD_S)
        self.xdo("mouseup", 1)
        self.sent.append({"t": time.time(), "act": "up", "label": label})


def phase_script(cold, capture, script, hard_limit_s, t0, alive):
    """Drives the boot from what the frames show. Returns the reason it ended and fills script.sent."""
    state = "terms" if cold else "menu"
    seen = {"terms": 0, "menu": 0}
    next_at, jiggles, ended = 0.0, 0, None
    effect_deadline, counted = None, 0
    while time.time() - t0 < hard_limit_s:
        if not alive():
            return "client exited"
        total = capture.count()
        if total != counted:                              # the rules count captured frames, not loop passes
            frames, _ = capture.recent(max(1, min(total - counted, 30)))
            for frame in frames:
                seen["terms"] = seen["terms"] + 1 if looks_like_terms(frame) else 0
                seen["menu"] = seen["menu"] + 1 if looks_like_menu(frame) else 0
            counted = total
        now = time.time()
        if state == "terms":
            if seen["terms"] >= STABLE_FRAMES:
                time.sleep(REACTION_S)
                script.move("accept", ACCEPT_AT)
                time.sleep(PRESS_HOLD_S)
                script.press("accept")
                state = "terms_wait"
                script.terms_clicked = time.time()
            elif seen["menu"] >= STABLE_FRAMES:
                script.terms_absent = True               # the menu came with no terms dialog
                state = "jiggle"
        elif state == "terms_wait":
            if seen["menu"] >= STABLE_FRAMES and seen["terms"] == 0:
                state = "jiggle"
        elif state == "menu":
            if seen["menu"] >= STABLE_FRAMES:
                state = "jiggle"
        if state == "jiggle" and now >= next_at:
            script.move("onto" if jiggles % 2 == 0 else "away", OPTIONS_AT if jiggles % 2 == 0 else POINTER_AWAY)
            jiggles += 1
            next_at = time.time() + JIGGLE_STEP_S
            if jiggles >= JIGGLE_MOVES:
                state, next_at = "click_wait", time.time() + CLICK_DELAY_S
        elif state == "click_wait" and now >= next_at:
            script.move("click_onto", OPTIONS_AT)
            time.sleep(PRESS_HOLD_S)
            script.press("click")
            state, effect_deadline = "effect", time.time() + EFFECT_WAIT_S
        elif state == "effect":
            frames, _ = capture.recent(STABLE_FRAMES)
            if effect_deadline and now >= effect_deadline:
                return "effect timeout"
            if len(frames) >= STABLE_FRAMES and not any(looks_like_menu(f) for f in frames):
                time.sleep(TAIL_S)
                return "done"
        time.sleep(TICK_S)
    return "hard limit"


def analyse_frames(frames, times, script, t0):
    """Phase times (seconds after t0) from the captured frames and the script's own log. Rules and their thresholds are the constants above."""
    out = {"frames": len(frames)}
    if not frames:
        return out
    flags_black = [not is_nonblack(f) for f in frames]
    nb = [not b for b in flags_black]
    t, idx = first_run(nb, times, 0, 2)
    out["first_frame"] = None if t is None else t - t0
    terms_t = None
    clicked = getattr(script, "terms_clicked", None)
    if clicked:
        flags = [looks_like_terms(f) for f in frames]
        terms_t, _ = first_run(flags, times, 0)
    out["terms"] = None if terms_t is None else terms_t - t0
    onto = [s for s in script.sent if s["act"] == "move" and s["label"] in ("onto",)]
    first_move = onto[0]["t"] if onto else None
    out["menu"] = out["hover"] = out["click"] = None
    if first_move is None:
        return out
    flags = [looks_like_menu(f) for f in frames]
    t, mi = first_run(flags, times, 0)
    out["menu"] = None if t is None else t - t0
    if clicked:                                   # the dialog is gone: its picture is not there for 3 frames after the click
        after = next((i for i, ti in enumerate(times) if ti >= clicked), 0)
        t, _ = first_run([not looks_like_terms(f) for f in frames], times, after)
        out["terms_closed"] = None if t is None else t - t0
    # Hover: the OPTIONS row gets a light box behind it after a move onto it.
    rises = [hover_signal(f) >= HOVER_LEVEL for f in frames]
    start = next((i for i, ti in enumerate(times) if ti >= first_move), 0)
    th, hi = first_run(rises, times, start, 2)
    out["hover"] = None if th is None else th - t0
    if th is not None:
        sent = [s["t"] for s in onto if s["t"] <= th]
        out["hover_latency"] = th - sent[-1] if sent else None
        out["hover_first_move"] = first_move - t0
    click = [s for s in script.sent if s["act"] == "up" and s["label"] == "click"]
    if click:
        gone = [not f for f in flags]
        s = next((i for i, ti in enumerate(times) if ti >= click[0]["t"]), 0)
        tc, _ = first_run(gone, times, s, 2)
        out["click"] = None if tc is None else tc - t0
        out["click_latency"] = None if tc is None else tc - click[0]["t"]
    return out


def save_key_frames(frames, times, phases, t0, out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    for name in ("first_frame", "terms", "menu", "hover", "click"):
        t = phases.get(name)
        if t is None:
            continue
        i = min(range(len(times)), key=lambda k: abs(times[k] - t0 - t))
        pgm = out_dir / f"{name}.pgm"
        pgm.write_bytes(f"P5 {FRAME_W} {FRAME_H} 255\n".encode() + frames[i].tobytes())
        subprocess.run(["convert", str(pgm), "-scale", "400%", str(out_dir / f"{name}.png")], capture_output=True)
        pgm.unlink()


def audio_streams_of_tree(pid):
    """Sound-server streams owned by the process tree (must be none: the owner's speakers stay silent); read once, with `pactl`."""
    capture = load_module("pzr_capture", ROOT / "tools" / "protocol" / "capture.py")
    return [list(x) for x in capture.audio_streams_of(children_of(pid))]


def run_boot(side, home, cold, display, label, out_dir, keep_frames, hard_limit_s):
    """One boot, start to finish. Returns the record of the run."""
    env = side.display_env(display, home)
    side.prepare(home, cold)
    audio_dir = env.pop("_AUDIO_DIR", None)
    from silence import require_silent_audio
    if side.name == "ours":
        require_silent_audio(env, "startup_menu")
    argv = side.argv(home)
    log_path = out_dir / f"{label}.log"
    capture = Capture(env, display.name, side.capture_mode, side.window_name)
    record = {"label": label, "side": side.name, "cold": cold, "argv": [a for a in argv if "pzr-" not in a][:40]}
    pre = {"load": loadavg(), "heavy": heavy_processes()}
    subprocess.run(["xdotool", "mousemove", *map(str, POINTER_AWAY)], env=env, capture_output=True, timeout=10)   # the pointer of the last boot stays on the display: it would hover OPTIONS at once
    capture.start()
    log = open(log_path, "wb")
    t0 = time.time()
    proc = subprocess.Popen(argv, cwd=side.cwd(), env=env, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    sampler = Sampler(proc.pid)
    sampler.start()
    script = Script(env)
    script.terms_clicked, script.terms_absent = None, False
    try:
        why = phase_script(cold, capture, script, hard_limit_s, t0, lambda: proc.poll() is None)
        record["ended"] = why
        record["audio_streams"] = audio_streams_of_tree(proc.pid)
        record["peak_hwm_mb"] = round(sampler.last_hwm_kb / 1024.0, 1)
    finally:
        sampler.stop()
        capture.stop()
        try:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait(10)
        except (ProcessLookupError, subprocess.TimeoutExpired):
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        log.close()
        if audio_dir:
            shutil.rmtree(audio_dir, ignore_errors=True)
    frames, times = capture.snapshot()
    phases = analyse_frames(frames, times, script, t0)
    phases["window"] = None if capture.window_seen_at is None else capture.window_seen_at - t0
    record["phases"] = phases
    record["stamps"] = side.stamps(log_path.read_text(errors="replace"), t0) if log_path.exists() else {}
    options = side.options_file(home)
    found = re.search(r"^termsOfServiceVersion=(-?\d+)", options.read_text(errors="replace"), re.M) if options.exists() else None
    record["terms_option_at_end"] = found.group(1) if found else None
    record["terms_dialog"] = script.terms_clicked is not None
    record["terms_absent"] = script.terms_absent
    record["script"] = [{**s, "t": round(s["t"] - t0, 4)} for s in script.sent]
    record["capture_segments"] = [{"t": round(s["t"] - t0, 3), "size": s["size"]} for s in capture.segments]
    rows = sampler.rows
    record["cpu_end_s"] = round(rows[-1][2], 2)
    record["rss_peak_mb"] = round(max(r[1] for r in rows) / 1024.0, 1)
    if phases.get("menu") is not None:
        k = min(range(len(rows)), key=lambda i: abs(rows[i][0] - t0 - phases["menu"]))
        record["rss_menu_mb"] = round(rows[k][1] / 1024.0, 1)
        record["cpu_menu_s"] = round(rows[k][2], 2)
    record["state"] = {**pre, "load_end": loadavg(), "heavy_end": heavy_processes()}
    record["run_s"] = round(time.time() - t0, 2)
    if keep_frames or True:
        save_key_frames(frames, times, phases, t0, out_dir / "frames" / label)
    if keep_frames:
        np.savez_compressed(out_dir / "frames" / label / "frames.npz", frames=np.stack(frames), times=np.array(times) - t0)
    return record


# ------------------------------------------------------------------ control boots (no capture)

def run_control(side, home, display, label, out_dir, hard_limit_s):
    """A boot with no frame capture and no pointer script, to see what the capture costs: the stock is timed by the mod's own stamps (first menu
    draw), ours by `--frames 1` (the process leaves after its first presented frame: start to exit)."""
    env = side.display_env(display, home)
    audio_dir = env.pop("_AUDIO_DIR", None)
    argv = side.argv(home) + (["--frames", "1"] if side.name == "ours" else [])
    from silence import require_silent_audio
    if side.name == "ours":
        require_silent_audio(env, "startup_menu")
    log_path = out_dir / f"{label}.log"
    log = open(log_path, "wb")
    t0 = time.time()
    proc = subprocess.Popen(argv, cwd=side.cwd(), env=env, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    sampler = Sampler(proc.pid)
    sampler.start()
    record = {"label": label, "side": side.name, "control": True, "state": {"load": loadavg(), "heavy": heavy_processes()}}
    try:
        if side.name == "ours":
            try:
                proc.wait(hard_limit_s)
            except subprocess.TimeoutExpired:
                pass
            record["exit_s"] = round(time.time() - t0, 3)
            record["ended"] = "exited" if proc.poll() is not None else "hard limit"
        else:
            while time.time() - t0 < hard_limit_s and proc.poll() is None:
                if "menu_tick" in side.stamps(log_path.read_text(errors="replace"), t0):
                    break
                time.sleep(0.01)
            record["stamps"] = side.stamps(log_path.read_text(errors="replace"), t0)
            record["ended"] = "menu stamp" if "menu_tick" in record["stamps"] else "hard limit"
            record["rss_menu_mb"] = round(sampler.sample()[1] / 1024.0, 1)
            record["cpu_menu_s"] = round(sampler.sample()[2], 2)
    finally:
        sampler.stop()
        try:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait(10)
        except (ProcessLookupError, subprocess.TimeoutExpired):
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        log.close()
        if audio_dir:
            shutil.rmtree(audio_dir, ignore_errors=True)
    return record


# ------------------------------------------------------------------ batch

def run_batch(args):
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    install = Path(cfg["install"]["oracle"])
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    out_dir = RESULT_DIR / run_id
    out_dir.mkdir(parents=True)
    scratch = Path(cfg["scratch"]["runs"]) / f"startup-{run_id}"
    scratch.mkdir(parents=True)
    binary_src = Path(args.binary).resolve()
    binary = scratch / "pz-client"
    shutil.copy2(binary_src, binary)
    meta = {"run_id": run_id, "binary": str(binary_src), "binary_mtime": datetime.fromtimestamp(binary_src.stat().st_mtime, timezone.utc).isoformat(),
            "binary_bytes": binary_src.stat().st_size, "rounds": args.rounds, "sides": args.sides, "ours_fresh_options": args.ours_fresh,
            "started": datetime.now(timezone.utc).isoformat(), "host_load_at_start": loadavg(), "zfs": True}
    scr = load_module("pzr_screens_runner", ROOT / "tools" / "oracle" / "screens.py")
    sides = {}
    if "stock" in args.sides:
        sides["stock"] = StockSide(install, scr)
    if "ours" in args.sides:
        sides["ours"] = OursSide(binary, args.ours_fresh)
    lock = take_client_lock(args.lock_wait)
    for sig in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sig, lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))     # the finally below ends the displays and the scratch
    displays, records, controls = {}, [], []
    try:
        meta["quiet_at_start"] = wait_for_quiet(say)
        for name, side in sides.items():
            displays[name] = side.display(scratch)
            say(f"{name} display {displays[name].name}")
        order = [("stock", True), ("ours", True), ("stock", False), ("ours", False)]
        order = [(s, c) for s, c in order if s in sides]
        for r in range(1, args.rounds + 1):
            homes = {n: scratch / f"{n}-{r}" for n in sides}
            for name, cold in order:
                label = f"{name}-{'cold' if cold else 'hot'}-{r}"
                if cold:
                    shutil.rmtree(homes[name], ignore_errors=True)
                    homes[name].mkdir(parents=True)
                rec = run_boot(sides[name], homes[name], cold, displays[name], label, out_dir, args.keep_frames, args.hard_limit)
                rec["round"] = r
                records.append(rec)
                p = rec["phases"]
                say(f"{label}: window {fmt(p.get('window'))} first {fmt(p.get('first_frame'))} terms {fmt(p.get('terms'))} menu {fmt(p.get('menu'))} "
                    f"hover {fmt(p.get('hover'))} click {fmt(p.get('click'))}  rss@menu {rec.get('rss_menu_mb')} MB cpu@menu {rec.get('cpu_menu_s')} s "
                    f"load {rec['state']['load'][0]} heavy {rec['state']['heavy']}  ended: {rec['ended']}")
                (out_dir / "runs.json").write_text(json.dumps({"meta": meta, "runs": records}, indent=1, default=str))
                time.sleep(args.pause)
            if args.control:
                for name in sides:
                    rec = run_control(sides[name], homes[name], displays[name], f"{name}-hot-nocapture-{r}", out_dir, args.hard_limit)
                    rec["round"] = r
                    controls.append(rec)
                    say(f"{rec['label']}: " + (f"exit {rec['exit_s']} s" if name == "ours" else f"menu stamp {fmt(rec['stamps'].get('menu_drawn'))} s") + f"  load {rec['state']['load'][0]}")
                    (out_dir / "runs.json").write_text(json.dumps({"meta": meta, "runs": records, "controls": controls}, indent=1, default=str))
                    time.sleep(args.pause)
        meta["ended"] = datetime.now(timezone.utc).isoformat()
    finally:
        for d in displays.values():
            try:
                d.stop()
            except Exception:
                pass
        release_client_lock(lock)
        shutil.rmtree(scratch, ignore_errors=True)
        (out_dir / "runs.json").write_text(json.dumps({"meta": meta, "runs": records, "controls": controls}, indent=1, default=str))
    print(report_text(meta, records, controls))
    streams = [r["label"] for r in records if r.get("audio_streams")]
    if streams:
        print(f"AUDIO STREAMS SEEN in {streams}: discard this batch")
        return 2
    return 0


def fmt(v):
    return "-" if v is None else f"{v:.2f}"


# ------------------------------------------------------------------ report

PHASES = [("window", "window exists"), ("first_frame", "first non-black frame"), ("terms", "terms dialog shown"), ("terms_closed", "terms dialog gone after the click"),
          ("menu", "main menu drawn (QUIT item visible)"),
          ("hover", "hover effect after pointer move"), ("click", "options screen after click")]


def cell(values):
    s = median_range(values)
    if s is None:
        return "-"
    return f"{s['median']:.2f} ({s['min']:.2f} to {s['max']:.2f})" + ("" if s["n"] == len(values) else f" n={s['n']}/{len(values)}")


def report_text(meta, records, controls=()):
    lines = [f"startup to the main menu, run {meta['run_id']}, {len(records)} boots, binary {meta.get('binary_mtime')}", ""]
    groups = {}
    for r in records:
        groups.setdefault((r["side"], "cold" if r["cold"] else "hot"), []).append(r)
    keys = [k for k in (("stock", "cold"), ("stock", "hot"), ("ours", "cold"), ("ours", "hot")) if k in groups]
    lines.append("seconds from process start, median (min to max)")
    lines.append("| phase | " + " | ".join(f"{s} {c}" for s, c in keys) + " |")
    lines.append("|---|" + "---|" * len(keys))
    for key, title in PHASES:
        lines.append(f"| {title} | " + " | ".join(cell([r["phases"].get(key) for r in groups[k]]) for k in keys) + " |")
    for key, title in (("hover_latency", "hover latency (move to frame)"), ("click_latency", "click latency (release to frame)")):
        lines.append(f"| {title} | " + " | ".join(cell([r["phases"].get(key) for r in groups[k]]) for k in keys) + " |")
    lines.append("")
    lines.append("| process | " + " | ".join(f"{s} {c}" for s, c in keys) + " |")
    lines.append("|---|" + "---|" * len(keys))
    for key, title in (("rss_menu_mb", "resident at the menu, MB"), ("rss_peak_mb", "resident peak (sampled), MB"), ("peak_hwm_mb", "resident high-water mark, MB"),
                       ("cpu_menu_s", "cpu to the menu, s (user+sys)"), ("cpu_end_s", "cpu at the end, s")):
        lines.append(f"| {title} | " + " | ".join(cell([r.get(key) for r in groups[k]]) for k in keys) + " |")
    stamps = [(k, name) for k in keys if k[0] == "stock" for name in ("game_boot", "terms_drawn", "menu_drawn")]
    if stamps:
        lines += ["", "stock, the mod's own clock stamps (s from process start): " + "; ".join(
            f"{k[1]} {name} {cell([r['stamps'].get(name) for r in groups[k]])}" for k, name in stamps)]
    for side_name in ("stock", "ours"):
        rows = [c for c in controls if c["side"] == side_name]
        if not rows:
            continue
        if side_name == "stock":
            lines += ["", "control, stock hot with no capture and no pointer script (the mod's stamp of the first menu draw, s): " + cell([c["stamps"].get("menu_drawn") for c in rows]) +
                      "; same stamp in the captured hot boots: " + cell([r["stamps"].get("menu_drawn") for r in groups.get(("stock", "hot"), [])])]
        else:
            lines += ["", "control, ours hot with --frames 1 and no capture (start to exit, s): " + cell([c.get("exit_s") for c in rows]) +
                      "; first non-black frame in the captured hot boots: " + cell([r["phases"].get("first_frame") for r in groups.get(("ours", "hot"), [])])]
    lines += ["", "per boot: load average at start, compiler processes at start", ]
    for r in records:
        lines.append(f"  {r['label']}: load {r['state']['load'][0]} heavy {r['state']['heavy'] or 'none'}; ended {r['ended']}; terms dialog {r['terms_dialog']}")
    return "\n".join(lines)


def cmd_report(args):
    data = json.loads((Path(args.dir) / "runs.json").read_text())
    print(report_text(data["meta"], data["runs"], data.get("controls", [])))
    return 0


def cmd_reanalyse(args):
    """Applies the current picture rules again to the frames kept by `--keep-frames` and rewrites runs.json."""
    folder = Path(args.dir)
    data = json.loads((folder / "runs.json").read_text())
    for r in data["runs"]:
        kept = folder / "frames" / r["label"] / "frames.npz"
        if not kept.exists():
            continue
        z = np.load(kept)
        script = Script({})
        script.sent = r["script"]
        script.terms_clicked = next((s["t"] for s in r["script"] if s["label"] == "accept"), None)
        window = r["phases"].get("window")
        r["phases"] = {**analyse_frames(list(z["frames"]), list(z["times"]), script, 0.0), "window": window}
    (folder / "runs.json").write_text(json.dumps(data, indent=1, default=str))
    print(report_text(data["meta"], data["runs"], data.get("controls", [])))
    return 0


# ------------------------------------------------------------------ self test

def blank():
    return np.zeros((FRAME_H, FRAME_W), np.uint8)


def self_test():
    f = blank()
    assert not is_nonblack(f) and not looks_like_terms(f) and not looks_like_menu(f)
    f[10:14, 10:20] = 200
    assert is_nonblack(f)
    terms = blank()
    terms[TERMS_SLICES][:, :] = 120
    assert looks_like_terms(terms)
    terms[TERMS_SLICES][:, 6:] = 0
    assert not looks_like_terms(terms)
    menu = blank()
    menu[MENU_SLICES][3:12, 5:15] = 220
    assert looks_like_menu(menu) and not looks_like_terms(menu)
    flags = [False, True, True, False, True, True, True, True]
    times = list(range(len(flags)))
    assert first_run(flags, times, 0, 3) == (4, 4) and first_run(flags, times, 0, 5) == (None, None)
    # analyse_frames on a synthetic boot: black, terms, menu, hover, options screen
    sc = Script({})
    t0, dt = 1000.0, 1 / 60
    seq, now = [], t0
    def add(n, fr):
        nonlocal now
        for _ in range(n):
            seq.append((fr, now)); now += dt
    terms = blank()
    terms[TERMS_SLICES][:, :] = 120
    add(30, blank()); add(30, terms); sc.terms_clicked = now; add(10, blank()); add(60, menu)
    sc.sent = [{"t": now - 0.1, "act": "move", "label": "onto"}]
    hov = menu.copy(); hov[OPTIONS_SLICES] = 90
    add(20, hov); sc.sent.append({"t": now, "act": "up", "label": "click"}); add(10, blank())
    ph = analyse_frames([s[0] for s in seq], [s[1] for s in seq], sc, t0)
    assert abs(ph["first_frame"] - 0.5) < 0.02 and abs(ph["terms"] - 0.5) < 0.05, ph
    assert ph["menu"] is not None and abs(ph["menu"] - (30 + 30 + 10) * dt) < 0.05, ph
    assert ph["hover"] is not None and ph["click"] is not None, ph
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    run = sub.add_parser("run")
    run.add_argument("--rounds", type=int, default=5)
    run.add_argument("--sides", default="stock,ours")
    run.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    run.add_argument("--ours-fresh", action="store_true", help="ours: no options file at all in the cold boot (the client then starts with the terms accepted)")
    run.add_argument("--keep-frames", action="store_true", help="keep every captured frame (npz) of every boot: large")
    run.add_argument("--control", action="store_true", help="after each round also boot each side hot once with no capture (what does the capture cost)")
    run.add_argument("--hard-limit", type=float, default=150.0)
    run.add_argument("--pause", type=float, default=2.0, help="seconds between boots")
    run.add_argument("--lock-wait", type=int, default=1800)
    rep = sub.add_parser("report")
    rep.add_argument("dir")
    rean = sub.add_parser("reanalyse")
    rean.add_argument("dir")
    sub.add_parser("self-test")
    args = ap.parse_args()
    if args.cmd == "self-test":
        return self_test()
    if args.cmd == "report":
        return cmd_report(args)
    if args.cmd == "reanalyse":
        return cmd_reanalyse(args)
    args.sides = args.sides.split(",")
    return run_batch(args)


if __name__ == "__main__":
    sys.exit(main())
