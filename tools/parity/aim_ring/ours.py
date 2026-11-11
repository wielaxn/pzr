#!/usr/bin/env python3
"""Our side of the aim-ring check (spec render/aim-ring.md, ledger render.aimring.*): the window client plays an aim scene on a private hidden display
and writes the frames in the layout of the stock's run (`shots/<tag>.png` and `mod_output.jsonl` with one `snap` row per frame), so that
`tests/oracle/player/aiming/check_aim_ring.py` reads ours exactly as it reads the stock's.

    python3 tools/parity/aim_ring/ours.py [--out DIR] [--pointer 900,300]
    python3 tests/oracle/player/aiming/check_aim_ring.py DIR --tex .local/oracle-install/media/ui/isocursor.png

The scenes are those of the stock's script `aim_ring.lua` that need no hands or interface: `a0` (the aim input held, `iso_cursor` 0: no marker) and
`a1` to `a6` (the six alpha steps), at the pointer given (the window pointer; the game reads its row one less). Each frame is a script of the
player-motion harness: the player stands still, the right button is held and the pointer is at a place of the screen (`screen` of the
pointer line); `--step-to` holds the world so that the frame is exact. The marker is drawn after the world's last pass, so the pair of
frames differ by the marker alone. A private Xvfb, silent audio (`PZR_AUDIO=nosound`) and a scratch home: nothing reaches the desktop or the
real ~/Zomboid. Python 3.11+, standard library, the release client built (`cargo build --release -p pz-client@0.1.0`).
"""
import argparse
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import capture_ours                       # noqa: E402  (one captured frame of the window client)
from run_client import Display, client_env    # noqa: E402  (the private display and the silent environment)

START = [10721.5, 10630.5, 0]        # where the stock's scene stood (the world line of the run), a street
SETTLE = 30
UPDATES = 4
SIZE = "1280x720"
AIM_OFFSET = (200, -40)              # the pointer from the character, for the direction the player aims
ALPHA_STEPS = range(0, 7)            # iso_cursor values: 0 is a0, the pair's frame without the marker
DEFAULT_POINTER = (900, 300)


def write_script(path, pointer):
    head = {"kind": "scenario", "name": "aim_ring", "actor": "player", "start": START, "facing": [0.7, 0.7],
            "settle": SETTLE, "updates": UPDATES}
    pointer_line = {"u": -SETTLE, "mouse": list(AIM_OFFSET), "screen": list(pointer), "button": "right"}
    path.write_text("".join(json.dumps(line, separators=(",", ":")) + "\n" for line in (head, pointer_line)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / ".local" / "engine" / "aim-ring" / "ours"))
    ap.add_argument("--pointer", default="%d,%d" % DEFAULT_POINTER, help="the window pointer, x,y")
    args = ap.parse_args()
    pointer = tuple(int(v) for v in args.pointer.split(","))
    out = Path(args.out)
    shots = out / "shots"
    shots.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="aim-ring-ours-"))
    script = scratch / "aim_ring.jsonl"
    write_script(script, pointer)
    rows = []
    display = Display(scratch, tuple(int(v) for v in SIZE.split("x")))
    try:
        env = client_env(display, scratch)
        for step in ALPHA_STEPS:
            tag = f"a{step}"
            capture_ours.capture_update(script, SETTLE, UPDATES - 1, shots / f"{tag}.png", env, SIZE,
                                        ["--set", f"option.iso_cursor={step}"])
            rows.append({"ev": "snap", "tag": tag, "iso": step, "mx": pointer[0], "my": pointer[1] - 1, "zoom": 1, "aiming": True})
            print("captured", tag)
    finally:
        display.stop()
    (out / "mod_output.jsonl").write_text("".join(json.dumps(row) + "\n" for row in rows))
    print("written", out)


if __name__ == "__main__":
    main()
