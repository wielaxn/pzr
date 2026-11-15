"""Reads the rows of a stock run of vis_replay.lua (one scenario file of tools/parity/vision_smooth/stock.py) into arrays.

A `Run` has: name, header (box, start place, n0), t (update numbers), and per update the player (x, y, look angle in degrees, anim angle, camera offsets) and,
for the box of squares (rows y0..y1, columns x0..x1), the arrays can (bool), could (bool), seen (bool), dm and tdm (0 to 1, steps of 0.05), lum (0 to 255),
all of shape (updates, rows, columns); squares that do not exist read as flags 0 and `exists` false. Python 3.11+, numpy."""
import json
from pathlib import Path

import numpy as np

CHARS_PER_SQUARE = 5


class Run:
    def __init__(self, name):
        self.name = name
        self.header = {}
        self.rows = []
        self.objs = []
        self.frames = []
        self.end = {}

    # ---- the player and the camera, per update
    def col(self, key, default=float("nan")):
        return np.array([r.get(key, default) if r.get(key) is not None else default for r in self.rows], float)

    @property
    def updates(self):
        return len(self.rows)

    @property
    def t(self):
        return self.col("su")

    def look_deg(self):
        lx, ly = self.col("lx"), self.col("ly")
        return np.degrees(np.arctan2(ly, lx)) % 360.0

    def hitches(self):
        tf = self.col("tf")
        expected = float(np.nanmedian(tf))            # 0.5 at 60 updates a second, 1.0 at 30
        return int(np.sum(np.abs(tf - expected) > 0.06 * expected))


def load(path):
    path = Path(path)
    run = Run(path.stem)
    for text in path.read_text().splitlines():
        row = json.loads(text)
        kind = row.get("kind")
        if kind == "vsh":
            run.header = row
        elif kind == "vs":
            run.rows.append(row)
        elif kind == "vo":
            run.objs.append(row)
        elif kind == "vf":
            run.frames.append(row)
        elif kind == "vse":
            run.end = row
    decode_box(run)
    return run


def decode_box(run):
    x0, y0, x1, y1, _ = run.header["box"]
    w, h = x1 - x0 + 1, y1 - y0 + 1
    n = len(run.rows)
    flags = np.zeros((n, h, w), np.uint8)
    dm = np.zeros((n, h, w), np.int8)
    tdm = np.zeros((n, h, w), np.int8)
    lum = np.zeros((n, h, w), np.uint8)
    exists = np.zeros((n, h, w), bool)
    for i, row in enumerate(run.rows):
        s = row["box"]
        for j in range(h * w):
            c = s[j * CHARS_PER_SQUARE:(j + 1) * CHARS_PER_SQUARE]
            if c[0] == "-":
                continue
            yy, xx = divmod(j, w)
            flags[i, yy, xx] = int(c[0], 16)
            dm[i, yy, xx] = ord(c[1]) - 97
            tdm[i, yy, xx] = ord(c[2]) - 97
            lum[i, yy, xx] = int(c[3:5], 16)
            exists[i, yy, xx] = True
    run.x0, run.y0, run.w, run.h = x0, y0, w, h
    run.can = (flags & 1) > 0
    run.could = (flags & 2) > 0
    run.seen = (flags & 4) > 0
    run.dm, run.tdm, run.lum, run.exists = dm / 20.0, tdm / 20.0, lum, exists
    # squares' centres in the world
    run.sx = (np.arange(w) + x0 + 0.5)[None, :].repeat(h, 0)
    run.sy = (np.arange(h) + y0 + 0.5)[:, None].repeat(w, 1)
    return run


def first_change(series, start=0, tol=0.0):
    """First index at or after `start` where `series` differs from its value at `start`, or None."""
    base = series[start]
    for i in range(start + 1, len(series)):
        if abs(series[i] - base) > tol:
            return i
    return None


def wrap180(a):
    return (np.asarray(a, float) + 180.0) % 360.0 - 180.0


def bearing_deg(dx, dy):
    return np.degrees(np.arctan2(dy, dx)) % 360.0
