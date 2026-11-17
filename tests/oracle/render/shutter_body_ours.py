#!/usr/bin/env python3
"""Our window client's picture of the played character against a shuttered window, standing and walking into the wall (spec/sim/object-collision.md, "Window shutters and
porch posts"). Uses the cases of `fence_body_ours.py` with the north key of the played game held toward the wall:

    python3 tests/oracle/render/shutter_body_ours.py --out .local/golden/frames/shutter-ours-a [--scene r_shut_play] [--hold 1.6]

`stand`: the character stands where the scene puts it; `move`: the north key is held for HOLD seconds (the character walks into the wall and is stopped there) and the window is
closed with the key still down, so the picture is a frame of the held key; `rest`: the key is let go and the window closed 1.5 s later. Same private Xvfb, silent audio, scratch home
and client lock as fence_body_ours.py. Python 3.11+, PIL optional.
"""
import argparse
import shutil
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fence_body_ours as base       # noqa: E402

NORTH_KEY = "w d"      # the real keys of the played game: W up, A left, S down, D right on the screen; north (up-right on the screen) is W and D together
DEFAULT_HOLD_S = 1.6


def keys_together():
    """The base script presses one key; north is two (W and D), so a key name with a space is pressed and released as its parts."""
    original = base.run_client.xdo

    def xdo(env, command, *args, **kwargs):
        if command in ("keydown", "keyup") and args and isinstance(args[0], str) and " " in args[0]:
            result = None
            for key in args[0].split():
                result = original(env, command, key, *args[1:], **kwargs)
            return result
        return original(env, command, *args, **kwargs)

    base.run_client.xdo = xdo


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--scene", default="r_shut_play")
    ap.add_argument("--binary", default=str(base.BINARY))
    ap.add_argument("--cases", default="stand,move,rest")
    ap.add_argument("--hold", type=float, default=DEFAULT_HOLD_S)
    args = ap.parse_args()
    keys_together()
    base.EAST_KEY = NORTH_KEY
    base.HOLD_S = args.hold
    args.out.mkdir(parents=True, exist_ok=True)
    import fcntl
    import time
    lock = open(base.ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + base.LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    status, cases = 0, args.cases.split(",")
    for case in cases:
        scratch = Path(tempfile.mkdtemp(prefix="pzr-shut-"))
        try:
            code = base.play_case(case, Path(args.binary), args.scene, args.out, scratch)
            print(f"{case}: exit {code}")
            status |= code != 0
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    base.crops(args.out, cases)
    return status


if __name__ == "__main__":
    sys.exit(main())
