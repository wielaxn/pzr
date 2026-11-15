#!/usr/bin/env python3
"""Our side of the vision-smoothing harness.

    python3 tools/parity/vision_smooth/ours.py log --scenarios all --out .local/golden/vision_smooth/<set>/ours
    python3 tools/parity/vision_smooth/ours.py flags --scenarios turn,walk,pan --out .local/golden/vision_smooth/<set>/ours_flags
    python3 tools/parity/vision_smooth/ours.py pictures --scenario turn90_aim_r0 --updates 38:80:2 --out DIR [--no-lock]

`log`: our client plays each scenario's key script window-less (`pz-client -nosound pzr --profile faithful --position-log OUT script FILE --then-exit`, a second or
two each) and writes one position log per scenario: the player's place, facing (the axis our cone takes), body angle, twist, aim flag, camera pan and offsets
per update. The same script file drives the stock capture (stock.py).

`flags`: the same with `--flag-log DIR` (the flags of our played character's view per update in the stock probe's shape: `analyse.py DIR`, `compare.py`).

`pictures`: the window client (a private hidden display, silent, scratch home: tools/parity/player_motion/capture_ours.py, which uses the helpers of
tools/parity/client_window/run_client.py) plays the script one update a frame, holds the world after update N and writes the picture of the last frame
(`--step-to N --capture`), for each wanted update N; the client lock is taken first (waited for). Python 3.11+, standard library only."""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import scenarios  # noqa: E402

CLIENT = ROOT / "crates" / "target" / "release" / "pz-client"


def silent_env(extra=None):
    import os
    env = dict(os.environ)
    for k in ("DISPLAY", "WAYLAND_DISPLAY"):
        env.pop(k, None)
    env["PZR_AUDIO"] = "nosound"
    env.update(extra or {})
    return env


def log_one(name, out_dir, profile="faithful", extra=None):
    out_dir.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="vsmooth-ours-"))
    script = scenarios.write_script(name, work)
    log = out_dir / f"{name}.pos.jsonl"
    cmd = [str(CLIENT), "-nosound", "pzr", "--profile", profile, "--position-log", str(log), "script", str(script), "--then-exit", *(extra or [])]
    done = subprocess.run(cmd, cwd=ROOT, env=silent_env(), capture_output=True, text=True, timeout=300)
    if done.returncode != 0 or not log.exists():
        raise SystemExit(f"{' '.join(cmd)}\n{done.stderr[-1500:]}")
    return log


def flags_one(name, out_dir, profile="faithful", client=None, extra=None):
    """Plays the scenario's script window-less with `--flag-log`: `out_dir/<name>.jsonl` holds the flags of our played character's view per update, in the
    shape of the stock probe, for analyse.py and compare.py."""
    out_dir.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="vsmooth-flags-"))
    script = scenarios.write_script(name, work)
    cmd = [str(client or CLIENT), "-nosound", "pzr", "--profile", profile, "--flag-log", str(out_dir), "script", str(script), "--then-exit", *(extra or [])]
    done = subprocess.run(cmd, cwd=ROOT, env=silent_env(), capture_output=True, text=True, timeout=600)
    log = out_dir / f"{name}.jsonl"
    if done.returncode != 0 or not log.exists():
        raise SystemExit(f"{' '.join(cmd)}\n{done.stderr[-1500:]}")
    return log


def read_log(path):
    """The update rows of a position log: per update su (the script update, 0 after the settle), n, x, y, facing, body, aim, pan, centre, drawn, twist."""
    rows = [json.loads(t) for t in Path(path).read_text().splitlines() if t.strip()]
    head = next(r for r in rows if r.get("kind") == "header")
    ups = [r for r in rows if r.get("kind") == "update"]
    return head, ups


def parse_updates(text):
    if ":" in text:
        a, b, step = (int(x) for x in text.split(":"))
        return list(range(a, b, step))
    return [int(x) for x in text.split(",")]


def cmd_log(args):
    names = scenarios.select(args.scenarios)
    for name in names:
        log = log_one(name, args.out, args.profile)
        print(f"{name}: {log}")


def cmd_flags(args):
    for name in scenarios.select(args.scenarios):
        log = flags_one(name, args.out, args.profile, args.client)
        print(f"{name}: {log}")


def cmd_pictures(args):
    import capture_ours
    from run_client import Display, client_env
    import importlib.util
    spec = importlib.util.spec_from_file_location("pzr_screens_runner", ROOT / "tools" / "oracle" / "screens.py")
    scr = importlib.util.module_from_spec(spec)
    sys.modules["pzr_screens_runner"] = scr
    spec.loader.exec_module(scr)
    work = Path(tempfile.mkdtemp(prefix="vsmooth-pics-"))
    script = scenarios.write_script(args.scenario, work)
    lines = scenarios.catalog()[args.scenario][0]
    settle = lines[0]["settle"]
    args.out.mkdir(parents=True, exist_ok=True)
    lock = None
    if not args.no_lock:
        lock = scr.Lock(args.lock_wait, lambda text: print(text, flush=True))
    scratch = Path(tempfile.mkdtemp(prefix="vsmooth-disp-"))
    display = Display(scratch, tuple(int(v) for v in args.size.split("x")))
    try:
        env = client_env(display, scratch)
        for update in parse_updates(args.updates):
            png = args.out / f"{args.scenario}_{update}.png"
            capture_ours.capture_update(script, settle, update, png, env, args.size, ["--profile", args.profile], log=args.out / f"{args.scenario}_{update}.log.jsonl")
            print(png, flush=True)
    finally:
        display.stop()
        if lock is not None:
            lock.release()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    a = sub.add_parser("log")
    a.add_argument("--scenarios", default="all")
    a.add_argument("--out", required=True, type=Path)
    a.add_argument("--profile", default="faithful")
    f = sub.add_parser("flags", help="the flag log of our client (--flag-log) for each scenario")
    f.add_argument("--scenarios", default="turn,walk,pan")
    f.add_argument("--out", required=True, type=Path)
    f.add_argument("--profile", default="faithful")
    f.add_argument("--client", type=Path, default=None, help="a client binary other than the release one")
    b = sub.add_parser("pictures")
    b.add_argument("--scenario", required=True)
    b.add_argument("--updates", required=True, help="a:b:step or a list of script updates")
    b.add_argument("--out", required=True, type=Path)
    b.add_argument("--size", default="1280x720")
    b.add_argument("--profile", default="faithful")
    b.add_argument("--lock-wait", type=int, default=600)
    b.add_argument("--no-lock", action="store_true")
    args = ap.parse_args()
    {"log": cmd_log, "flags": cmd_flags, "pictures": cmd_pictures}[args.cmd](args)


if __name__ == "__main__":
    main()
