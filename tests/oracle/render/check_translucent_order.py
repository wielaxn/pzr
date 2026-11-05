#!/usr/bin/env python3
"""Draw order of furniture against its neighbours (spec/render/objects.md, rules D1 to D4), on a golden frame with a sidecar listing.

    python3 tests/oracle/render/check_translucent_order.py RUN SHOT X0 Y0 X1 Y1 [--layout NAME]

Rebuilds, for the objects of every listed square whose sprite touches the pixel box, the candidate sprites of each pixel
(pack pixels, depth picture cell) and predicts the winner under two models:
  depth   every sprite writes depth, nearer wins (key 64 (x + y + 2 z) + 255 - grey, a tie goes to the later drawn)
  layers  sprites of tiles with the property Translucent (tileGeometry.txt), windows, doors and curtains are painted afterwards in the
          order of their squares (y, then x, then list position), tested against the depth of the other sprites but writing none
The winner in the stock frame is the candidate whose colour (put through the colour curve F1) is nearest the stock pixel; only
pixels where at least two candidates are opaque and the two models disagree and the nearest candidate is clearly nearest are counted.
Prints the agreement of each model. Reads the user's install through .local/config.toml.
"""
import argparse
import re
import sys

import numpy as np
from PIL import Image

from common import Run, Sprites, ROOT

sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pztilecompanion as comp  # noqa: E402

MEDIA = ROOT / ".local" / "oracle-install" / "media"
LUMA = np.array([0.2126, 0.7152, 0.0722])
MARGIN = 25          # the nearest candidate colour must be this much nearer (sum of channels, 0..765) than the second
TRANSLUCENT_PREFIXES = ("fixtures_windows_01", "fixtures_doors", "fixtures_windows_curtains")


def curve(c):
    c = np.asarray(c, float) / 255.0
    y = c @ LUMA
    d = c * 0.9 + y[..., None] * 0.1 if c.ndim > 1 else c * 0.9 + y * 0.1
    return np.clip(1.2 * (d - 0.4) + 0.4, 0, 1) * 255.0


class Depth:
    def __init__(self):
        self.assign = {}
        for line in (MEDIA / "tileDepthTextureAssignments.txt").read_text().splitlines():
            m = re.match(r"\s*(\S+)\s*=\s*(\S+?),?\s*$", line)
            if m:
                self.assign[m.group(1)] = m.group(2)
        self.pics = {}
        geom = comp.read_geometry(str(MEDIA / "tileGeometry.txt"))
        self.translucent = {k for k, v in geom.items() if v["props"] and v["props"].get("Translucent") == "true"}
        self.tile_width = {}

    def picture(self, tileset):
        if tileset not in self.pics:
            path = MEDIA / "depthmaps" / f"DEPTH_{tileset}.png"
            if not path.exists():
                self.pics[tileset] = None
            else:
                im = Image.open(path)
                if im.mode == "P":
                    pal = np.array(im.getpalette()[:768]).reshape(-1, 3)[:, 0]
                    idx = np.asarray(im)
                    grey, alpha = pal[idx].astype(float), idx > 0
                else:
                    la = np.asarray(im.convert("LA"))
                    grey, alpha = la[..., 0].astype(float), la[..., 1] > 0
                self.pics[tileset] = (grey, alpha)
        return self.pics[tileset]

    def cell(self, sprite):
        """(grey, drawn) 256 by 128 arrays of the sprite's depth cell, or None."""
        target = self.assign.get(sprite, sprite)
        m = re.match(r"(.*)_(\d+)$", target)
        if not m:
            return None
        pic = self.picture(m.group(1))
        if pic is None:
            return None
        n = int(m.group(2))
        cols = pic[0].shape[1] // 128
        c, r = n % cols, n // cols
        g, a = pic[0][r * 256:(r + 1) * 256, c * 128:(c + 1) * 128], pic[1][r * 256:(r + 1) * 256, c * 128:(c + 1) * 128]
        return (g, a) if g.shape == (256, 128) else None

    def is_translucent(self, sprite):
        if sprite.startswith(TRANSLUCENT_PREFIXES):
            return True
        m = re.match(r"(.*)_(\d+)$", sprite)
        return False


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("shot")
    ap.add_argument("box", nargs=4, type=int)
    ap.add_argument("--all", action="store_true", help="count every pixel with two or more candidates, not only those where the models disagree")
    ap.add_argument("--tilewidth", type=int, default=8, help="sprite sheet width in tiles for the Translucent lookup (stock: 8)")
    args = ap.parse_args()
    x0, y0, x1, y1 = args.box
    run, sprites, depth = Run(args.run), Sprites(), Depth()
    side = run.sidecars[args.shot]
    cam = side["projection"]["camera"]
    img = run.image(args.shot)
    squares = side["visibility"]["squares"]
    order = sorted(range(len(squares)), key=lambda i: (squares[i][2], squares[i][1], squares[i][0]))   # level, y, x
    cands = []   # per candidate: dict
    for si in order:
        x, y, z, flags, _, _, _, objs = squares[si]
        if z != 0 or flags & 32:   # level 0 only; squares with a room are hidden under the roof in these shots
            continue
        cx, cy = 64 * (x - y) - cam["offX"], 32 * (x + y) - cam["offY"] - 192 * z * 0
        for li, o in enumerate(objs.split("|")):
            name = o.split(":")[0]
            tex = sprites.get(name)
            if tex is None:
                continue
            rgba, ox, oy, _, _ = tex
            left, top = int(round(cx - 64 + ox)), int(round(cy - 192 + oy))
            h, w = rgba.shape[:2]
            if left >= x1 or top >= y1 or left + w <= x0 or top + h <= y0:
                continue
            cell = depth.cell(name)
            m = re.match(r"(.*)_(\d+)$", name)
            n = int(m.group(2))
            trans = depth.is_translucent(name) or (m.group(1), n % args.tilewidth, n // args.tilewidth) in depth.translucent
            cands.append(dict(name=name, rgba=rgba, left=left, top=top, key=64 * (x + y + 2 * z), cell=cell, ox=ox, oy=oy, trans=trans,
                              order=(z, y, x, li), seq=len(cands)))
    print(f"{len(cands)} sprites touch the box; translucent ones: {sorted(set(c['name'] for c in cands if c['trans']))}")
    stats = {"pixels": 0, "depth": 0, "layers": 0, "both": 0}
    bad_depth = []
    for py in range(y0, y1):
        for px in range(x0, x1):
            here = []
            for c in cands:
                rx, ry = px - c["left"], py - c["top"]
                h, w = c["rgba"].shape[:2]
                if not (0 <= rx < w and 0 <= ry < h) or c["rgba"][ry, rx, 3] < 200:
                    continue
                if c["cell"] is None:
                    continue
                g, a = c["cell"]
                fx, fy = rx + c["ox"], ry + c["oy"]
                if not (0 <= fx < 128 and 0 <= fy < 256) or not a[fy, fx]:
                    continue
                here.append((c, c["key"] + 255 - g[fy, fx], c["rgba"][ry, rx, :3]))
            if len(here) < 2:
                continue
            win_depth = max(here, key=lambda t: (t[1], t[0]["seq"]))
            opaque = [t for t in here if not t[0]["trans"]]
            buf = max((t[1] for t in opaque), default=-1e9)
            win_layers = None
            for t in sorted((t for t in here if t[0]["trans"]), key=lambda t: t[0]["order"]):
                if t[1] >= buf:
                    win_layers = t
            if win_layers is None:
                win_layers = max(opaque, key=lambda t: (t[1], t[0]["seq"]))
            if win_depth[0] is win_layers[0] and not args.all:
                continue
            cols = [curve(t[2]) for t in here]
            stock = img[py, px]
            dist = [float(np.abs(c - stock).sum()) for c in cols]
            srt = sorted(dist)
            if srt[1] - srt[0] < MARGIN:
                continue
            best = here[int(np.argmin(dist))][0]
            stats["pixels"] += 1
            stats["depth"] += best is win_depth[0]
            stats["layers"] += best is win_layers[0]
            if best is not win_depth[0]:
                bad_depth.append((px, py, best["name"], win_depth[0]["name"]))
    n = max(stats["pixels"], 1)
    print(f"disputed pixels {stats['pixels']}: model depth right in {stats['depth']} ({100 * stats['depth'] / n:.1f} percent), "
          f"model layers right in {stats['layers']} ({100 * stats['layers'] / n:.1f} percent)")
    for row in bad_depth[:10]:
        print("  stock shows", row[2], "depth model says", row[3], "at", row[0], row[1])


if __name__ == "__main__":
    main()
