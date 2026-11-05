"""Bot processes for the benchmark scenarios that need connected players (tools/protocol/bot.py).

The runner starts N bot processes against the scenario's server, pinned away from the server's cpus, and reads each
bot's status file (JSON lines). A bot is a separate process so its cpu is measured on its own and never counted as the
server's. Standard library only. Stopped by exact pid (SIGTERM so the bot can leave and write a last status, then SIGKILL).
"""
import json
import math
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BOT = ROOT / "tools" / "protocol" / "bot.py"
DEFAULT_CENTER = (10640, 9400)       # Muldraugh, the scenarios' standing place
DEFAULT_SPACING = 150
DEFAULT_BOT_CPUS = "16-19"
LOAD_POLL_S = 1.0
STOP_GRACE_S = 6.0


def grid_positions(count, center, spacing):
    """Standing places for `count` bots: a near-square grid `spacing` tiles apart, centred on `center`. One bot stands at the centre."""
    if count == 1:
        return [center]
    cols = math.ceil(math.sqrt(count))
    rows = math.ceil(count / cols)
    out = []
    for i in range(count):
        col, row = i % cols, i // cols
        out.append((round(center[0] + (col - (cols - 1) / 2) * spacing), round(center[1] + (row - (rows - 1) / 2) * spacing)))
    return out


def last_status(path):
    """The last complete JSON line of a bot's status file, or None."""
    try:
        lines = Path(path).read_text(errors="replace").splitlines()
    except OSError:
        return None
    for line in reversed(lines):
        try:
            return json.loads(line)
        except ValueError:
            continue
    return None


class BotFleet:
    def __init__(self, cfg, port, directory, cpus, nice=0):
        self.count = int(cfg.get("count", 1))
        self.port, self.dir, self.cpus, self.nice = port, Path(directory), cpus, nice
        self.prefix = cfg.get("user_prefix", "benchbot")
        self.center = tuple(cfg.get("center", DEFAULT_CENTER))
        self.spacing = cfg.get("spacing", DEFAULT_SPACING)
        self.stand_at = grid_positions(self.count, self.center, self.spacing) if cfg.get("spread", self.count > 1) else None
        self.min_chunks = int(cfg.get("min_chunks", 81))
        self.procs = []
        self.status_files = []

    def argv(self, i):
        user = f"{self.prefix}{i:02d}"
        a = [sys.executable, str(BOT), "--port", str(self.port), "--user", user, "--forename", f"Bench{i:02d}", "--surname", "Bot",
             "--status-file", str(self.status_files[i]), "--status-every", "2", "--stay", "--quiet"]
        if self.stand_at:
            a += ["--walk-to", f"{self.stand_at[i][0] + 0.5},{self.stand_at[i][1] + 0.5}"]
        return a

    def start(self):
        self.dir.mkdir(parents=True, exist_ok=True)
        cpus = self.cpus

        def pin():
            os.sched_setaffinity(0, set(cpus))
            if self.nice:
                os.nice(self.nice)
        for i in range(self.count):
            self.status_files.append(self.dir / f"bot{i:02d}.jsonl")
            log = open(self.dir / f"bot{i:02d}.log", "wb")
            self.procs.append(subprocess.Popen(self.argv(i), stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT,
                                               preexec_fn=pin))
            time.sleep(0.4)          # stagger the logins (each hashes a password and takes a connection details download)

    def pids(self):
        return [p.pid for p in self.procs]

    def statuses(self):
        return [last_status(f) for f in self.status_files]

    def settled(self, st, i):
        """A bot is settled when it is in the world, has its chunks, is not walking and (if it has a place) stands there."""
        if not st or st.get("phase") != "in_world" or st.get("chunks_loaded", 0) < self.min_chunks:
            return False
        if st.get("chunks_pending", 1) > 0 or st.get("moving") or st.get("target"):
            return False
        if self.stand_at:
            px, py = st["player"][0], st["player"][1]
            return abs(px - self.stand_at[i][0] - 0.5) < 1 and abs(py - self.stand_at[i][1] - 0.5) < 1
        return True

    def wait_settled(self, timeout_s):
        """Block until every bot is settled. Returns (ok, reason)."""
        end = time.monotonic() + timeout_s
        while time.monotonic() < end:
            sts = self.statuses()
            for i, p in enumerate(self.procs):
                if p.poll() is not None:
                    return False, f"bot {i} exited with {p.returncode}: {self.tail_log(i)}"
            if all(self.settled(st, i) for i, st in enumerate(sts)):
                return True, ""
            time.sleep(LOAD_POLL_S)
        pending = [i for i, st in enumerate(self.statuses()) if not self.settled(st, i)]
        return False, f"bots {pending} were not settled after {timeout_s} s: {[self.statuses()[i] and self.statuses()[i].get('phase') for i in pending][:5]}"

    def tail_log(self, i):
        try:
            return (self.dir / f"bot{i:02d}.log").read_text(errors="replace").strip().splitlines()[-1][:160]
        except (OSError, IndexError):
            return ""

    def alive(self):
        return sum(1 for p in self.procs if p.poll() is None)

    def stop(self):
        for p in self.procs:
            if p.poll() is None:
                try:
                    p.send_signal(signal.SIGTERM)
                except ProcessLookupError:
                    pass
        end = time.monotonic() + STOP_GRACE_S
        for p in self.procs:
            try:
                p.wait(max(end - time.monotonic(), 0.1))
            except subprocess.TimeoutExpired:
                p.kill()
        for p in self.procs:
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                pass
