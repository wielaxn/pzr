"""Per-square light readers for the lighting spec (spec/render/lighting.md): the colour the client reads for each square, by shot.

A golden screen run (tools/oracle/screens.py, scenes r_lt_*) holds, per shot, the sidecar list `visibility.squares` of
[x, y, z, flags, r, g, b, objects]. Flags: 1 exists, 2 can see, 4 could see, 8 seen, 16 outside, 32 has a room. A colour of -1 means the
client gave no reading for that square. Built on `common.Run` (no second loader). Python 3.11+, numpy.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import Run  # noqa: E402

EXISTS, CAN_SEE, COULD_SEE, SEEN, OUTSIDE, ROOM = 1, 2, 4, 8, 16, 32
VIEW = CAN_SEE | COULD_SEE | SEEN        # in view and seen


class Squares:
    """The listed squares of one shot as arrays: x, y, z, flags, rgb (n by 3)."""

    def __init__(self, rows):
        self.x = np.array([r[0] for r in rows])
        self.y = np.array([r[1] for r in rows])
        self.z = np.array([r[2] for r in rows])
        self.flags = np.array([r[3] for r in rows])
        self.rgb = np.array([[r[4], r[5], r[6]] for r in rows], dtype=float)
        self.objects = [r[7] for r in rows]

    def read(self):
        """Mask of squares that have a light reading."""
        return self.rgb[:, 0] >= 0

    def in_view(self):
        return (self.flags & VIEW) == VIEW

    def where(self, mask):
        return self.rgb[mask & self.read()]

    def mean_rgb(self, mask):
        v = self.where(mask)
        return v.mean(axis=0) if len(v) else None

    def at(self, x, y, z=0):
        m = (self.x == x) & (self.y == y) & (self.z == z)
        return self.rgb[m][0] if m.any() else None

    def distance_from(self, px, py):
        return np.hypot(self.x + 0.5 - px, self.y + 0.5 - py)


def squares(run, shot):
    return Squares(run.sidecars[shot]["visibility"]["squares"])


def camera(run, shot):
    return run.sidecars[shot]["projection"]["camera"]


def open_run(run_id):
    return Run(run_id)
