#!/usr/bin/env python3
"""Stock side of the player-motion harness: runs key scripts in the stock client (a client mod; Lua only) and writes one position-log file
per scenario run.

    python3 tools/oracle/player_motion_stock.py --scenarios reversal_run_da --repeat 2 --out .local/golden/player_motion/run1
    python3 tools/oracle/player_motion_stock.py --scenarios turn --out DIR             # a group: reversal start stop turn sneak all
    python3 tools/oracle/player_motion_stock.py --scenarios reversal_run_da --shots 0:300:1 --out DIR     # a screenshot of the paused world per update

All scenarios of a call run in ONE client session (a start costs minutes and 4 GB). Input is applied at update granularity (see
tests/oracle/player_motion/replay.lua); the client, display, silence of audio, the client lock and the scratch profile are those of
tools/oracle/client_motion.py, run behind tools/oracle/resource_guard.py. Output: DIR/<scenario>.jsonl (pzr-position-log/1 family),
DIR/shots/<scenario>_<update>.png, DIR/meta.json (run folder, validity). Gitignored places only (.local/).
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import scripts as sc          # noqa: E402
import stock_log              # noqa: E402

REPLAY = ROOT / "tests" / "oracle" / "player_motion" / "replay.lua"
MOTION_RESULTS = ROOT / ".local" / "motion"


def parse_shots(text):
    """'a:b:step' or 'u1,u2,...' -> list of updates."""
    if not text:
        return []
    if ":" in text:
        a, b, step = (int(x) for x in text.split(":"))
        return list(range(a, b, step))
    return [int(x) for x in text.split(",")]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenarios", default="reversal_run_da", help="names and groups, comma separated")
    ap.add_argument("--repeat", type=int, default=1, help="run each scenario this many times in the session")
    ap.add_argument("--script", action="append", default=[], metavar="FILE.jsonl", help="a key script of your own (repeatable)")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--shots", default="", help="updates to capture (a:b:step or a list) in the scripts given with --script; the script must be long enough")
    ap.add_argument("--label", default="pmotion")
    ap.add_argument("--size", default="1280x720")
    ap.add_argument("--seconds", type=int, default=1800)
    ap.add_argument("--lock-wait", type=int, default=0, help="seconds to wait for the client lock (0: the client's default, 1800)")
    ap.add_argument("--refresh", type=int, default=0, help="refresh rate (Hz) of the hidden display the stock client is paced by (0: 60)")
    ap.add_argument("--option", action="append", default=[], metavar="KEY=VALUE")
    ap.add_argument("--debug", action="store_true", help="start the client with -debug")
    ap.add_argument("--from-run", type=Path, help="do not run the client: convert the mod output of this .local/motion run folder again")
    args = ap.parse_args()

    scripts = {}
    for name in (sc.select(args.scenarios) if args.scenarios else []):
        scripts[name] = sc.catalog()[name]
    for path in args.script:
        lines = sc.read_jsonl(path)
        scripts[lines[0]["name"]] = lines
    shots = {}
    for path in args.script:      # screenshots are asked for in the scripts given with --script (the catalog scenarios stay unpaused, except those whose
        if args.shots:            # own first line lists "shots", the `pose_*` ones: their pictures and bone dumps are taken at that update)
            shots[sc.read_jsonl(path)[0]["name"]] = parse_shots(args.shots)
    order = [scripts[n] for n in scripts for _ in range(args.repeat)]
    if args.from_run:
        rows = stock_log.read_mod_rows(args.from_run / "mod_output.jsonl")
        written = stock_log.write_logs(rows, {n: sc.catalog()[n] for n in {r["scn"] for r in rows if r.get("kind") == "pmh"} if n in sc.catalog()}, args.out, args.from_run.name)
        print(f"converted {len(written)} scenario runs into {args.out}")
        return 0
    work = Path(tempfile.mkdtemp(prefix="pmotion-"))
    lua = work / "pm_scenarios.lua"
    lua.write_text(sc.lua_table(order, shots))
    cmd = [sys.executable, str(ROOT / "tools" / "oracle" / "resource_guard.py"), "run", "--role", "motion", "--label", args.label, "--",
           sys.executable, str(ROOT / "tools" / "oracle" / "client_motion.py"), "--accept-tos", "--label", args.label, "--script", str(REPLAY),
           "--extra-lua", str(lua), "--seconds", str(args.seconds), "--size", args.size]
    for opt in args.option:
        cmd += ["--option", opt]
    if args.refresh:
        cmd += ["--refresh", str(args.refresh)]
    if args.lock_wait:
        cmd += ["--lock-wait", str(args.lock_wait)]
    if args.debug:
        cmd.append("--debug")
    print("+", " ".join(cmd), flush=True)
    before = set(MOTION_RESULTS.glob(f"{args.label}-*")) if MOTION_RESULTS.exists() else set()
    status = subprocess.run(cmd, cwd=ROOT).returncode
    runs = sorted(set(MOTION_RESULTS.glob(f"{args.label}-*")) - before, key=lambda p: p.stat().st_mtime)
    shutil.rmtree(work, ignore_errors=True)
    if not runs:
        print("no result folder; the client did not run", file=sys.stderr)
        return status or 1
    run = runs[-1]
    result = json.loads((run / "result.json").read_text()) if (run / "result.json").exists() else {}
    rows = stock_log.read_mod_rows(run / "mod_output.jsonl") if (run / "mod_output.jsonl").exists() else []
    written = stock_log.write_logs(rows, scripts, args.out, run.name)
    if (run / "shots").exists():
        shutil.copytree(run / "shots", args.out / "shots", dirs_exist_ok=True)
    complete = [p.name for p in written if json.loads(p.read_text().splitlines()[-1]).get("complete")]
    meta = {"run": run.name, "valid": bool(result.get("valid")) and len(complete) == len(written) and bool(written), "scenarios": [p.name for p in written],
            "complete": complete, "lua_errors_ours": result.get("lua_errors_ours"), "audio_streams": result.get("audio_streams"),
            "finished": result.get("finished"), "created_utc": datetime.now(timezone.utc).isoformat(), "status": status,
            "script_errors": result.get("script_errors")}
    (args.out / "meta.json").write_text(json.dumps(meta, indent=1) + "\n")
    print(f"{'VALID' if meta['valid'] else 'INVALID'}: {len(written)} scenario runs in {args.out} (run {run.name})")
    return 0 if meta["valid"] else 2


if __name__ == "__main__":
    sys.exit(main())
