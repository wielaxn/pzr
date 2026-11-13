#!/usr/bin/env python3
"""Wiggle the keys against a wall in the live client (`pzr play` on a private hidden display) and read where the player was.

The scene's start has a wall 4.5 squares to the north (the north edge of row 9373). The script holds W and D alternately (north-west and
north-east, which both point at the wall) every N milliseconds, then W+D (straight in) with taps, with the run or sprint key, reads the
`--frame-trace` and reports the least distance of the followed place from the wall's line and whether it was ever beyond it. A client of
the owner is never touched: only the processes this script starts are stopped.

    python3 tools/parity/client_window/wiggle.py [--check] [--json FILE]

`--check` exits 1 when the player was ever beyond the wall's line.
"""
import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import run_client  # noqa: E402

WALL_Y = 9373.0
# The wall's blocked edges run along the squares 10680 to 10719 of the row; beyond them the player walks round its end.
WALL_X = (10680.0, 10720.0)
SETTLE_S = 3.0
# (name, keys down in turn, milliseconds each, repeats, extra keys held all along)
SEQUENCES = [
    ("taps w/d every 80 ms", [["w"], ["d"]], 80, 30, []),
    ("taps w/d every 170 ms", [["w"], ["d"]], 170, 20, []),
    ("taps w+d/d every 170 ms", [["w", "d"], ["d"]], 170, 20, []),
    ("taps w+d/w every 330 ms", [["w", "d"], ["w"]], 330, 12, []),
    ("run: taps w/d every 170 ms", [["w"], ["d"]], 170, 20, ["Shift_L"]),
    ("sprint: taps w/d every 170 ms", [["w"], ["d"]], 170, 20, ["Alt_L"]),
    ("sprint: w+d in, release, in again", [["w", "d"], []], 400, 10, ["Alt_L"]),
    # pressed in for a second, then along the wall (east) with a short nudge in each time: the grazing slide
    ("slide along, nudge in", [["w", "d"], ["s", "d"], ["w", "d"], ["s", "d"]], None, 1, []),
    ("sprint: slide along, nudge in", [["w", "d"], ["s", "d"], ["w", "d"], ["s", "d"]], None, 1, ["Alt_L"]),
]
# For the grazing sequences the milliseconds of each step: press in 1 s, slide 330 ms, nudge 50 ms, slide 330 ms, ... (see `grazing`)
GRAZING = [1000, 330, 50, 330, 50, 330, 50, 330, 50, 330, 50, 330, 50, 330, 50, 330, 50, 330]


def run_sequence(binary, scratch, index, sequence, profile):
    name, steps, millis, repeats, extra = sequence
    case = scratch / f"seq{index}"
    case.mkdir()
    display = run_client.Display(scratch, (640, 360))
    env = run_client.client_env(display, scratch)
    try:
        args = ["--window", "640x360", "--profile", profile, "--frame-trace", str(case / "trace.jsonl"),
                "--report", str(case / "report.json"), "play"]
        run_client.require_silent_audio(env, "wiggle")
        client = subprocess.Popen([str(binary), "-nosound", "pzr", *args], cwd=run_client.ROOT, env=env, stdout=open(case / "client.log", "w"),
                                  stderr=subprocess.STDOUT)
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(SETTLE_S)
        for key in extra:
            run_client.xdo(env, "keydown", key)
        for _ in range(repeats):
            sequence_steps = [(keys, millis) for keys in steps] if millis else \
                list(zip((steps * 10)[: len(GRAZING)], GRAZING))
            for keys, hold_ms in sequence_steps:
                for key in keys:
                    run_client.xdo(env, "keydown", key)
                time.sleep(hold_ms / 1000)
                for key in keys:
                    run_client.xdo(env, "keyup", key)
        for key in extra:
            run_client.xdo(env, "keyup", key)
        time.sleep(0.5)
        run_client.press_escape(env)
        run_client.finish(client, "Escape", case)
        frames = [json.loads(l) for l in (case / "trace.jsonl").read_text().splitlines() if l.strip()]
        places = [f["followed"] for f in frames if f.get("kind") == "frame"]
        # Only the passes level with the wall count, and of those the ones near it (the walk there starts at 4.5 squares).
        level = [y for x, y, _ in places if WALL_X[0] <= x < WALL_X[1]]
        near = [y for y in level if y < WALL_Y + 1.5]
        return {"name": name, "least_distance": min(y - WALL_Y for y in near) if near else None,
                "crossed": any(y < WALL_Y for y in level), "passes": len(places)}
    finally:
        display.stop()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--json", default=None)
    parser.add_argument("--profile", default="faithful-cosmetic", help="the settings profile: faithful has no wall clearance (Q302), the default and clean have 0.3")
    args = parser.parse_args()
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    binary = run_client.build_client("release")
    scratch = Path(tempfile.mkdtemp(prefix="pzr-wiggle-"))
    rows = []
    try:
        for index, sequence in enumerate(SEQUENCES):
            row = run_sequence(binary, scratch, index, sequence, args.profile)
            rows.append(row)
            least = row["least_distance"]
            print(f"{row['name']}: least distance from the wall {least if least is None else round(least, 3)}"
                  f"{'  CROSSED' if row['crossed'] else ''} ({row['passes']} passes)")
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    if args.json:
        Path(args.json).write_text(json.dumps(rows, indent=1))
    return 1 if args.check and any(r["crossed"] for r in rows) else 0


if __name__ == "__main__":
    sys.exit(main())
