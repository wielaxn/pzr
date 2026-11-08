#!/usr/bin/env python3
"""Probe of harness net_session: start one stock dedicated server, join it with the Rust client session and then with the
Python bot, and write both reports. Standard library only.

    python3 tools/parity/net_session/drive.py --out .local/engine/net_session

The outer call puts the work behind the oracle resource guard (`tools/oracle/resource_guard.py run`: a server slot, 8 GB of
free memory, a hard deadline); the inner call (`--inner`, started by the guard) runs the server and the clients one at a
time. The server is `tools/protocol/capture.py --serve-only --no-proxy` (scratch cache directory, private port, no Steam,
headless: no audio device is opened), stopped with SIGTERM to that process group and then by its exact pid. The game
client is never started. Nothing touches ~/Zomboid.

When the install or the server tooling is missing, or the guard gives up waiting, no report is written; `blocked.json` says
why and the compare script exits 3 (BLOCKED).
"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from net_engine import cargo_manifest_args, engine_dir, target_dir, write_verdict  # noqa: E402
HERE = Path(__file__).resolve().parent
GUARD = ROOT / "tools" / "oracle" / "resource_guard.py"
CAPTURE = ROOT / "tools" / "protocol" / "capture.py"
EX_TEMPFAIL = 75
SERVER_START_TIMEOUT_S = 300
SERVER_STOP_TIMEOUT_S = 120


def scenario():
    return tomllib.loads((HERE / "scenario.toml").read_text())


def blocked(out: Path, reason: str):
    out.mkdir(parents=True, exist_ok=True)
    (out / "blocked.json").write_text(json.dumps({"reason": reason}) + "\n")
    print(f"blocked: {reason}")
    return 0


def outer(args):
    out = Path(args.out)
    if out.exists():
        for name in ("blocked.json", "rust.json", "python.json", "server.log", "meta.json"):
            (out / name).unlink(missing_ok=True)
    try:
        install = Path(tomllib.loads((ROOT / ".local" / "config.toml").read_text())["install"]["oracle"])
    except (OSError, KeyError, ValueError) as e:
        return blocked(out, f"no oracle install configured in .local/config.toml ({e})")
    if not (install / "start-server.sh").exists() or not CAPTURE.exists() or not GUARD.exists():
        return blocked(out, f"the stock server cannot be started: {install}/start-server.sh, capture.py or the guard is missing")
    command = [sys.executable, str(GUARD), "run", "--role", "net_session", "--label", "net_session", "--",
               sys.executable, str(Path(__file__).resolve()), "--inner", "--out", str(out)]
    status = subprocess.run(command, cwd=ROOT).returncode
    if status == EX_TEMPFAIL:
        return blocked(out, "the resource guard found no server slot or not enough free memory in time")
    return status


def start_server(port, out: Path, run_id: str):
    log = open(out / "serve.log", "wb")
    process = subprocess.Popen(
        [sys.executable, str(CAPTURE), "--serve-only", "--no-proxy", "--server-port", str(port), "--run-id", run_id],
        cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    deadline = time.time() + SERVER_START_TIMEOUT_S
    while time.time() < deadline:
        if "serving; send SIGTERM" in (out / "serve.log").read_text(errors="replace"):
            return process
        if process.poll() is not None:
            raise RuntimeError("the server tool exited early; see " + str(out / "serve.log"))
        time.sleep(1)
    stop_server(process)
    raise RuntimeError("the server did not start in time; see " + str(out / "serve.log"))


def stop_server(process):
    """SIGTERM to the tool's process group (it asks the game server to quit), then SIGKILL of that exact group."""
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(SERVER_STOP_TIMEOUT_S)
        except subprocess.TimeoutExpired:
            pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass


def run_client(argv, log_path: Path, timeout: float):
    with open(log_path, "wb") as log:
        return subprocess.run(argv, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, timeout=timeout,
                              env={**os.environ, "CARGO_BUILD_JOBS": "2"}).returncode


def inner(args):
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    session = scenario()["session"]
    port = session["port"]
    run_id = "netsession-" + datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    common = ["--port", str(port), "--world-seconds", str(session["world_seconds"]),
              "--login-timeout", str(session["login_timeout_s"])]
    meta = {"run_id": run_id, "port": port, "started_utc": datetime.now(timezone.utc).isoformat(), "clients": {}}
    server = start_server(port, out, run_id)
    try:
        limit = session["login_timeout_s"] + session["world_seconds"] + 120
        rust = ["cargo", "run", *cargo_manifest_args(), "-p", "pz-net", "--release", "--example", "net_session_probe", "--"]
        meta["clients"]["rust"] = run_client(rust + common + ["--user", "rsplayer", "--out", str(out / "rust.json")],
                                             out / "rust.log", limit)
        python = [sys.executable, str(HERE / "python_side.py")]
        meta["clients"]["python"] = run_client(python + common + ["--user", "pyplayer", "--out", str(out / "python.json")],
                                               out / "python.log", limit)
    finally:
        stop_server(server)
        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        capture_dir = ROOT / ".local" / "captures" / run_id
        for name in ("server.log",):
            if (capture_dir / name).exists():
                (out / name).write_bytes((capture_dir / name).read_bytes())
        (out / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
        subprocess.run(["rm", "-rf", str(capture_dir)])
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True)
    ap.add_argument("--inner", action="store_true", help="used by the guard: run the server and the clients")
    args = ap.parse_args()
    return inner(args) if args.inner else outer(args)


if __name__ == "__main__":
    sys.exit(main())
