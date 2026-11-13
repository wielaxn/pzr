#!/usr/bin/env python3
"""Pairs the pictures of a stock (or our) run with the frames of a video file, to measure which frame is on screen when (task VID0, spec/ui/video.md section "Measurement plan").

The reference frames come from the system ffmpeg decoding the install's own file (a development reference only; nothing of it is shipped). Each picture is
cropped to the region the video is drawn in, shrunk to the reference size, and compared with every frame; the best frame is the pairing. A straight line through
(time since the run's mark, frame number) gives the rate and the start.

    python3 tests/oracle/ui/video_pair.py RUN_DIR VIDEO --prefix a --mark click --region X,Y,W,H [--ref-width 480] [--ref-height 168]
                [--max-diff 7.5] [--loop-frames N]

RUN_DIR holds mod_output.jsonl and shots/ (the probes V0_title_video.lua and V1_preview_video.lua write them: rows `shot` with `name` and `abs` (or `ms`),
rows named by --mark with `abs`). Prints one line per picture (name, seconds since the mark, best frame, mean absolute difference per colour channel out of 255) and the fit.
Python 3.11+, numpy and Pillow, ffmpeg on the path.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image


def decode_reference(video, width, height):
    command = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", f"scale={width}:{height}", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    data = subprocess.run(command, check=True, capture_output=True).stdout
    return np.frombuffer(data, dtype=np.uint8).reshape(-1, height, width, 3)


def read_rows(run_dir, prefix, mark):
    shots, mark_time = [], None
    for line in (run_dir / "mod_output.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("tag") == "shot" and row["d"]["name"].startswith(prefix):
            shots.append((row["d"]["name"], row["d"].get("abs", row["d"].get("ms"))))
        if row.get("tag") == mark:
            mark_time = row["d"].get("abs", 0)
    return shots, mark_time


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run_dir")
    parser.add_argument("video")
    parser.add_argument("--prefix", default="")
    parser.add_argument("--mark", default="")
    parser.add_argument("--region", required=True, help="X,Y,W,H of the video's picture on screen")
    parser.add_argument("--ref-width", type=int, default=480)
    parser.add_argument("--ref-height", type=int, default=168)
    parser.add_argument("--max-diff", type=float, default=7.5, help="pairings worse than this are left out of the fit")
    parser.add_argument("--loop-frames", type=int, default=0, help="frames in the file when the run covers more than one loop (the fit unwraps by this)")
    args = parser.parse_args()
    run_dir = Path(args.run_dir)
    x, y, w, h = (int(v) for v in args.region.split(","))
    frames = decode_reference(args.video, args.ref_width, args.ref_height)
    flat = frames.reshape(len(frames), -1).astype(np.float32)
    shots, mark_time = read_rows(run_dir, args.prefix, args.mark)
    rows = []
    for name, stamp in shots:
        picture = Image.open(run_dir / "shots" / f"{name}.png").convert("RGB").crop((x, y, x + w, y + h)).resize((args.ref_width, args.ref_height), Image.LANCZOS)
        diff = np.abs(flat - np.asarray(picture).astype(np.float32).reshape(-1)).mean(axis=1)
        best = int(diff.argmin())
        seconds = (stamp - (mark_time or 0)) / 1000.0
        rows.append((name, seconds, best, float(diff[best])))
        print(f"{name} {seconds:.3f} {best} {diff[best]:.2f}")
    good = np.array([(s, f) for _, s, f, d in rows if d <= args.max_diff])
    if len(good) >= 2:
        if args.loop_frames:
            guess = np.median((good[:, 1] - good[:, 0] * (good[-1, 1] - good[0, 1]) / max(good[-1, 0] - good[0, 0], 1e-9)) % args.loop_frames)
            rate0 = (good[-1, 1] - good[0, 1]) / max(good[-1, 0] - good[0, 0], 1e-9)
            rate0 = round(rate0)
            good[:, 1] += args.loop_frames * np.round((rate0 * good[:, 0] + guess - good[:, 1]) / args.loop_frames)
        rate, start = np.polyfit(good[:, 0], good[:, 1], 1)
        residual = np.abs(good[:, 1] - (rate * good[:, 0] + start)).max()
        print(f"fit: {rate:.3f} frames per second, frame {start:.2f} at the mark, largest residual {residual:.2f} frames, {len(good)} of {len(rows)} pictures used")
    else:
        print("fit: too few good pairings", file=sys.stderr)


if __name__ == "__main__":
    main()
