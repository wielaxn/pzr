#!/usr/bin/env python3
"""The memory probe of the window client (queue task MEM1): resident memory over time through a whole session, the Lua heap, video memory, and the
allocator's own counts, in one command.

    python3 tools/perf/mem_probe.py run [--out DIR] [--games 2] [--malloc-watch] [--heaptrack] [--stop-after PHASE] [--env K=V] [--preload LIB]
    python3 tools/perf/mem_probe.py report DIR          # the tables again from a finished run's files

`run` starts the release client (`pz-client -nosound`, the stock's own start: the main menu) on a private Xvfb with a scratch cache and home (through the
helpers of tools/parity/client_window/run_client.py: no window on any desktop, silent audio, `WAYLAND_DISPLAY` removed; never Steam, never `~/Zomboid`),
under the client lock. A driver of the menu's Lua (tests/oracle/ui/mem_probe_driver.lua, public Lua API) plays Play, and the harness sends real X input.
The phases, in order (a name after `--stop-after` ends the run there):

  launch         process start to the main menu drawn
  menu_idle      the menu left alone for 30 s (the title sequence plays; the owner's 900 MB peak and its fall sit here)
  loading        Play to the click that ends the loading screen (the world build, the loading screen's intro)
  world_settle   10 s after the click (the first pictures of the world)
  still          the player stands still for 60 s
  walk           legs of a growing square, the walk keys only (30 s)
  run            the same with Left Shift held (30 s)
  sprint         the same with Left Alt held (45 s)
  zoom           the wheel in three steps and out six, two seconds apart (20 s)
  still_after    standing still again (20 s)
  menu_return    exit to the menu, then 20 s there (with `--games 2` a second game follows: Play again, 20 s still, exit again: the second menu_return)

Samples, every 100 ms, from /proc/PID/status: VmRSS, VmHWM, RssAnon, RssFile, RssShmem, VmSwap, Threads; every 500 ms the proportional set size
(smaps_rollup); every second video memory (nvidia-smi per process when the GPU is an Nvidia one, the drm fdinfo counters otherwise), and the Lua heap
(the driver writes it from inside the VM, with no collection). At every phase end the driver also runs a full collection and counts the Lua tables
(`gc` and `census` words), and the probe writes the biggest mappings of the process. Whenever the resident set sets a new high by 80 MB or more
a snapshot of the biggest mappings is written too (peaks.json), to say what a peak is made of.

`--malloc-watch` preloads tools/perf/mallocwatch.c (built into .local/mem/): the C allocator's in-use, free and mapped bytes ten times a second, to tell
live data from freed memory the allocator did not return. `--heaptrack` runs the client under heaptrack (slow: three to five times; its peak is the run's
peak, so pair it with `--stop-after`); the analysis is printed with heaptrack_print into heaptrack.txt. `--preload LIB` and `--env K=V` (repeatable)
set a what-if: another allocator (libjemalloc.so), `MALLOC_ARENA_MAX=2`, `MALLOC_TRIM_THRESHOLD_=...`.

Output in `.local/mem/<run-id>/`: samples.csv, gpu.csv, lua_heap.csv, malloc.csv (with --malloc-watch), phases.json, peaks.json, result.json, report.md (a table per phase:
start, peak, end, growth per 10 s). Exit status 0 when the run completed, 3 when blocked (a tool, the install or the client lock is missing), 1 on a failure.
"""
import argparse
import csv
import fcntl
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import run_client as rc  # noqa: E402  (private display, silent environment, window wait)
import live_game as lg  # noqa: E402  (the loading-screen click and the log waits)

OUT_ROOT = ROOT / ".local" / "mem"
DRIVER = ROOT / "tests" / "oracle" / "ui" / "mem_probe_driver.lua"
MALLOC_WATCH_SO = OUT_ROOT / "libmallocwatch.so"
MALLOC_WATCH_C = HERE / "mallocwatch.c"
CLIENT_BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
KB = 1024.0
SAMPLE_S = 0.1
ROLLUP_S = 0.5
GPU_S = 1.0
PEAK_STEP_MB = 80.0
PEAK_MIN_GAP_S = 2.0
PEAK_SNAPSHOT_CAP = 30
TOP_MAPPINGS = 14
TOP_ANON = 8
LOCK_WAIT_S = 600
# Hard limits (owner rule 2026-11-14, after a run without them used all the swap of the machine). The whole probe runs in one cgroup scope and the client in
# a second one inside it, both with no swap; `--cap-mb` can lower the client's cap, never raise it or remove it. The in-probe watchdog kills the client's process
# group at WATCHDOG_RSS_MB resident or a growth of WATCHDOG_STEP_MB within one second, or when the machine has less than WATCHDOG_AVAILABLE_MB available.
PROBE_CAP = "4G"
CLIENT_CAP_MB = 3072
CLIENT_HIGH_MB = 2560
WATCHDOG_RSS_MB = 2500.0
WATCHDOG_STEP_MB = 500.0
WATCHDOG_STEP_FROM_MB = 1500.0   # the start-up of the client itself grows 540 MB in a second below 1 GB (measured); the growth rule counts from here
WATCHDOG_AVAILABLE_MB = 4096.0
SCOPED_ENV = "PZR_MEMPROBE_SCOPED"
HEAP_NOTE_WAIT_S = 20
SHIFT, ALT = "Shift_L", "Alt_L"

PHASE_ORDER = ["launch", "menu_idle", "loading", "world_settle", "still", "walk", "run", "sprint", "zoom", "still_after", "menu_return"]
MENU_IDLE_S, SETTLE_S, STILL_S, WALK_S, RUN_S, SPRINT_S, ZOOM_S, STILL_AFTER_S, MENU_RETURN_S, SECOND_GAME_S = 30, 10, 60, 30, 30, 45, 20, 20, 20, 20
LEG_S = 3.0           # the first leg of the walk's growing square; leg k lasts LEG_S * (1 + k // 2)
MIB = 1024 * 1024


def available_mb():
    """MemAvailable of the machine in MB, or None."""
    try:
        for line in Path("/proc/meminfo").read_text().splitlines():
            if line.startswith("MemAvailable:"):
                return int(line.split()[1]) / KB
    except OSError:
        pass
    return None


def read_status(pid):
    """The status fields the probe keeps, in MB (threads as a count), or None when the process is gone."""
    try:
        text = Path(f"/proc/{pid}/status").read_text()
    except OSError:
        return None
    wanted = {"VmRSS": "rss", "VmHWM": "hwm", "RssAnon": "anon", "RssFile": "file", "RssShmem": "shmem", "VmSwap": "swap", "Threads": "threads"}
    row = {}
    for line in text.splitlines():
        name, _, rest = line.partition(":")
        if name in wanted:
            number = float(rest.split()[0])
            row[wanted[name]] = number if name == "Threads" else number / KB
    row.update(read_faults_and_cpu(pid))
    return row if "rss" in row else None   # a process that is exiting has no resident figure


def read_faults_and_cpu(pid):
    """The process's minor page faults so far and its user and system cpu time in clock ticks, from /proc/PID/stat (nothing when unreadable)."""
    try:
        text = Path(f"/proc/{pid}/stat").read_text()
    except OSError:
        return {}
    fields = text.rpartition(")")[2].split()
    try:
        return {"minflt": int(fields[7]), "utime": int(fields[11]), "stime": int(fields[12])}
    except (IndexError, ValueError):
        return {}


def read_rollup(pid):
    """Pss and Private_Dirty of the process in MB."""
    out = {}
    try:
        for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines():
            name, _, rest = line.partition(":")
            if name in ("Pss", "Private_Dirty", "Pss_Anon", "Pss_File", "Pss_Shmem"):
                out[name.lower()] = int(rest.split()[0]) / KB
    except OSError:
        pass
    return out


MAP_HEADER = re.compile(r"^([0-9a-f]+)-([0-9a-f]+) (\S+) \S+ \S+ \S+\s*(.*)$")


def read_mappings(pid):
    """The mappings of the process with size and resident kB: [{path, size_kb, rss_kb, pss_kb, anon_kb, perms}]."""
    maps, current = [], None
    try:
        text = Path(f"/proc/{pid}/smaps").read_text()
    except OSError:
        return maps
    for line in text.splitlines():
        header = MAP_HEADER.match(line)
        if header:
            low, high, perms, path = int(header[1], 16), int(header[2], 16), header[3], header[4].strip()
            current = {"path": path or "[anon]", "size_kb": (high - low) // 1024, "rss_kb": 0, "pss_kb": 0, "anon_kb": 0, "perms": perms}
            maps.append(current)
        elif current is not None:
            name, _, rest = line.partition(":")
            key = {"Rss": "rss_kb", "Pss": "pss_kb", "Anonymous": "anon_kb"}.get(name)
            if key:
                current[key] = int(rest.split()[0])
    return maps


def summarise_mappings(maps):
    """The biggest holders of resident memory: files and kinds grouped by path (MB), and the biggest single anonymous maps."""
    groups = {}
    for m in maps:
        key = os.path.basename(m["path"]) if m["path"].startswith("/") else m["path"]
        g = groups.setdefault(key, {"rss_mb": 0.0, "pss_mb": 0.0, "maps": 0})
        g["rss_mb"] += m["rss_kb"] / KB
        g["pss_mb"] += m["pss_kb"] / KB
        g["maps"] += 1
    top = sorted(groups.items(), key=lambda kv: -kv[1]["rss_mb"])[:TOP_MAPPINGS]
    anon = sorted((m for m in maps if m["path"] in ("[anon]", "[heap]") and m["rss_kb"]), key=lambda m: -m["rss_kb"])[:TOP_ANON]
    return {"groups": [{"name": k, **{n: round(v, 1) if isinstance(v, float) else v for n, v in g.items()}} for k, g in top],
            "anon_maps": [{"size_mb": round(m["size_kb"] / KB, 1), "rss_mb": round(m["rss_kb"] / KB, 1), "perms": m["perms"]} for m in anon],
            "total_rss_mb": round(sum(m["rss_kb"] for m in maps) / KB, 1)}


def gpu_vendor():
    """`nvidia` when nvidia-smi answers, else `drm` (fdinfo counters), else none."""
    if shutil.which("nvidia-smi"):
        done = subprocess.run(["nvidia-smi", "-L"], capture_output=True, text=True)
        if done.returncode == 0 and done.stdout.strip():
            return "nvidia"
    return "drm"


def nvidia_process_mb(pid):
    """Video memory of the process and of the whole GPU in MB through nvidia-smi: (process or None, total used or None).
    The process figure comes from the compute listing or the full query's process list (graphics contexts show there)."""
    total = None
    done = subprocess.run(["nvidia-smi", "--query-gpu=memory.used", "--format=csv,noheader,nounits"], capture_output=True, text=True)
    if done.returncode == 0 and done.stdout.strip():
        total = float(done.stdout.split()[0])
    mine = None
    done = subprocess.run(["nvidia-smi", "-q", "-x"], capture_output=True, text=True)
    if done.returncode == 0:
        for block in re.findall(r"<process_info>(.*?)</process_info>", done.stdout, re.S):
            if re.search(rf"<pid>{pid}</pid>", block):
                used = re.search(r"<used_memory>(\d+)", block)
                if used:
                    mine = (mine or 0.0) + float(used.group(1))
    return mine, total


def drm_process_mb(pid):
    """Video memory of the process from the drm fdinfo counters (amdgpu, Intel), summed over the open device files, or None."""
    total, seen = 0.0, False
    try:
        for fd in os.listdir(f"/proc/{pid}/fdinfo"):
            for line in Path(f"/proc/{pid}/fdinfo/{fd}").read_text().splitlines():
                m = re.match(r"drm-(?:total|memory)-(?:vram\d*|local\d*)\s*:\s*(\d+)\s*(\w*)", line)
                if m:
                    seen = True
                    unit = {"KiB": KB, "MiB": MIB / KB, "": 1 / KB}.get(m[2], KB)
                    total += int(m[1]) * unit / KB
    except OSError:
        pass
    return total if seen else None


class Sampler:
    """Reads the client's memory on its own threads; `phase` is the label the main thread keeps current."""

    def __init__(self, pid, t0, out_dir, group):
        self.pid, self.t0, self.out_dir, self.group = pid, t0, out_dir, group
        self.phase = "launch"
        self.rows, self.gpu_rows, self.peaks = [], [], []
        self.stop = threading.Event()
        self.vendor = gpu_vendor()
        self.threads = [threading.Thread(target=self._status_loop, daemon=True), threading.Thread(target=self._gpu_loop, daemon=True)]
        self.last_peak_rss, self.last_peak_t, self.high = 0.0, -99.0, 0.0
        self.lock = threading.Lock()
        self.growth_rule = True   # the one-second growth rule; `--no-growth-rule` leaves the 2.5 GB limit and the machine check
        self.gdb_at_mb = 0        # the size at which the client under gdb is stopped for its backtraces
        self.gdb_sent = False
        self.tripped = None       # the watchdog's reason when it killed the client
        self.recent = []          # (t, rss) of the last second

    def start(self):
        for t in self.threads:
            t.start()

    def finish(self):
        self.stop.set()
        for t in self.threads:
            t.join(timeout=5)

    def _status_loop(self):
        next_rollup, rollup = 0.0, {}
        while not self.stop.is_set():
            t = time.monotonic() - self.t0
            status = read_status(self.pid)
            if status is None:
                return
            if t >= next_rollup:
                rollup, next_rollup = read_rollup(self.pid), t + ROLLUP_S
            with self.lock:
                self.rows.append({"t": round(t, 3), "phase": self.phase, **status, **rollup, "foot": status["rss"] + status.get("swap", 0.0)})
            self._watchdog(t, status["rss"])
            self._maybe_snapshot_peak(t, status["rss"])
            time.sleep(SAMPLE_S)

    def _watchdog(self, t, rss):
        """Kills the client's process group when its resident set is over WATCHDOG_RSS_MB, grew by WATCHDOG_STEP_MB in one second, or the machine runs short."""
        self.recent = [(u, r) for u, r in self.recent if t - u <= 1.0] + [(t, rss)]
        if self.gdb_at_mb and rss > self.gdb_at_mb and not self.gdb_sent:
            self.gdb_sent = True
            print(f"  gdb stop at resident {rss:.0f} MB, phase {self.phase}", flush=True)
            os.kill(self.group, signal.SIGINT)   # the probe's child is gdb: it stops the client, prints the backtraces and kills it
            self.tripped = f"stopped under gdb at resident {rss:.0f} MB in phase {self.phase} (backtraces in client.log)"
            return
        available = available_mb()
        reason = None
        if rss > WATCHDOG_RSS_MB:
            reason = f"resident {rss:.0f} MB is over {WATCHDOG_RSS_MB:.0f} MB"
        elif self.growth_rule and rss > WATCHDOG_STEP_FROM_MB and rss - min(r for _, r in self.recent) > WATCHDOG_STEP_MB:
            reason = f"resident grew {rss - min(r for _, r in self.recent):.0f} MB in one second (now {rss:.0f} MB)"
        elif available is not None and available < WATCHDOG_AVAILABLE_MB:
            reason = f"the machine has {available:.0f} MB available (client resident {rss:.0f} MB)"
        if reason and self.tripped is None or reason and self.gdb_sent and rss > WATCHDOG_RSS_MB:
            self.tripped = f"watchdog at t={t:.1f} s in phase {self.phase}: {reason}"
            print(f"  {self.tripped}; killing the client", flush=True)
            self.peaks.append({"t": round(t, 2), "phase": self.phase, "rss_mb": round(rss, 1), "at_kill": True, **summarise_mappings(read_mappings(self.pid))})
            try:
                os.killpg(self.group, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass

    def _maybe_snapshot_peak(self, t, rss):
        if rss <= self.high:
            return
        self.high = rss
        if rss - self.last_peak_rss >= PEAK_STEP_MB and t - self.last_peak_t >= PEAK_MIN_GAP_S and len(self.peaks) < PEAK_SNAPSHOT_CAP:
            self.last_peak_rss, self.last_peak_t = rss, t
            self.peaks.append({"t": round(t, 2), "phase": self.phase, "rss_mb": round(rss, 1), **summarise_mappings(read_mappings(self.pid))})

    def _gpu_loop(self):
        while not self.stop.is_set():
            t = time.monotonic() - self.t0
            if self.vendor == "nvidia":
                mine, total = nvidia_process_mb(self.pid)
            else:
                mine, total = drm_process_mb(self.pid), None
            with self.lock:
                self.gpu_rows.append({"t": round(t, 2), "phase": self.phase, "process_mb": mine, "gpu_used_mb": total})
            self.stop.wait(GPU_S)

    def snapshot_now(self, label):
        return {"label": label, "t": round(time.monotonic() - self.t0, 2), **summarise_mappings(read_mappings(self.pid))}


def write_csv(path, rows, fields):
    with open(path, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, extrasaction="ignore")
        w.writeheader()
        w.writerows(rows)


def slope_per_10s(points):
    """Least-squares growth in MB per 10 s over (t, mb) points; 0 for fewer than 3 points or a flat time axis."""
    n = len(points)
    if n < 3:
        return 0.0
    mt, mv = sum(p[0] for p in points) / n, sum(p[1] for p in points) / n
    den = sum((p[0] - mt) ** 2 for p in points)
    return 0.0 if den == 0 else 10.0 * sum((p[0] - mt) * (p[1] - mv) for p in points) / den


def phase_table(rows, phases, gpu_rows, lua_by_phase):
    """Per phase: start, peak, end, growth per 10 s of the footprint (resident plus swapped out: a machine under memory pressure moves pages to swap
    and the resident set falls though the program still holds them), the resident set at the end, the swap, the high-water mark, anon and file shares."""
    table = []
    for name, (t_start, t_end) in phases.items():
        span = [r for r in rows if t_start <= r["t"] <= t_end]
        if not span:
            continue
        rss = [(r["t"], r["foot"]) for r in span]
        last = span[-1]
        gpu = [g for g in gpu_rows if t_start <= g["t"] <= t_end and g.get("process_mb") is not None]
        row = {"phase": name, "t_start": round(t_start, 1), "t_end": round(t_end, 1), "seconds": round(t_end - t_start, 1),
               "start_mb": round(span[0]["foot"], 0), "peak_mb": round(max(r["foot"] for r in span), 0), "end_mb": round(last["foot"], 0),
               "growth_per_10s_mb": round(slope_per_10s(rss), 1), "rss_end_mb": round(last["rss"], 0), "swap_end_mb": round(last.get("swap", 0), 0),
               "rss_peak_mb": round(max(r["rss"] for r in span), 0), "hwm_end_mb": round(last["hwm"], 0),
               "anon_end_mb": round(last.get("anon", 0), 0), "file_end_mb": round(last.get("file", 0), 0), "shmem_end_mb": round(last.get("shmem", 0), 0)}
        if gpu:
            row["gpu_proc_end_mb"] = round(gpu[-1]["process_mb"], 0)
            row["gpu_proc_peak_mb"] = round(max(g["process_mb"] for g in gpu), 0)
        if name in lua_by_phase:
            row.update(lua_by_phase[name])
        table.append(row)
    return table


def read_lua_heap(cache, t0_epoch):
    """The driver's heap log as (t since the probe's start, state, MB); the stamp is the VM's clock in ms (checked to be the epoch's)."""
    path = cache / "Lua" / "lua_heap.csv"
    out = []
    if not path.exists():
        return out
    for line in path.read_text().splitlines():
        parts = line.split(",")
        if len(parts) == 3:
            try:
                out.append({"t": round(int(parts[0]) / 1000.0 - t0_epoch, 2), "state": parts[1], "kb": float(parts[2]), "mb": round(float(parts[2]) / KB, 2)})
            except ValueError:
                pass
    return out


def read_driver_log(cache):
    path = cache / "Lua" / "mem_probe.log"
    return path.read_text().splitlines() if path.exists() else []


def gc_result(cache, label):
    """(heap before, heap after a full collection, in MB) from the driver's `gc LABEL before after` line, or None."""
    for line in reversed(read_driver_log(cache)):
        parts = line.split()
        if len(parts) == 4 and parts[0] == "gc" and parts[1] == label:
            return round(float(parts[2]) / KB, 1), round(float(parts[3]) / KB, 1)
    return None


def census_result(cache, label):
    for line in reversed(read_driver_log(cache)):
        parts = line.split()
        if len(parts) == 5 and parts[0] == "census" and parts[1] == label:
            return {"tables": int(parts[2]), "keys": int(parts[3]), "globals": int(parts[4])}
    return None


def send(cache, word):
    (cache / "Lua" / "probe_cmd.txt").write_text(word + "\n")


def ask_lua(cache, word, wait_for_prefix_label, kind):
    """Writes a word for the driver and waits until its answer line is in the log (the driver looks every 30 frames)."""
    send(cache, word)
    deadline = time.time() + HEAP_NOTE_WAIT_S
    while time.time() < deadline:
        if (gc_result(cache, wait_for_prefix_label) if kind == "gc" else census_result(cache, wait_for_prefix_label)):
            return
        time.sleep(0.2)


class Run:
    def __init__(self, args, out):
        self.args, self.out = args, out
        self.phases, self.marks, self.lua_after_gc, self.snapshots = {}, {}, {}, []
        self.in_phase = None

    def begin(self, name):
        self.end()
        self.in_phase = name
        self.sampler.phase = name
        self.marks[name] = [time.monotonic() - self.t0, None]
        print(f"  phase {name} ...", flush=True)

    def end(self):
        if self.in_phase:
            self.marks[self.in_phase][1] = time.monotonic() - self.t0
            self.in_phase = None

    def hold(self, seconds, what=None):
        """Waits `seconds`, stopping early only when the client died."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if self.client.poll() is not None:
                raise RuntimeError(self.sampler.tripped or f"the client exited with {self.client.returncode} during {what or self.in_phase}")
            time.sleep(0.2)

    def lua_checkpoint(self, label):
        """A full collection and a table census in the Lua VM, then the biggest mappings; the answer goes to lua_after_gc under the phase name."""
        if self.args.checkpoints != "none":
            ask_lua(self.cache, f"gc {label}", label, "gc")
        if self.args.checkpoints == "all":
            ask_lua(self.cache, f"census {label}", label, "census")
        result = gc_result(self.cache, label)
        census = census_result(self.cache, label)
        entry = {}
        if result:
            entry.update(lua_mb_before_gc=result[0], lua_mb_after_gc=result[1])
        if census:
            entry.update(lua_tables=census["tables"], lua_keys=census["keys"])
        self.lua_after_gc[label] = entry
        self.snapshots.append(self.sampler.snapshot_now(label))

    def stop_here(self, phase):
        return self.args.stop_after == phase


def keys_for_legs(extra, seconds, run):
    """The walk keys of a growing square (W then D then S then A, legs 1, 1, 2, 2, 3, 3 ... times LEG_S) with `extra` (a modifier key or None) held, for `seconds`."""
    env, order = run.env, ["w", "d", "s", "a"]
    end, leg = time.monotonic() + seconds, 0
    while time.monotonic() < end:
        length = min(LEG_S * (1 + leg // 2), end - time.monotonic())
        key = order[leg % 4]
        rc.xdo(env, "keydown", key)
        if extra:
            rc.xdo(env, "keydown", extra)
        run.hold(length)
        if extra:
            rc.xdo(env, "keyup", extra)
        rc.xdo(env, "keyup", key)
        leg += 1
        time.sleep(0.1)


def zoom_phase(run):
    """The wheel in three steps and out six, two seconds apart; the player stands still."""
    for button in (4, 4, 4, 5, 5, 5, 5, 5, 5):
        rc.xdo(run.env, "click", button)
        run.hold(2.0)


def play_one_game(run, game, first):
    cache, env, client, log_path = run.cache, run.env, run.client, run.log_path
    if not first:
        lg.wait_for(log_path, "menu", game, f"the menu ({game})", client)
        time.sleep(1.0)
    send(cache, "play")
    run.begin("loading" if first else f"loading_{game}")
    lg.wait_for(log_path, "loading", game, f"the loading screen ({game})", client)
    lg.wait_for(log_path, "build_done", game, f"the end of the build ({game})", client)
    lg.click_to_end_the_loading_screen(env, client, log_path, game)
    return True


WINDOW_WAIT_S = 120


def wait_for_window(env, client):
    """Waits for the client's window (a loaded machine and heaptrack make the start slow; one slow `xdotool` call is tried again)."""
    deadline = time.time() + WINDOW_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} before it opened a window")
        try:
            found = rc.xdo(env, "search", "--name", rc.WINDOW_NAME, check=False, timeout=30)
        except subprocess.TimeoutExpired:
            continue
        if found.stdout.split():
            time.sleep(rc.INPUT_SETTLE_S)
            return
        time.sleep(0.2)
    raise RuntimeError("no window appeared")


def drive(run):
    args, cache, env, client, log_path = run.args, run.cache, run.env, run.client, run.log_path
    wait_for_window(env, client)
    run.begin("launch")
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    run.begin("menu_idle")
    run.hold(MENU_IDLE_S)
    run.lua_checkpoint("menu_idle")
    if run.stop_here("menu_idle"):
        return
    play_one_game(run, 1, True)
    if run.stop_here("loading_no_census"):
        return
    run.lua_checkpoint("loading")
    if run.stop_here("loading"):
        return
    run.begin("world_settle")
    run.hold(SETTLE_S)
    if run.stop_here("world_settle"):
        return
    run.begin("still")
    run.hold(STILL_S)
    run.lua_checkpoint("still")
    if run.stop_here("still"):
        return
    for name, extra, seconds in (("walk", None, WALK_S), ("run", SHIFT, RUN_S), ("sprint", ALT, SPRINT_S)):
        run.begin(name)
        keys_for_legs(extra, seconds, run)
        run.lua_checkpoint(name)
        if run.stop_here(name):
            return
    run.begin("zoom")
    zoom_phase(run)
    run.begin("still_after")
    run.hold(STILL_AFTER_S)
    run.lua_checkpoint("still_after")
    for game in range(1, args.games + 1):
        send(cache, "exit")
        run.begin("menu_return" if game == 1 else "menu_return_2")
        lg.wait_for(log_path, "menu", game + 1, f"the menu after game {game}", client)
        run.hold(MENU_RETURN_S)
        run.lua_checkpoint("menu_return" if game == 1 else "menu_return_2")
        if game < args.games:
            play_one_game(run, game + 1, False)
            run.begin("second_game_still")
            run.hold(SECOND_GAME_S)
            run.lua_checkpoint("second_game_still")


def start_client(run):
    args = run.args
    binary = Path(args.binary)
    scratch_binary = run.scratch / "pz-client"
    shutil.copy2(binary, scratch_binary)   # the run measures one build even if another agent builds meanwhile
    argv = [str(scratch_binary), "-nosound", f"-cachedir={run.cache}", "pzr", "--position-log", str(run.out / "position.jsonl"), "--report", str(run.out / "report.json")]
    argv += args.client_arg
    env = dict(run.env)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    if args.malloc_watch:
        env["LD_PRELOAD"] = ":".join(p for p in (str(MALLOC_WATCH_SO), env.get("LD_PRELOAD", "")) if p)
        env["PZR_MEMPROBE_MALLOC"] = str(run.out / "malloc.csv")
    if args.gpu_report:
        env["PZR_GPU_REPORT"] = str(run.out / "gpu_report.jsonl")
    if args.preload:
        env["LD_PRELOAD"] = ":".join(p for p in (args.preload, env.get("LD_PRELOAD", "")) if p)
    for pair in args.env:
        key, _, value = pair.partition("=")
        env[key] = value
    run.env = env
    if args.heaptrack:
        argv = ["heaptrack", "-r", "-o", str(run.out / "heaptrack"), *argv]
    if args.gdb_at_mb:
        argv = ["gdb", "-q", "-batch", "-ex", "set pagination off", "-ex", "set print thread-events off", "-ex", "run", "-ex", "thread apply all bt 22", "-ex", "kill", "--args", *argv]
    cap = min(args.cap_mb, CLIENT_CAP_MB)
    rc.require_silent_audio(env, "mem_probe")
    # systemd-run needs the caller's own environment to reach the user manager; the client gets its private one through `env -i`.
    scope = ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={cap}M", "-p", f"MemoryHigh={min(CLIENT_HIGH_MB, cap * 5 // 6)}M", "-p", "MemorySwapMax=0", "--",
             "env", "-i", *[f"{k}={v}" for k, v in env.items()]]
    return subprocess.Popen([*scope, *argv], cwd=ROOT, stdout=open(run.out / "client.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)


def find_client_pid(popen, heaptrack):
    """The pid of the client process (under heaptrack the child of the wrapper script)."""
    if not heaptrack:
        return popen.pid
    deadline = time.time() + 30
    while time.time() < deadline:
        found = subprocess.run(["pgrep", "-x", "pz-client"], capture_output=True, text=True).stdout.split()
        for pid in found:
            try:
                parent = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[1]
            except OSError:
                continue
            if int(parent) == popen.pid or Path(f"/proc/{parent}/cmdline").exists() and b"heaptrack" in Path(f"/proc/{parent}/cmdline").read_bytes():
                return int(pid)
        time.sleep(0.2)
    return popen.pid


def acquire_lock():
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return lock
        except BlockingIOError:
            if time.time() > deadline:
                return None
            time.sleep(2)


def enter_probe_scope():
    """Re-runs this command inside a cgroup scope with a memory cap and no swap (unless it is already in one); never returns when it re-runs."""
    if os.environ.get(SCOPED_ENV):
        return
    if shutil.which("systemd-run") is None:
        print("blocked: systemd-run is not there: the probe does not run without a memory cap")
        sys.exit(3)
    env = dict(os.environ, **{SCOPED_ENV: "1"})
    os.execvpe("systemd-run", ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={PROBE_CAP}", "-p", "MemorySwapMax=0", "--", sys.executable, *sys.argv], env)


def command_run(args):
    enter_probe_scope()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    if args.heaptrack and shutil.which("heaptrack") is None:
        print("blocked: heaptrack is not installed")
        return 3
    if not Path(args.binary).exists():
        print(f"blocked: no client binary at {args.binary} (cd crates && cargo build --release -p pz-client)")
        return 3
    if args.malloc_watch:
        OUT_ROOT.mkdir(parents=True, exist_ok=True)
        built = subprocess.run(["gcc", "-shared", "-fPIC", "-O2", "-o", str(MALLOC_WATCH_SO), str(MALLOC_WATCH_C), "-lpthread"], capture_output=True, text=True)
        if built.returncode != 0:
            print(f"blocked: mallocwatch.c did not build: {built.stderr}")
            return 3
    out = Path(args.out) if args.out else OUT_ROOT / time.strftime("%Y%m%dT%H%M%S")
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    lock = acquire_lock()
    if lock is None:
        print("blocked: the client lock stayed held")
        return 3
    run = Run(args, out)
    (OUT_ROOT / "scratch").mkdir(parents=True, exist_ok=True)
    run.scratch = Path(tempfile.mkdtemp(prefix="run-", dir=OUT_ROOT / "scratch"))   # on the disk: /tmp is memory
    run.cache = run.scratch / "cache"
    (run.cache / "Lua").mkdir(parents=True)
    display = rc.Display(run.scratch)
    run.env = rc.client_env(display, run.scratch)
    run.log_path = run.cache / "Lua" / "mem_probe.log"
    result = {"binary": str(args.binary), "binary_mtime": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(Path(args.binary).stat().st_mtime)),
              "options": {k: v for k, v in vars(args).items() if k != "func"}, "status": "ok"}
    status = 0
    run.client = start_client(run)
    run.t0 = time.monotonic()
    t0_epoch = time.time()
    run.sampler = Sampler(find_client_pid(run.client, args.heaptrack or bool(args.gdb_at_mb)), run.t0, out, run.client.pid)
    run.sampler.gdb_at_mb = args.gdb_at_mb
    run.sampler.growth_rule = not args.no_growth_rule
    run.sampler.start()
    try:
        drive(run)
    except Exception as error:  # a run that breaks keeps what it sampled
        result.update(status="error", error=str(error))
        status = 1
    finally:
        run.end()
        run.sampler.finish()
        stop_client_group(run.client, 90 if args.heaptrack else 30)
        display.stop()
        lua_heap = read_lua_heap(run.cache, t0_epoch)
        shutil.copytree(run.cache / "Lua", out / "driver", dirs_exist_ok=True)
        if args.heaptrack:
            analyse_heaptrack(out)
        shutil.rmtree(run.scratch, ignore_errors=True)
    finish_outputs(run, lua_heap, result)
    print((out / "report.md").read_text())
    print(f"wrote {out}")
    return status


def stop_client_group(client, wait_s):
    """SIGTERM to the client's whole process group (the client, and heaptrack's wrapper and interpreter when there are some), SIGKILL when it does not end in time."""
    try:
        os.killpg(client.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    deadline = time.time() + wait_s
    while time.time() < deadline and client.poll() is None:
        time.sleep(0.2)
    if client.poll() is None:
        os.killpg(client.pid, signal.SIGKILL)
        client.wait()


def analyse_heaptrack(out):
    """Turns the raw heaptrack file into its analysis (heaptrack.txt: the biggest peaks by call site, the biggest allocators, top-down callers), under a memory cap.
    It runs while the scratch folder still holds the client's binary: the symbols are read from the path the client ran from. The raw file is deleted after."""
    raw = out / "heaptrack.raw.zst"
    if not raw.exists() or shutil.which("heaptrack_print") is None:
        return
    script = (f"zstd -dc {raw} 2>/dev/null | /usr/lib/heaptrack/libexec/heaptrack_interpret 2>{out}/interpret.err | zstd -c > {out}/heaptrack.zst; "
              f"heaptrack_print -f {out}/heaptrack.zst -n 30 -s 12 -p 0 -a 0 -T 0 -l 0 > {out}/heaptrack.txt 2>&1")
    done = subprocess.run(["systemd-run", "--user", "--scope", "-q", "-p", "MemoryMax=3G", "-p", "MemorySwapMax=0", "--", "bash", "-c", script], capture_output=True, text=True)
    (out / "heaptrack.err").write_text(done.stderr[-4000:])
    if "total runtime" not in (out / "heaptrack.txt").read_text():
        return   # the analysis did not finish: the raw file stays for another try
    for name in ("heaptrack.raw.zst", "heaptrack.zst"):
        (out / name).unlink(missing_ok=True)


def finish_outputs(run, lua_heap, result):
    rows, gpu_rows, out = run.sampler.rows, run.sampler.gpu_rows, run.out
    fields = ["t", "phase", "foot", "rss", "hwm", "anon", "file", "shmem", "swap", "threads", "minflt", "utime", "stime", "pss", "pss_anon", "pss_file", "pss_shmem", "private_dirty"]
    write_csv(out / "samples.csv", rows, fields)
    write_csv(out / "gpu.csv", gpu_rows, ["t", "phase", "process_mb", "gpu_used_mb"])
    write_csv(out / "lua_heap_t.csv", lua_heap, ["t", "state", "kb", "mb"])
    phases = {name: tuple(span) for name, span in run.marks.items() if span[1] is not None}
    (out / "phases.json").write_text(json.dumps(phases, indent=1))
    (out / "peaks.json").write_text(json.dumps({"peaks": run.sampler.peaks, "phase_ends": run.snapshots}, indent=1))
    table = phase_table(rows, phases, gpu_rows, run.lua_after_gc)
    result.update(phases=table, gpu_vendor=run.sampler.vendor, peak_rss_mb=round(max((r["rss"] for r in rows), default=0), 0),
                  peak_footprint_mb=round(max((r["foot"] for r in rows), default=0), 0),
                  hwm_mb=round(max((r["hwm"] for r in rows), default=0), 0), samples=len(rows),
                  lua_samples=len(lua_heap), gpu_samples=len(gpu_rows))
    (out / "result.json").write_text(json.dumps(result, indent=1))
    text = render_report(result, table, run.sampler.peaks, run.snapshots, lua_heap)
    (out / "report.md").write_text(text + gpu_report_text(out / "gpu_report.jsonl"))


def gpu_report_text(path):
    """The last line of the client's video memory report as a table: bytes in use and reserved and the biggest groups of allocations by label."""
    if not path.exists():
        return ""
    lines = [line for line in path.read_text().splitlines() if line.strip()]
    if not lines:
        return ""
    last = json.loads(lines[-1])
    peak = max(json.loads(line)["allocated"] for line in lines)
    out = ["", "## Video memory held by the renderer (its own allocator report, last line)", "",
           f"In use {last['allocated'] / MIB:.0f} MB (highest {peak / MIB:.0f} MB), reserved {last['reserved'] / MIB:.0f} MB, at {last['t_ms'] / 1000:.0f} s after the device opened.", "",
           "| label | MB | count |", "|---|---|---|"]
    out += [f"| {g['label']} | {g['bytes'] / MIB:.1f} | {g['count']} |" for g in last["groups"]]
    return "\n".join(out) + "\n"


def render_report(result, table, peaks, snapshots, lua_heap):
    lines = [f"# Memory probe {result.get('binary_mtime', '')} (binary built)", ""]
    if result.get("status") != "ok":
        lines += [f"**The run stopped early: {result.get('error')}**", ""]
    lines += [f"Peak footprint (resident plus swapped out) {result.get('peak_footprint_mb', result['peak_rss_mb']):.0f} MB; peak resident {result['peak_rss_mb']:.0f} MB (kernel high-water mark {result['hwm_mb']:.0f} MB); "
              f"samples {result['samples']}; video memory source: {result['gpu_vendor']}.", "",
              "Start, peak, end and growth are the footprint (resident plus swap): a loaded machine swaps pages out and the resident set falls though the program still holds them.", ""]
    lines += ["| phase | s | start MB | peak MB | end MB | growth MB/10 s | resident end | swap end | hwm MB | anon end | file end | shmem end | Lua MB (no gc) | Lua MB after gc | Lua tables | video MB end (peak) |",
              "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in table:
        gpu = f"{r['gpu_proc_end_mb']:.0f} ({r['gpu_proc_peak_mb']:.0f})" if "gpu_proc_end_mb" in r else "-"
        lines.append(f"| {r['phase']} | {r['seconds']} | {r['start_mb']:.0f} | {r['peak_mb']:.0f} | {r['end_mb']:.0f} | {r['growth_per_10s_mb']:+.1f} | {r['rss_end_mb']:.0f} | {r['swap_end_mb']:.0f} | {r['hwm_end_mb']:.0f} | "
                     f"{r['anon_end_mb']:.0f} | {r['file_end_mb']:.0f} | {r['shmem_end_mb']:.0f} | {r.get('lua_mb_before_gc', '-')} | {r.get('lua_mb_after_gc', '-')} | {r.get('lua_tables', '-')} | {gpu} |")
    lines += ["", "## Biggest holders at the peaks (resident MB by file or kind; the largest single anonymous maps)", ""]
    for p in peaks:
        lines.append(f"- t={p['t']} s in `{p['phase']}`, resident {p['rss_mb']} MB: " + ", ".join(f"{g['name']} {g['rss_mb']}" for g in p["groups"][:8]) +
                     "; anon maps " + ", ".join(f"{m['rss_mb']}/{m['size_mb']}" for m in p["anon_maps"][:5]))
    lines += ["", "## Biggest holders at the end of each checkpointed phase", ""]
    for s in snapshots:
        lines.append(f"- `{s['label']}` t={s['t']} s, mapped resident {s['total_rss_mb']} MB: " + ", ".join(f"{g['name']} {g['rss_mb']}" for g in s["groups"][:8]) +
                     "; anon maps " + ", ".join(f"{m['rss_mb']}/{m['size_mb']}" for m in s["anon_maps"][:5]))
    return "\n".join(lines) + "\n"


def command_report(args):
    out = Path(args.dir)
    result = json.loads((out / "result.json").read_text())
    peaks = json.loads((out / "peaks.json").read_text())
    rows = list(csv.DictReader(open(out / "samples.csv")))
    for r in rows:
        for k, v in list(r.items()):
            if k != "phase" and v not in ("", None):
                r[k] = float(v)
        r.setdefault("foot", r["rss"] + r.get("swap", 0.0))
    phases = {k: tuple(v) for k, v in json.loads((out / "phases.json").read_text()).items()}
    gpu_rows = [{**g, "t": float(g["t"]), "process_mb": float(g["process_mb"]) if g["process_mb"] else None} for g in csv.DictReader(open(out / "gpu.csv"))]
    lua_after_gc = {p["phase"]: {k: v for k, v in p.items() if k.startswith("lua_")} for p in result["phases"]}
    table = phase_table(rows, phases, gpu_rows, lua_after_gc)
    text = render_report(result, table, peaks["peaks"], peaks["phase_ends"], [])
    (out / "report.md").write_text(text)
    print(text)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run", help="run the probe")
    run.add_argument("--out", default="", help="output folder (default .local/mem/<time>)")
    run.add_argument("--binary", default=str(CLIENT_BINARY), help="the client binary (copied into the scratch folder first)")
    run.add_argument("--games", type=int, default=1, help="games played in the session; with 2 the menu is left and a second game played (memory across games)")
    run.add_argument("--stop-after", default="", choices=[""] + PHASE_ORDER + ["loading_no_census"], help="end the run after this phase (menu_idle, still, walk, run, sprint)")
    run.add_argument("--cap-mb", type=int, default=CLIENT_CAP_MB, help=f"the client's memory cap in MB (at most {CLIENT_CAP_MB}: a lower value only)")
    run.add_argument("--checkpoints", default="gc", choices=["none", "gc", "all"],
                     help="what the driver does inside the Lua VM at the end of a phase: nothing, a full collection (default), or a collection and a table census")
    run.add_argument("--no-growth-rule", action="store_true", help="the watchdog keeps its 2.5 GB limit but not the 500 MB in one second rule (to see how a fast climb goes)")
    run.add_argument("--gdb-at-mb", type=int, default=0, help="run the client under gdb (a child of the probe) and, when it passes this resident size, stop it and write every "
                     "thread's backtrace to client.log, then kill it: to find who allocates in a climb (needs a value under the watchdog's 2500)")
    run.add_argument("--gpu-report", action="store_true", help="ask the client for its video memory report by allocation label (PZR_GPU_REPORT, D360) and print it")
    run.add_argument("--malloc-watch", action="store_true", help="preload the allocator counter (tools/perf/mallocwatch.c)")
    run.add_argument("--heaptrack", action="store_true", help="run under heaptrack and print its analysis (slow)")
    run.add_argument("--preload", default="", help="LD_PRELOAD library for a what-if (another allocator)")
    run.add_argument("--env", action="append", default=[], help="K=V for the client's environment (repeatable)")
    run.add_argument("--client-arg", action="append", default=[], help="an option after `pzr` (repeatable)")
    run.set_defaults(func=command_run)
    report = sub.add_parser("report", help="print the tables of a finished run")
    report.add_argument("dir")
    report.set_defaults(func=command_report)
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
