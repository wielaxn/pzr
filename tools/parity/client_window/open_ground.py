#!/usr/bin/env python3
"""Run about on open ground in the live client and tell whether the simulated place or the picture stalls.

Starts `pz-client pzr play --position-log --frame-trace` on a private hidden display, holds the run key and alternates A and D (or
another pair) every N milliseconds for a number of seconds, then reads both logs:

  * the position log (the simulation, one line per update): updates with keys held in which the place did not move, in stretches, with
    the blocker the collision reported (`hit`) and the square state;
  * the frame trace (the picture, one line per pass): stretches in which the place the picture was made at did not change although the
    simulated place moved.

A stall in the first is a hold of the player (collision or loading); a stall in the second only is the renderer's. A client of the owner is
never touched: only the processes this script starts are stopped. The client runs silent (PZR_AUDIO=nosound, scratch home, no sound socket: the helpers of run_client.py).

    python3 tools/parity/client_window/open_ground.py [--seconds 20] [--every 150] [--keys a,d] [--gait Shift_L] [--json FILE]
"""
import argparse
import json
import math
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_client  # noqa: E402

SETTLE_S = 3.0
STALL_UPDATES = 6          # updates in a row with keys held and no step
STALL_PASSES_S = 0.3       # seconds in which the picture's place did not change while the simulated one moved
STILL = 1e-6


def sim_stalls(updates):
    stalls, start, last = [], None, None
    for line in updates:
        moved = last is not None and math.hypot(line["pos"][0] - last["pos"][0], line["pos"][1] - last["pos"][1]) > STILL
        held = bool(line.get("keys"))
        if held and last is not None and not moved:
            start = start or line
        else:
            if start is not None and line["n"] - start["n"] >= STALL_UPDATES:
                stalls.append({"from": start["n"], "updates": line["n"] - start["n"], "pos": start["pos"], "hit": start.get("hit"),
                               "sq": start.get("sq"), "keys": start.get("keys")})
            start = None
        last = line
    return stalls


def picture_stalls(frames, moved_between):
    """Stretches of passes in which `followed` did not change for STALL_PASSES_S while the simulation moved (moved_between(ms0, ms1))."""
    stalls, start = [], None
    for a, b in zip(frames, frames[1:]):
        same = a["followed"][:2] == b["followed"][:2]
        if same and start is None:
            start = a
        if (not same or b is frames[-1]) and start is not None:
            if (a["at_ms"] - start["at_ms"]) / 1000 >= STALL_PASSES_S:
                stalls.append({"from_ms": start["at_ms"], "seconds": round((a["at_ms"] - start["at_ms"]) / 1000, 2), "at": start["followed"]})
            start = None
    return stalls


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--seconds", type=float, default=20.0)
    parser.add_argument("--every", type=int, default=150, help="milliseconds between the key changes")
    parser.add_argument("--keys", default="a,d", help="the two keys alternated, or one key (held)")
    parser.add_argument("--gait", default="Shift_L", help="held all along: Shift_L (run), Alt_L (sprint) or none")
    parser.add_argument("--profile", default="faithful-cosmetic")
    parser.add_argument("--json", default=None)
    parser.add_argument("--dump", default=None, help="copy the position log here")
    args = parser.parse_args()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = run_client.build_client("release")
    scratch = Path(tempfile.mkdtemp(prefix="pzr-ground-"))
    display = run_client.Display(scratch, (640, 360))
    env = run_client.client_env(display, scratch)
    try:
        trace, log = scratch / "trace.jsonl", scratch / "position.jsonl"
        extra = ["--window", "640x360", "--profile", args.profile, "--frame-trace", str(trace), "--position-log", str(log),
                 "--report", str(scratch / "report.json"), "play"]
        run_client.require_silent_audio(env, "open-ground")
        client = subprocess.Popen([str(binary), "-nosound", "pzr", *extra], cwd=run_client.ROOT, env=env, stdout=open(scratch / "client.log", "w"),
                                  stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(SETTLE_S)
        gait = [] if args.gait == "none" else [args.gait]
        pair = args.keys.split(",")
        for key in gait:
            run_client.xdo(env, "keydown", key)
        end = time.time() + args.seconds
        index = 0
        while time.time() < end:
            key = pair[index % len(pair)]
            run_client.xdo(env, "keydown", key)
            time.sleep(args.every / 1000)
            run_client.xdo(env, "keyup", key)
            index += 1
        for key in gait:
            run_client.xdo(env, "keyup", key)
        time.sleep(0.5)
        run_client.press_escape(env)
        run_client.finish(client, "Escape", scratch)
        updates = [json.loads(l) for l in log.read_text().splitlines() if l.startswith("{") and '"update"' in l]
        frames = [f for f in (json.loads(l) for l in trace.read_text().splitlines() if l.strip()) if f.get("kind") == "frame"]
        walking = [f for f in frames if f["followed"][:2] != frames[0]["followed"][:2]]
        sim = sim_stalls(updates)
        pic = picture_stalls(walking, None)
        hits = {}
        for line in updates:
            hit = line.get("hit")
            hits[str(hit)] = hits.get(str(hit), 0) + 1
        steps = [math.hypot(b["pos"][0] - a["pos"][0], b["pos"][1] - a["pos"][1]) for a, b in zip(updates, updates[1:])]
        print(f"{len(updates)} updates, {len(frames)} passes; hits {hits}")
        print(f"simulation: {len(sim)} stalls of {STALL_UPDATES}+ updates with keys held: {sim[:6]}")
        print(f"picture: {len(pic)} stretches of {STALL_PASSES_S}+ s with the picture's place unchanged: {pic[:6]}")
        print(f"largest step of an update {max(steps) if steps else 0:.4f} (the sprint's is 0.088)")
        if args.dump:
            Path(args.dump).write_text("\n".join(l for l in log.read_text().splitlines()))
        if args.json:
            Path(args.json).write_text(json.dumps({"sim": sim, "picture": pic, "hits": hits}, indent=1))
    finally:
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
