#!/usr/bin/env python3
"""A and B of the same game state: our window client's picture of update N of a key script drawn (A) while the camera and the character have just moved
(the frame right after the update: the window draws the body over the held canvas, with no depth of the world to meet) and (B) after 40 frames of rest
(the exact canvas, the body drawn between the sprites). Each with the character and without it, so the body's pixels are known exactly (spec/render/char-fence-depth.md, FD1 to FD3).

    python3 tests/oracle/render/fence_body_ab.py fencebody_low_walk_e --updates 20,40 --out .local/golden/frames/fs1-ab-a

Writes OUT/<update>_moving.png, <update>_moving_bg.png, <update>_rest.png, <update>_rest_bg.png, a side-by-side sheet `<update>.png` (moving | rest | the body's mask
of each) and `summary.json` with, per update, the number of body pixels each picture shows and the pixels of the body that show in the moving picture and not in the
rest picture (the pixels the fence or wall hides at rest). The script is the catalog's (tools/parity/player_motion/scripts.py). Holds the client lock; a private display,
silent audio, scratch home (the helpers of tools/parity/client_window and player_motion/capture_ours.py). Python 3.11+, numpy and Pillow.
"""
import argparse
import fcntl
import json
import shutil
import sys
import tempfile
import time
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import capture_ours  # noqa: E402
import scripts as sc  # noqa: E402

MASK_THRESHOLD = 10        # a pixel is the character when a channel differs by more than this between the frame with it and the one without
LOCK_WAIT_S = 1800
MOVING_EXTRA_FRAMES = 0
REST_EXTRA_FRAMES = 40


def take(script, settle, update, out, env, size, extra_frames, with_character):
    capture_ours.EXTRA_FRAMES = extra_frames
    capture_ours.capture_update(script, settle, update, out, env, size, [] if with_character else capture_ours.NO_CHARACTER)


def mask_of(with_body, without):
    a, b = np.asarray(Image.open(with_body).convert("RGB"), dtype=np.int16), np.asarray(Image.open(without).convert("RGB"), dtype=np.int16)
    return np.abs(a - b).max(axis=2) > MASK_THRESHOLD


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("name")
    ap.add_argument("--updates", default="20,40")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--size", default="1280x720")
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    ap.add_argument("--variant", action="append", default=[], metavar="NAME=PATH",
                    help="repeatable: run with each existing build NAME=PATH of pz-client in turn under one hold of the lock, into OUT/NAME (this script never builds)")
    args = ap.parse_args()
    lines = sc.catalog()[args.name]
    args.out.mkdir(parents=True, exist_ok=True)
    script = args.out / f"{args.name}.jsonl"
    sc.write_jsonl(lines, script)
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + args.lock_wait
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    builds = [(name, Path(path)) for name, path in (v.split("=", 1) for v in args.variant)] or [("", capture_ours.CLIENT)]
    status = 0
    for name, binary in builds:
        capture_ours.CLIENT = binary
        out = args.out / name if name else args.out
        out.mkdir(parents=True, exist_ok=True)
        status |= run_build(lines, script, args, out, binary)
    return status


def run_build(lines, script, args, out, binary):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-fs1ab-"))
    display = capture_ours.Display(scratch, tuple(int(v) for v in args.size.split("x")))
    summary = {}
    try:
        env = capture_ours.client_env(display, scratch)
        for update in (int(u) for u in args.updates.split(",")):
            paths = {}
            for state, extra in (("moving", MOVING_EXTRA_FRAMES), ("rest", REST_EXTRA_FRAMES)):
                for suffix, with_character in (("", True), ("_bg", False)):
                    path = out / f"{update}_{state}{suffix}.png"
                    take(script, lines[0]["settle"], update, path, env, args.size, extra, with_character)
                    paths[(state, suffix)] = path
            moving, rest = mask_of(paths[("moving", "")], paths[("moving", "_bg")]), mask_of(paths[("rest", "")], paths[("rest", "_bg")])
            summary[update] = {"binary": str(binary), "body_pixels_moving": int(moving.sum()), "body_pixels_rest": int(rest.sum()),
                               "shown_moving_not_at_rest": int((moving & ~rest).sum()), "shown_at_rest_not_moving": int((rest & ~moving).sum())}
            sheet = np.concatenate([np.asarray(Image.open(paths[("moving", "")]).convert("RGB")), np.asarray(Image.open(paths[("rest", "")]).convert("RGB"))], axis=1)
            Image.fromarray(sheet).save(out / f"{update}.png")
            print(binary.name, update, summary[update])
    finally:
        display.stop()
        shutil.rmtree(scratch, ignore_errors=True)
    (out / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
