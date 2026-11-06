#!/usr/bin/env python3
"""Runs one Lua VM spec probe on the stock dedicated server and writes its output lines.

    python3 tests/oracle/lua_vm/run.py NAME [--tz ZONE] [--extra-mod DIR ...] [--keep] [--port N] [--auto] [--tag TAG]

Takes tests/oracle/lua_vm/probes/NAME.lua behind prelude.lua (and NAME.tail, raw bytes, appended if present), runs it through the
`explore` scenario of tools/oracle/run.py (scratch cache directory, private port, `quit` stop, one server at a time) and writes
the `out` lines to .local/lua_vm/NAME[.TAG].txt. `--tz` sets TZ in the server's environment only; `--keep` keeps the scratch
cache folder (its path is printed) so files the probe wrote can be read. `--auto` restarts the server after a probe call that took
the host script down (the call numbered by the last BEGIN line gets an ABORT line with the host's error text) until the file
runs to its end line. Research tool for spec writers; nothing here is used by the engine. Standard library only.
"""
import argparse, json, os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PROBES = ROOT / "tests/oracle/lua_vm/probes"
WORK = ROOT / ".local/lua_vm"
END_LINE = "END-OF-PROBE"


MIN_FREE_GB = 12


def wait_for_memory(max_wait_s=900):
    """Do not start a server while less than MIN_FREE_GB of memory is available (other agents run Java servers)."""
    waited = 0
    while True:
        free = 0
        for line in open("/proc/meminfo"):
            if line.startswith("MemAvailable:"):
                free = int(line.split()[1]) / 1024 / 1024
        if free >= MIN_FREE_GB or waited >= max_wait_s:
            return free
        time.sleep(15)
        waited += 15


def run_once(args, start):
    full = WORK / f"{args.name}.full.lua"
    data = f"PZR_START = {start}\nPZR_ONLY = {args.only if args.only else 'nil'}\n".encode() + (PROBES / "prelude.lua").read_bytes() + (PROBES / f"{args.name}.lua").read_bytes()
    data += f'\nout("{END_LINE}")\n'.encode()
    tail = PROBES / f"{args.name}.tail"
    if tail.exists():
        data += tail.read_bytes()
    full.write_bytes(data)
    cmd = [sys.executable, str(ROOT / "tools/oracle/run.py"), "--scenario", "explore", "--map-setup", "--port", str(args.port),
           "--timeout", str(args.timeout), "--probe-lua", str(full)]
    for m in args.extra_mod:
        cmd += ["--extra-mod", str(m)]
    if args.keep:
        cmd.append("--keep-scratch")
    env = dict(os.environ)
    env["PZR_RUNNER_AS_LIMIT_MB"] = "2048"  # memory cap of the runner process (tools/oracle/run.py); the server child lifts it
    env.pop("JAVA_TOOL_OPTIONS", None)
    wait_for_memory(900 if start == 1 else 120)  # a restart after an aborted call waits less: the machine was fine a minute ago
    if args.jopt:
        env["JAVA_TOOL_OPTIONS"] = " ".join(args.jopt)
    if args.tz:
        env["TZ"] = args.tz
    res = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=args.timeout + 120)
    text = res.stdout + res.stderr
    runs = re.findall(r"-> (/\S+/explore/\S+)", text)
    if not runs:
        print(text[-3000:])
        return None
    run_dir = Path(runs[-1])
    meta = json.loads((run_dir / "meta.json").read_text())
    lines, err = [], None
    for line in open(run_dir / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "out":
            lines.append(d["text"])
        elif d.get("kind") == "error":
            err = d.get("message")
    if args.only:
        log = (run_dir / "server.log").read_text(errors="replace").splitlines()
        hits = [l for l in log if "Exception" in l or l.startswith("ERROR") or l.startswith("SEVERE") or "attempt to" in l]
        lines.append("LOG " + " || ".join(h.strip()[:200] for h in hits[-6:]))
    return lines, err, run_dir, meta


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("name")
    ap.add_argument("--tz")
    ap.add_argument("--tag", default="")
    ap.add_argument("--extra-mod", type=Path, action="append", default=[])
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--port", type=int, default=17771)
    ap.add_argument("--timeout", type=int, default=300)
    ap.add_argument("--jopt", action="append", default=[])
    ap.add_argument("--auto", action="store_true")
    ap.add_argument("--only", type=int, help="run only the T call with this number (each risky call in its own server run)")
    args = ap.parse_args(argv)
    WORK.mkdir(parents=True, exist_ok=True)
    start, all_lines, runs = 1, [], 0
    while True:
        got = run_once(args, start)
        if got is None:
            return 1
        lines, err, run_dir, meta = got
        runs += 1
        all_lines += lines
        finished = bool(lines) and lines[-1] == END_LINE
        bad = [c["check"] for c in meta["checks"] if not c["ok"]]
        print(f"{run_dir.name}: {len(lines)} lines; valid={meta['valid']} failed_checks={bad} stop={meta['stop_method']}"
              + (f" probe_error={err!r}" if err else ""))
        if args.keep:
            print("scratch:", meta["cachedir"])
        if finished or not args.auto:
            break
        begins = [l for l in lines if l.startswith("BEGIN ")]
        if not begins:
            print("no BEGIN line; cannot restart")
            break
        n = int(begins[-1].split()[1])
        done = any(l.startswith(f"#{n} ") for l in lines)
        if done:
            start = n + 1
        else:
            all_lines.append(f"#{n} {begins[-1].split(' ', 2)[2]} => ABORT host script stopped: {err}")
            start = n + 1
        if runs >= 25:
            print("too many restarts")
            break
    suffix = f".{args.tag}" if args.tag else ""
    out = WORK / f"{args.name}{suffix}.txt"
    keep = [l for l in all_lines if not l.startswith("BEGIN ") and l != END_LINE]
    out.write_text("".join(l + "\n" for l in keep))
    print(f"{len(keep)} lines -> {out} ({runs} server runs)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
