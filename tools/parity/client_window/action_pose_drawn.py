#!/usr/bin/env python3
"""Window run of the live game: the played character performs the shipped eat, drink, pills, equip and wear actions standing still, and the real window's picture of each
pose is taken (queue ANIM-HELD task A; spec/sim/action-animations.md AA-A, AA-D; the stock's pictures are `tests/oracle/player_motion/action_poses.lua`).

    python3 tools/parity/client_window/action_pose_drawn.py [--out DIR] [--pose eat ...] [--binary PATH] [--zoom-presses N]

It starts `pz-client -nosound` (the stock's start) on a private Xvfb (nothing appears on any desktop; the audio is silent) under the client lock, with the driver
tests/oracle/ui/wear_game_driver.lua, plays the creation screens, zooms in twice (zoom 0.5, the stock's), hides the interface and for each pose writes `act POSE` into
the driver's command file, waits for its `pose_ready` (60 game updates after the action was queued, 35 for the wear actions), takes the screenshot `pose_POSE_SE.png`
and writes `stand`. A second launch with the body's drawing off gives `nobody.png` (the same camera): the pair is the body's mask, as in tools/parity/wear_stockpic.
Our character faces the camera (the stock's SE). Exit status 0: every picture was taken; 1: a step failed; 3: blocked (a tool, the binary or the lock missing).
Compare with the stock's pictures: `python3 tools/parity/client_window/action_pose_compare.py STOCK_SHOTS OURS_DIR`.
"""
import argparse
import fcntl
import shutil
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "wear_stockpic"))
import capture_ours as co  # noqa: E402
import live_game as lg  # noqa: E402

# the description of tools/oracle/screen_scenes/make_wear_scenes.py: a man with short hair, skin 0, no body hair; the stock's action_poses.lua sets the same
DESCRIPTION = {"female": "0", "hair": "Short", "haircolor": "0.6509804,0.6431373,0.6235294", "beard": "", "skin": "0", "bodyhair": "0"}
POSES = ["idle", "eat", "eat_burger", "drink", "pills", "equip", "wear_hat", "wear_jacket"]
SETTLE_S = 0.4


def capture_poses(args, out):
    scratch = Path(tempfile.mkdtemp(prefix="pzr-action-pose-"))
    display, env, cache, log_path, client = co.start_game(args, scratch, out, co.SAME_GAME, args.zoom_presses)
    try:
        co.command(cache, co.description_word("pose", {"dress": DESCRIPTION, "worn": []}))
        lg.wait_for(log_path, "dressed", 1, "the description", client)
        time.sleep(SETTLE_S * 4)
        for count, pose in enumerate(args.poses, start=1):
            co.command(cache, f"act {pose}")
            lg.wait_for(log_path, "pose_ready", count, f"the pose {pose}", client)   # the driver pauses the game at the 60th update
            time.sleep(SETTLE_S)
            lg.screenshot(env, out / f"pose_{pose}_SE.png")
            print(f"pose_{pose}_SE", flush=True)
            co.command(cache, "stand")
            lg.wait_for(log_path, "stood", count, "the end of the pose", client)
            time.sleep(SETTLE_S)
    finally:
        co.stop(display, client, scratch, out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--pose", action="append")
    parser.add_argument("--out", default=str(ROOT / ".local" / "engine" / "action_pose"))
    parser.add_argument("--binary", default=str(ROOT / "crates" / "target" / "release" / "pz-client"))
    parser.add_argument("--zoom-presses", type=int, default=2, help="presses of the zoom-in key (the stock's pictures are at zoom 0.5)")
    args = parser.parse_args()
    args.poses = args.pose or POSES
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    binary = Path(args.binary)
    if not binary.exists() or shutil.which("Xvfb") is None or shutil.which("xdotool") is None:
        print("blocked: the client binary, Xvfb or xdotool is missing")
        return 3
    copy = out / "pz-client"
    shutil.copy2(binary, copy)          # other work rebuilds the binary at any time: both launches run one copy
    args.binary = copy
    lock = open(ROOT / ".local" / "client.lock", "a")
    deadline = time.time() + lg.LOCK_WAIT_S
    while True:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            break
        except BlockingIOError:
            if time.time() > deadline:
                print("blocked: the client lock stayed held")
                return 3
            time.sleep(2)
    try:
        capture_poses(args, out)
        co.capture_nobody(args, out)
    except Exception as error:  # a harness that breaks says why
        print(f"failed: {error}")
        return 1
    finally:
        fcntl.flock(lock, fcntl.LOCK_UN)
        copy.unlink(missing_ok=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
