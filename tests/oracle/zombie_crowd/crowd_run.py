#!/usr/bin/env python3
"""ZOMBIE-CROWD runner: starts the stock client sessions of this folder, one after the other, behind the resource guard (client lock, silent audio, scratch profile,
private display; no Steam, never the real ~/Zomboid).

    python3 tests/oracle/zombie_crowd/crowd_run.py suite NAME [--pilot] [--blocks sep,att,keys,trip,hurt]   one survivable session (about 25 minutes with every block)
    python3 tests/oracle/zombie_crowd/crowd_run.py dd NAME --opt 2 --k 3 [--speed 3] [--keys none|w|shift_w|space|click] [--no-debug]    one fatal cell (about 3 minutes)
    python3 tests/oracle/zombie_crowd/crowd_run.py plan [--only SUBSTRING] [--skip-done]   the whole drag-down matrix (PLAN below), one session per line
    python3 tests/oracle/zombie_crowd/crowd_run.py list                            the sessions run so far (the manifest .local/zcrowd/manifest.jsonl)

Every session starts the client with -debug (the player's god mode only works then; cells that need a vulnerable player turn it off in Lua) and waits for the client lock
(--lock-wait 21600). The run folders are .local/motion/zcrowd_<NAME>-<id>/ (gitignored); the report is crowd_report.py. A fatal cell ends with the player dead, so its
result.json says INVALID (`player_dead_rows`); that is expected and the rows are good.
"""
import argparse, json, os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
WORK = ROOT / ".local" / "zcrowd"
MANIFEST = WORK / "manifest.jsonl"
LUA = [HERE / "crowd_lib.lua", HERE / "crowd_runs.lua", HERE / "crowd_dd.lua"]

# the drag-down matrix: name, Strength option (1 Superhuman: 2 attackers drag, 2 Normal: 3, 3 Weak: 6), zombies, speed option, keys, repeats
PLAN = []
for opt, ks in ((2, (3, 4, 6)), (1, (2, 3)), (3, (5, 6, 8))):
    for k in ks:
        PLAN.append(dict(opt=opt, k=k, speed=3, keys="none", reps=3 if (opt, k) in ((2, 3), (2, 4), (1, 2), (3, 6)) else 2))
PLAN.append(dict(opt=2, k=3, speed=1, keys="none", reps=3))        # sprinters
PLAN.append(dict(opt=2, k=2, speed=3, keys="none", reps=2))        # one below the threshold: no drag-down expected, the player dies by its wounds or lives
for keys in ("w", "shift_w", "space", "click"):
    PLAN.append(dict(opt=2, k=3, speed=3, keys=keys, reps=5))
PLAN.append(dict(opt=1, k=1, speed=3, keys="none", reps=3))        # one attacker at the lowest threshold (2): no drag-down expected
PLAN.append(dict(opt=3, k=4, speed=3, keys="none", reps=2))
PLAN.append(dict(opt=2, k=3, speed=2, keys="none", reps=3))        # fast shamblers
PLAN.append(dict(opt=2, k=3, speed=3, keys="none", reps=3, radii=[2.5, 2.5, 8.0]))   # the third attacker arrives about 4 s late
PLAN.append(dict(opt=1, k=2, speed=3, keys="none", reps=2, radii=[2.5, 8.0]))
PLAN.append(dict(opt=3, k=6, speed=3, keys="none", reps=2, radii=[2.5, 2.5, 2.5, 2.5, 2.5, 8.0]))
PLAN.append(dict(opt=2, k=3, speed=3, keys="none", reps=2, debug=False))   # the same cell in a client started without -debug (a cross-check that -debug changes nothing here)


def wrapper_dd(z, name):
    fields = ", ".join(f'{k} = {json.dumps(v)}' for k, v in {"tag": name, "opt": z["opt"], "k": z["k"], "speed": z["speed"], "keys": z["keys"]}.items())
    if z.get("radii"):
        fields += ", radii = { " + ", ".join(str(r) for r in z["radii"]) + " }"
    return f"Pz.zc = {{ {fields} }}\nPz.dofile(\"crowd_dd.lua\")\nPz.done()\n"


def run_session(name, wrapper, seconds, debug=True, meta=None):
    wdir = WORK / "wrap" / name
    wdir.mkdir(parents=True, exist_ok=True)
    wfile = wdir / f"{name}.lua"
    wfile.write_text(wrapper)
    cmd = [sys.executable, str(ROOT / "tools/oracle/resource_guard.py"), "run", "--role", "motion", "--",
           sys.executable, str(ROOT / "tools/oracle/client_motion.py"), "--accept-tos", "--lock-wait", "21600", "--label", f"zcrowd_{name}",
           "--script", str(wfile), "--seconds", str(seconds)]
    if debug:
        cmd.append("--debug")
    for f in LUA:
        cmd += ["--extra-lua", str(f)]
    t0 = time.time()
    r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    tail = (r.stdout + r.stderr).strip().splitlines()
    verdict = next((l for l in reversed(tail) if l.startswith(("VALID", "INVALID"))), tail[-1] if tail else "")
    m = re.search(r": (\S+motion/zcrowd_\S+)", verdict)
    row = {"name": name, "run": m.group(1) if m else None, "verdict": verdict, "rc": r.returncode, "seconds": round(time.time() - t0), "debug": debug, **(meta or {})}
    WORK.mkdir(parents=True, exist_ok=True)
    with MANIFEST.open("a") as f:
        f.write(json.dumps(row) + "\n")
    print(json.dumps(row), flush=True)
    return row


def done_names():
    if not MANIFEST.exists():
        return set()
    return {json.loads(l)["name"] for l in MANIFEST.read_text().splitlines() if l.strip() and json.loads(l).get("run")}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("suite"); s.add_argument("name"); s.add_argument("--pilot", action="store_true"); s.add_argument("--blocks", default="sep,att,keys,trip,hurt")
    d = sub.add_parser("dd"); d.add_argument("name"); d.add_argument("--opt", type=int, required=True); d.add_argument("--k", type=int, required=True)
    d.add_argument("--speed", type=int, default=3); d.add_argument("--keys", default="none"); d.add_argument("--no-debug", action="store_true")
    pl = sub.add_parser("plan"); pl.add_argument("--only", default=""); pl.add_argument("--skip-done", action="store_true"); pl.add_argument("--pilot", action="store_true")
    sub.add_parser("list")
    a = ap.parse_args()
    if a.cmd == "suite":
        blocks = "{ " + ", ".join(json.dumps(b) for b in a.blocks.split(",")) + " }"
        text = f"Pz.zc = {{ blocks = {blocks}, pilot = {'true' if a.pilot else 'false'} }}\nPz.dofile(\"crowd_runs.lua\")\nPz.done()\n"
        run_session(a.name, text, 1500 if a.pilot else 6600, True, {"kind": "suite", "pilot": a.pilot, "blocks": a.blocks})
    elif a.cmd == "dd":
        z = dict(opt=a.opt, k=a.k, speed=a.speed, keys=a.keys)
        run_session(a.name, wrapper_dd(z, a.name), 400, not a.no_debug, {"kind": "dd", **z})
    elif a.cmd == "plan":
        have = done_names()
        for z in PLAN:
            for rep in range(1, (1 if a.pilot else z["reps"]) + 1):
                name = f"dd_o{z['opt']}_k{z['k']}_s{z['speed']}_{z['keys']}{'_late' if z.get('radii') else ''}{'' if z.get('debug', True) else '_nodebug'}_r{rep}"
                if a.only and a.only not in name or (a.skip_done and name in have):
                    continue
                run_session(name, wrapper_dd(z, name), 400, z.get("debug", True), {"kind": "dd", **{k: v for k, v in z.items() if k != "reps"}})
    else:
        for l in (MANIFEST.read_text().splitlines() if MANIFEST.exists() else []):
            print(l)


if __name__ == "__main__":
    main()
