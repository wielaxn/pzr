#!/usr/bin/env python3
"""Runs the real client (`pz-client pzr`, real time) on a private hidden display and pairs pictures of its title screen with the title video's frames: the wall-clock
half of the video checks (task VID1, spec/ui/video.md measurement plan item 3). The pictures are `import -window root` at known times; the frames come from an ffmpeg decode of
the install's own file (a development reference only).

    python3 tools/parity/ui_flow/window_video.py [--out DIR] [--seconds 40] [--spacing 0.5]

It starts the client through `tools/parity/client_window/run_client.py` (a private Xvfb, no Wayland variable, `-nosound`, a scratch cache folder), takes a picture every
`--spacing` seconds for `--seconds`, pairs each picture (its right 60 %, the menu's buttons are at the left) with the nearest frame of the video and fits frame number against time.
Prints the fit rate in frames per second (the file's is 60), the loop period and the cost of the pictures' own timing. The jitter of the picture's time (the capture takes a
few tens of milliseconds) limits the fit: the spec's tolerance of 0.05 frames per second needs the simulated-clock check of `tests/oracle/ui/video_flow_check.py`; this run shows that the
window path draws the video and that the worker keeps up in real time.
"""
import argparse
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "client_window"))
import run_client as rc  # noqa: E402

SIZE = (1280, 720)
PROFILE = ["version=8", "soundVolume=0", "musicVolume=0", "ambientVolume=0", "vehicleEngineVolume=0", "jumpScareVolume=0",
           "voiceEnable=false", "fullScreen=false", "showSurvivalGuide=false", "termsOfServiceVersion=1", f"width={SIZE[0]}", f"height={SIZE[1]}"]
REFERENCE = (320, 180)
FRAME_RATE = 60.0


def reference_frames(video):
    command = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"scale={REFERENCE[0]}:{REFERENCE[1]}:flags=area", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    data = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(data, dtype=np.uint8).reshape(-1, REFERENCE[1], REFERENCE[0], 3).astype(int)


def run(out, seconds, spacing, profile):
    out.mkdir(parents=True, exist_ok=True)
    binary = rc.build_client(profile)
    scratch = Path(tempfile.mkdtemp(prefix="window_video_"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    (cache / "options.ini").write_text("\n".join(PROFILE) + "\n")
    display = rc.Display(scratch, SIZE)
    taken = []
    try:
        env = rc.client_env(display, scratch)
        rc.require_silent_audio(env, "window_video")
        log = open(out / "client.log", "w")
        argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--window", f"{SIZE[0]}x{SIZE[1]}", "--fixed-size"]
        client = subprocess.Popen(argv, cwd=rc.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
        rc.wait_for_window(env, client)
        time.sleep(3.0)
        started = time.time()
        while time.time() - started < seconds:
            moment = time.time()
            path = out / f"p{len(taken):04d}.png"
            subprocess.run(["import", "-window", "root", str(path)], env=env, check=True, timeout=30)
            taken.append((moment + (time.time() - moment) / 2, path))
            time.sleep(max(0.0, spacing - (time.time() - moment)))
        client.terminate()
        try:
            client.wait(timeout=15)
        except subprocess.TimeoutExpired:
            client.kill()
        log.close()
    finally:
        display.stop()
    return taken


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", default=str(rc.engine_out() / "window_video"))
    parser.add_argument("--seconds", type=float, default=40.0)
    parser.add_argument("--spacing", type=float, default=0.5)
    parser.add_argument("--profile", default="release")
    arguments = parser.parse_args()
    install = Path(__import__("re").search(r'oracle\s*=\s*"([^"]+)"', (rc.ROOT / ".local/config.toml").read_text()).group(1))
    frames = reference_frames(install / "media/videos/title_screen_background.bik")
    taken = run(Path(arguments.out), arguments.seconds, arguments.spacing, arguments.profile)
    times, numbers, differences = [], [], []
    for moment, path in taken:
        picture = Image.open(path).convert("RGB").resize(REFERENCE, Image.BOX)
        shot = np.asarray(picture).astype(int)[: REFERENCE[1] * 9 // 10, REFERENCE[0] * 4 // 10:]
        wanted = frames[:, : shot.shape[0], REFERENCE[0] * 4 // 10:]
        scores = np.abs(wanted - shot).mean(axis=(1, 2, 3))
        times.append(moment - taken[0][0])
        numbers.append(int(scores.argmin()))
        differences.append(float(scores.min()))
    numbers = np.unwrap(np.asarray(numbers) * 2 * np.pi / len(frames)) * len(frames) / (2 * np.pi)
    rate, offset = np.polyfit(times, numbers, 1)
    residual = np.abs(numbers - (rate * np.asarray(times) + offset))
    print(f"{len(taken)} pictures over {times[-1]:.1f} s: fit {rate:.3f} frames per second (the file's is {FRAME_RATE}), median residual {np.median(residual):.1f} frames, "
          f"largest {residual.max():.1f}; mean difference to the best frame {np.mean(differences):.2f} of 255 (worst {max(differences):.2f})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
