#!/usr/bin/env python3
"""Compare of harness net_pump: checks the pump probe's report for the things the net tests assert, so a pump that is equal on both
trees but broken cannot pass.

    python3 tools/parity/net_pump/compare.py

For each run (clean link, lossy link): the client entered the world and loaded every chunk it asked for, neither side saw a packet that
did not decode or that the script does not expect, the server counted a login, an entry into the world and a left client, and no client
or user remained at the end. Exit status 0 pass, 1 differences, 3 the probe could not run (no replay content).
"""
import json
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from net_engine import engine_dir  # noqa: E402

EXIT_PASS, EXIT_DIFFERENT, EXIT_BLOCKED = 0, 1, 3


def settings():
    return tomllib.loads((HERE / "scenario.toml").read_text())["compare"]


def judge_run(run, cfg):
    name = run["run"]
    problems = []
    if run["client_entered_world_at_ms"] is None:
        problems.append(f"{name}: the client never entered the world")
    if run["client_chunks_loaded"] != cfg["chunks_requested"]:
        problems.append(f"{name}: {run['client_chunks_loaded']} chunks loaded, {cfg['chunks_requested']} asked for")
    if run["client_packets_failed"]:
        problems.append(f"{name}: the client could not decode {run['client_packets_failed']} packets")
    stats = run["server_stats"]
    for needle in ("decode_errors: 0", "logins_accepted: 1", "entered_world: 1", "unexpected: {}"):
        if needle not in stats:
            problems.append(f"{name}: the server's counters lack `{needle}`")
    if not any("Left(Disconnected)" in line for line in run["server_events"]):
        problems.append(f"{name}: the server did not see the client leave")
    if run["server_clients_at_end"] or run["server_users_online_at_end"]:
        problems.append(f"{name}: a client or user remained at the end")
    return problems


def run():
    directory = engine_dir("net_pump")
    if (directory / "blocked.json").exists():
        print("BLOCKED: " + json.loads((directory / "blocked.json").read_text())["reason"])
        return EXIT_BLOCKED
    try:
        report = json.loads((directory / "pump_report.json").read_text())
    except (OSError, ValueError) as error:
        print(f"FAIL: the report is missing ({error})")
        return EXIT_DIFFERENT
    cfg = settings()
    problems = [problem for one in report["runs"] for problem in judge_run(one, cfg)]
    summary = "; ".join(f"{r['run']}: {r['datagrams']} datagrams, wire {r['wire_digest']}, {len(r['server_events'])} events"
                        for r in report["runs"])
    if problems:
        print("FAIL: " + summary)
        for line in problems:
            print("  - " + line)
        return EXIT_DIFFERENT
    print("PASS: " + summary)
    return EXIT_PASS


if __name__ == "__main__":
    sys.exit(run())
