#!/usr/bin/env python3
"""Checker of the drawn-picture probe (tests/oracle/motion/cone_face_shots.lua): the cone as the stock draws it, against the look vector.

    python3 tests/oracle/motion/cone_face_picture.py RUN_DIR [AGENT_DIR_OF_BONEDUMP]

Per paused moment the run holds three pictures (`<name>_lit.png`, `_flat.png`, `_flatnp.png`): the lit frame, the frame with the lighting off and the
vision polygon on, and the same without the polygon. The ratio of the last two is the polygon's shadow (about 7 percent darker, soft edges): the region
outside the view cone (and behind obstacles; the probe's field has none in the ring looked at). The picture's pixels are put back on the ground plane
with the screen places the probe logged for the player and the points one square away along x and y (zoom 1), and the angle of every pixel round the
player's exact place is taken: the lit sector's two edges give the drawn cone's axis (the middle) and half width. The axis is compared with the Lua look
vector of the moment, the body angle and (with the bone dump of the moment) the head bone's world heading. Angles in degrees, atan2(y, x), 0 east, 90 south.
Python 3.11+, numpy and Pillow.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

R_MIN, R_MAX = 3.0, 11.0
LIT_THRESHOLD = 0.965       # ratio of the picture with the polygon to the one without: the shadow is about 0.92, the lit part 1.0


def wrap(a):
    return (a + 180.0) % 360.0 - 180.0


def gray(path):
    return np.asarray(Image.open(path).convert("L"), float)


def pixel_angles(ev, shape):
    """(world angle in degrees, distance in squares) of every pixel, taking the picture as the ground plane at the player's level."""
    h, w = shape
    a = np.array([[ev["sxx"] - ev["sx0"], ev["sxy"] - ev["sx0"]], [ev["syx"] - ev["sy0"], ev["syy"] - ev["sy0"]]])     # screen change per world square
    inv = np.linalg.inv(a)
    u, v = np.meshgrid(np.arange(w) + 0.5, np.arange(h) + 0.5)
    # the pixel of a screen place is (place - camera offset); the player's place is (sx0 - camx, sy0 - camy)
    du = u - (ev["sx0"] - ev["camx"])
    dv = v - (ev["sy0"] - ev["camy"])
    dx = inv[0, 0] * du + inv[0, 1] * dv
    dy = inv[1, 0] * du + inv[1, 1] * dv
    return np.degrees(np.arctan2(dy, dx)) % 360.0, np.hypot(dx, dy)


def drawn_cone(ev, flat, flatnp):
    ratio = flat / np.maximum(flatnp, 1.0)
    ang, dist = pixel_angles(ev, flat.shape)
    ring = (dist >= R_MIN) & (dist <= R_MAX) & (flatnp > 20)
    lit = ratio > LIT_THRESHOLD
    bins = np.arange(0, 361, 2.0)
    frac = np.full(len(bins) - 1, np.nan)
    for i in range(len(bins) - 1):
        m = ring & (ang >= bins[i]) & (ang < bins[i + 1])
        if m.sum() >= 150:
            frac[i] = lit[m].mean()
    return bins, frac, ratio, ring


def sector(bins, frac):
    """Middle and half width of the longest run of bins whose lit share is above one half (the run may cross 0)."""
    n = len(frac)
    ok = np.nan_to_num(frac, nan=0.0) > 0.5
    best, run, start = (0, None), 0, None
    for i in range(2 * n):
        if ok[i % n] and (i < n or start is not None and i - start < n):
            if run == 0:
                start = i
            run += 1
            if run > best[0]:
                best = (run, start)
        else:
            run, start = 0, None
    if best[1] is None:
        return None
    s, e = best[1], best[1] + best[0] - 1
    # edges: interpolate the 0.5 crossing of the share between the last bin inside and the first outside, each side
    def edge(i_in, i_out):
        a, b = frac[i_in % n], frac[i_out % n]
        if np.isnan(a) or np.isnan(b) or a == b:
            return bins[i_in % n] + 1.0
        t = (a - 0.5) / (a - b)
        centre_in, centre_out = bins[i_in % n] + 1.0, bins[i_out % n] + 1.0
        return centre_in + wrap(centre_out - centre_in) * t
    lo = edge(s, s - 1)
    hi = edge(e, e + 1)
    width = wrap(hi - lo) if hi != lo else 0.0
    width = (hi - lo) % 360.0
    return (lo + width / 2.0) % 360.0, width / 2.0, ((hi - lo) % 360.0)


def fit_sector(ev, flat, flatnp, half=74.4):
    """The axis of a lit sector of the given half angle that agrees best with the lit and shadowed pixels of the ring (pixels outside the picture count for
    nothing, so a cone that runs off the screen is still found); returns (axis, share of pixels that agree, ties width)."""
    ratio = flat / np.maximum(flatnp, 1.0)
    ang, dist = pixel_angles(ev, flat.shape)
    ring = (dist >= R_MIN) & (dist <= R_MAX) & (flatnp > 20)
    a = ang[ring]
    lit = (ratio > LIT_THRESHOLD)[ring]
    # histogram the pixels by degree to keep the search cheap
    cell = np.floor(a).astype(int) % 360
    n_lit = np.bincount(cell[lit], minlength=360).astype(float)
    n_dark = np.bincount(cell[~lit], minlength=360).astype(float)
    best = []
    for axis in np.arange(0.0, 360.0, 0.5):
        inside = np.abs(wrap((np.arange(360) + 0.5) - axis)) <= half
        agree = n_lit[inside].sum() + n_dark[~inside].sum()
        best.append(agree)
    best = np.array(best)
    top = np.flatnonzero(best >= best.max() - 1e-9) * 0.5
    ref = top[0]
    rel = wrap(top - ref)
    return (ref + (rel.min() + rel.max()) / 2.0) % 360.0, best.max() / max(1.0, n_lit.sum() + n_dark.sum()), float(rel.max() - rel.min())


def head_world_heading(dump, body_deg):
    bones = {b["name"]: b for b in dump["bones"]}
    m = np.array(bones["Bip01_Head"]["model"], float).reshape(4, 4).T
    v = np.array([0, 0, -1.0]) @ m[:3, :3]
    return (body_deg + math.degrees(math.atan2(v[0], v[2]))) % 360.0


def vec_angle(x, y):
    return math.degrees(math.atan2(y, x)) % 360.0


def main():
    run = Path(sys.argv[1])
    dumps = Path(sys.argv[2]) if len(sys.argv) > 2 else None
    events = []
    for line in open(run / "mod_output.jsonl"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("ev") == "pic":
            events.append(d)
    print(f"{'moment':14s} {'n':>6s} {'drawn axis':>10s} {'agree':>6s} {'look':>7s} {'body':>7s} {'head':>7s} {'aim':>7s} | drawn-look drawn-body drawn-head")
    for ev in events:
        name = ev["name"]
        try:
            flat, flatnp = gray(run / "shots" / f"{name}_flat.png"), gray(run / "shots" / f"{name}_flatnp.png")
        except FileNotFoundError:
            print(f"{name:14s} no picture")
            continue
        bins, frac, ratio, ring = drawn_cone(ev, flat, flatnp)
        s = sector(bins, frac)
        look = vec_angle(ev["lx"], ev["ly"])
        aim = vec_angle(ev["ax"], ev["ay"]) if ev.get("ax") is not None and (abs(ev["ax"]) + abs(ev["ay"])) > 1e-6 else float("nan")
        head = float("nan")
        body = float("nan")
        if dumps is not None and (dumps / f"{name}_flat.json").exists():
            dump = json.load(open(dumps / f"{name}_flat.json"))
            body = math.degrees(dump["player"]["angle"]) % 360.0
            head = head_world_heading(dump, body)
        axis, agree, tie = fit_sector(ev, flat, flatnp)
        half = agree
        print(f"{name:14s} {ev['n']:6d} {axis:10.1f} {half:6.1f} {look:7.1f} {body:7.1f} {head:7.1f} {aim:7.1f} | {wrap(axis - look):9.1f} {wrap(axis - body):10.1f} {wrap(axis - head):10.1f}")


if __name__ == "__main__":
    main()
