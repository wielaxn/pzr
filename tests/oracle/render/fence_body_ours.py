#!/usr/bin/env python3
"""Our window client's picture of the played character beside a fence, standing and moving (spec/render/char-fence-depth.md, FS1).

    python3 tests/oracle/render/fence_body_ours.py --out .local/golden/frames/fs1-ours-a [--scene r_char_rm_fence_n_a] [--binary PATH] [--cases stand,move,rest]

Starts `pz-client -nosound pzr play --scene SCENE --capture` on a private Xvfb through the harness helpers of tools/parity/client_window (no window on
any desktop; sound off; scratch home), holding the client lock. Cases, each its own run of the client, which writes the picture of the frame before the
window closes (`--capture`):
  stand  the character stands where the scene puts it; nothing is pressed (the exact canvas holds the body, drawn between the sprites)
  move   the key of the world's east (screen down-right, `s`) is held for HOLD seconds and the window is closed with the key still down: the frame
         captured is one of the motion (the window draws the body over the held canvas)
  run    like move with the run key (shift) held too
  rest   the same walk, the key let go, and the window closed REST seconds later: the standing picture again, a little east of `stand`
Also writes `<case>.crop.png` (the 320 x 200 pixels round the character's feet, shown at 3 times) and, with PIL, `sheet.png` (the three side by side).
The scene's character is the 3D body; the scene's fence in front of the character (the fence_n scenes: the character one square north of a fence on the
north edge of the square south of it, the camera looking from the south-east). Python 3.11+, PIL optional.
"""
import argparse
import fcntl
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "client_window"))
import run_client  # noqa: E402

BINARY = ROOT / "crates" / "target" / "release" / "pz-client"
WORLD_SETTLE_S = 5.0
HOLD_S = 0.30
REST_S = 1.5
RUN_KEY = "shift"         # held with the east key: the character runs
EAST_KEY = "s"            # the real keys of the played game: W up-left, A down-left, S down-right, D up-right on the screen; east is down-right
LOCK_WAIT_S = 1800
CROP = (320, 200)         # pixels round the feet; the character stands at the middle of a 1280 x 720 window


def play_case(case, binary, scene, out, scratch):
    case_dir = out / case
    case_dir.mkdir(parents=True, exist_ok=True)
    display = run_client.Display(scratch)
    env = run_client.client_env(display, scratch)
    env["PZR_AUDIO"] = "nosound"
    run_client.require_silent_audio(env, "fence_body_ours")
    picture = out / f"{case}.png"
    argv = [str(binary), "-nosound", "pzr", "--window", "1280x720", "--position-log", str(case_dir / "position.jsonl"), "play", "--scene", scene,
            "--capture", str(picture)]
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(case_dir / "client.log", "w"), stderr=subprocess.STDOUT)
    try:
        run_client.wait_for_window(env, client)
        run_client.xdo(env, "mousemove", 640, 360)
        time.sleep(WORLD_SETTLE_S)
        if case in ("move", "run"):
            if case == "run":
                run_client.xdo(env, "keydown", RUN_KEY)
            run_client.xdo(env, "keydown", EAST_KEY)
            time.sleep(HOLD_S)
            run_client.press_escape(env)          # the key is still down: the last frame is one of the motion
            run_client.xdo(env, "keyup", EAST_KEY, check=False)
            if case == "run":
                run_client.xdo(env, "keyup", RUN_KEY, check=False)
        elif case == "rest":
            run_client.xdo(env, "keydown", EAST_KEY)
            time.sleep(HOLD_S)
            run_client.xdo(env, "keyup", EAST_KEY)
            time.sleep(REST_S)
            run_client.press_escape(env)
        else:
            run_client.press_escape(env)
        return run_client.finish(client, "Escape", case_dir)
    finally:
        if client.poll() is None:
            client.kill()
        display.stop()


def crops(out, cases):
    try:
        from PIL import Image
    except ImportError:
        return
    images = []
    for case in cases:
        path = out / f"{case}.png"
        if not path.exists():
            continue
        image = Image.open(path).convert("RGB")
        cx, cy = image.width // 2, image.height // 2
        crop = image.crop((cx - CROP[0] // 2, cy - CROP[1] // 2, cx + CROP[0] // 2, cy + CROP[1] // 2)).resize((CROP[0] * 3, CROP[1] * 3), Image.NEAREST)
        crop.save(out / f"{case}.crop.png")
        images.append(crop)
    if images:
        sheet = Image.new("RGB", (sum(i.width for i in images) + 8 * (len(images) - 1), images[0].height), (255, 0, 255))
        x = 0
        for image in images:
            sheet.paste(image, (x, 0))
            x += image.width + 8
        sheet.save(out / "sheet.png")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--scene", default="r_char_rm_fence_n_a")
    ap.add_argument("--binary", default=str(BINARY), help="an existing release build of pz-client (this script never builds)")
    ap.add_argument("--cases", default="stand,move,rest")
    ap.add_argument("--lock-wait", type=int, default=LOCK_WAIT_S)
    args = ap.parse_args()
    for tool in ("xdotool", "Xvfb"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    args.out.mkdir(parents=True, exist_ok=True)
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
    status = 0
    cases = args.cases.split(",")
    for case in cases:
        scratch = Path(tempfile.mkdtemp(prefix="pzr-fs1-"))
        try:
            code = play_case(case, Path(args.binary), args.scene, args.out, scratch)
            print(f"{case}: exit {code}")
            status |= code != 0
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
    crops(args.out, cases)
    return status


if __name__ == "__main__":
    sys.exit(main())
