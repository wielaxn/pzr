#!/usr/bin/env python3
"""Tile against tile depth test (spec/render/draw-order.md D1 to D3), from golden frames of scene r_depth_pairs.

    python3 tests/oracle/render/check_depth_pairs.py RUN_ID [--fit]

The scene draws wall piece A on a reference square and wall piece B (a different wall of another colour) or a floor on a
square at an offset (dx, dy). Frames: base, A alone, B alone and floor alone at the reference square, and the pair frames
A_B_dx_dy. B's pixels at the offset are the "B alone" frame shifted by the exact screen offset (projection rule W1). For
every pixel where both are opaque and of different colour, the winner in the pair frame is found from the colour, and
compared with the rule under test. Both depth pictures are read two ways: grey = the palette entry (what a graphics card
samples, d = grey / 255) and index = the palette index / 255.

The rule: the nearer pixel has the smaller depth value  chunk + d  with chunk growing by K per tile step of x + y.
--fit scans K and prints the best value per reading.
"""
import sys

import numpy as np
from PIL import Image

from common import changed_mask, ROOT
from check_order import shifted

DEPTHMAP = ROOT / ".local" / "oracle-install" / "media" / "depthmaps" / "DEPTH_preset_depthmaps_01.png"
PRESET = {"N": 5, "W": 4, "floor": 0}      # depth presets of walls_exterior_house_01_1/_0 (and the wooden pair) and the floor
ALONE = {"AN": "alone_AN", "AW": "alone_AW", "BN": "alone_fBN", "BW": "alone_fBW", "floor": "alone_floor"}
MIN_DIFF = 40           # sum of channel differences between the two sprites' colours for a pixel to count
MARGIN = 20             # the winner's colour distance must beat the loser's by this


def preset_cells():
    im = Image.open(DEPTHMAP)
    palette = np.array(im.getpalette()[:768]).reshape(-1, 3)[:, 0]
    index = np.asarray(im)
    out = {}
    for name, i in PRESET.items():
        col, row = i % 8, i // 8
        idx = index[row * 256:(row + 1) * 256, col * 128:(col + 1) * 128]
        out[name] = (idx.astype(float), palette[idx].astype(float))
    return out


REFERENCE_CORNER = (640, 384)   # north corner of the player's square at zoom 1, 1280 by 720, player at (0.5, 0.5) (projection C1)


class Frames:
    """The png frames of a run by name; works while a run is still in progress (no sidecars yet)."""

    def __init__(self, run_id):
        self.dir = ROOT / ".local" / "golden" / "screens" / run_id
        self.cache = {}

    def names(self, prefix):
        return sorted(p.stem for p in self.dir.glob(prefix + "*.png"))

    def image(self, name):
        if name not in self.cache:
            self.cache[name] = np.asarray(Image.open(self.dir / f"{name}.png").convert("RGB")).astype(np.int16)
        return self.cache[name]

    def __contains__(self, name):
        return (self.dir / f"{name}.png").exists()


def reference_square(run):
    return REFERENCE_CORNER


def collect(run, prefix="r_depth_pairs__"):
    """Per overlap pixel: (xy_a - xy_b, kind_a, kind_b, idx_a, grey_a, idx_b, grey_b, a_wins). xy is x + y of the tile."""
    cells = preset_cells()
    base = run.image(prefix + "base")
    alone = {k: run.image(prefix + v) for k, v in ALONE.items() if prefix + v in run}
    ref_x, ref_y = reference_square(run)
    samples = []
    for name in run.names(prefix):
        short = name[len(prefix):]
        if short.startswith("alone") or short == "base":
            continue
        parts = short.split("_")      # AN, BN|floor, dx, dy
        ka = parts[0]
        kb = "floor" if parts[1] == "floor" else parts[1]
        dx, dy = int(parts[2]), int(parts[3])
        key_b = "floor" if kb == "floor" else kb
        if ka not in alone or key_b not in alone:
            continue
        sx, sy = 64 * (dx - dy), 32 * (dx + dy)
        img = run.image(name)
        a_img = alone[ka]
        b_img = shifted(alone[key_b], sx, sy)
        b_base = shifted(base, sx, sy)       # not used for the mask: B's mask comes from its own frame
        a_mask = changed_mask(base, a_img)
        b_mask = shifted(changed_mask(base, alone[key_b]).astype(np.int16)[..., None].repeat(3, 2), sx, sy)[..., 0] > 0
        both = a_mask & b_mask & (np.abs(a_img - b_img).sum(axis=2) > MIN_DIFF)
        ys, xs = np.nonzero(both)
        da = np.abs(img - a_img).sum(axis=2)
        db = np.abs(img - b_img).sum(axis=2)
        a_win = da + MARGIN < db
        b_win = db + MARGIN < da
        left_a, top_a = ref_x - 64, ref_y - 192
        left_b, top_b = left_a + sx, top_a + sy
        shape_a = ka[1] if ka[0] == "A" else None
        cell_a = cells["N" if ka == "AN" else "W"]
        cell_b = cells["floor"] if kb == "floor" else cells["N" if kb == "BN" else "W"]
        for x, y in zip(xs, ys):
            if not (a_win[y, x] or b_win[y, x]):
                continue
            fa = (y - top_a, x - left_a)
            fb = (y - top_b, x - left_b)
            if not (0 <= fa[0] < 256 and 0 <= fa[1] < 128 and 0 <= fb[0] < 256 and 0 <= fb[1] < 128):
                continue
            ia, ga = cell_a[0][fa], cell_a[1][fa]
            ib, gb = cell_b[0][fb], cell_b[1][fb]
            if ia == 0 or ib == 0:
                continue
            samples.append((dx * 0 + 0 - (dx + dy), ka, kb, ia, ga, ib, gb, bool(a_win[y, x]), x, y, dx, dy))
    return samples


def accuracy(samples, step, reading):
    """A wins when its depth is smaller: d_a - step * dxy_a < d_b, with dxy_a = tile x + y of A minus that of B."""
    n = ok = 0
    for s in samples:
        dxy_a = s[0]
        da, db = (s[4] / 255, s[6] / 255) if reading == "grey" else (s[3] / 255, s[5] / 255)
        pred = (da - step * dxy_a) < db
        ok += pred == s[7]
        n += 1
    return ok, n


def geometry():
    """The depth pictures against the planes they depict (D2): for a wall on the north edge of its tile (the plane y = 0),
    a wall on the west edge (x = 0) and a floor (z = 0), the key x + y + 2 z of the screen pixel's point (projection W1, S1)
    against 4 (1 - d) for d = grey / 255 and for d = index / 255. Prints the mean and rms error per picture and reading."""
    cells = preset_cells()
    planes = {
        "N wall": ("N", lambda px, py: (lambda x: x + 2 * (192 + 32 * x - py) / 192)((px - 64) / 64)),
        "W wall": ("W", lambda px, py: (lambda y: y + 2 * (192 + 32 * y - py) / 192)((64 - px) / 64)),
        "floor": ("floor", lambda px, py: (py - 192) / 32),
    }
    for label, (name, key) in planes.items():
        idx, grey = cells[name]
        ys, xs = np.nonzero(idx > 0)
        want = key(xs.astype(float), ys.astype(float))
        for reading, k in (("grey", 4 * (1 - grey[ys, xs] / 255)), ("index", 4 * (1 - idx[ys, xs] / 255))):
            err = k - want
            print(f"  {label:7s} d = {reading:5s}/255: {len(err)} pixels, key error mean {err.mean():+.3f} rms {np.sqrt((err ** 2).mean()):.3f} max {np.abs(err).max():.3f}")


def main(argv):
    print("depth pictures against the planes they depict")
    geometry()
    run = Frames(argv[0])
    samples = collect(run)
    frames = len({(s[1], s[2], s[10], s[11]) for s in samples})
    print(f"{len(samples)} overlap pixels in {frames} pair frames")
    by = {}
    for s in samples:
        by.setdefault(s[0], []).append(s)
    for d in sorted(by):
        rows = by[d]
        ok_g, n = accuracy(rows, 0.25, "grey")
        ok_i, _ = accuracy(rows, 0.25, "index")
        near = sum(r[7] for r in rows)
        print(f"  x+y of A minus B = {d:+d}: {n:6d} px  A wins {near / n:6.1%}  grey rule {ok_g / n:6.1%}  index rule {ok_i / n:6.1%}")
    for reading in ("grey", "index"):
        ok, n = accuracy(samples, 0.25, reading)
        print(f"{reading:5s} reading, 0.25 depth per tile step: {ok} of {n} ({ok / n:.1%})")
        best = max((accuracy(samples, k, reading)[0], k) for k in np.arange(-0.6, 0.601, 0.005))
        print(f"      best step {best[1]:+.3f}: {best[0] / n:.1%}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
