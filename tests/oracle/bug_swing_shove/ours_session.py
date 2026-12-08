#!/usr/bin/env python3
"""Our window client on a private Xvfb for the two owner bug reports (BUG-DOUBLE-SWING, BUG-SHOVE-LOOK), with real X input.

The helper class `Ours` boots the client from the menu to a started game (the window-checks driver `tests/oracle/ui/window_checks_driver.lua`:
`give`, `hold`, `exec`), writes the client's `--position-log` and `--frame-trace` and takes screenshots. The scenarios are in `ours_run.py`.
Silence: `-nosound` in front of `pzr`, `PZR_AUDIO=nosound`, a scratch home and cache, a private Xvfb with `WAYLAND_DISPLAY` removed (run_client.client_env).
The client lock (`.local/client.lock`) is held for the whole run.
"""
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402
import right_click_menus  # noqa: E402
from right_click_menus import take_the_lock  # noqa: E402

DRIVER = ROOT / "tests" / "oracle" / "ui" / "window_checks_driver.lua"
COMMAND_FILE = "window_checks_cmd.txt"
LOG_FILE = "window_checks.log"
NOTE_WAIT_S = 25
PAN_KEY = "F8"         # the key the camera pan (`PanCamera`) is bound to on both sides (not P: the stock binds P to the clothing protection panel); ours takes it with `--set key.pan-camera=F8`


class Ours:
    """One client of ours, started from the menu into a solo game, driven by real X input."""

    def __init__(self, out, binary, window=(1280, 720), position_log=True, extra_argv=(), pan_key=True):
        self.out = Path(out)
        self.out.mkdir(parents=True, exist_ok=True)
        (self.out / "shots").mkdir(exist_ok=True)
        self.scratch = Path(tempfile.mkdtemp(prefix="pzr-bugswing-"))
        self.cache = self.scratch / "cache"
        (self.cache / "Lua").mkdir(parents=True)
        self.display = rc.Display(self.scratch, screen=window)
        self.env = rc.client_env(self.display, self.scratch)
        self.env["PZR_MENU_DRIVER"] = str(DRIVER)
        sets = [self.env.get("PZR_SET", "")]
        if pan_key:
            sets.append(f"key.pan-camera={PAN_KEY.upper()}")
        self.env["PZR_SET"] = "\n".join(s for s in sets if s)
        argv = [str(binary), "-nosound", f"-cachedir={self.cache}", "pzr", "--window", f"{window[0]}x{window[1]}", "--report", str(self.out / "report.json")]
        if position_log:
            argv += ["--position-log", str(self.out / "position.jsonl"), "--frame-trace", str(self.out / "frames.jsonl")]
        argv += list(extra_argv)
        rc.require_silent_audio(self.env, "bug_swing_shove")
        self.argv = argv
        self.client = subprocess.Popen(argv, cwd=ROOT, env=self.env, stdout=open(self.out / "client.log", "w"), stderr=subprocess.STDOUT)
        self.log_path = self.cache / "Lua" / LOG_FILE

    # ------------------------------------------------------------------ the driver's commands
    def lines(self):
        return lg.read_log(self.log_path)

    def ask_lines(self, word, prefix, more_wait=0.7):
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
        return self.ask(f"exec {code}", "exec")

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

    # ------------------------------------------------------------------ real input
    def key(self, name, down):
        rc.xdo(self.env, "keydown" if down else "keyup", name)

    def button(self, n, down):
        rc.xdo(self.env, "mousedown" if down else "mouseup", n)

    def move(self, x, y):
        rc.xdo(self.env, "mousemove", int(x), int(y))

    def shot(self, name):
        path = self.out / "shots" / f"{name}.png"
        lg.screenshot(self.env, path)
        return path

    def stop(self):
        if self.client.poll() is None:
            self.client.terminate()
            try:
                self.client.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.client.kill()
        self.display.stop()
        if self.log_path.exists():
            shutil.copy(self.log_path, self.out / LOG_FILE)
        shutil.rmtree(self.scratch, ignore_errors=True)


LOCK_WAIT_S = 6 * 3600     # the client lock is contended: wait for it


def lock_or_exit():
    right_click_menus.LOCK_WAIT_S = LOCK_WAIT_S
    lock = take_the_lock()
    if lock is None:
        print("blocked: the client lock stayed held")
        raise SystemExit(3)
    return lock
