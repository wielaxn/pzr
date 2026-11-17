#!/usr/bin/env python3
"""Window run of the custom sandbox screen (roadmap A7, queue SO tasks): the client's menu on a private Xvfb is taken to the sandbox screen of the Custom
Sandbox choice with the driver tests/oracle/ui/sandbox_screen_driver.lua, and the pictures of its pages are taken (sandbox_page1.png, sandbox_page2.png), to be
compared by eye with the stock's own (`tests/oracle/ui/probes/SB_sandbox_screen.lua` through `tools/oracle/ui_oracle.py`, shots of the same names).

    python3 tools/parity/client_window/sandbox_screen.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software]

It starts `pz-client -nosound` (no command: the stock's start) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock,
with a scratch cache folder. Exit status 0: the sandbox screen came up and both pictures were taken; 1: it did not; 3: blocked (a tool or the lock is missing).
"""
import argparse
import fcntl
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import run_client as rc  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "sandbox_screen_driver.lua"
LOCK_WAIT_S = 600
STAGE_WAIT_S = 90
SETTLE_S = 2.0


def read_log(path):
    return path.read_text().splitlines() if path.exists() else []


def wait_for(log_path, word, client):
    deadline = time.time() + STAGE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for {word}")
        if word in read_log(log_path):
            return
        time.sleep(0.3)
    raise RuntimeError(f"timed out waiting for {word}: {read_log(log_path)}")


def command(cache, text):
    (cache / "Lua" / "sandbox_cmd.txt").write_text(text + "\n")


def screenshot(env, path):
    subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "sandbox_screen"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default=os.environ.get("PZR_CLIENT_ADAPTER", ""))
    parser.add_argument("--software", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool", "import"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    binary = rc.build_client(args.profile)
    scratch = Path(tempfile.mkdtemp(prefix="pzr-sandbox-screen-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    log_path = cache / "Lua" / "sandbox_screen.log"
    argv = [str(binary), "-nosound", f"-cachedir={cache}"]
    if args.adapter_name:
        argv += ["pzr", "--adapter-name", args.adapter_name]
    if args.software:
        argv += (["pzr"] if not args.adapter_name else []) + ["--software"]
    rc.require_silent_audio(env, "sandbox_screen")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    status = 0
    try:
        rc.wait_for_window(env, client)
        wait_for(log_path, "menu", client)
        time.sleep(1.0)
        command(cache, "go")
        wait_for(log_path, "sandbox", client)
        time.sleep(SETTLE_S)
        screenshot(env, out / "sandbox_page1.png")
        command(cache, "page 2")
        wait_for(log_path, "page 2", client)
        time.sleep(SETTLE_S)
        screenshot(env, out / "sandbox_page2.png")
        print(f"PASS  the sandbox screen came up and its pages were taken: {out}")
        client.send_signal(signal.SIGTERM)
        rc.finish(client, "SIGTERM", out)
    except Exception as error:
        print(f"FAIL  {error}")
        status = 1
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "sandbox_screen.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    return status


if __name__ == "__main__":
    sys.exit(main())
