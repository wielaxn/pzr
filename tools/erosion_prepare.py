#!/usr/bin/env python3
"""Local prepare step of the erosion system: makes the draw table cache from the user's own install.

    python3 tools/erosion_prepare.py [--force] [--check] [--out FILE] [--port N] [--timeout S] [--wait-minutes M]
    python3 tools/erosion_prepare.py --from-golden [--out FILE]      (developer shortcut, no game process)

Contract: spec/data/erosion.md, "The draw table". The table of 8,100 numbers (0 to 99) is data of the user's install and is
never committed. This step starts the stock dedicated server once in debug mode (a scratch cache folder, no steam, no
audio, through the oracle runner tools/oracle/run.py), lets the table probe tests/oracle/erosion/probes/erosion_tables.lua
read the table through the game's own field-reading helpers, and writes `.local/cache/erosion/draw-table.bin`:
8,100 bytes, one per value, row-major, byte 90 * (y mod 90) + (x mod 90) for the world square (x, y). The file is accepted only
when the SHA-256 of the bytes is the fingerprint of the spec; another game build, or a damaged read, is refused.

Safety: one game server at a time. The step waits (up to --wait-minutes, default 10) while another game server or client runs
or another parity runner holds the oracle lock, then fails without starting anything. The server run has a time limit; anything
the run started is stopped by its exact process ids (never by a name pattern). The real ~/Zomboid is not touched.
Exit status 0: the cache file is present and its hash is right. Python 3.11+, standard library only.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.golden import OracleBusy, OracleLock, running_game_processes  # noqa: E402

TABLE_SIDE = 90
TABLE_SIZE = TABLE_SIDE * TABLE_SIDE
TABLE_VALUE_MAX = 99
TABLE_SHA256 = "ef2ff90d696f8434db218fd1d0f90b2f2c2025bbf708a7c9e16a4cecf7b688ab"
DEFAULT_OUT = ROOT / ".local" / "cache" / "erosion" / "draw-table.bin"
PROBE = ROOT / "tests" / "oracle" / "erosion" / "probes" / "erosion_tables.lua"
GOLDEN_TABLES = ROOT / ".local" / "golden" / "erosion" / "tables.jsonl"
LOG_DIR = ROOT / ".local" / "scratch" / "erosion-prepare"
DEBUG_OPTION = "-Ddebug=true"
POLL_SECONDS = 2
WAIT_POLL_SECONDS = 10
TERM_GRACE_SECONDS = 20
RUN_RESULT = re.compile(r"-> (/\S+/explore/\S+)")


def say(text):
    print(f"erosion_prepare: {text}", flush=True)


def table_problem(data):
    """Why these bytes are not the draw table, or None."""
    if len(data) != TABLE_SIZE:
        return f"{len(data)} bytes, expected {TABLE_SIZE}"
    if max(data) > TABLE_VALUE_MAX:
        return f"a value above {TABLE_VALUE_MAX}"
    digest = hashlib.sha256(data).hexdigest()
    if digest != TABLE_SHA256:
        return f"SHA-256 {digest} differs from the fingerprint {TABLE_SHA256} (another game build, or a damaged read)"
    return None


def table_from_lines(texts):
    """The table bytes from the probe's `magic` lines (one per row of 90 numbers), or raises ValueError."""
    rows = {}
    for text in texts:
        try:
            line = json.loads(text)
        except ValueError:
            continue
        if line.get("kind") == "magic":
            rows[line["row"]] = line["v"]
    if sorted(rows) != list(range(TABLE_SIDE)) or any(len(v) != TABLE_SIDE for v in rows.values()):
        raise ValueError(f"the probe gave {len(rows)} rows, expected {TABLE_SIDE} rows of {TABLE_SIDE} numbers")
    return bytes(value for row in range(TABLE_SIDE) for value in rows[row])


def write_atomic(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + ".part")
    temporary.write_bytes(data)
    os.replace(temporary, path)


def existing_is_good(path):
    try:
        return table_problem(path.read_bytes()) is None
    except OSError:
        return False


def child_pids(parent_of, root_pid):
    """Process ids below `root_pid` (children, grandchildren, ...), from a {pid: parent pid} map."""
    found, frontier = set(), {root_pid}
    while frontier:
        frontier = {pid for pid, parent in parent_of.items() if parent in frontier and pid not in found}
        found |= frontier
    return found


def read_parent_map():
    parents = {}
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            stat = (entry / "stat").read_text()
        except OSError:
            continue
        parents[int(entry.name)] = int(stat.rsplit(")", 1)[1].split()[1])
    return parents


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    try:
        return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError:
        return False


def stop_by_pid(pids):
    """SIGTERM, a grace period, then SIGKILL, to exactly these process ids."""
    for sig, wait in ((signal.SIGTERM, TERM_GRACE_SECONDS), (signal.SIGKILL, 5)):
        for pid in pids:
            try:
                os.kill(pid, sig)
            except (ProcessLookupError, PermissionError):
                pass
        deadline = time.time() + wait
        while time.time() < deadline and any(alive(p) for p in pids):
            time.sleep(0.5)
        if not any(alive(p) for p in pids):
            return


def wait_until_quiet(wait_minutes):
    """Waits while a game process runs; returns the held oracle lock, or raises OracleBusy after the wait."""
    deadline = time.time() + wait_minutes * 60
    last_report = 0.0
    while True:
        running = running_game_processes()
        if not running:
            lock = OracleLock(ROOT / ".local" / "parity-runner" / "oracle.lock")
            try:
                lock.__enter__()
                if not running_game_processes():
                    return lock
                lock.__exit__(None, None, None)
            except OracleBusy:
                running = ["another parity runner holds the oracle lock"]
        if time.time() >= deadline:
            raise OracleBusy(f"still busy after {wait_minutes} minutes: {'; '.join(running[:2])}")
        if time.time() - last_report >= 60:
            say(f"waiting for the game server or client to finish: {running[0][:100] if running else ''}")
            last_report = time.time()
        time.sleep(WAIT_POLL_SECONDS)


def run_oracle(args, log_path):
    """Runs the table probe through the oracle runner; returns the run folder. Stops everything it started on any exit."""
    env = dict(os.environ)
    env["JAVA_TOOL_OPTIONS"] = " ".join(x for x in (env.get("JAVA_TOOL_OPTIONS"), DEBUG_OPTION) if x)
    command = [sys.executable, str(ROOT / "tools" / "oracle" / "run.py"), "--scenario", "explore", "--map-setup",
               "--port", str(args.port), "--timeout", str(args.timeout), "--probe-lua", str(PROBE)]
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    started = set()
    with open(log_path, "wb") as log:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        started.add(process.pid)
        say(f"oracle runner pid {process.pid}, log {log_path}")
        deadline = time.time() + args.timeout + 180
        try:
            while process.poll() is None:
                started |= child_pids(read_parent_map(), process.pid)
                if time.time() > deadline:
                    raise TimeoutError(f"the oracle run did not finish within {args.timeout + 180} s")
                time.sleep(POLL_SECONDS)
        except BaseException:
            started |= child_pids(read_parent_map(), process.pid)
            stop_by_pid(sorted(started))
            raise
    started |= child_pids(read_parent_map(), process.pid)
    leftovers = [p for p in started if alive(p)]
    if leftovers:
        stop_by_pid(leftovers)
    text = log_path.read_text(errors="replace")
    runs = RUN_RESULT.findall(text)
    if process.returncode != 0 or "VALID" not in text or not runs:
        raise RuntimeError(f"the oracle run failed (exit {process.returncode}); see {log_path}")
    return Path(runs[-1])


def probe_lines(run_folder):
    lines = []
    for text in (run_folder / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") == "out":
            lines.append(row["text"])
        elif row.get("kind") == "error":
            raise RuntimeError(f"the probe reported an error: {row.get('message')}")
    return lines


def remove_run_folder(run_folder):
    """The run folder is this step's own scratch result (under the golden explore folder); keep the golden folder tidy."""
    if run_folder.parent.name == "explore" and run_folder.is_dir():
        shutil.rmtree(run_folder, ignore_errors=True)


def build_from_golden():
    return table_from_lines(GOLDEN_TABLES.read_text().splitlines())


def build_from_oracle(args):
    lock = wait_until_quiet(args.wait_minutes)
    try:
        stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        run_folder = run_oracle(args, LOG_DIR / f"prepare-{stamp}.log")
    finally:
        lock.__exit__(None, None, None)
    data = table_from_lines(probe_lines(run_folder))
    if table_problem(data) is None and not args.keep_run:
        remove_run_folder(run_folder)
    return data


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT, help="the cache file to write (default .local/cache/erosion/draw-table.bin)")
    ap.add_argument("--force", action="store_true", help="read the table again even if the cache file is already right")
    ap.add_argument("--check", action="store_true", help="only verify the existing cache file")
    ap.add_argument("--from-golden", action="store_true", help="developer shortcut: use the stored oracle table dump instead of a server run")
    ap.add_argument("--port", type=int, default=17261, help="UDP game port of the server run (port+1 is also used)")
    ap.add_argument("--timeout", type=int, default=240, help="seconds the server run may take (the probe needs about 25 s of server time)")
    ap.add_argument("--wait-minutes", type=float, default=10.0, help="how long to wait for other game processes to finish")
    ap.add_argument("--keep-run", action="store_true", help="keep the oracle run folder under the golden explore folder")
    args = ap.parse_args(argv)

    if args.check:
        problem = None if existing_is_good(args.out) else f"{args.out} is missing or wrong; run tools/erosion_prepare.py"
        say(problem or f"{args.out} is right ({TABLE_SIZE} bytes, SHA-256 {TABLE_SHA256[:12]}...)")
        return 1 if problem else 0
    if existing_is_good(args.out) and not args.force:
        say(f"{args.out} is already right; use --force to read the table again")
        return 0
    started = time.time()
    try:
        data = build_from_golden() if args.from_golden else build_from_oracle(args)
    except (OracleBusy, TimeoutError, RuntimeError, ValueError, OSError) as error:
        say(f"failed: {error}")
        return 1
    problem = table_problem(data)
    if problem:
        say(f"refused: {problem}")
        return 1
    write_atomic(args.out, data)
    say(f"wrote {args.out}: {len(data)} bytes, SHA-256 {TABLE_SHA256[:12]}... ok, {time.time() - started:.1f} s")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
