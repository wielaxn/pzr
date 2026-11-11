#!/usr/bin/env python3
"""Checker of the aim-ring run (script aim_ring.lua): measures the marker the stock draws at the aim point from pairs of screenshots.

    python3 tests/oracle/player/aiming/check_aim_ring.py .local/motion/aimring-<run>            # all pairs below
    python3 tests/oracle/player/aiming/check_aim_ring.py RUN --tex .local/oracle-install/media/ui/isocursor.png

A pair is two shots of the same scene (the camera pan is off, the player stands still), one with the marker and one without it (the same aim
input held with the option iso_cursor at 0, shot a0). The difference between them is the marker alone. Per pair it prints the pixels
that differ, the box of them, the pole's columns, the ring's box, the position against the window pointer and the alpha seen on the pole.
With --tex the difference is also matched against the marker's own picture (alpha above 0.1 is the mask) at every integer shift near the pointer.
Python 3.11+, numpy and Pillow. Reads .local/ only.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

THRESH = 3                # a pixel is the marker when any channel differs by more than this (the picture is lossless; noise is 0)
WINDOW = (140, 260)       # half sizes (x, y) of the box around the pointer in which the marker is looked for (keeps the player's own motion out)


def load(shots, name):
    return np.array(Image.open(shots / f"{name}.png").convert("RGB")).astype(int)


def snaps(run):
    out = {}
    log = run / "mod_output.jsonl"
    if not log.exists():      # a run still going: the mod's own file in the scratch profile
        log = next((Path(__file__).resolve().parents[4] / ".local" / "scratch").glob(f"motion-{run.name.split('-', 1)[1]}/client/Lua/pzr_motion_out.txt"))
    for line in log.read_text().splitlines():
        row = json.loads(line)
        if row.get("ev") == "snap":
            out[row["tag"]] = row
    return out


def marker_mask(a, b, pointer):
    diff = np.abs(a - b).max(axis=2) > THRESH
    px, py = pointer
    keep = np.zeros_like(diff)
    keep[max(py - WINDOW[1], 0):py + WINDOW[1], max(px - WINDOW[0], 0):px + WINDOW[0]] = True
    return diff & keep


def describe(name, a, b, pointer):
    m = marker_mask(a, b, pointer)
    ys, xs = np.where(m)
    if len(xs) == 0:
        print(f"{name:16s} no difference near the pointer {pointer}")
        return m
    px, py = pointer
    cols = {}
    for x in xs:
        cols[x] = cols.get(x, 0) + 1
    pole_x = [x for x, n in cols.items() if n > 40]
    top = ys.min()
    ring_rows = ys[ys > top + 60]
    ring = (xs[ys > top + 60].min(), xs[ys > top + 60].max(), ring_rows.min(), ring_rows.max()) if len(ring_rows) else None
    gain = (b[m] - a[m]).mean(axis=0)
    head = a[m].mean(axis=0)
    alpha = ((b[m] - a[m]).mean() / max((255 - a[m]).mean(), 1))
    print(f"{name:16s} px {m.sum():5d} box x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()}  pole columns {sorted(pole_x)}  ring box {ring}  "
          f"top-pointer ({top - py:+d})  pole-x - pointer-x {([x - px for x in sorted(pole_x)])}  mean before {head.round(0).tolist()} change {gain.round(1).tolist()} alpha~{alpha:.3f}")
    return m


def match_texture(mask, tex_path, pointer, name):
    tex = np.array(Image.open(tex_path).convert("RGBA"))
    t = tex[:, :, 3] / 255.0 > 0.1
    th, tw = t.shape
    px, py = pointer
    best = None
    for dy in range(-6, 7):
        for dx in range(-6, 7):
            x0, y0 = px - tw // 2 + dx, py - th // 2 + dy
            canvas = np.zeros_like(mask)
            ys, xs = np.where(t)
            ys, xs = ys + y0, xs + x0
            ok = (ys >= 0) & (ys < canvas.shape[0]) & (xs >= 0) & (xs < canvas.shape[1])
            canvas[ys[ok], xs[ok]] = True
            inter = (canvas & mask).sum()
            union = (canvas | mask).sum()
            score = inter / max(union, 1)
            if best is None or score > best[0]:
                best = (score, dx, dy, inter, union)
    print(f"  {name}: best match with the texture mask: IoU {best[0]:.3f} at shift ({best[1]:+d},{best[2]:+d}) from the image centred on the pointer "
          f"(inter {best[3]}, union {best[4]})")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--tex")
    ap.add_argument("--base", default="a0")
    args = ap.parse_args()
    run = Path(args.run)
    shots = run / "shots"
    rows = snaps(run)
    base = load(shots, args.base)
    base_row = rows[args.base]
    pointer = (base_row["mx"], base_row["my"] + 1)      # the window pointer (the game reads y one less: camera P10)
    print("pointer (window)", pointer, "base", args.base, "zoom", base_row["zoom"])
    for n in range(1, 7):
        m = describe(f"a{n} (iso_cursor {n})", base, load(shots, f"a{n}"), pointer)
        if args.tex and n == 5:
            match_texture(m, args.tex, pointer, f"a{n}")


if __name__ == "__main__":
    sys.exit(main())
