#!/usr/bin/env python3
"""Runs one erosion probe on the stock dedicated server (scenario `explore`) in debug mode and prints its output lines.

    python3 tests/oracle/erosion/run_probe.py PROBE.lua [--out FILE] [--sandbox K=V ...] [--ndebug]

Debug mode (`-Ddebug=true` through JAVA_TOOL_OPTIONS) is what lets the Lua-visible reflection helpers read the erosion
data. `--ndebug` runs without it (control runs: the object lists must not depend on debug mode). The probe file is the
Lua text the `explore` scenario runs; each `emit(text)` becomes one `out` line, whose text is written to FILE (default:
the run folder's `erosion.jsonl`). Research tool for spec writers; nothing here is used by the engine.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("probe", type=Path)
    ap.add_argument("--out", type=Path)
    ap.add_argument("--sandbox", action="append", default=[])
    ap.add_argument("--ndebug", action="store_true")
    ap.add_argument("--jopt", action="append", default=[], help="extra JVM option, e.g. -Duser.timezone=UTC")
    ap.add_argument("--port", type=int, default=17261)
    ap.add_argument("--timeout", type=int, default=600)
    args = ap.parse_args(argv)
    cmd = [sys.executable, str(ROOT / "tools/oracle/run.py"), "--scenario", "explore", "--map-setup", "--port", str(args.port),
           "--timeout", str(args.timeout), "--probe-lua", str(args.probe)]
    for s in args.sandbox:
        cmd += ["--sandbox", s]
    env = dict(os.environ)
    opts = ([] if args.ndebug else ["-Ddebug=true"]) + args.jopt
    if opts:
        env["JAVA_TOOL_OPTIONS"] = " ".join(opts)
    res = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=args.timeout + 120)
    text = res.stdout + res.stderr
    m = re.search(r"run (\S+) attempt \d+: (VALID|INVALID|FAILED)[^\n]*-> (\S+)", text) or re.search(r"(VALID|INVALID)[^\n]*-> (\S+)", text)
    runs = re.findall(r"-> (/\S+/explore/\S+)", text)
    if "VALID" not in text or not runs:
        print(text[-3000:])
        return 1
    run_dir = Path(runs[-1])
    out = args.out or (run_dir / "erosion.jsonl")
    n = 0
    with open(out, "w") as f:
        for line in open(run_dir / "snapshots.jsonl"):
            d = json.loads(line)
            if d.get("kind") == "out":
                f.write(d["text"] + "\n")
                n += 1
            elif d.get("kind") == "error":
                print("probe error:", d.get("message"))
    print(f"{run_dir.name}: {n} lines -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
