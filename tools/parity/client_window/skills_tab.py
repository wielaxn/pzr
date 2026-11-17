#!/usr/bin/env python3
"""Our side of the Skills and Info tab oracle (task SKILLS-TAB): plays one description of tests/oracle/ui/skills_tab/ in the window client and writes the rows and pictures the
stock's probe mod writes for the same description (the same script body runs on both sides).

    python3 tools/parity/client_window/skills_tab.py --probe skills_a [--out DIR] [--binary PATH]
    stock:  python3 tools/oracle/ui_oracle.py --accept-tos --label skills --script tests/oracle/ui/skills_tab/skills_a.lua

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb under the client lock with a scratch cache folder and the driver skills_driver.lua
(PZR_MENU_DRIVER), clicks away the loading screen, takes the pictures the driver asks for, and writes OUT/mod_output.jsonl (the driver's rows), OUT/shots/*.png and OUT/client.log.
Exit status 0: the run reached its end row; 1: it did not; 3: blocked.
"""
import argparse
import fcntl
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import live_game as lg  # noqa: E402
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
SCRIPTS = ROOT / "tests" / "oracle" / "ui" / "skills_tab"
RUN_LIMIT_S = 900
POLL_S = 0.3
CLICK_EVERY_S = 6


def description_of(probe):
    """The description table the probe passes to the body: the argument of its last line `run(P, {...})`."""
    last = [line for line in (SCRIPTS / f"{probe}.lua").read_text().splitlines() if line.startswith("run(P, ")][-1]
    return "return " + re.match(r"run\(P, (.*)\)$", last).group(1) + "\n"


def lines_of(path):
    return path.read_text().splitlines() if path.exists() else []


def serve(env, cache, out, client):
    """Takes the pictures the driver asks for and clicks away the loading screen until the run ends."""
    lua = cache / "Lua"
    answered, deadline, build_done_at, last_click = set(), time.time() + RUN_LIMIT_S, None, 0.0
    while time.time() < deadline:
        if client.poll() is not None:
            return "the client exited with " + str(client.returncode)
        rows = lines_of(lua / "skills_out.txt")
        tags = [re.search(r'"tag":"([^"]*)"', line).group(1) for line in rows if '"tag"' in line]
        if "end" in tags:
            return None
        if "error" in tags:
            return "the script raised an error: " + [line for line in rows if '"tag":"error"' in line][-1]
        if "build_done" in tags and build_done_at is None:
            build_done_at = time.time()
        if build_done_at and "start" not in tags and time.time() - build_done_at > lg.INTRO_S and time.time() - last_click > CLICK_EVERY_S:
            rc.xdo(env, "mousemove", 640, 360)
            time.sleep(0.2)
            rc.xdo(env, "mousedown", 1)
            time.sleep(0.15)
            rc.xdo(env, "mouseup", 1)
            last_click = time.time()
        for name in lines_of(lua / "skills_shot_req.txt"):
            if name and name not in answered:
                lg.screenshot(env, out / "shots" / f"{name}.png")
                answered.add(name)
                (lua / "skills_shot_ack.txt").write_text(name + "\n")
        time.sleep(POLL_S)
    return "the run did not end within " + str(RUN_LIMIT_S) + " seconds"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--probe", required=True, help="skills_a or skills_b: the description's file beside skills_body.lua")
    parser.add_argument("--out", default="")
    parser.add_argument("--binary", default="")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))  # the finally block stops the client and the display
    out = Path(args.out) if args.out else rc.engine_out() / f"skills_tab_{args.probe}"
    shutil.rmtree(out, ignore_errors=True)
    (out / "shots").mkdir(parents=True)
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + lg.LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    binary = Path(args.binary) if args.binary else rc.build_client("release")
    scratch = Path(tempfile.mkdtemp(prefix="pzr-skills-tab-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    shutil.copy(SCRIPTS / "skills_body.lua", cache / "Lua" / "skills_body.lua")
    (cache / "Lua" / "skills_desc.lua").write_text(description_of(args.probe))
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(SCRIPTS / "skills_driver.lua")
    rc.require_silent_audio(env, "skills_tab")
    client = subprocess.Popen([str(binary), "-nosound", f"-cachedir={cache}", "pzr"], cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    problem = None
    try:
        rc.wait_for_window(env, client)
        problem = serve(env, cache, out, client)
    except Exception as error:  # a harness that breaks says why
        problem = str(error)
    finally:
        if client.poll() is None:
            client.send_signal(signal.SIGTERM)
            rc.finish(client, "SIGTERM", out)
        display.stop()
        rows = cache / "Lua" / "skills_out.txt"
        if rows.exists():
            shutil.copy(rows, out / "mod_output.jsonl")
        shutil.rmtree(scratch, ignore_errors=True)
    print("FAIL " + problem if problem else f"PASS  rows and pictures in {out}")
    return 1 if problem else 0


if __name__ == "__main__":
    sys.exit(main())
