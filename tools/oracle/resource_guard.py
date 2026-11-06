#!/usr/bin/env python3
"""Resource guard shared by the oracle runners (run.py, sim.py, screens.py, mods_load.py, ...). Standard library only.

  * server slots: a machine-wide limit on concurrent stock server runs (flock files in .local/slots/, default 3);
  * memory guard: do not start a server while less than `min_free_gb` of memory is available (default 8), counting
    the memory that servers started a moment ago have reserved but not yet used;
  * bounded readers: snapshot files and server logs are read as streams with line and total caps, never whole;
  * safety nets: the runner's own memory watchdog, a hard deadline and signal handlers that kill the server by its exact
    process group id (the server is started with start_new_session, so its group id is its pid);
  * `python3 tools/oracle/resource_guard.py run [--role R] [--label L] -- COMMAND...` puts any command behind a slot.

Settings (first found wins): environment variable, `[limits]` table of .local/config.toml, default.
  max_servers   PZR_ORACLE_MAX_SERVERS    3     concurrent stock servers (0 turns the slot limit off)
  min_free_gb   PZR_ORACLE_MIN_FREE_GB    8     MemAvailable needed before a server starts (0 turns the check off)
  wait_s        PZR_ORACLE_SLOT_WAIT_S    3600  how long to wait for a slot or for memory before giving up (exit 75)
  server_gb     PZR_ORACLE_SERVER_GB      3.5   memory a starting server is expected to grow to
  runner_mb     PZR_ORACLE_RUNNER_MB      4096  resident-memory ceiling of the runner process itself (0 turns it off)
  count_unguarded PZR_ORACLE_COUNT_UNGUARDED 0    1: servers started by launchers that do not use the guard (zrun.py, own_run.py, ...)
                                                  also use up slots, so the limit holds machine-wide
PZR_ORACLE_GUARD=off turns the whole guard off. The guard never kills a process it did not start.
"""
import atexit, fcntl, json, os, re, signal, sys, threading, time, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SLOT_DIR = ROOT / ".local" / "slots"
DEFAULTS = {"max_servers": 3, "min_free_gb": 8.0, "wait_s": 3600, "server_gb": 3.5, "runner_mb": 4096, "count_unguarded": 0}
HELD_ENV = "PZR_ORACLE_SLOT_HELD"       # set while this process tree holds a slot: nested runners do not take another
FRESH_S = 150                            # a server younger than this may still be growing: its unused share is reserved
WAIT_POLL_S = 2.0
WAIT_REPORT_S = 30.0
EX_TEMPFAIL = 75
EX_WATCHDOG = 70


# ---------------------------------------------------------------- settings

def settings():
    out = dict(DEFAULTS)
    try:
        table = tomllib.loads((ROOT / ".local" / "config.toml").read_text()).get("limits", {})
    except (OSError, ValueError):
        table = {}
    for key, default in DEFAULTS.items():
        raw = os.environ.get("PZR_ORACLE_" + {"max_servers": "MAX_SERVERS", "min_free_gb": "MIN_FREE_GB", "wait_s": "SLOT_WAIT_S",
                                               "server_gb": "SERVER_GB", "runner_mb": "RUNNER_MB", "count_unguarded": "COUNT_UNGUARDED"}[key], table.get(key, default))
        out[key] = type(default)(raw)
    return out


def guard_off():
    return os.environ.get("PZR_ORACLE_GUARD", "").lower() in ("off", "0", "no")


def say(text):
    print(f"[oracle guard] {text}", file=sys.stderr, flush=True)


# ---------------------------------------------------------------- /proc

def available_gb():
    with open("/proc/meminfo") as f:
        for line in f:
            if line.startswith("MemAvailable:"):
                return int(line.split()[1]) / 2**20
    return 0.0


def total_gb():
    with open("/proc/meminfo") as f:
        for line in f:
            if line.startswith("MemTotal:"):
                return int(line.split()[1]) / 2**20
    return 0.0


def process_table():
    """{pid: {ppid, rss_kb, start_ticks, cmd, comm}} for every readable process (one pass over /proc)."""
    table = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            with open(f"/proc/{name}/stat", "rb") as f:
                raw = f.read().decode(errors="replace")
            rest = raw[raw.rindex(")") + 2:].split()
            comm = raw[raw.index("(") + 1:raw.rindex(")")]
            with open(f"/proc/{name}/statm") as f:
                rss_pages = int(f.read().split()[1])
            with open(f"/proc/{name}/cmdline", "rb") as f:
                cmd = f.read().replace(b"\0", b" ").decode(errors="replace").strip()
        except (OSError, ValueError, IndexError):
            continue
        table[int(name)] = {"ppid": int(rest[1]), "pgid": int(rest[2]), "start_ticks": int(rest[19]), "comm": comm,
                            "rss_kb": rss_pages * (os.sysconf("SC_PAGE_SIZE") // 1024), "cmd": cmd}
    return table


def descendants(table, pid):
    kids = {}
    for p, row in table.items():
        kids.setdefault(row["ppid"], []).append(p)
    out, todo = [], [pid]
    while todo:
        cur = todo.pop()
        out.append(cur)
        todo += kids.get(cur, [])
    return [p for p in out if p in table]


def tree_rss_gb(pid, table=None):
    table = table or process_table()
    return sum(table[p]["rss_kb"] for p in descendants(table, pid)) / 2**20


def process_age_s(row):
    with open("/proc/uptime") as f:
        up = float(f.read().split()[0])
    return max(0.0, up - row["start_ticks"] / os.sysconf("SC_CLK_TCK"))


def self_rss_mb():
    with open("/proc/self/statm") as f:
        return int(f.read().split()[1]) * os.sysconf("SC_PAGE_SIZE") / 2**20


# ---------------------------------------------------------------- server slots

def _slot_files(limit):
    SLOT_DIR.mkdir(parents=True, exist_ok=True)
    return [SLOT_DIR / f"server-{n}.lock" for n in range(limit)]


def read_holder(path):
    try:
        return json.loads(path.read_text() or "{}")
    except (OSError, ValueError):
        return {}


def slot_state(limit=None):
    """[(path, holder dict or None)] for the configured slots; a slot is held when its flock cannot be taken."""
    limit = settings()["max_servers"] if limit is None else limit
    state = []
    for path in _slot_files(limit):
        fd = os.open(path, os.O_RDWR | os.O_CREAT, 0o644)
        try:
            fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
            state.append((path, None))
        except OSError:
            state.append((path, read_holder(path)))
        finally:
            os.close(fd)
    return state


def describe_holder(holder, table=None):
    if not holder:
        return "unknown holder"
    age = max(0, int(time.time() - holder.get("started", time.time())))
    return f"pid {holder.get('pid')} {holder.get('role', '?')} {holder.get('label', '')} ({age} s)"


def unguarded_servers(table=None):
    """Number of running stock servers that no slot holder started (their launcher does not use this guard)."""
    table = table or process_table()
    held = [h["pid"] for _, h in slot_state() if h and h.get("pid") in table]
    under_holder = set()
    for pid in held:
        under_holder.update(descendants(table, pid))
    return sum(1 for pid, row in table.items() if row["comm"] == "java" and "GameServer" in row["cmd"] and pid not in under_holder)


def reserved_gb(own_pid, table, want_gb):
    """Memory that other servers started recently are still expected to use (their expected size minus what they hold)."""
    total = 0.0
    for _, holder in slot_state():
        if not holder or holder.get("pid") == own_pid or time.time() - holder.get("started", 0) > FRESH_S:
            continue
        held = tree_rss_gb(holder["pid"], table) if holder.get("pid") in table else 0.0
        total += max(0.0, holder.get("expected_gb", want_gb) - held)
    return total


class ServerSlot:
    """Context manager: wait for a free server slot and enough free memory, hold the slot for the run's duration.

    `info` (a dict) is filled for the run's meta: slot, waited_s, waited_for, available_gb_at_start, limits."""

    def __init__(self, role="server", label="", expected_gb=None):
        self.role, self.label = role, label
        self.cfg = settings()
        self.expected_gb = expected_gb or self.cfg["server_gb"]
        self.fd = None
        self.start_lock = None
        self.info = {"guard": "off" if guard_off() else "on", "slot": None, "waited_s": 0.0, "waited_for": None}

    def _take_slot(self):
        for index, path in enumerate(_slot_files(self.cfg["max_servers"])):
            fd = os.open(path, os.O_RDWR | os.O_CREAT, 0o644)
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError:
                os.close(fd)
                continue
            return fd, index
        return None, None

    def _write_holder(self):
        record = {"pid": os.getpid(), "role": self.role, "label": self.label, "started": time.time(),
                  "expected_gb": self.expected_gb, "cmd": " ".join(sys.argv)[:200]}
        os.ftruncate(self.fd, 0)
        os.pwrite(self.fd, json.dumps(record).encode(), 0)

    def _memory_short(self):
        need = self.cfg["min_free_gb"]
        if need <= 0:
            return None
        table = process_table()
        free = available_gb() - reserved_gb(os.getpid(), table, self.expected_gb)
        return None if free >= need else f"memory: {free:.1f} GB available (after reservations), need {need:g} GB"

    def __enter__(self):
        if guard_off() or os.environ.get(HELD_ENV) or self.cfg["max_servers"] <= 0 and self.cfg["min_free_gb"] <= 0:
            self.info["guard"] = "off" if guard_off() else "nested-or-disabled"
            return self
        SLOT_DIR.mkdir(parents=True, exist_ok=True)
        begin = last_report = time.time()
        reason = None
        while True:
            self.start_lock = os.open(SLOT_DIR / "start.lock", os.O_RDWR | os.O_CREAT, 0o644)
            fcntl.flock(self.start_lock, fcntl.LOCK_EX)          # one starter at a time decides on slot and memory
            try:
                foreign = unguarded_servers() if self.cfg["count_unguarded"] and self.cfg["max_servers"] > 0 else 0
                fd, index = self._take_slot() if self.cfg["max_servers"] > 0 else (None, 0)
                if fd is not None and foreign and sum(1 for _, h in slot_state() if h is not None) + foreign > self.cfg["max_servers"]:
                    os.close(fd)                                    # others' unguarded servers use up the limit as well
                    fd, index = None, None
                if self.cfg["max_servers"] > 0 and fd is None:
                    reason = "slot"
                    detail = "; ".join(describe_holder(h) for _, h in slot_state() if h is not None)
                    detail = f"{self.cfg['max_servers']} servers allowed: {detail or 'none held'}" + (f"; {foreign} more started without the guard" if foreign else "")
                else:
                    self.fd = fd
                    short = self._memory_short()
                    if short is None:
                        if fd is not None:
                            self._write_holder()
                        self.info.update(slot=index, available_gb_at_start=round(available_gb(), 1), limits={
                            k: self.cfg[k] for k in ("max_servers", "min_free_gb")})
                        break
                    reason, detail = "memory", short
                    if fd is not None:
                        os.close(fd)
                        self.fd = None
            finally:
                fcntl.flock(self.start_lock, fcntl.LOCK_UN)
                os.close(self.start_lock)
            waited = time.time() - begin
            if self.info["waited_for"] is None:
                say(f"{self.role} {self.label}: waiting for {reason}: {detail}")
                self.info["waited_for"] = reason
            elif time.time() - last_report >= WAIT_REPORT_S:
                say(f"still waiting after {int(waited)} s for {reason}: {detail}")
                last_report = time.time()
            if waited >= self.cfg["wait_s"]:
                say(f"gave up after {int(waited)} s waiting for {reason}; nothing was started (limits: PZR_ORACLE_MAX_SERVERS, "
                    "PZR_ORACLE_MIN_FREE_GB, PZR_ORACLE_SLOT_WAIT_S or [limits] in .local/config.toml)")
                raise SystemExit(EX_TEMPFAIL)
            time.sleep(WAIT_POLL_S)
        self.info["waited_s"] = round(time.time() - begin, 1)
        if self.info["waited_for"]:
            say(f"{self.role} {self.label}: got slot {self.info['slot']} after {self.info['waited_s']} s waiting for {self.info['waited_for']}")
        os.environ[HELD_ENV] = str(os.getpid())
        return self

    def __exit__(self, *exc):
        if os.environ.get(HELD_ENV) == str(os.getpid()):
            del os.environ[HELD_ENV]
        if self.fd is not None:
            try:
                os.ftruncate(self.fd, 0)
                os.close(self.fd)                                # closing the descriptor drops the flock
            except OSError:
                pass
            self.fd = None
        return False


# ---------------------------------------------------------------- killing servers by exact pid

_servers = {}                       # pid -> Popen of servers this process started
_lock = threading.Lock()


def register_server(proc):
    """Remember a server we started (start_new_session: its process group id is its pid) so every exit path ends it."""
    with _lock:
        _servers[proc.pid] = proc
    _install_handlers()


def forget_server(proc):
    with _lock:
        _servers.pop(proc.pid, None)


def kill_registered(sig=signal.SIGKILL):
    """Kill the process group of every registered server, by pid, only when the group id equals the server's pid."""
    with _lock:
        procs = list(_servers.values())
    for proc in procs:
        try:
            if os.getpgid(proc.pid) == proc.pid and proc.pid != os.getpgrp():
                os.killpg(proc.pid, sig)
        except (ProcessLookupError, PermissionError):
            pass


_handlers_done = False


def _install_handlers():
    global _handlers_done
    if _handlers_done or threading.current_thread() is not threading.main_thread():
        return
    _handlers_done = True
    atexit.register(kill_registered)

    def on_signal(signum, _frame):
        say(f"signal {signum}: ending the server this run started")
        kill_registered()
        os._exit(128 + signum)
    for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(sig, on_signal)


class Watchdog(threading.Thread):
    """Daemon thread: ends the run when the runner itself grows past `runner_mb` or the hard deadline passes."""

    def __init__(self, deadline_s=None, runner_mb=None):
        super().__init__(daemon=True)
        self.t_end = None
        self.set_deadline(deadline_s)
        self.runner_mb = settings()["runner_mb"] if runner_mb is None else runner_mb
        self.peak_mb = 0.0
        self.tripped = None

    def set_deadline(self, seconds):
        """Hard deadline `seconds` from now (None removes it)."""
        self.t_end = time.time() + seconds if seconds else None

    def run(self):
        while True:
            time.sleep(1.0)
            self.peak_mb = max(self.peak_mb, self_rss_mb())
            if self.runner_mb and self.peak_mb > self.runner_mb:
                self.tripped = f"runner process reached {self.peak_mb:.0f} MB (limit {self.runner_mb} MB)"
            elif self.t_end and time.time() > self.t_end:
                self.tripped = "hard deadline passed"
            if self.tripped:
                say(f"{self.tripped}: killing the server this run started and stopping")
                kill_registered()
                os._exit(EX_WATCHDOG)


def start_watchdog(deadline_s=None, runner_mb=None):
    if guard_off():
        return None
    dog = Watchdog(deadline_s, runner_mb)
    dog.start()
    return dog


# ---------------------------------------------------------------- bounded readers

class Rows(list):
    """A list of parsed JSON rows that also says whether the file was cut: `.truncation` is None or a dict."""
    truncation = None


SNAPSHOT_CAP_BYTES = 256 * 1024 * 1024      # the biggest valid golden is 112 MB; parsed rows cost about 12 times their size (a 100 MB map dump takes 1.3 GB)
SNAPSHOT_LINE_CAP_BYTES = 64 * 1024 * 1024


def read_snapshots_bounded(path, max_bytes=None, max_line=None):
    """(rows, unparseable) like the runners' read_snapshots, but as a stream: a line longer than `max_line` or bytes past
    `max_bytes` are not parsed; each counts as one unparseable line and `rows.truncation` says what was cut."""
    max_bytes = int(os.environ.get("PZR_ORACLE_SNAPSHOT_CAP_MB", 0) or 0) * 2**20 or max_bytes or SNAPSHOT_CAP_BYTES
    max_line = max_line or SNAPSHOT_LINE_CAP_BYTES
    rows, bad, read = Rows(), 0, 0
    if not path.exists():
        return rows, bad
    cut = {"long_lines": 0, "long_line_bytes": 0, "cap_hit": False, "file_bytes": path.stat().st_size}
    with open(path, "rb") as f:
        while True:
            chunk = f.readline(max_line + 1)
            if not chunk:
                break
            read += len(chunk)
            if len(chunk) > max_line and not chunk.endswith(b"\n"):          # a line over the cap: skip its rest
                skipped = len(chunk)
                while True:
                    more = f.readline(1 << 20)
                    skipped += len(more)
                    if not more or more.endswith(b"\n"):
                        break
                cut["long_lines"] += 1
                cut["long_line_bytes"] += skipped
                read += skipped - len(chunk)
                bad += 1
            else:
                for line in chunk.decode(errors="replace").splitlines() or [""]:
                    try:
                        rows.append(json.loads(line))
                    except ValueError:
                        bad += 1
            if read > max_bytes:
                cut["cap_hit"] = True
                bad += 1
                break
    if cut["long_lines"] or cut["cap_hit"]:
        rows.truncation = cut
    return rows, bad


class LogWatch:
    """Looks for byte strings in a growing log by reading only the bytes that are new since the last poll."""

    def __init__(self, path, needles):
        self.path, self.needles, self.offset, self.carry = path, [n if isinstance(n, bytes) else n.encode() for n in needles], 0, b""
        self.found = set()

    def poll(self):
        try:
            with open(self.path, "rb") as f:
                f.seek(self.offset)
                while True:
                    data = f.read(1 << 22)
                    if not data:
                        break
                    self.offset += len(data)
                    window = self.carry + data
                    self.found.update(n for n in self.needles if n in window)
                    self.carry = window[-max(len(n) for n in self.needles):]
        except FileNotFoundError:
            pass
        return self.found

    def seen(self, needle):
        needle = needle if isinstance(needle, bytes) else needle.encode()
        return needle in self.poll()


def read_text_capped(path, cap_bytes=512 * 1024 * 1024):
    """(text, bytes_left_out): the file's text, or its first and last halves of `cap_bytes` with a marker between."""
    size = path.stat().st_size
    with open(path, "rb") as f:
        if size <= cap_bytes:
            return f.read().decode(errors="replace"), 0
        half = cap_bytes // 2
        head = f.read(half)
        f.seek(size - half)
        tail = f.read(half)
    cut = size - 2 * half
    return head.decode(errors="replace") + f"\n[... {cut} bytes of log left out ...]\n" + tail.decode(errors="replace"), cut


class SnapshotTail:
    """Cheap per-second view of a growing snapshot file for the wait loop: reads only the new bytes, keeps the first
    line time and the kind of the last complete line. `first_seen` is set when a line has been read."""

    def __init__(self, path, max_line=SNAPSHOT_LINE_CAP_BYTES):
        self.path, self.offset, self.max_line = path, 0, max_line
        self.pending = b""
        self.lines = 0
        self.last_kind = None
        self.last_row = None

    def poll(self):
        try:
            with open(self.path, "rb") as f:
                f.seek(self.offset)
                while True:
                    data = f.read(1 << 22)
                    if not data:
                        break
                    self.offset += len(data)
                    self.pending += data
                    *complete, self.pending = self.pending.split(b"\n")
                    for line in complete:
                        self._take(line)
                    if len(self.pending) > self.max_line:
                        self.pending = b""                  # an over-long unfinished line is dropped, not buffered
        except FileNotFoundError:
            pass
        return self

    def _take(self, line):
        self.lines += 1
        if len(line) > self.max_line:
            return
        try:
            row = json.loads(line.decode(errors="replace"))
        except ValueError:
            return                                          # like read_snapshots: an unparseable line is not a row
        self.last_row = row
        self.last_kind = row.get("kind") if isinstance(row, dict) else None


LOG_HEAD_BYTES = 4 * 1024 * 1024
LOG_TAIL_BYTES = 4 * 1024 * 1024
LOG_MIDDLE_KEEP = 2000
LOG_LINE_KEEP = 65536
FRAME = re.compile(r"f:(\d+) st:")


class LogDigest:
    """What the validity checks need from a server log without holding it: `text` is the head, every middle line that
    matched a pattern of interest (in order), and the tail; `size`, `cut_bytes`, `error_lines` (lines starting ERROR over the
    whole file), `last_frame`. A log up to head + tail bytes is returned whole and `text` equals the file's text."""

    def __init__(self, text, size, cut_bytes, error_lines, last_frame, kept_matches, dropped_matches):
        self.text, self.size, self.cut_bytes = text, size, cut_bytes
        self.error_lines, self.last_frame = error_lines, last_frame
        self.kept_matches, self.dropped_matches = kept_matches, dropped_matches

    @property
    def truncated(self):
        return self.cut_bytes > 0

    def info(self):
        return {"log_bytes": self.size, "log_bytes_left_out": self.cut_bytes, "middle_matches_kept": self.kept_matches,
                "middle_matches_dropped": self.dropped_matches}


def digest_log(path, interesting, head=LOG_HEAD_BYTES, tail=LOG_TAIL_BYTES):
    size = path.stat().st_size
    with open(path, "rb") as f:
        if size <= head + tail:
            text = f.read().decode(errors="replace")
            frames = FRAME.findall(text)
            return LogDigest(text, size, 0, len(re.findall(r"^ERROR", text, re.M)), int(frames[-1]) if frames else None, 0, 0)
        head_text = f.read(head)
        head_text = head_text[:head_text.rindex(b"\n") + 1] if b"\n" in head_text else head_text
        f.seek(size - tail)
        tail_bytes = f.read(tail)
        tail_text = tail_bytes[tail_bytes.index(b"\n") + 1:] if b"\n" in tail_bytes else tail_bytes
        mid_start, mid_end = len(head_text), size - len(tail_text)
        f.seek(mid_start)
        kept, dropped, errors, last_frame, pos = [], 0, 0, None, mid_start
        while pos < mid_end:
            line = f.readline(LOG_LINE_KEEP)
            if not line:
                break
            pos += len(line)
            if len(line) == LOG_LINE_KEEP and not line.endswith(b"\n"):      # a very long line: keep its start only
                while True:
                    rest = f.readline(1 << 20)
                    pos += len(rest)
                    if not rest or rest.endswith(b"\n"):
                        break
                line += b"\n"
            decoded = line.decode(errors="replace")
            if decoded.startswith("ERROR"):
                errors += 1
            frame = FRAME.search(decoded)
            if frame:
                last_frame = int(frame.group(1))
            if any(p.search(decoded) for p in interesting):
                if len(kept) < LOG_MIDDLE_KEEP:
                    kept.append(decoded)
                else:
                    dropped += 1
    tail_str = tail_text.decode(errors="replace")
    head_str = head_text.decode(errors="replace")
    tail_errors = len(re.findall(r"^ERROR", tail_str, re.M))
    head_errors = len(re.findall(r"^ERROR", head_str, re.M))
    tail_frames = FRAME.findall(tail_str)
    cut = mid_end - mid_start
    marker = (f"\n[... {cut} bytes of log left out; {len(kept)} of its lines that match a validity pattern follow"
              f"{f', {dropped} more not kept' if dropped else ''} ...]\n")
    text = head_str + marker + "".join(kept) + "[... end of kept middle lines ...]\n" + tail_str
    frames = int(tail_frames[-1]) if tail_frames else last_frame
    return LogDigest(text, size, cut, head_errors + errors + tail_errors, frames, len(kept), dropped)


STOCK_HEAP_FLAGS = "-Xms2048m -Xmx2048m -XX:+UseZGC"
# lite: same 2 GB heap ceiling (the live set of even the light scenarios is about 1.25 GB, a smaller heap fails), but the
# serial collector and a small initial heap: measured resident size of the server 2.1 GB instead of 3.2 GB, same start-up time.
# Only for data and map dumps: its collection pauses are longer, and game rules that scale by frame time would see them.
JVM_PROFILES = {"stock": STOCK_HEAP_FLAGS, "lite": "-Xms256m -Xmx2048m -XX:+UseSerialGC"}
JVM_CACHE_DIR = ROOT / ".local" / "jvm-cache"


def server_script(inst, dest_dir, heap_flags):
    """Path of a copy of the install's start-server.sh whose heap and collector flags are `heap_flags`. Everything else is the
    stock script (same classpath, properties and library paths); it changes into the install folder by itself."""
    text = (inst / "start-server.sh").read_text()
    if STOCK_HEAP_FLAGS not in text:
        raise SystemExit("start-server.sh does not hold the expected heap flags; the JVM profile cannot be applied")
    text = text.replace(STOCK_HEAP_FLAGS, heap_flags)
    text = text.replace('INSTDIR="`dirname $0`"', f'INSTDIR="{inst}"')
    path = dest_dir / "start-server-profile.sh"
    path.write_text(text)
    return path


STAMP = re.compile(r"st:([\d,]+)>")
PHASE_MARKERS = (("mod_load", "loading "), ("assets_start", "LOADING ASSETS: START"), ("assets_end", "LOADING ASSETS: FINISH"),
                 ("world_start", "Loading world..."), ("server_started", "*** SERVER STARTED ****"))


def log_phases(text):
    """Seconds from the first stamped log line to each start-up milestone, and to the last stamped line, read from the
    server's own `st:` clock (milliseconds). Works on the head of a log; empty dict when there are no stamps."""
    first = last = None
    marks = {}
    for line in text.splitlines():
        m = STAMP.search(line[:120])
        if not m:
            continue
        t = int(m.group(1).replace(",", ""))
        first = t if first is None else first
        last = t
        for key, needle in PHASE_MARKERS:
            if key not in marks and needle in line and (key != "mod_load" or line.startswith("LOG  : Mod")):
                marks[key] = t
    if first is None:
        return {}
    out = {k: round((v - first) / 1000, 2) for k, v in marks.items()}
    out["last_stamp"] = round((last - first) / 1000, 2)
    return out


def write_rows(path, rows):
    """Write rows as compact JSON lines, one at a time (the same bytes as joining them, without the joined copy)."""
    with open(path, "w") as f:
        for row in rows:
            f.write(json.dumps(row, separators=(",", ":")) + "\n")


# ---------------------------------------------------------------- command line

def _run_command(argv, role, label):
    import subprocess
    with ServerSlot(role=role, label=label) as slot:
        proc = subprocess.Popen(argv)
        try:
            return proc.wait()
        except KeyboardInterrupt:
            proc.terminate()
            return 130


def main():
    import argparse
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run", help="run COMMAND behind a server slot and the memory guard")
    r.add_argument("--role", default="server")
    r.add_argument("--label", default="")
    r.add_argument("argv", nargs=argparse.REMAINDER)
    sub.add_parser("show", help="print the limits and the slots")
    args = ap.parse_args()
    if args.cmd == "show":
        cfg = settings()
        print(f"limits: {cfg}; available {available_gb():.1f} GB of {total_gb():.1f} GB")
        for path, holder in slot_state():
            print(f"{path.name}: {'free' if holder is None else describe_holder(holder)}")
        return 0
    argv = args.argv[1:] if args.argv[:1] == ["--"] else args.argv
    return _run_command(argv, args.role, args.label or Path(argv[0]).name)


if __name__ == "__main__":
    sys.exit(main())
