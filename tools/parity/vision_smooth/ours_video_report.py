#!/usr/bin/env python3
"""The lit region of OUR running window, frame by frame, from the video of `ours_video.py --display xvfb`, against the wall-clock moment of the real event that turned the
character.

    python3 tools/parity/vision_smooth/ours_video_report.py .local/golden/vision_smooth/ours_video3/turn180 --event pointer_w [--before 10 --after 40]

For each video frame from `--before` frames before the event to `--after` frames after it: its wall clock (the video's pts), the pass of the client's frame trace nearest
before it (the player's place the picture was made for, the camera offsets), the squares between 4.5 and 12 squares from the player that look lit (patch grey over the
picture's brightest ordinary ground, 40 % or more) and the axis of the 74.4 degree sector that fits them, and the ring squares whose lit state changed since the frame
before. The event's time is the moment xdotool sent it (`events.json`); the client's facing changes about 20 ms later (position log). The video's clock and the trace's
clock are both the unix wall clock (the trace's `at_ms` from the position log's `started_unix_ms`). Python 3.11+, numpy."""
import argparse
import bisect
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pic_report  # noqa: E402
import video  # noqa: E402
import video_report  # noqa: E402


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("case_dir", type=Path)
    ap.add_argument("--event", required=True, help="the label of an action of events.json")
    ap.add_argument("--before", type=int, default=10)
    ap.add_argument("--after", type=int, default=40)
    ap.add_argument("--offset-ms", type=float, default=0.0, help="the display latency between a pass and the frame that shows it")
    args = ap.parse_args()
    d = args.case_dir
    events = json.loads((d / "events.json").read_text())
    t_event = next(a["sent_unix"] for a in events["actions"] if a["label"] == args.event)
    head = json.loads((d / "position.jsonl").read_text().splitlines()[0])
    t0 = head["started_unix_ms"] / 1000.0
    passes = [json.loads(t) for t in (d / "trace.jsonl").read_text().splitlines()[1:]]
    pass_t = [t0 + p["at_ms"] / 1000.0 for p in passes]
    times = video.frame_times(d / "video.mkv.showinfo.log")
    ftimes = [t for _, t in times]
    first = max(0, bisect.bisect_left(ftimes, t_event) - args.before)
    last = bisect.bisect_left(ftimes, t_event) + args.after
    prev = None
    print("frame  ms from event  pass  player place          lit/total  axis  changed")
    for n, grey in video.frames(d / "video.mkv", (1280, 720), start_n=first, count=last - first):
        t = times[n][1]
        i = bisect.bisect_right(pass_t, t - args.offset_ms / 1000.0) - 1
        if i < 0:
            continue
        p = passes[i]
        shown = p["shown"]
        row = {"x": shown[0], "y": shown[1], "ox": p["offsets"][0], "oy": p["offsets"][1], "zoom": p["zoom"]}
        pts = video_report.ring_squares(row["x"], row["y"])
        v = video_report.lit_of_frame(grey, row, pts)
        ref = np.nanpercentile(v, 90) if np.isfinite(v).any() else 1.0
        lit = np.where(np.isfinite(v), v / max(ref, 1.0) >= video_report.LIT_SHARE, False)
        ok = np.isfinite(v)
        axis, wrong = pic_report.fit_axis([(xx + 0.5 - row["x"], yy + 0.5 - row["y"]) for xx, yy in pts], lit)
        changed = int(np.sum(lit != prev)) if prev is not None and len(prev) == len(lit) else 0
        prev = lit
        print(f"{n:5d}  {1000 * (t - t_event):9.1f}  {i:5d}  ({row['x']:.2f}, {row['y']:.2f})  {int(lit.sum()):4d}/{len(lit):4d}  {axis:5.0f}  {changed:4d}")


if __name__ == "__main__":
    main()
