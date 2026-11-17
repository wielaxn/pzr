#!/usr/bin/env python3
"""A running window client of ours that takes Lua snippets and requests from files, for looking at a screen and asking its Lua what it holds (task SKILLS-TAB).

    python3 tools/parity/client_window/lua_session.py SESSION_DIR [--binary PATH] [--no-lock]

It starts `pz-client -nosound` (no command: the stock's start, the menu) on a private Xvfb under the client lock with a scratch cache folder and the driver
tests/oracle/ui/lua_session_driver.lua, then serves requests until it gets `quit` or the client exits. A request is a file SESSION_DIR/in.NNNN (NNNN counts up); the
answer is SESSION_DIR/out.NNNN, written when the request is done. The first line of a request is the verb:
  lua        the following lines run in the client's Lua (the driver's out(...) exists; a snippet runs to its end in one frame); the answer is what they printed
  shot NAME  the whole screen of the display as SESSION_DIR/shots/NAME.png
  click X Y [BUTTON]   a mouse click (real X input); wheel X Y UP|DOWN   a wheel step at that place
  key NAME   a key press (xdotool names)
  quit       the client gets SIGTERM and the session ends
The scratch folder (cache, home) is removed at the end; the cache's Lua folder is SESSION_DIR/cache/Lua while the session runs.
"""
import argparse
import fcntl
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
DRIVER = ROOT / "tests" / "oracle" / "ui" / "lua_session_driver.lua"
POLL_S = 0.2
CODE_WAIT_S = 600
WHEEL_BUTTON = {"UP": 4, "DOWN": 5}


def run_lua(cache, request_id, code, client):
    lua = cache / "Lua"
    (lua / "session_cmd.txt").write_text(f"#{request_id}\n{code}\n")
    answer = lua / "session_out.txt"
    deadline = time.time() + CODE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            return "the client exited"
        if answer.exists():
            text = answer.read_text()
            if text.startswith(f"#{request_id}\n"):
                return text.split("\n", 1)[1]
        time.sleep(0.1)
    return "timed out"


def serve_one(env, cache, session, path, client):
    lines = path.read_text().splitlines()
    verb = lines[0].split() if lines else [""]
    request_id = path.name.split(".")[1]
    if verb[0] == "lua":
        return run_lua(cache, request_id, "\n".join(lines[1:]), client)
    if verb[0] == "shot":
        target = session / "shots" / f"{verb[1]}.png"
        lg.screenshot(env, target)
        return str(target)
    if verb[0] == "click":
        button = verb[3] if len(verb) > 3 else "1"
        rc.xdo(env, "mousemove", verb[1], verb[2])
        time.sleep(0.2)
        rc.xdo(env, "mousedown", button)
        time.sleep(0.12)
        rc.xdo(env, "mouseup", button)
        return "clicked"
    if verb[0] == "wheel":
        rc.xdo(env, "mousemove", verb[1], verb[2])
        time.sleep(0.2)
        rc.xdo(env, "click", WHEEL_BUTTON[verb[3]])
        return "wheeled"
    if verb[0] == "key":
        rc.xdo(env, "keydown", verb[1])
        time.sleep(0.15)
        rc.xdo(env, "keyup", verb[1])
        return "pressed"
    return f"unknown verb {verb[0]}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("session")
    parser.add_argument("--binary", default="")
    parser.add_argument("--no-lock", action="store_true", help="do not take the client lock (a caller that holds it already)")
    args = parser.parse_args()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))  # the finally block stops the client and the display
    session = Path(args.session).resolve()
    shutil.rmtree(session, ignore_errors=True)
    (session / "shots").mkdir(parents=True)
    lock = open(ROOT / ".local" / "client.lock", "a")
    if not args.no_lock:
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
    scratch = Path(tempfile.mkdtemp(prefix="pzr-lua-session-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    (session / "cache").symlink_to(cache)
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr"]
    rc.require_silent_audio(env, "lua_session")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(session / "client.log", "w"), stderr=subprocess.STDOUT)
    (session / "ready").write_text("")
    try:
        rc.wait_for_window(env, client)
        (session / "window").write_text("")
        while client.poll() is None:
            pending = sorted(session.glob("in.*"))
            if not pending:
                time.sleep(POLL_S)
                continue
            path = pending[0]
            if path.read_text().split("\n", 1)[0].strip() == "quit":
                path.unlink()
                break
            try:
                answer = serve_one(env, cache, session, path, client)
            except Exception as error:  # a request that breaks says why
                answer = f"error: {error}"
            (session / path.name.replace("in.", "out.")).write_text(answer if answer.endswith("\n") else answer + "\n")
            path.unlink()
    finally:
        if client.poll() is None:
            client.send_signal(signal.SIGTERM)
            rc.finish(client, "SIGTERM", session)
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
        (session / "cache").unlink()
        (session / "ended").write_text("")
    return 0


if __name__ == "__main__":
    sys.exit(main())
