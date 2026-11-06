#!/usr/bin/env python3
"""Runs the constants census probe on the stock dedicated server (scenario `explore`, plain world, no debug mode).

    python3 tests/oracle/census/run_census.py [PROBE.lua] [--name NAME] [--extra-mod DIR ...] [--port P]

The probe's `emit` lines are written to .local/golden/census/<NAME>/<run id>.jsonl (never committed). The server start goes
through tools/oracle/run.py, so it takes a server slot and waits for free memory (tools/oracle/resource_guard.py).
Research tool for spec writers; nothing here is used by the engine.
"""
import argparse
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("probe", type=Path, nargs="?", default=ROOT / "tests/oracle/census/census_dump.lua")
    ap.add_argument("--name", default="census")
    ap.add_argument("--extra-mod", action="append", type=Path, default=[])
    ap.add_argument("--port", type=int, default=17301)
    ap.add_argument("--timeout", type=int, default=300)
    args = ap.parse_args(argv)
    cmd = [sys.executable, str(ROOT / "tools/oracle/run.py"), "--scenario", "explore", "--port", str(args.port),
           "--timeout", str(args.timeout), "--probe-lua", str(args.probe), "--keep-scratch"]
    for mod in args.extra_mod:
        cmd += ["--extra-mod", str(mod)]
    res = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=args.timeout + 4500)
    text = res.stdout + res.stderr
    runs = re.findall(r"-> (/\S+/explore/\S+)", text)
    if "VALID" not in text or not runs:
        print(text[-3000:])
        return 1
    run_dir = Path(runs[-1])
    out_dir = ROOT / ".local/golden/census" / args.name
    out_dir.mkdir(parents=True, exist_ok=True)
    out = out_dir / f"{run_dir.name}.jsonl"
    n = 0
    scratch = ROOT / ".local/scratch" / run_dir.name
    big = scratch / "Lua" / "pzr_census.txt"
    if big.exists():
        out_big = out_dir / f"{run_dir.name}.census.jsonl"
        shutil.copy(big, out_big)
        print(f"census file {out_big} ({out_big.stat().st_size} bytes)")
    with open(out, "w") as f:
        for line in open(run_dir / "snapshots.jsonl"):
            d = json.loads(line)
            if d.get("kind") == "out":
                f.write(d["text"] + "\n")
                n += 1
            elif d.get("kind") == "error":
                print("probe error:", d.get("message"))
    shutil.rmtree(scratch, ignore_errors=True)
    print(f"{run_dir.name}: {n} lines -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
