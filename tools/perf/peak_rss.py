#!/usr/bin/env python3
"""Runs a command inside a memory-capped cgroup scope (no swap) and prints its peak resident memory and wall time.

    python3 tools/perf/peak_rss.py [--cap-mb 3072] [--timeout 300] -- COMMAND ARGS...

The scope is not optional: `--cap-mb` can lower the cap (at most 3072; a cargo build is not run through this tool), and without systemd-run the tool refuses to run.
The command's own output goes to stdout and stderr; the last line is `peak_rss_mb=... wall_s=... exit=...` (also in the json file of `--json`).
Offscreen examples and window-less runs only: a window client goes through tools/perf/mem_probe.py (private display, watchdog).
"""
import argparse
import json
import resource
import shutil
import subprocess
import sys
import time

MAX_CAP_MB = 3072


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cap-mb", type=int, default=MAX_CAP_MB)
    parser.add_argument("--timeout", type=int, default=300)
    parser.add_argument("--json", default="")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("no command")
    if shutil.which("systemd-run") is None:
        print("refusing to run without systemd-run: the command needs a memory cap")
        return 3
    cap = min(args.cap_mb, MAX_CAP_MB)
    scope = ["systemd-run", "--user", "--scope", "-q", "-p", f"MemoryMax={cap}M", "-p", f"MemoryHigh={cap * 5 // 6}M", "-p", "MemorySwapMax=0", "--"]
    started = time.monotonic()
    try:
        code = subprocess.run([*scope, *command], timeout=args.timeout).returncode
    except subprocess.TimeoutExpired:
        code = -9
    wall = time.monotonic() - started
    peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024.0
    result = {"peak_rss_mb": round(peak, 0), "wall_s": round(wall, 1), "exit": code, "cap_mb": cap}
    print("peak_rss_mb={peak_rss_mb} wall_s={wall_s} exit={exit} cap_mb={cap_mb}".format(**result))
    if args.json:
        open(args.json, "w").write(json.dumps(result))
    return 0 if code == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
