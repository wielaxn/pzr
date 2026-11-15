"""A lossless video of the game window with the wall clock of every frame, so that the frames of a running game (not a paused one) can be put beside the
per-update rows of the probe (`ms` is the unix time in milliseconds on both).

`Recorder` follows a stock session of tools/oracle/client_motion.py: it waits for the hidden display the runner made (`display.txt` in the client's scratch folder),
the game window, and the first `vsh` row of the probe's output file, then starts `ffmpeg -f x11grab` on that window (60 frames a second, the pts of each frame is the unix
wall clock: `-use_wallclock_as_timestamps 1 -copyts`) writing UT Video (lossless, cheap enough not to fall behind real time) into the run's folder, with the frame list (`showinfo`: frame number and pts) in a text file; it stops
when every wanted scenario has written its `vse` row or the client is gone. `frames()` reads the video back as numpy arrays with their wall clocks.
A private display on both sides (gamescope for the stock, Xvfb for ours): nothing appears on any desktop. Python 3.11+, numpy; ffmpeg and xdotool installed."""
import re
import signal
import subprocess
import threading
import time
from pathlib import Path

import numpy as np

SHOWINFO = re.compile(r"n:\s*(\d+)\s+pts:\s*(\d+)\s+pts_time:([\d.]+)")


def find_window(env):
    out = subprocess.run(["xdotool", "search", "--name", "Zomboid"], env=env, capture_output=True, text=True).stdout.split()
    return out[-1] if out else None


def window_size(env, window):
    text = subprocess.run(["xdotool", "getwindowgeometry", window], env=env, capture_output=True, text=True).stdout
    m = re.search(r"Geometry:\s*(\d+)x(\d+)", text)
    return (int(m.group(1)), int(m.group(2))) if m else None


class Recorder(threading.Thread):
    def __init__(self, scratch_root, started_after, out_path, wanted_scenarios, process, log=print, fps=60):
        super().__init__(daemon=True)
        self.scratch_root, self.started_after, self.out, self.wanted, self.process, self.log, self.fps = scratch_root, started_after, Path(out_path), wanted_scenarios, process, log, fps
        self.stop_flag = threading.Event()
        self.started_unix = None
        self.error = None
        self.client_dir = None          # the runner's client folder of THIS session (from its "scratch profile" line), set by the caller

    def _display(self):
        if self.client_dir is None:
            return None, None
        p = Path(self.client_dir) / "display.txt"
        if p.exists() and p.read_text().strip():
            return p, p.read_text().strip()
        return None, None

    def _wait(self, cond, what, limit=14400):
        t0 = time.time()
        while not self.stop_flag.is_set() and self.process.poll() is None:
            value = cond()
            if value:
                return value
            if time.time() - t0 > limit:
                raise RuntimeError(f"timed out waiting for {what}")
            time.sleep(0.5)
        return None

    def run(self):
        try:
            self._record()
        except Exception as e:      # a recorder must never take the session down
            self.error = repr(e)
            self.log(f"video recorder: {e!r}")

    def _record(self):
        found = self._wait(lambda: self._display()[0], "the runner's display file")
        if not found:
            return
        display_file = found
        env = {"DISPLAY": display_file.read_text().strip(), "PATH": "/usr/sbin:/usr/bin:/bin"}
        window = self._wait(lambda: find_window(env), "the game window")
        out_file = display_file.parent / "Lua" / "pzr_motion_out.txt"

        def first_scenario():
            return out_file.exists() and '"kind":"vsh"' in out_file.read_text(errors="replace")

        if not self._wait(first_scenario, "the first scenario"):
            return
        size = window_size(env, window)
        cmd = ["ffmpeg", "-nostdin", "-y", "-hide_banner", "-loglevel", "info", "-f", "x11grab", "-use_wallclock_as_timestamps", "1", "-framerate", str(self.fps),
               "-video_size", f"{size[0]}x{size[1]}", "-window_id", window, "-i", env["DISPLAY"], "-copyts", "-vf", "showinfo", "-c:v", "utvideo", "-fps_mode", "passthrough", str(self.out)]
        self.started_unix = time.time()
        with open(str(self.out) + ".showinfo.log", "w") as err:
            ff = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=err, env=env)
            self.log(f"video recorder: ffmpeg {ff.pid} on window {window} {size} -> {self.out}")
            try:
                def finished():
                    text = out_file.read_text(errors="replace") if out_file.exists() else ""
                    return text.count('"kind":"vse"') >= self.wanted
                self._wait(finished, "the last scenario", limit=3600)
                time.sleep(2.0)
            finally:
                ff.send_signal(signal.SIGINT)
                try:
                    ff.wait(timeout=60)
                except subprocess.TimeoutExpired:
                    ff.kill()


def frame_times(showinfo_log):
    """[(n, unix seconds)] of the frames in the order of the file."""
    out = []
    for line in Path(showinfo_log).read_text(errors="replace").splitlines():
        m = SHOWINFO.search(line)
        if m:
            out.append((int(m.group(1)), float(m.group(3))))
    return out


def frames(video, size, start_n=0, count=None, crop=None):
    """Yields (n, grey array) for frames of the video from frame start_n. crop = (x, y, w, h) in pixels."""
    vf = ["format=gray"]
    if crop:
        vf.insert(0, f"crop={crop[2]}:{crop[3]}:{crop[0]}:{crop[1]}")
    w, h = (crop[2], crop[3]) if crop else size
    cmd = ["ffmpeg", "-nostdin", "-loglevel", "error", "-i", str(video), "-vf", ",".join(vf), "-f", "rawvideo", "-pix_fmt", "gray", "-"]
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE)
    n = 0
    try:
        while True:
            buf = p.stdout.read(w * h)
            if len(buf) < w * h:
                break
            if n >= start_n:
                yield n, np.frombuffer(buf, np.uint8).reshape(h, w)
            n += 1
            if count is not None and n >= start_n + count:
                break
    finally:
        p.kill()
