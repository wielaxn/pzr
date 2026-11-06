#!/usr/bin/env python3
"""Probe of harness net_stub_bot: start the replay stub server on a private port, log the Python bot and the Rust client
session into it, and keep the server's report and event log. Standard library only.

    python3 tools/parity/net_stub_bot/drive.py --out .local/engine/net_stub_bot

No game is started. When the recorded captures the replay content is made from are missing, `blocked.json` says so and
the compare script exits 3 (BLOCKED).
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
HERE = Path(__file__).resolve().parent
CONTENT_DIR = ROOT / ".local" / "golden" / "net_replay"
PREPARE = ROOT / "tools" / "protocol" / "replay_content.py"
STUB = ROOT / "target" / "release" / "examples" / "net_stub_server"
SESSION_PROBE = ROOT / "target" / "release" / "examples" / "net_session_probe"
STUB_START_TIMEOUT_S = 20
STUB_STOP_TIMEOUT_S = 10


def scenario():
    return tomllib.loads((HERE / "scenario.toml").read_text())


def blocked(out: Path, reason: str):
    out.mkdir(parents=True, exist_ok=True)
    (out / "blocked.json").write_text(json.dumps({"reason": reason}) + "\n")
    print(f"blocked: {reason}")
    return 0


def prepare_content(captures):
    """The replay content, made from the recorded captures when it is not there yet. Returns a reason when it cannot."""
    if (CONTENT_DIR / "manifest.tsv").exists():
        return None
    paths = [ROOT / ".local" / "captures" / name for name in captures]
    present = [p for p in paths if (p / "datagrams.jsonl").exists()]
    if not present or present[0] != paths[0]:
        return f"no replay content under {CONTENT_DIR} and the stock-client capture {paths[0]} is missing"
    subprocess.run([sys.executable, str(PREPARE), *map(str, present)], cwd=ROOT, check=True)
    return None


def target_dir():
    """Cargo's target directory (the workspace may redirect it)."""
    try:
        text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT, capture_output=True,
                              text=True, check=True).stdout
        return Path(json.loads(text)["target_directory"])
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError):
        return ROOT / "target"


def start_stub(binary: Path, port: int, out: Path):
    log = open(out / "stub.log", "wb")
    process = subprocess.Popen(
        [str(binary), "--port", str(port), "--report", str(out / "server.json"), "--events", str(out / "events.jsonl")],
        cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
    deadline = time.time() + STUB_START_TIMEOUT_S
    while time.time() < deadline:
        if "listening" in (out / "stub.log").read_text(errors="replace"):
            return process
        if process.poll() is not None:
            raise RuntimeError("the stub server exited early; see " + str(out / "stub.log"))
        time.sleep(0.1)
    stop_stub(process)
    raise RuntimeError("the stub server did not start in time; see " + str(out / "stub.log"))


def stop_stub(process):
    """SIGTERM to the stub's own process group, then SIGKILL of that exact group (never a pattern match)."""
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(STUB_STOP_TIMEOUT_S)
        except subprocess.TimeoutExpired:
            pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass


def run_client(argv, log_path: Path, timeout: float):
    with open(log_path, "wb") as log:
        return subprocess.run(argv, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, timeout=timeout).returncode


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    for name in ("blocked.json", "rust.json", "python.json", "server.json", "events.jsonl", "meta.json"):
        (out / name).unlink(missing_ok=True)
    cfg = scenario()["session"]
    reason = prepare_content(cfg["captures"])
    if reason:
        return blocked(out, reason)
    binary = target_dir() / "release" / "examples" / "net_stub_server"
    probe = target_dir() / "release" / "examples" / "net_session_probe"
    if not binary.exists() or not probe.exists():
        return blocked(out, f"build the examples first (cargo build -p pz-net --release --example net_stub_server --example net_session_probe): {binary}")
    port = cfg["port"]
    meta = {"port": port, "started_utc": datetime.now(timezone.utc).isoformat(), "clients": {}}
    stub = start_stub(binary, port, out)
    limit = cfg["login_timeout_s"] + cfg["world_seconds"] + 60
    try:
        rust = [str(probe), "--port", str(port), "--user", "rsplayer", "--world-seconds", str(cfg["rust_world_seconds"]),
                "--login-timeout", str(cfg["login_timeout_s"]), "--out", str(out / "rust.json")]
        meta["clients"]["rust"] = run_client(rust, out / "rust.log", limit)
        python = [sys.executable, str(HERE.parent / "net_session" / "python_side.py"), "--port", str(port), "--user", "pyplayer",
                  "--world-seconds", str(cfg["world_seconds"]), "--login-timeout", str(cfg["login_timeout_s"]),
                  "--out", str(out / "python.json")]
        meta["clients"]["python"] = run_client(python, out / "python.log", limit)
        time.sleep(1.5)   # one more report write
    finally:
        stop_stub(stub)
        meta["ended_utc"] = datetime.now(timezone.utc).isoformat()
        (out / "meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
