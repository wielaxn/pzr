#!/usr/bin/env python3
"""The lit region of the stock's RUNNING game, frame by frame, from the video of its window (stock.py --video), against the probe's flags.

    python3 tools/parity/vision_smooth/video_report.py .local/golden/vision_smooth/<set> --scenarios turn90_aim_r0,walk_e_r0 [--offset-ms 40] [--json OUT.json]

For every video frame of a scenario: the wall clock of the frame (the video's own pts, unix time), the probe's last `vf` row (the frame the game drew) at that time
less the display latency (`--offset-ms`, or measured: the first frame the picture moves against the first `vf` row where the camera moves, in a walk scenario), the ground squares
between 4.5 and 12 squares from the player that look lit (patch grey over the picture's brightest ordinary ground, `pictures.py`), and the axis of the 74.4 degree sector
that fits them. Against the flags: for every lag L (in updates) the share of those squares whose lit state equals the can-see flag of the update L before the frame's, so that
the lag between the Lua flags and the picture is read; and the lit set's response time to the command in frames. Python 3.11+, numpy."""
import argparse
import bisect
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import analyse  # noqa: E402
import pic_report  # noqa: E402
import pictures  # noqa: E402
import series  # noqa: E402
import video  # noqa: E402

FPS = 60.0
LIT_SHARE = 0.4


def load_rows(path):
    vf, vs = [], []
    for t in Path(path).read_text().splitlines():
        r = json.loads(t)
        if r.get("kind") == "vf":
            vf.append(r)
        elif r.get("kind") == "vs":
            vs.append(r)
    return vf, vs


def frame_window(times, t0, t1):
    ts = [t for _, t in times]
    a = bisect.bisect_left(ts, t0)
    b = bisect.bisect_right(ts, t1)
    return a, b


def ring_squares(px, py):
    pts = []
    for yy in range(int(py) - 13, int(py) + 14):
        for xx in range(int(px) - 13, int(px) + 14):
            d = math.hypot(xx + 0.5 - px, yy + 0.5 - py)
            if analyse.R_MIN <= d <= analyse.R_MAX:
                pts.append((xx, yy))
    return pts


def lit_of_frame(grey, vfrow, pts):
    zoom = vfrow["zoom"]
    ref = []
    vals = []
    for xx, yy in pts:
        sx = ((xx + 0.5 - (yy + 0.5)) * 64.0 - vfrow["ox"]) / zoom
        sy = ((xx + 0.5 + yy + 0.5) * 32.0 - vfrow["oy"]) / zoom
        ix, iy = int(round(sx)), int(round(sy))
        h, w = grey.shape
        if ix - pictures.PATCH_HALF_W < 0 or iy - pictures.PATCH_HALF_H < 0 or ix + pictures.PATCH_HALF_W >= w or iy + pictures.PATCH_HALF_H >= h:
            vals.append(np.nan)
            continue
        vals.append(float(grey[iy - pictures.PATCH_HALF_H:iy + pictures.PATCH_HALF_H + 1, ix - pictures.PATCH_HALF_W:ix + pictures.PATCH_HALF_W + 1].mean()))
    v = np.array(vals)
    return v


def measure(set_dir, name, offset_ms):
    run = series.load(set_dir / f"{name}.jsonl")
    vf, vs = load_rows(set_dir / f"{name}.jsonl")
    times = video.frame_times(set_dir / "video.mkv.showinfo.log")
    t0, t1 = vs[0]["ms"] / 1000.0 - 0.5, vs[-1]["ms"] / 1000.0 + 0.5
    a, b = frame_window(times, t0, t1)
    vf_ms = [r["ms"] for r in vf]
    vs_ms = [r["ms"] for r in vs]
    size = (1280, 720)
    out = []
    first = None
    for n, grey in video.frames(set_dir / "video.mkv", size, start_n=a, count=b - a):
        t = times[n][1]
        i = bisect.bisect_right(vf_ms, t * 1000.0 - offset_ms) - 1
        if i < 0:
            continue
        row = vf[i]
        j = bisect.bisect_right(vs_ms, t * 1000.0 - offset_ms) - 1
        if j < 0:
            continue
        pts = ring_squares(row["x"], row["y"])
        v = lit_of_frame(grey, row, pts)
        ref = np.nanpercentile(v, 90) if np.isfinite(v).any() else 1.0
        lit = (v / max(ref, 1.0)) >= LIT_SHARE
        out.append({"frame": n, "t": t, "vf": i, "su": vs[j]["su"], "lit": lit, "ok": np.isfinite(v), "pts": pts, "x": row["x"], "y": row["y"]})
    return run, out


def agreement_with_flags(run, frames_out, lags=range(0, 17), flag="seen"):
    """For each lag L: the mean share of ring squares whose lit state equals the `seen` flag (or `can`) of update su - L (flags of the box, matched by square). Ground by day
    is lit when seen (the memory), so `seen` is the flag that the picture follows; `can` is the cone."""
    res = {}
    for L in lags:
        shares = []
        for f in frames_out:
            u = f["su"] - L
            if u < 0 or u >= run.updates:
                continue
            agree, n = 0, 0
            for (xx, yy), lit, ok in zip(f["pts"], f["lit"], f["ok"]):
                cx, cy = xx - run.x0, yy - run.y0
                if not ok or not (0 <= cx < run.w and 0 <= cy < run.h):
                    continue
                agree += int(bool(getattr(run, flag)[u, cy, cx]) == bool(lit))
                n += 1
            if n:
                shares.append(agree / n)
        res[L] = float(np.mean(shares)) if shares else float("nan")
    return res


def frame_table(run, frames_out, event="look", before=6, after=70):
    """One line per video frame from `before` frames before the update the look first moves (`event` look) or the command (`cmd`) to `after` frames after it: the
    milliseconds from that update's own wall clock, the update the frame shows, the number of lit ring squares, the axis of the sector that fits them and how many changed."""
    t = analyse.triggers(run)
    u_event = t.get(event) if event != "cmd" else t["cmd"]
    t_event = run.rows[u_event]["ms"] / 1000.0
    idx = min(range(len(frames_out)), key=lambda i: abs(frames_out[i]["t"] - t_event))
    print(f"event: update {u_event} (the {event}), frame {frames_out[idx]['frame']}")
    print("frame  ms from event  update  lit/total  axis  changed")
    prev = None
    for f in frames_out[max(0, idx - before): idx + after]:
        axis, _ = pic_report.fit_axis([(xx + 0.5 - f["x"], yy + 0.5 - f["y"]) for xx, yy in f["pts"]], f["lit"])
        changed = int(np.sum(f["lit"] != prev)) if prev is not None and len(prev) == len(f["lit"]) else 0
        prev = f["lit"]
        print(f"{f['frame']:5d}  {1000 * (f['t'] - t_event):9.1f}  {f['su']:6d}  {int(f['lit'].sum()):4d}/{len(f['lit']):4d}  {axis:5.0f}  {changed:4d}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dir", type=Path)
    ap.add_argument("--scenarios", required=True)
    ap.add_argument("--offset-ms", type=float, default=40.0)
    ap.add_argument("--json", type=Path)
    ap.add_argument("--table", action="store_true", help="also the per-frame table of the lit ring squares round the moment the look first moves (turn scenarios)")
    args = ap.parse_args()
    out = {}
    for name in args.scenarios.split(","):
        run, frames_out = measure(args.dir, name, args.offset_ms)
        agree = agreement_with_flags(run, frames_out)
        L, share = analyse.best_lag(agree)
        print(f"\n== {name}: {len(frames_out)} video frames; picture against the flags: best lag {L} updates ({100 * share:.1f} %)")
        print("   share by lag: " + " ".join(f"{k}:{100 * v:.0f}" for k, v in agree.items()))
        out[name] = {"frames": len(frames_out), "agreement_by_lag": agree, "best_lag": L}
        if args.table:
            frame_table(run, frames_out)
    if args.json:
        args.json.write_text(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main()
