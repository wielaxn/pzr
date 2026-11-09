#!/usr/bin/env python3
"""Tree fade zone (spec tree-fade.md TF5, TF6): does the faded part of a tree equal the stock's own see-through mask picture?

The stock draws a picture (`media/mask_transparency_player.png` of the install, 1024 by 1024 texels, alpha 0 or 255) at twice its size,
centred on the middle of the world picture; a tree that is flagged for fading is drawn at its faded alpha where the picture is set and
whole elsewhere. This script takes the pixels of a tree sprite in a golden run of the scenes `r_tf_*` (check_tree_fade.py solves the
alpha of each), calls a pixel faded when its alpha is under 0.5, predicts it from the mask and prints the share that agree.

    check_tree_mask.py RUN SCENE [--read nearest|bilinear] [--shift DX DY]

The prediction reads the mask picture bilinearly with an alpha test of 0.1 (`--read bilinear`, the default; `nearest` reads the texel the
pixel is in). Only pixels deep inside the sprite (two pixels from its edge, so the outline does not count) and clearly faded (alpha under
0.3) or whole (over 0.7) are counted. Python 3.11+, numpy, Pillow; the mask is read from the oracle install (`.local/config.toml`).
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import ROOT, Run, Sprites  # noqa: E402
import check_tree_fade as T  # noqa: E402

MASK_TEXELS = 1024
MASK_SCALE = 2            # the mask is drawn at twice its size
ALPHA_TEST = 0.1          # the stock keeps the pixels whose mask alpha passes this
EDGE_PIXELS = 2           # pixels kept away from the sprite's own edge
COVERED_BELOW, FADED_BELOW, WHOLE_ABOVE = 0.02, 0.3, 0.7   # alpha under 0.02: another object of the frame is over the tree, not counted
FEET_BELOW_CENTRE = 56


def load_mask(install=None):
    import tomllib
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    path = Path(install or cfg["install"]["oracle"]) / "media" / "mask_transparency_player.png"
    return np.asarray(Image.open(path))[..., 3] > 25


def predict(mask, x, y, kappa=1.0, window=(1280, 720), read="bilinear", shift=(0, 0)):
    """Whether the mask is set at window pixels (x, y): the pixel's middle from the middle of the window, times `kappa` (1: the mask is fixed in
    window pixels whatever the zoom), over the mask scale."""
    ux = (x + 0.5 - window[0] / 2) * kappa - shift[0]
    uy = (y + 0.5 - window[1] / 2) * kappa - shift[1]
    fu = ux / MASK_SCALE + MASK_TEXELS / 2 - 0.5
    fv = uy / MASK_SCALE + MASK_TEXELS / 2 - 0.5

    def texel(u, v):
        ok = (u >= 0) & (u < MASK_TEXELS) & (v >= 0) & (v < MASK_TEXELS)
        out = np.zeros(u.shape)
        out[ok] = mask[v[ok], u[ok]]
        return out

    if read == "nearest":
        return texel(np.floor(fu + 0.5).astype(int), np.floor(fv + 0.5).astype(int)) > 0
    u0, v0 = np.floor(fu).astype(int), np.floor(fv).astype(int)
    au, av = fu - u0, fv - v0
    value = (texel(u0, v0) * (1 - au) * (1 - av) + texel(u0 + 1, v0) * au * (1 - av)
             + texel(u0, v0 + 1) * (1 - au) * av + texel(u0 + 1, v0 + 1) * au * av)
    return value > ALPHA_TEST


def erode(m, n):
    for _ in range(n):
        p = np.pad(m, 1)
        m = m & p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:]
    return m


def inner_pixels(sprites, name, dx, dy, zoom, window=(1280, 720), shift=0.0):
    """Like check_tree_fade.sprite_pixels but only the sprite pixels two pixels inside its edge."""
    img, ox, oy, fw, fh = sprites.get(name)
    feet_x, feet_y = window[0] / 2, window[1] / 2 + FEET_BELOW_CENTRE / zoom
    left = feet_x + (dx - dy + shift) * 64 / zoom - fw / 2 / zoom
    top = feet_y + (dx + dy) * 32 / zoom + 32 / zoom - fh / zoom
    v, u = np.nonzero(erode(img[:, :, 3] >= T.OPAQUE, EDGE_PIXELS))
    x = np.round((u + ox) / zoom + left).astype(int)
    y = np.round((v + oy) / zoom + top).astype(int)
    keep = (x >= 0) & (x < window[0]) & (y >= 0) & (y < window[1])
    return x[keep], y[keep], img[v[keep], u[keep], :3].astype(int)


def whole_table(run, sprites, scene, kind, zoom, bg):
    """Picture colour of each sprite colour at this zoom, from the frame where the tree stands where it is whole (the scene's `whole` shot)."""
    name = f"{scene}__whole" if zoom == 1.0 else f"{scene}__z{int(zoom * 100):03d}_whole"
    x, y, rgb = T.sprite_pixels(sprites, T.TREE_SPRITES[kind], -6, -6, zoom)
    shown = run.image(name)[y, x]
    solid = np.abs(shown - bg[y, x]).sum(axis=1) >= T.MIN_CONTRAST
    table = [dict() for _ in range(3)]
    for c in range(3):
        for value, out in zip(rgb[solid, c], shown[solid, c]):
            table[c].setdefault(int(value), []).append(int(out))
    return [{k: float(np.median(v)) for k, v in t.items() if len(v) >= 3} for t in table]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("scene")
    ap.add_argument("--read", default="bilinear", choices=("nearest", "bilinear"))
    ap.add_argument("--shift", type=int, nargs=2, default=(0, 0))
    ap.add_argument("--min-pixels", type=int, default=300)
    ap.add_argument("--kappa", type=float, default=1.0,
                    help="mask texels per window pixel scale: 1 (default) is a mask fixed in window pixels, 'zoom' would make it follow the world")
    ap.add_argument("--table-from", metavar="RUN:SCENE",
                    help="take the sprite-colour table from the unfaded frames of this run and scene (zoom 1) when this scene has no clear whole frame "
                         "(the tree where it is whole stands off the picture)")
    ap.add_argument("--skip", nargs="*", default=[], help="phases to leave out (their background holds other objects over the tree)")
    a = ap.parse_args()
    run, sprites, mask = Run(a.run), Sprites(), load_mask()
    pooled_ok = pooled_n = 0
    tables = {}
    for phase in sorted(T.phases_of(run, a.scene)):
        info = T.parse(phase)
        if not info or info[1] < 0 or info[2] < 0 or phase in a.skip:
            continue
        kind, dx, dy, zoom = info
        bg_key = f"{a.scene}__bg" if zoom == 1.0 else f"{a.scene}__z{int(zoom * 100):03d}_bg"
        if not (run.dir / f"{bg_key}.png").exists():
            continue
        bg = run.image(bg_key)
        if (kind, zoom) not in tables:
            if a.table_from:
                ref_run, ref_scene = a.table_from.split(":")
                ref = Run(ref_run)
                tables[(kind, zoom)] = T.colour_table(ref, ref_scene, kind, ref.image(f"{ref_scene}__bg"))
            else:
                tables[(kind, zoom)] = whole_table(run, sprites, a.scene, kind, zoom, bg)
        table = tables[(kind, zoom)]
        x, y, rgb = inner_pixels(sprites, T.TREE_SPRITES[kind], dx, dy, zoom, shift=T.phase_shift(phase))
        colour = np.stack([[table[c].get(int(v), np.nan) for v in rgb[:, c]] for c in range(3)], axis=1)
        frame = run.image(f"{a.scene}__{phase}")
        d_tree, d_seen = colour - bg[y, x], frame[y, x] - bg[y, x]
        den = (d_tree * d_tree).sum(axis=1)
        good = np.isfinite(den) & (den >= T.MIN_CONTRAST ** 2 / 3)
        alpha = (d_seen * d_tree).sum(axis=1)[good] / den[good]
        x, y = x[good], y[good]
        clear = ((alpha >= COVERED_BELOW) & (alpha < FADED_BELOW)) | (alpha > WHOLE_ABOVE)
        if clear.sum() < a.min_pixels:
            continue
        faded = alpha[clear] < FADED_BELOW
        pred = predict(mask, x[clear], y[clear], a.kappa, read=a.read, shift=a.shift)
        agree = (faded == pred).mean()
        pooled_ok += (faded == pred).sum()
        pooled_n += clear.sum()
        print(f"{phase:22s} pixels {clear.sum():6d}  faded {faded.mean():5.2f}  mask {pred.mean():5.2f}  agree {agree:6.3f}")
    print(f"pooled: {pooled_n} pixels, agreement {pooled_ok / max(pooled_n, 1):.4f}")


if __name__ == "__main__":
    main()
