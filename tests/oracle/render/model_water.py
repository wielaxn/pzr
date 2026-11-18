#!/usr/bin/env python3
"""A numpy model of the stock's high-quality water surface for open still water (spec/render/water.md, rules WD5 to WD12), a spec-writer reference.

    python3 tests/oracle/render/model_water.py [--time T] [--sky ref|FLAT:r,g,b] [--offset X,Y] [--out PNG] [--stock PNG]

It evaluates the surface colour of a square of deep, still, external water (depth 1 on all corners, flow speed 0, no wind, no rain) for every pixel of a
1280 by 720 picture at zoom 1 and prints its mean colour and the mean luma in rings around the picture's centre. `--stock PNG` prints the same of a stock picture
(the open-water shots of `wat-1`). The numbers of the shader are the install's own data (`media/shaders/water_hq.frag`, class A); the model is a
transcription of what that file computes per pixel, not engine code. The noise is the shader's sine hash in double precision; a GPU's sine differs, so the
pattern is not the same pixel for pixel, only its statistics are. The sky picture is `media/textures/CMVehicleReflection/ref_am.png` (what the game
reflects when its sky box is off) or a flat colour. Python 3.11+, numpy and Pillow.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
INSTALL = ROOT / ".local" / "oracle-install" / "media"
WIDTH, HEIGHT = 1280, 720
LIGHT = np.array([0.0, 2.1, 14.0]) / np.linalg.norm([0.0, 2.1, 14.0])
WATER_BLUE = np.array([0.0, 95.0, 110.0]) / 255.0 * 0.75
NOISE_LEVELS = 4          # the high quality surface adds four octaves (the medium quality one)
BUMP = 0.075
SCALE = np.array([0.35, 0.4])
CYCLE_UNITS = 4.0


def hash2(x, y):
    h = x * 127.1 + y * 311.7
    s = np.sin(h) * 43758.5453123
    return s - np.floor(s)


def noise(px, py):
    ix, iy = np.floor(px), np.floor(py)
    fx, fy = px - ix, py - iy
    ux, uy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a = hash2(ix, iy)
    b = hash2(ix + 1, iy)
    c = hash2(ix, iy + 1)
    d = hash2(ix + 1, iy + 1)
    top = a + (b - a) * ux
    bottom = c + (d - c) * ux
    return -1 + 2 * (top + (bottom - top) * uy)


def river(ux, uy):
    s = 0.0
    for i in range(1, NOISE_LEVELS + 1):
        ux, uy = 0.4 * ux + 0.4 * uy, -0.24 * ux + 0.27 * uy
        s = s + noise(ux * i * 2 * 0.8, uy * i * 2 * 0.8)
    return s / (NOISE_LEVELS + 1)


def normalize(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def seagrad(px, py, t):
    ux, uy = px * 14, py * 14
    hc = river(ux, uy)
    hh = river(ux + 3 / t, uy)
    hv = river(ux, uy + 3 / t)
    zero = np.zeros_like(hc)
    h = normalize(np.stack([np.full_like(hc, BUMP), hh - hc, zero], -1))
    v = normalize(np.stack([zero, hv - hc, np.full_like(hc, BUMP)], -1))
    return -normalize(np.cross(h, v))


def surface(shape_xy, offset, time, sky):
    """RGB (0 to 1) of deep still water for the pixels `shape_xy` = (sx, sy) arrays of screen pixels (y down)."""
    sx, sy = shape_xy
    ux = sx * 0.0008 + (offset[0] - 90000) * 0.0008
    uy = sy * 0.0008 + (offset[1] - 640000) * 0.0008
    t = (0.0 - 15.0) / -0.4
    pxz_x, pxz_z = ux * t, 5.0 - 0.001 + uy * t
    cycle = (time % CYCLE_UNITS) / CYCLE_UNITS
    mixval = cycle * 2
    if mixval > 1:
        mixval = 2 - mixval
    o1 = cycle
    o2 = (o1 + 0.5) % 1.0
    del o1, o2  # still water: the flow speed is zero, the offsets do not move the pattern
    px, py = SCALE[0] * pxz_x, SCALE[1] * pxz_z
    g1 = seagrad(px, py, t)
    g2 = seagrad(px + 0.2, py + 0.2, t)
    g3 = seagrad(px + 0.1, py + 0.2, t)
    g4 = seagrad(px + 0.3, py + 0.2, t)
    gm = g2 + (g1 - g2) * mixval
    gm = gm + (g4 + (g3 - g4) * mixval)
    gm = gm + np.array([0.0, 1.0, 0.0])
    gm = normalize(gm * 0.7)
    wd = np.clip((np.maximum(0.0, gm @ LIGHT) + 0.5) / 1.5, 0, 1)
    colour = WATER_BLUE[None, :] * wd[..., None] * 0.3 + 0.01
    fx, fy = (sx + 0.5) / WIDTH, (sy + 0.5) / HEIGHT
    eye = normalize(np.stack([fx - 0.5, 0.18 * np.sqrt(1 + (fx - 0.5) ** 2 - (fy - 0.5) ** 2), fy - 0.5], -1))
    r = eye - 2 * np.sum(gm * eye, -1, keepdims=True) * gm
    m = 2 * np.sqrt(r[..., 0] ** 2 + r[..., 1] ** 2 + (r[..., 2] + 1) ** 2)
    u, v = r[..., 0] / m + 0.5, r[..., 1] / m + 0.5
    tex = sky(u, v)
    colour = colour + (tex - colour) * (0.25 * np.sum(gm * eye, -1))[..., None]
    return np.clip(colour * 1.7, 0, None) ** (1 / 2.2)


def sky_from(spec):
    if spec.startswith("FLAT:"):
        rgb = np.array([float(c) for c in spec[5:].split(",")]) / 255.0
        return lambda u, v: np.broadcast_to(rgb, u.shape + (3,))
    img = np.asarray(Image.open(INSTALL / "textures" / "CMVehicleReflection" / "ref_am.png").convert("RGB")).astype(float) / 255.0
    h, w = img.shape[:2]

    def sample(u, v):
        x = np.clip(u * w - 0.5, 0, w - 1.001)
        y = np.clip(v * h - 0.5, 0, h - 1.001)
        x0, y0 = np.floor(x).astype(int), np.floor(y).astype(int)
        fx, fy = (x - x0)[..., None], (y - y0)[..., None]
        top = img[y0, x0] * (1 - fx) + img[y0, x0 + 1] * fx
        bot = img[y0 + 1, x0] * (1 - fx) + img[y0 + 1, x0 + 1] * fx
        return top * (1 - fy) + bot * fy
    return sample


def rings(img):
    luma = img @ np.array([0.299, 0.587, 0.114])
    yy, xx = np.mgrid[0:HEIGHT, 0:WIDTH]
    r = np.hypot((xx - 640) / 640, (yy - 360) / 360)
    out = []
    for lo in np.arange(0, 1.4, 0.2):
        k = (r >= lo) & (r < lo + 0.2)
        out.append((round(float(lo), 1), round(float(luma[k].mean()), 1), img[k].mean(0).round(1).tolist()))
    return out


def report(name, img):
    print(f"{name}: mean rgb {img.reshape(-1, 3).mean(0).round(1).tolist()}, luma std {float((img @ np.array([0.299, 0.587, 0.114])).std()):.2f}")
    for lo, luma, rgb in rings(img):
        print(f"   ring {lo:.1f}  luma {luma:6.1f}  rgb {rgb}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--time", type=float, default=1.0)
    ap.add_argument("--sky", default="ref")
    ap.add_argument("--offset", default="-741184,430048")
    ap.add_argument("--out")
    ap.add_argument("--stock")
    args = ap.parse_args()
    offset = [float(c) for c in args.offset.split(",")]
    sx, sy = np.meshgrid(np.arange(WIDTH, dtype=float), np.arange(HEIGHT, dtype=float))
    img = surface((sx, sy), offset, args.time, sky_from(args.sky)) * 255
    report("model", img)
    if args.out:
        Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).save(args.out)
    if args.stock:
        report("stock", np.asarray(Image.open(args.stock).convert("RGB")).astype(float))


if __name__ == "__main__":
    main()
