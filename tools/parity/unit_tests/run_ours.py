#!/usr/bin/env python3
"""Our side of the unit-test suite (task UNIT-TESTS): runs the shipped Debug Menu's Unit Tests window in our window client and records, for every test, the status the window shows.

    python3 tools/parity/unit_tests/run_ours.py [--mode single|all|both] [--only a,b] [--test-timeout S] [--binary PATH] [--out DIR]

It starts `pz-client -nosound -debug` (the stock's start, the menu) on a private Xvfb (nothing appears on any desktop; WAYLAND_DISPLAY removed by run_client.client_env) under the client lock,
with a scratch cache folder and the driver tests/oracle/ui/unit_tests/ut_driver.lua (PZR_MENU_DRIVER), which runs the same Lua body as the stock side
(tests/oracle/ui/unit_tests/unit_tests_body.lua): it plays the creation screens, stands the player on the open field, opens the Debug Menu, presses its Unit Tests button and then every Run button.
The harness clicks away the loading screen, takes the pictures the body asks for, and writes OUT/results.json (format: results.py), OUT/mod_output.jsonl, OUT/client.log, OUT/shots/.
Default OUT: `.local/engine/unit_tests/<run-id>/` with a pointer `.local/engine/unit_tests/latest.json` (a run with --shim writes `latest_shim.json` instead; gitignored).
--shim defines the few names the window needs and the engine lacks (the `shims` row lists them) so the run shows what fails behind them; that run is not the status of ours.
Exit status 0: the run reached its end row; 1: it did not (results.json says why); 3: blocked (the client lock stayed held, or no binary).
The binary is not built here: pass --binary, or build it first (`cargo build --release -p pz-client`, in a memory-capped scope).
"""
import argparse
import fcntl
import json
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "client_window"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import live_game as lg  # noqa: E402
import results as rs  # noqa: E402
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
BODY_DIR = ROOT / "tests" / "oracle" / "ui" / "unit_tests"
OUT_ROOT = ROOT / ".local" / "engine" / "unit_tests"
POLL_S = 0.3
CLICK_EVERY_S = 6
LOCK_WAIT_S = 1800
OUT_FILE, REQ_FILE, ACK_FILE = "ut_out.txt", "ut_shot_req.txt", "ut_shot_ack.txt"


def lines_of(path):
    return path.read_text(errors="replace").splitlines() if path.exists() else []


def serve(env, cache, out, client, limit_s):
    """Takes the pictures the body asks for and clicks away the loading screen until the run ends."""
    lua = cache / "Lua"
    answered, deadline, build_done_at, last_click = set(), time.time() + limit_s, None, 0.0
    while time.time() < deadline:
        if client.poll() is not None:
            return "the client exited with " + str(client.returncode)
        rows = lines_of(lua / OUT_FILE)
        tags = [m.group(1) for m in (re.search(r'"tag":"([^"]*)"', line) for line in rows) if m]
        if "end" in tags:
            return None
        if "error" in tags:
            return "the script raised an error: " + [line for line in rows if '"tag":"error"' in line][-1][:400]
        if "build_done" in tags and build_done_at is None:
            build_done_at = time.time()
        if build_done_at and "start" not in tags and time.time() - build_done_at > lg.INTRO_S and time.time() - last_click > CLICK_EVERY_S:
            rc.xdo(env, "mousemove", 640, 360)
            time.sleep(0.2)
            rc.xdo(env, "mousedown", 1)
            time.sleep(0.15)
            rc.xdo(env, "mouseup", 1)
            last_click = time.time()
        for name in lines_of(lua / REQ_FILE):
            if name and name not in answered:
                lg.screenshot(env, out / "shots" / f"{name}.png")
                answered.add(name)
                (lua / ACK_FILE).write_text(name + "\n")
        time.sleep(POLL_S)
    return f"the run did not end within {limit_s} seconds"


def description(args):
    parts = [f'mode = "{args.mode}"', f"test_timeout_s = {args.test_timeout}", f"idle_hang_s = {args.idle_hang}", "shim = " + ("true" if args.shim else "false"), "console = " + ("false" if args.no_console else "true")]
    if args.only:
        parts.append("only = {" + ", ".join(f'"{n}"' for n in args.only.split(",")) + "}")
    return "return { " + ", ".join(parts) + " }\n"


def take_lock(wait_s):
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + wait_s
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return lock
        except BlockingIOError:
            if time.time() > deadline:
                return None
            time.sleep(2)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mode", default="single", choices=["single", "all", "both"])
    ap.add_argument("--only", default="")
    ap.add_argument("--test-timeout", type=int, default=150)
    ap.add_argument("--limit", type=int, default=7200, help="seconds the whole run may take")
    ap.add_argument("--idle-hang", type=int, default=10, help="seconds the window may wait for a test whose action queue is empty before the harness records a hang")
    ap.add_argument("--shim", action="store_true", help="define the names the shipped window needs and the engine lacks (listed in the `shims` row), to see what fails behind them")
    ap.add_argument("--no-console", action="store_true")
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    ap.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    ap.add_argument("--out", type=Path, default=None)
    args = ap.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))      # the finally block stops the client and the display
    binary = Path(args.binary)
    if not binary.exists():
        print(f"blocked: no client binary at {binary}")
        return 3
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    out = args.out or OUT_ROOT / run_id
    shutil.rmtree(out, ignore_errors=True)
    (out / "shots").mkdir(parents=True)
    lock = take_lock(args.lock_wait)
    if lock is None:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-unit-tests-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    shutil.copy(BODY_DIR / "unit_tests_body.lua", cache / "Lua" / "unit_tests_body.lua")
    (cache / "Lua" / "ut_desc.lua").write_text(description(args))
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(BODY_DIR / "ut_driver.lua")
    rc.require_silent_audio(env, "unit_tests")
    client = subprocess.Popen([str(binary), "-nosound", "-debug", f"-cachedir={cache}", "pzr"], cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    problem = None
    try:
        rc.wait_for_window(env, client)
        problem = serve(env, cache, out, client, args.limit)
    except Exception as error:      # a harness that breaks says why
        problem = str(error)
    finally:
        if client.poll() is None:
            client.send_signal(signal.SIGTERM)
            rc.finish(client, "SIGTERM", out)
        display.stop()
        rows = cache / "Lua" / OUT_FILE
        if rows.exists():
            shutil.copy(rows, out / "mod_output.jsonl")
        shutil.rmtree(scratch, ignore_errors=True)
        lock.close()
    rows = rs.read_rows(out / "mod_output.jsonl") if (out / "mod_output.jsonl").exists() else []
    data = rs.build("ours", rows, out / "client.log")
    data["run"] = {"folder": out.name, "created_utc": datetime.now(timezone.utc).isoformat(), "mode": args.mode, "shim": args.shim, "binary": str(binary), "problem": problem,
                   "binary_mtime_utc": datetime.fromtimestamp(binary.stat().st_mtime, timezone.utc).isoformat()}
    (out / "results.json").write_text(json.dumps(data, indent=1) + "\n")
    OUT_ROOT.mkdir(parents=True, exist_ok=True)
    (OUT_ROOT / ("latest_shim.json" if args.shim else "latest.json")).write_text(json.dumps({"folder": str(out)}) + "\n")
    counts = {}
    for row in data["tests"].values():
        counts[row["result"]] = counts.get(row["result"], 0) + 1
    print(("FAIL " + problem if problem else "COMPLETE") + f": {len(data['tests'])} tests {counts} in {out}  blocked={data['blocked']}")
    return 1 if problem or data["blocked"] else 0


if __name__ == "__main__":
    sys.exit(main())
