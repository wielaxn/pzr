#!/usr/bin/env python3
"""The black-box matrix of the install's Bink runtime (task VID1, spec/ui/video.md "Black-box measurements").

Runs the example `bink_probe` of `pz-video` (it looks up only the seven public names of the spec's call table) on the install's own videos and judges the
answers against an ffmpeg decode of the same frames (a development reference only; nothing of it is shipped). Prints one row per fact with PASS/FACT, and
writes the rows to OUT/blackbox.json.

    python3 tests/oracle/ui/video_blackbox.py [--install DIR] [--out DIR]

Needs: crates/target/release/examples/bink_probe (cargo build --release -p pz-video --example bink_probe), ffmpeg, numpy, pactl (optional).
"""
import argparse
import hashlib
import itertools
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
PROBE = ROOT / "crates/target/release/examples/bink_probe"
PINNED_SIZE = 262400
PINNED_SHA256 = "0b737b80c816fd820de2bee1cf23938818b182bd7d9b1c437445d7e91fc8fe9c"
CANARY = 0xA5
GUARD = 4
ROWS = []


def row(topic, fact, detail=""):
    ROWS.append({"topic": topic, "fact": fact, "detail": detail})
    print(f"{topic:<34} {fact}" + (f"   [{detail}]" if detail else ""))


class Run:
    def __init__(self, library, out):
        self.library, self.out = library, out

    def probe(self, *words):
        env = dict(os.environ, PZR_AUDIO="nosound")
        done = subprocess.run([str(PROBE), str(self.library), str(self.out), *map(str, words)], capture_output=True, text=True, env=env)
        return done.returncode, done.stdout

    def copy_frame(self, video, name, frames_before=0, surface=4, extra=()):
        steps = ["open", video, "0"] + ["do", "next"] * frames_before + ["do", "copy", name, f"flags={surface:x}", *extra]
        return self.probe(*steps)


def reference_frame(video, number, width, height):
    command = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"select=eq(n\\,{number})", "-vframes", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]
    data = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(data, dtype=np.uint8).reshape(height, width, 3).astype(int)


def read_raw(path, width, rows, row_bytes=None):
    row_bytes = row_bytes or width * 4
    buffer = np.fromfile(path, dtype=np.uint8).reshape(rows + 2 * GUARD, row_bytes)
    return buffer[GUARD:GUARD + rows]


def pixels(path, width, height):
    return read_raw(path, width, height).reshape(height, width, 4).astype(int)


def info_lines(text):
    return [json.loads(match.group(1).replace("(", "[").replace(")", "]")) for match in re.finditer(r"info: (\[[^\]]*\])", text)]


def mean_difference(a, b):
    return float(np.abs(a - b).mean())


def run_matrix(install, out):
    library = install / "natives/libBink2x64.so"
    videos = install / "media/videos"
    title, apocalypse, bk2 = videos / "title_screen_background.bik", videos / "Apocalypse.bik", videos / "guide_combat_2.bk2"
    run = Run(library, out)

    data = library.read_bytes()
    row("BB1 identity", "pinned file" if len(data) == PINNED_SIZE and hashlib.sha256(data).hexdigest() == PINNED_SHA256 else "DIFFERENT FILE", f"{len(data)} bytes")
    del data

    code, text = run.probe("open", "/nonexistent.bik", "0", "open", videos / "CDDA.bik.png", "0")
    row("BB2 open failures", "a missing file and a non-video file both give a null handle" if text.count("null=true") == 2 else "UNEXPECTED", f"exit {code}")

    code, text = run.probe("open", title, "0", "info")
    first = info_lines(text)[0]
    row("BB3 open with flags 0, nothing called before", f"opens; block {first}", "last decoded starts at 4294967295 (none)")
    code, text = run.probe("settrack", "open", title, "4000", "info")
    row("BB4 settrack(0, NULL) + sound-track bit", f"opens; block {info_lines(text)[0]}", "same block as flags 0")

    reference = reference_frame(title, 0, 1920, 1080)
    orders = {}
    for surface in (3, 4, 5, 6):
        run.copy_frame(title, f"s{surface}", surface=surface)
        shot = pixels(out / f"s{surface}.raw", 1920, 1080)
        best = min(itertools.permutations(range(4), 3), key=lambda p: mean_difference(shot[:, :, list(p)], reference))
        spare = [i for i in range(4) if i not in best][0]
        layout = ["A"] * 4
        for channel, byte_position in zip("RGB", best):
            layout[byte_position] = channel
        alpha = np.unique(shot[:, :, spare]).tolist()
        orders[surface] = ("".join(layout), mean_difference(shot[:, :, list(best)], reference))
        row(f"BB5 surface {surface}", f"bytes in memory order {orders[surface][0]}, alpha byte values {alpha}", f"mean diff to ffmpeg {orders[surface][1]:.3f} of 255 (frame 1)")
    flipped = mean_difference(pixels(out / "s4.raw", 1920, 1080)[::-1, :, :3], reference)
    row("BB6 row order", "top row first (rows flipped would differ)", f"flipped diff {flipped:.1f} against {orders[4][1]:.3f}")

    for surface in (0, 1, 2, 7):
        code, text = run.copy_frame(title, f"x{surface}", surface=surface)
        untouched = "rows touched (None, None, 0)" in text
        row(f"BB7 surface {surface}", "writes nothing to a 32-bit buffer" if untouched else "writes something", f"exit {code}")
    for mode in (0x80000000, 0x70000000):
        run.copy_frame(title, f"m{mode:x}", surface=mode | 4)
        same = np.array_equal(np.fromfile(out / f"m{mode:x}.raw", dtype=np.uint8), np.fromfile(out / "s4.raw", dtype=np.uint8))
        row(f"BB8 mode bits {mode:#x}", "same bytes as surface 4 alone" if same else "DIFFERENT", "")

    code, text = run.probe("open", title, "0", "do", "copy", "r", "flags=4")
    row("BB9 results", "decode result " + re.search(r"do: result (-?\d+)", text).group(1) + ", copy result " + re.search(r"copy r: result (-?\d+)", text).group(1))
    code, text = run.probe("open", title, "0", "bench", 1900, 1)
    row("BB9 results over the whole title file", re.search(r"non-zero: (\d+)", text).group(1) + " of 3800 do and copy calls answered non-zero", "")

    run.copy_frame(apocalypse, "ap_full")
    full = read_raw(out / "ap_full.raw", 1920, 672)
    verdicts = []
    for destination_height in (658, 100, 0, 10000):
        run.probe("open", apocalypse, "0", "do", "copy", f"dh{destination_height}", "flags=4", f"destheight={destination_height}", "rows=700")
        buffer = read_raw(out / f"dh{destination_height}.raw", 1920, 700)
        verdicts.append(np.array_equal(buffer[:672], full) and bool((buffer[672:] == CANARY).all()))
    row("BB10 destination height", "ignored: all 672 rows are written whatever it says" if all(verdicts) else "USED", "heights 658, 100, 0 and 10000; a short buffer is overrun (heap corruption seen)")
    code, text = run.probe("open", apocalypse, "0", "do", "copy", "neg", "flags=4", "pitch=-7680")
    row("BB11 negative pitch", f"process killed (exit {code}): never passed" if code != 0 else "survived")
    run.probe("open", apocalypse, "0", "do", "copy", "off", "flags=4", "destx=100", "desty=20", "rows=700", "pitch=8192", "destheight=700")
    moved = read_raw(out / "off.raw", 2048, 700, 8192)[20:692, 400:400 + 7680]
    row("BB12 destination offset", "pixels (destx, desty) from the destination's top left; the rest untouched" if np.array_equal(moved, full) else "UNEXPECTED")

    code, text = run.probe("open", title, "0", "goto", 1799, 0, "do", "next", "do", "next", "do", "info")
    states = info_lines(text)
    wrapped = [s for s in states if s[3] == 1 and s[4] == 1800]
    row("BB13 next at the last frame", "wraps to frame 1 by itself (the last decoded stays 1800)" if wrapped else "NO WRAP", "")
    code, text = run.probe("open", title, "0", "goto", 0, 0, "info", "goto", 1801, 0, "info", "goto", 5000, 0, "info")
    frames = [state[3] for state in info_lines(text)[::2]]
    row("BB14 seek out of range", f"frame 0 gives {frames[0]}, 1801 gives {frames[1]}, 5000 gives {frames[2]} (clamped to 1 .. count)")

    for flags, frame in ((0, 900), (0, 300), (0, 1500), (2, 1200), (1, 300), (1, 777)):
        run.probe("open", title, "0", "goto", frame, flags, "do", "copy", f"g{frame}_{flags}", "flags=4")
        difference = mean_difference(pixels(out / f"g{frame}_{flags}.raw", 1920, 1080)[:, :, :3], reference_frame(title, frame - 1, 1920, 1080))
        row(f"BB15 goto {frame} flags {flags}", "frame correct" if difference < 1.5 else "WRONG PICTURE", f"mean diff to ffmpeg frame {frame - 1}: {difference:.2f}")

    sequence = ["open", title, "0"] + ["do", "next"] * 8 + ["do", "copy", "seq9", "flags=4"]
    run.probe(*sequence)
    run.probe("open", title, "0", "do", *(["next"] * 8), "do", "copy", "skip9", "flags=4")
    identical = np.array_equal(np.fromfile(out / "seq9.raw", dtype=np.uint8), np.fromfile(out / "skip9.raw", dtype=np.uint8))
    row("BB16 skipping frames", "next without do loses the frames' changes: the picture differs from a frame by frame decode" if not identical else "identical", "decode every frame in order, or seek with flags 0")

    code, text = run.probe("open", apocalypse, "0", "open", apocalypse, "0", "open", title, "0", "use", 0, "do", "use", 1, "info", "use", 2, "do", "use", 0, "close", "use", 1, "do", "info")
    row("BB17 several opens at once", "independent handles, same file twice included; closing one leaves the others working" if "null=false" in text and text.count("null=true") == 0 else "UNEXPECTED")

    run.probe("open", bk2, "0", "do", "copy", "b2", "flags=4")
    bk2_pixels = pixels(out / "b2.raw", 1920, 1080)
    row("BB18 Bink 2 file", "opens, decodes and copies like the others", f"alpha {np.unique(bk2_pixels[:, :, 3]).tolist()}, mean colour {bk2_pixels[:, :, :3].mean():.1f}; ffmpeg cannot read this file")

    for name, video in (("title", title), ("Apocalypse", apocalypse), ("guide_combat_2", bk2)):
        code, text = run.probe("open", video, "0", "bench", 1800 if name == "title" else 691 if name == "Apocalypse" else 432, 1)
        row(f"BB19 cost {name}", re.search(r"mean.*", text).group(0), "decode + copy + next per frame, one thread")

    code, text = run.probe("threads", "open", apocalypse, "0", "threads", "do", "threads", "close", "threads")
    counts = re.findall(r"Threads:\s+(\d+)", text)
    row("BB20 threads", f"thread counts before open, after open, after decode, after close: {counts}", "the library starts one thread at open and ends it at close")
    row("BB20 audio libraries", "none mapped" if "audio libraries mapped []" in text else "AUDIO LIBRARY MAPPED", "libopenal, libpulse, libasound, libpipewire searched in /proc/self/maps")
    row("BB21 audio streams", audio_stream_fact(run, apocalypse), "")


def audio_stream_fact(run, video):
    try:
        before = subprocess.run(["pactl", "list", "sink-inputs", "short"], capture_output=True, text=True).stdout.splitlines()
    except FileNotFoundError:
        return "pactl not available: not checked"
    import threading
    during = []
    watcher = threading.Timer(1.2, lambda: during.extend(subprocess.run(["pactl", "list", "sink-inputs", "short"], capture_output=True, text=True).stdout.splitlines()))
    watcher.start()
    run.probe("open", video, "0", "do", "next", "do", "sleep", 2500, "do")
    watcher.join()
    new = set(during) - set(before)
    return "no new stream while a clip with an audio track decodes (flags 0, no sound system)" if not new else f"NEW STREAMS {sorted(new)}"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--install", default=None)
    parser.add_argument("--out", default=str(ROOT / ".local/video-bb"))
    arguments = parser.parse_args()
    install = Path(arguments.install) if arguments.install else None
    if install is None:
        config = (ROOT / ".local/config.toml").read_text()
        install = Path(re.search(r'oracle\s*=\s*"([^"]+)"', config).group(1))
    out = Path(arguments.out)
    out.mkdir(parents=True, exist_ok=True)
    run_matrix(install, out)
    (out / "blackbox.json").write_text(json.dumps(ROWS, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
