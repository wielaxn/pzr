#!/usr/bin/env python3
"""Runs tests/oracle/logging/probe_logging.lua on the stock dedicated server with chosen log arguments (spec/ui/logging.md).

    python3 tests/oracle/logging/run.py TAG [--flood N] [--jopt=-Ddebug=true] -- SERVER_ARG [SERVER_ARG ...]

One server through tools/oracle/run.py (resource guard, scratch cache folder, silent: a server makes no sound). Copies the
probe's `out` lines and the server's own files (console, Logs/ set, folder listing) to .local/logging/TAG/ (not committed). Research tool;
nothing here is used by the engine.
"""
import argparse, json, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PROBE = Path(__file__).with_name("probe_logging.lua")
WORK = ROOT / ".local/logging"


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("tag")
    ap.add_argument("--flood", type=int, default=0, help="print this many 100-character lines from the probe")
    ap.add_argument("--jopt", action="append", default=[])
    ap.add_argument("--timeout", type=int, default=240)
    ap.add_argument("--port", type=int, default=17781)
    ap.add_argument("server_args", nargs="*")
    args = ap.parse_args(argv)
    dest = WORK / args.tag
    shutil.rmtree(dest, ignore_errors=True)
    dest.mkdir(parents=True)
    probe = dest / "probe.full.lua"
    head = f"PZR_LG_FLOOD = {args.flood or 'nil'}\n"
    probe.write_text(head + PROBE.read_text() + '\nout("END-OF-PROBE")\n')
    cmd = [sys.executable, str(ROOT / "tools/oracle/run.py"), "--scenario", "explore", "--map-setup", "--port", str(args.port),
           "--timeout", str(args.timeout), "--probe-lua", str(probe), "--keep-scratch"]
    cmd += [f"--server-arg={a}" for a in args.server_args]
    env = dict(os.environ)
    env["PZR_RUNNER_AS_LIMIT_MB"] = "2048"
    env.pop("JAVA_TOOL_OPTIONS", None)
    if args.jopt:
        env["JAVA_TOOL_OPTIONS"] = " ".join(args.jopt)
    res = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=args.timeout + 120)
    text = res.stdout + res.stderr
    (dest / "runner.txt").write_text(text[-6000:])
    runs = re.findall(r"-> (/\S+/explore/\S+)", text)
    if not runs:
        print(text[-2000:])
        return 1
    run_dir = Path(runs[-1])
    meta = json.loads((run_dir / "meta.json").read_text())
    lines = [json.loads(l).get("text") for l in open(run_dir / "snapshots.jsonl") if '"kind":"out"' in l]
    (dest / "probe_out.txt").write_text("".join(l + "\n" for l in lines if l))
    cache = Path(meta["cachedir"])
    for name in ("server-console.txt",):
        if (cache / name).exists():
            shutil.copy(cache / name, dest / name)
    if (cache / "Logs").exists():
        shutil.copytree(cache / "Logs", dest / "Logs")
    listing = []
    for p in sorted(cache.rglob("*")):
        if "Logs" in p.parts or p.name in ("server-console.txt", "console.txt") or p.parent == cache:
            if p.is_file() and (p.parent == cache or "Logs" in p.parts):
                listing.append(f"{p.relative_to(cache)}\t{p.stat().st_size}")
    (dest / "listing.tsv").write_text("\n".join(listing) + "\n")
    bad = [c["check"] for c in meta["checks"] if not c["ok"]]
    print(f"{run_dir.name}: {len(lines)} out lines; valid={meta['valid']} failed_checks={bad}; copied to {dest}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
