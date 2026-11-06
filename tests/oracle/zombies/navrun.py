#!/usr/bin/env python3
"""Navigation research driver (spec writer, written for this project): a persistent scratch stock server with the zombie probe mod and one
protocol bot; Lua blocks dropped into a queue folder are run one by one and their JSON lines written next to them.

    python3 tests/oracle/zombies/navrun.py serve [--debug] [--port N] [--queue DIR] [--sandbox K=V ...]

The queue (default `.local/nav/queue`): a file `NAME.lua` is run once as a block (the function `emit` is its first argument); the lines it emits
go to `NAME.out` (one JSON object or string per line). A block says it is finished by emitting a line that contains `"kind":"fin"`; the driver
waits up to `NAME.wait` seconds (first line of an optional file, default 120). A file `STOP` ends the server. Never touches ~/Zomboid.
"""
import argparse
import importlib.util
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def load_zrun():
    spec = importlib.util.spec_from_file_location("zrun", Path(__file__).with_name("zrun.py"))
    mod = importlib.util.module_from_spec(spec)
    sys.modules["zrun"] = mod
    spec.loader.exec_module(mod)
    return mod


def run_block(run, text, wait):
    """Appends one block to the probe mod's command file and collects its lines until a `fin` line, an error or the wait ends."""
    run.cmd_n += 1
    cid = f"q{run.cmd_n}"
    with open(run.cache / "Lua" / "pzr_zed_cmd.txt", "a") as f:
        f.write(f"--@@ {cid}\nlocal emit = ...\n{text}\n")
    t0 = time.time()
    rows = []
    while time.time() - t0 < wait:
        rows = [r for r in run.read_out() if r.get("id") == cid]
        if any(r.get("kind") == "err" for r in rows) or any(r.get("kind") == "out" and '"kind":"fin"' in r.get("text", "") for r in rows):
            break
        time.sleep(0.4)
    out = []
    for r in rows:
        if r.get("kind") == "out":
            out.append(r["text"])
        elif r.get("kind") == "err":
            out.append(json.dumps({"kind": "error", "text": r["text"]}))
    return out, time.time() - t0


def serve(run, queue):
    run.add_bot()
    time.sleep(run.args.warm)
    run.event("serving", queue=str(queue))
    while not (queue / "STOP").exists():
        for mv in sorted(queue.glob("*.move")):
            out_file = mv.with_suffix(".mout")
            if out_file.exists():
                continue
            x, y = (float(v) for v in mv.read_text().split())
            bot = run.bots[0]
            bot.walk_speed = 8.0
            bot.walk_to_and_wait(x, y, timeout=120)
            time.sleep(8)
            out_file.write_text(json.dumps({"x": bot.x, "y": bot.y}) + "\n")
            run.event("moved", x=round(bot.x, 1), y=round(bot.y, 1))
        for lua in sorted(queue.glob("*.lua")):
            out_file = lua.with_suffix(".out")
            if out_file.exists():
                continue
            wait_file = lua.with_suffix(".wait")
            wait = int(wait_file.read_text().split()[0]) if wait_file.exists() else 120
            try:
                text = lua.read_text()
            except OSError:
                continue
            lines, took = run_block(run, text, wait)
            tmp = out_file.with_suffix(".tmp")
            tmp.write_text("\n".join(lines) + "\n")
            tmp.replace(out_file)
            run.event("block", name=lua.name, lines=len(lines), seconds=round(took, 1))
        time.sleep(0.5)


def main():
    zrun = load_zrun()
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["serve"])
    ap.add_argument("--port", type=int, default=27720)
    ap.add_argument("--seed", default="pzr")
    ap.add_argument("--spawn", default="10640,9400")
    ap.add_argument("--sandbox", action="append", default=["ZombieConfig.PopulationMultiplier=0"])
    ap.add_argument("--ini", action="append", default=[])
    ap.add_argument("--server-arg", action="append", default=[])
    ap.add_argument("--warm", type=float, default=10)
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--keep-scratch", action="store_true")
    ap.add_argument("--label", default="NAVSERVE")
    ap.add_argument("--queue", default=str(ROOT / ".local" / "nav" / "queue"))
    args = ap.parse_args()
    queue = Path(args.queue)
    queue.mkdir(parents=True, exist_ok=True)
    (queue / "STOP").unlink(missing_ok=True)
    run = zrun.Run(args, args.label)
    try:
        run.start_server()
        serve(run, queue)
    finally:
        run.close()
    print("done", run.out)


if __name__ == "__main__":
    main()
