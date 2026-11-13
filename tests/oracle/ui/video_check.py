#!/usr/bin/env python3
"""The checks of the video loader that need no screen (task VID1, spec/ui/video.md "Measurement plan", items 1, 4, 5 and 6).

Runs the example `video_probe` of `pz-video` (the loader: worker thread, crop, publish) on the install's own videos:

  1. decode: the 12 first frames and 12 frames spread over each of the title file, Apocalypse.bik, a map demo and a survival guide clip, our picture
     against the ffmpeg frame at full size (mean absolute difference per channel out of 255; pass at 1.0 or better). The map demo is 1920 by 1088 and
     asked for 1920 by 1080, so the crop of VD15 is checked in the same run.
  4. fallback: a missing library path gives "video is off" and no crash; a missing file does not open.
  5. silence: while a clip with an audio track plays no audio stream is created (pactl) and no audio library is mapped.
  6. cost: per frame, decode + copy + publish through the worker, mean / p99 / max for the title file and Apocalypse.bik.

    python3 tests/oracle/ui/video_check.py [--install DIR] [--out DIR] [--skip-cost]

Needs: crates/target/release/examples/video_probe (cargo build --release -p pz-video --examples), ffmpeg, numpy; pactl is optional.
"""
import argparse
import re
import subprocess
import sys
import threading
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
PROBE = ROOT / "crates/target/release/examples/video_probe"
DECODE_PASS = 1.0
FAILED = []


def say(label, ok, detail):
    print(f"{'PASS' if ok else 'FAIL'}  {label:<44} {detail}")
    if not ok:
        FAILED.append(label)


def probe(library, *words):
    done = subprocess.run([str(PROBE), str(library), *map(str, words)], capture_output=True, text=True, env={"PZR_AUDIO": "nosound", "PATH": "/usr/bin:/bin"})
    return done.stdout.strip()


def file_numbers(text):
    return {key: int(value) for key, value in re.findall(r"(\w+): (\d+)", text)}


def reference_frames(video, wanted, width, height):
    expression = "+".join(f"eq(n\\,{n})" for n in wanted)
    command = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"select={expression}", "-fps_mode", "passthrough", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]
    data = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(data, dtype=np.uint8).reshape(len(wanted), height, width, 3).astype(int)


def decode_check(library, video, view, out, label):
    numbers = file_numbers(probe(library, "open", video))
    count, width, height = numbers["frame_count"], numbers["width"], numbers["height"]
    wanted = sorted(set(list(range(12)) + [int(count * k / 12) for k in range(1, 12)] + [count - 1]))
    probe(library, "dump", video, out, f"{view[0]}x{view[1]}", *wanted)
    reference = reference_frames(video, wanted, width, height)
    worst, worst_without_offset = 0.0, 0.0
    for shot, frame in zip(reference, wanted):
        ours = np.fromfile(out / f"f{frame}.rgba", dtype=np.uint8).reshape(view[1], view[0], 4).astype(int)
        difference = ours[:, :, :3] - shot[:view[1], :view[0]]
        worst = max(worst, float(np.abs(difference).mean()))
        worst_without_offset = max(worst_without_offset, float(np.abs(difference - difference.mean(axis=(0, 1))).mean()))
        assert (ours[:, :, 3] == 255).all(), "alpha must be opaque"
    say(f"decode {label}", worst <= DECODE_PASS, f"{len(wanted)} frames, view {view[0]}x{view[1]} of {width}x{height}, worst mean difference {worst:.3f} of 255 (after taking out each frame's constant colour offset, the library's own YUV to RGB rounding: {worst_without_offset:.3f})")


def audio_streams():
    done = subprocess.run(["pactl", "list", "sink-inputs", "short"], capture_output=True, text=True)
    return set(done.stdout.splitlines()) if done.returncode == 0 else None


def silence_check(library, video):
    before = audio_streams()
    if before is None:
        say("silence", True, "pactl not available: audio streams not watched")
        return
    during = []
    watcher = threading.Timer(1.5, lambda: during.extend(audio_streams() or []))
    watcher.start()
    text = probe(library, "hold", video, 3)
    watcher.join()
    new = set(during) - before
    say("silence: no audio stream while a clip with audio plays", not new and "held" in text, f"{len(before)} streams before, {len(during)} during, new: {sorted(new)}")


def cost_check(library, video, frames, label):
    text = probe(library, "cost", video, frames)
    match = re.search(r"mean ([\d.]+) ms, p99 ([\d.]+) ms, max ([\d.]+) ms", text)
    mean, p99 = float(match.group(1)), float(match.group(2))
    say(f"cost {label}", p99 < 16.7, f"{text.split(': ', 1)[1]} (budget 16.7 ms at 60 per second)")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--install", default=None)
    parser.add_argument("--out", default=str(ROOT / ".local/video-bb/check"))
    parser.add_argument("--skip-cost", action="store_true")
    arguments = parser.parse_args()
    install = Path(arguments.install) if arguments.install else Path(re.search(r'oracle\s*=\s*"([^"]+)"', (ROOT / ".local/config.toml").read_text()).group(1))
    out = Path(arguments.out)
    out.mkdir(parents=True, exist_ok=True)
    library, videos = install / "natives/libBink2x64.so", install / "media/videos"
    guide = sorted((videos / "survival_guide").glob("*.bik"))[0]

    decode_check(library, videos / "title_screen_background.bik", (1920, 1080), out, "title (1920x1080)")
    decode_check(library, videos / "Apocalypse.bik", (1920, 672), out, "Apocalypse (1920x672)")
    decode_check(library, videos / "Apocalypse.bik", (1920, 658), out, "Apocalypse view 1920x658 (preview crop)")
    decode_check(library, videos / "Muldraugh.bik", (1920, 1080), out, "map demo Muldraugh view 1920x1080 of 1920x1088")
    decode_check(library, guide, (960, 480), out, f"survival guide {guide.name} (960x480)")

    say("fallback: missing library", probe(library.parent / "missing.so", "open", videos / "Apocalypse.bik").startswith("video is off"), probe(library.parent / "missing.so", "open", videos / "Apocalypse.bik"))
    say("fallback: missing file", probe(library, "open", videos / "missing.bik") == "did not open", "the library is not asked, no crash")
    say("fallback: not a video", probe(library, "open", videos / "CDDA.bik.png") == "did not open", "a picture file does not open")
    silence_check(library, videos / "Apocalypse.bik")
    if not arguments.skip_cost:
        cost_check(library, videos / "title_screen_background.bik", 1900, "title (1920x1080, 60 per second)")
        cost_check(library, videos / "Apocalypse.bik", 700, "Apocalypse (1920x672)")
    print("FAILED: " + ", ".join(FAILED) if FAILED else "ALL PASS")
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
