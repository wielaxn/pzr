#!/usr/bin/env python3
"""A private display with a real refresh clock, for measuring what the window client shows when vertical sync paces it.

Xvfb has no vertical blank, so a window client on it is not paced (`jitter.py` there shows passes of 12.7 to 20 ms). This helper runs a
headless gamescope compositor (no window anywhere: its output is memory) at a refresh rate of your choice. gamescope has a vblank timer
at that rate and the client's Vulkan swapchain (Fifo) is released by it, so the loop is paced as a display paces it, on the real GPU.
The helper has the interface of `run_client.Display` (`name`, `stop()`), and `extra_env` that `run_client.client_env` adds to the client's
environment (the XWayland display of the compositor and the compositor's swapchain layer switch).

Isolation: the compositor gets a private runtime folder and the owner's `WAYLAND_DISPLAY` and `DISPLAY` are removed from its
environment, so nothing can appear on the owner's screen. Sound: the compositor's environment has PZR_AUDIO=nosound, the dummy SDL audio
driver and no sound server, and the clients started by the harnesses pass `-nosound`.

    python3 tools/parity/client_window/paced_display.py --probe [--hz 72]     start it, print the display name and the refresh the swapchain sees
"""
import argparse
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

START_WAIT_S = 30
# What the compositor puts in the environment of its one child: the keys a client needs to be drawn through it (and paced by it).
KEPT_KEYS = ("DISPLAY", "ENABLE_GAMESCOPE_WSI", "GAMESCOPE_WAYLAND_DISPLAY", "vk_xwayland_wait_ready", "XDG_CURRENT_DESKTOP")
CHILD = 'env > "$1/child-env"; exec sleep 100000'


def available():
    """None when gamescope can be used, else why not."""
    if shutil.which("gamescope") is None:
        return "gamescope is not installed"
    return None


class PacedDisplay:
    """A headless compositor with a vblank timer of `hz`, and an XWayland display the client's window opens on."""

    def __init__(self, scratch, screen=(1280, 720), hz=60):
        self.hz = hz
        self.scratch = Path(scratch) / f"paced-{hz}"
        self.scratch.mkdir()
        runtime = self.scratch / "runtime"
        runtime.mkdir()
        runtime.chmod(0o700)
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_DISPLAY", "DISPLAY", "PULSE_SINK", "PULSE_SERVER")}
        env.update(XDG_RUNTIME_DIR=str(runtime), PZR_AUDIO="nosound", SDL_AUDIODRIVER="dummy", SDL_VIDEODRIVER="x11",
                   PULSE_SERVER="unix:/nonexistent/pulse", HOME=str(self.scratch / "home"))
        (self.scratch / "home").mkdir()
        argv = ["gamescope", "--backend", "headless", "-w", str(screen[0]), "-h", str(screen[1]), "-W", str(screen[0]),
                "-H", str(screen[1]), "-r", str(hz), "--", "sh", "-c", CHILD, "sh", str(self.scratch)]
        self.log = open(self.scratch / "gamescope.log", "w")
        # A group of its own, so stop() ends the compositor, its XWayland and its child and nothing else.
        self.proc = subprocess.Popen(argv, env=env, stdout=self.log, stderr=subprocess.STDOUT, start_new_session=True)
        marker = self.scratch / "child-env"
        deadline = time.time() + START_WAIT_S
        while not marker.exists():
            if self.proc.poll() is not None or time.time() > deadline:
                self.stop()
                raise RuntimeError(f"gamescope did not start; see {self.scratch / 'gamescope.log'}")
            time.sleep(0.1)
        time.sleep(0.3)
        child = dict(line.split("=", 1) for line in marker.read_text().splitlines() if "=" in line)
        self.extra_env = {key: child[key] for key in KEPT_KEYS if key in child}
        self.extra_env["XDG_RUNTIME_DIR"] = str(runtime)
        self.name = self.extra_env["DISPLAY"]

    def stop(self):
        try:
            os.killpg(self.proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(self.proc.pid, signal.SIGKILL)
            self.proc.wait()
        self.log.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--probe", action="store_true")
    parser.add_argument("--hz", type=int, default=60)
    args = parser.parse_args()
    reason = available()
    if reason:
        print(f"blocked: {reason}")
        return 3
    scratch = tempfile.mkdtemp(prefix="pzr-paced-")
    try:
        display = PacedDisplay(scratch, hz=args.hz)
        print(f"paced display {display.name} at {args.hz} Hz: {display.extra_env}")
        display.stop()
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
