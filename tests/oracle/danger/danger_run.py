#!/usr/bin/env python3
"""DANGER probes on the stock client: starts one session behind the resource guard (client lock, silent audio, scratch profile, private display; no Steam, never the real
~/Zomboid), with the client's -debug, the Lua files of this folder and tests/oracle/zombie_crowd/crowd_lib.lua next to the script.

    python3 tests/oracle/danger/danger_run.py NAME CONFIG.lua --lua FILE.lua [--lua FILE2.lua ...] [--seconds 3000]

CONFIG.lua is the text that is put in front of the probe: a table assigned to a Pz field (for example `Pz.d1 = { blocks = { "dirs" }, n = 8 }`), then the file of the probe is
run with Pz.dofile. `--main FILE` is the probe file (default d1_live.lua). The run folder is .local/motion/danger_NAME-<id>/ (mod_output.jsonl, result.json, client.log); the
caller copies the good ones to .local/golden/danger_probes/. One session = one client; the client lock serialises sessions (--lock-wait 21600).
"""
import argparse, json, re, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
WORK = ROOT / ".local" / "danger"
LIBS = [ROOT / "tests/oracle/zombie_crowd/crowd_lib.lua"]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("name")
    ap.add_argument("config", help="Lua text (or a file name) set before the probe runs")
    ap.add_argument("--main", default="d1_live.lua")
    ap.add_argument("--lua", action="append", default=[], help="more files of this folder to copy next to the script")
    ap.add_argument("--seconds", type=int, default=3000)
    ap.add_argument("--no-debug", action="store_true")
    ap.add_argument("--zspeed", type=int, default=None)
    a = ap.parse_args()
    cfg = Path(a.config).read_text() if Path(a.config).exists() else a.config
    wdir = WORK / "wrap" / a.name
    wdir.mkdir(parents=True, exist_ok=True)
    wfile = wdir / f"{a.name}.lua"
    wfile.write_text(f"{cfg}\nPz.dofile(\"{a.main}\")\nPz.done()\n")
    cmd = [sys.executable, str(ROOT / "tools/oracle/resource_guard.py"), "run", "--role", "motion", "--",
           sys.executable, str(ROOT / "tools/oracle/client_motion.py"), "--accept-tos", "--lock-wait", "21600", "--label", f"danger_{a.name}",
           "--script", str(wfile), "--seconds", str(a.seconds)]
    if not a.no_debug:
        cmd.append("--debug")
    if a.zspeed:
        cmd += ["--zspeed", str(a.zspeed)]
    for f in LIBS + [HERE / a.main] + [HERE / x for x in a.lua]:
        cmd += ["--extra-lua", str(f)]
    t0 = time.time()
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    tail = (r.stdout + r.stderr).strip().splitlines()
    verdict = next((l for l in reversed(tail) if l.startswith(("VALID", "INVALID"))), tail[-1] if tail else "")
    m = re.search(r": (\S+motion/danger_\S+)", verdict)
    row = {"name": a.name, "run": m.group(1) if m else None, "verdict": verdict, "rc": r.returncode, "seconds": round(time.time() - t0)}
    WORK.mkdir(parents=True, exist_ok=True)
    with (WORK / "manifest.jsonl").open("a") as f:
        f.write(json.dumps(row) + "\n")
    print(json.dumps(row), flush=True)


if __name__ == "__main__":
    main()
