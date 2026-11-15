#!/usr/bin/env python3
"""Stock side of the vision-smoothing harness: the scenarios of scenarios.py in the stock client, one session, with the per-update reading of the squares'
sight flags, dark multipliers and light, the look vector and the camera (tests/oracle/vision_smooth/vis_replay.lua).

    python3 tools/parity/vision_smooth/stock.py --scenarios turn90_aim_r0,walk_e_r0 --out .local/golden/vision_smooth/<set>
    python3 tools/parity/vision_smooth/stock.py --scenarios all --out .local/golden/vision_smooth/<set>
    python3 tools/parity/vision_smooth/stock.py --scenarios door_in_r0 --shots 0:400:20 --out DIR     # a picture of the paused world at those updates

The client, the hidden display, the silence of the audio, the client lock (.local/client.lock, waited for) and the scratch profile are those of
tools/oracle/client_motion.py, started behind tools/oracle/resource_guard.py (a run is about 4 GB). Output: DIR/<scenario>.jsonl (the rows of the
scenario: `vsh` header, `vs` per update, `vo` objects per update, `vf` per frame, `vse` end), DIR/shots/, DIR/meta.json (run folder, validity, hitches
per scenario). Never touches ~/Zomboid or the real display. Python 3.11+, standard library only."""
import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import scenarios  # noqa: E402
import scripts as sc  # noqa: E402

PROBE = ROOT / "tests" / "oracle" / "vision_smooth" / "vis_replay.lua"
MOTION_RESULTS = ROOT / ".local" / "motion"
CLEAN_HITCHES = 3         # a scenario with more steps off the 60-a-second length than this is not clean (the game's time step follows the real frame time)


def parse_shots(text):
    if not text:
        return []
    if ":" in text:
        a, b, step = (int(x) for x in text.split(":"))
        return list(range(a, b, step))
    return [int(x) for x in text.split(",")]


def split_rows(path):
    """scenario name -> its rows, in file order."""
    out = {}
    for text in Path(path).read_text(errors="replace").splitlines():
        try:
            row = json.loads(text)
        except json.JSONDecodeError:
            continue
        if row.get("kind") in ("vsh", "vs", "vo", "vf", "vse"):
            out.setdefault(row["scn"], []).append(row)
        elif row.get("kind") == "ev" and row.get("scn"):
            out.setdefault(row["scn"], []).append(row)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenarios", default="turn90_aim_r0", help="names and groups, comma separated (scenarios.py)")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--shots", default="", help="updates at which the world is paused and a picture taken (a:b:step or a list), in every scenario of the call")
    ap.add_argument("--label", default="vsmooth")
    ap.add_argument("--size", default="1280x720")
    ap.add_argument("--seconds", type=int, default=1800)
    ap.add_argument("--lock-wait", type=int, default=0, help="seconds to wait for the client lock (0: the client's default)")
    ap.add_argument("--refresh", type=int, default=0, help="refresh rate (Hz) of the hidden display the client is paced by (0: 60)")
    ap.add_argument("--option", action="append", default=[], metavar="KEY=VALUE", help="a client option of the stock (options.ini), repeatable; for another update rate: --refresh 30 --option frameRate=30 --option vsync=true --option uncappedFPS=false")
    ap.add_argument("--video", action="store_true", help="record a lossless video of the game window with the wall clock of every frame (video.py) from the first scenario to the last; DIR/video.mkv")
    ap.add_argument("--from-run", type=Path, help="do not run the client: split the mod output of this .local/motion run folder again")
    args = ap.parse_args()

    names = scenarios.select(args.scenarios)
    cat = scenarios.catalog()
    lines = [cat[n][0] for n in names]
    shots = {n: parse_shots(args.shots) for n in names} if args.shots else {}
    args.out.mkdir(parents=True, exist_ok=True)
    if args.from_run:
        run = args.from_run
        status = 0
    else:
        work = Path(tempfile.mkdtemp(prefix="vsmooth-"))
        (work / "pm_scenarios.lua").write_text(sc.lua_table(lines, shots))
        (work / "vs_cfg.lua").write_text(scenarios.lua_cfg(names))
        cmd = [sys.executable, str(ROOT / "tools" / "oracle" / "resource_guard.py"), "run", "--role", "motion", "--label", args.label, "--",
               sys.executable, str(ROOT / "tools" / "oracle" / "client_motion.py"), "--accept-tos", "--label", args.label, "--script", str(PROBE),
               "--extra-lua", str(work / "pm_scenarios.lua"), "--extra-lua", str(work / "vs_cfg.lua"), "--seconds", str(args.seconds), "--size", args.size]
        for opt in args.option:
            cmd += ["--option", opt]
        if args.refresh:
            cmd += ["--refresh", str(args.refresh)]
        if args.lock_wait:
            cmd += ["--lock-wait", str(args.lock_wait)]
        print("+", " ".join(cmd), flush=True)
        before = set(MOTION_RESULTS.glob(f"{args.label}-*")) if MOTION_RESULTS.exists() else set()
        started = time.time()
        proc = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
        recorder = None
        if args.video:
            import video
            cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
            recorder = video.Recorder(cfg["scratch"]["runs"], started, args.out / "video.mkv", len(names), proc, log=lambda m: print(m, flush=True))
            recorder.start()
        for line in proc.stdout:                 # the runner's own lines; the one that names the scratch profile tells the recorder which display is ours
            print(line, end="", flush=True)
            m = re.search(r"scratch profile (\S+/motion-[^/\s]+/client)", line)
            if m and recorder is not None:
                recorder.client_dir = m.group(1)
        status = proc.wait()
        if recorder is not None:
            recorder.stop_flag.set()
            recorder.join(timeout=120)
        runs = sorted(set(MOTION_RESULTS.glob(f"{args.label}-*")) - before, key=lambda p: p.stat().st_mtime)
        shutil.rmtree(work, ignore_errors=True)
        if not runs:
            print("no result folder; the client did not run", file=sys.stderr)
            return status or 1
        run = runs[-1]
    result = json.loads((run / "result.json").read_text()) if (run / "result.json").exists() else {}
    per = split_rows(run / "mod_output.jsonl") if (run / "mod_output.jsonl").exists() else {}
    report = {}
    for name in names:
        rows = per.get(name, [])
        end = next((r for r in rows if r.get("kind") == "vse"), None)
        n_updates = sum(1 for r in rows if r.get("kind") == "vs")
        want = cat[name][0][0]["updates"]
        expected_tf = 30.0 / (args.refresh or 60)      # the game's time step of one update at the display's rate (0.5 at 60 Hz)
        hitches = sum(1 for r in rows if r.get("kind") == "vs" and r.get("tf") is not None and abs(r["tf"] - expected_tf) > 0.03 * expected_tf / 0.5) if end else None
        report[name] = {"updates": n_updates, "wanted": want, "complete": bool(end) and n_updates == want, "hitches": hitches,
                        "clean": bool(end) and n_updates == want and (hitches or 0) <= CLEAN_HITCHES}
        (args.out / f"{name}.jsonl").write_text("".join(json.dumps(r, separators=(",", ":")) + "\n" for r in rows))
    if (run / "shots").exists():
        shutil.copytree(run / "shots", args.out / "shots", dirs_exist_ok=True)
    meta = {"run": run.name, "valid": bool(result.get("valid")) and all(v["complete"] for v in report.values()), "scenarios": report,
            "lua_errors_ours": result.get("lua_errors_ours"), "audio_streams": result.get("audio_streams"), "finished": result.get("finished"),
            "created_utc": datetime.now(timezone.utc).isoformat(), "status": status, "script_errors": result.get("script_errors"), "size": args.size,
            "refresh": args.refresh or 60}
    (args.out / "meta.json").write_text(json.dumps(meta, indent=1) + "\n")
    for name, v in report.items():
        print(f"  {name}: {v['updates']}/{v['wanted']} updates, hitches {v['hitches']}, {'clean' if v['clean'] else 'NOT CLEAN'}")
    print(f"{'VALID' if meta['valid'] else 'INVALID'}: {len(report)} scenarios in {args.out} (run {run.name})")
    return 0 if meta["valid"] else 2


if __name__ == "__main__":
    sys.exit(main())
