#!/usr/bin/env python3
"""Reads the pictures of the weather drawing run (scenes r_wx_pre, r_wx_mask, r_wx_snow, r_wx_pud of tools/oracle/screen_scenes/make_weather_scenes.py) and prints the
numbers of spec/render/weather-draw.md: changed pixels and slant of rain and snow, where precipitation is drawn indoors, the snow squares against the layered-noise
model, the wet-ground and puddle changes.
  python3 tests/oracle/weather/analyze_wx.py RUN_ID [pre|mask|snow|pud] [--out DIR]"""
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_snow_ground as S  # noqa: E402

ROOT = Path(__file__).resolve().parents[3] / ".local" / "golden" / "screens"


def load(run, scene, phase):
    p = ROOT / run / f"{scene}__{phase}.png"
    return np.asarray(Image.open(p).convert("RGB")).astype(float)


def lum(a):
    return a @ np.array([0.299, 0.587, 0.114])


def slant_degrees(mask, weights=None):
    """Dominant slant of thin lines in a 0/1 picture: the angle from the vertical in degrees, positive when the lines run down and to the right."""
    m = mask.astype(float) if weights is None else weights
    gx = (np.roll(m, -1, axis=1) - np.roll(m, 1, axis=1)) / 2.0
    gy = (np.roll(m, -1, axis=0) - np.roll(m, 1, axis=0)) / 2.0
    jxx, jyy, jxy = (gx * gx).sum(), (gy * gy).sum(), (gx * gy).sum()
    theta = 0.5 * math.atan2(2 * jxy, jxx - jyy)            # dominant gradient direction
    return -math.degrees(theta)


def streak_angles(mask, min_pixels=6):
    """Angles (degrees from the vertical, positive down and to the right) of the major axis of every 8-connected component of at least `min_pixels` pixels:
    the long thin shapes of streaks; the median of them is the picture's slant."""
    h, w = mask.shape
    seen = np.zeros_like(mask, dtype=bool)
    angles = []
    ys, xs = np.nonzero(mask)
    for y0, x0 in zip(ys, xs):
        if seen[y0, x0]:
            continue
        stack = [(y0, x0)]
        seen[y0, x0] = True
        pts = []
        while stack:
            y, x = stack.pop()
            pts.append((x, y))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < h and 0 <= xx < w and mask[yy, xx] and not seen[yy, xx]:
                        seen[yy, xx] = True
                        stack.append((yy, xx))
        if len(pts) < min_pixels or len(pts) > 40:
            continue
        a = np.array(pts, dtype=float)
        a -= a.mean(axis=0)
        cov = a.T @ a / len(a)
        vals, vecs = np.linalg.eigh(cov)
        vx, vy = vecs[:, 1]
        if vy < 0:
            vx, vy = -vx, -vy
        if vals[1] < 1.5 * max(vals[0], 1e-9):         # not elongated: no angle
            continue
        angles.append(math.degrees(math.atan2(vx, vy)))
    return angles


def components(mask):
    """Number of 8-connected components of a boolean picture and their pixel counts (no scipy: a simple flood fill over the changed pixels)."""
    h, w = mask.shape
    seen = np.zeros_like(mask, dtype=bool)
    sizes = []
    ys, xs = np.nonzero(mask)
    for y0, x0 in zip(ys, xs):
        if seen[y0, x0]:
            continue
        stack = [(y0, x0)]
        seen[y0, x0] = True
        n = 0
        while stack:
            y, x = stack.pop()
            n += 1
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < h and 0 <= xx < w and mask[yy, xx] and not seen[yy, xx]:
                        seen[yy, xx] = True
                        stack.append((yy, xx))
        sizes.append(n)
    return sizes


def precip(run, out):
    base = lum(load(run, "r_wx_pre", "base"))
    names = [p.name.split("__")[1][:-4] for p in sorted((ROOT / run).glob("r_wx_pre__*.png"))]
    print(f"{'phase':14s} {'changed>10':>10s} {'lighter':>8s} {'darker':>8s} {'mean':>7s} {'components':>10s} {'median px':>9s} {'slant':>7s}")
    for n in names:
        im = lum(load(run, "r_wx_pre", n))
        d = im - base
        changed = np.abs(d) > 10
        lighter = d > 10
        sizes = components(lighter) if lighter.sum() < 60000 else []
        print(f"{n:14s} {int(changed.sum()):10d} {int(lighter.sum()):8d} {int((d < -10).sum()):8d} {d.mean():7.2f} {len(sizes):10d} {float(np.median(sizes)) if sizes else 0:9.1f} {slant_degrees(lighter):7.1f}")
        if out and (n.startswith("rain") or n.startswith("snow")):
            Image.fromarray(np.clip(128 + d * 2, 0, 255).astype(np.uint8)).save(out / f"pre_{n}_diff.png")


def mask(run, out):
    names = [p.name.split("__")[1][:-4] for p in sorted((ROOT / run).glob("r_wx_mask__*.png"))]
    for ref in ("in_base", "out_base"):
        base = lum(load(run, "r_wx_mask", ref))
        for n in names:
            if not n.startswith(ref[:3]) or n == ref:
                continue
            im = lum(load(run, "r_wx_mask", n))
            d = im - base
            print(f"{n:18s} against {ref}: lighter {int((d > 10).sum()):6d} darker {int((d < -10).sum()):6d} mean {d.mean():6.2f}")
            if out:
                Image.fromarray(np.clip(128 + d * 2, 0, 255).astype(np.uint8)).save(out / f"mask_{n}_diff.png")


def snow(run, out):
    for ph in ("snow000", "snow015", "snow030", "snow050", "snow070", "snow085", "snow100", "snow_off"):
        side = json.loads((ROOT / run / f"r_wx_snow__{ph}.json").read_text())
        proj = side["projection"]
        print(ph, {k: (str(v)[:80]) for k, v in proj.items() if k != "camera"})
        break


def pud(run, out):
    dry = lum(load(run, "r_wx_pud", "dry"))
    names = [p.name.split("__")[1][:-4] for p in sorted((ROOT / run).glob("r_wx_pud__*.png"))]
    for n in names:
        im = lum(load(run, "r_wx_pud", n))
        d = im - dry
        print(f"{n:16s} mean {d.mean():7.2f} darker {int((d < -6).sum()):7d} lighter {int((d > 6).sum()):7d} mean abs {np.abs(d).mean():6.2f}")
        if out:
            Image.fromarray(np.clip(128 + d * 3, 0, 255).astype(np.uint8)).save(out / f"pud_{n}_diff.png")


if __name__ == "__main__":
    run = sys.argv[1]
    which = sys.argv[2] if len(sys.argv) > 2 and not sys.argv[2].startswith("--") else "pre"
    out = None
    if "--out" in sys.argv:
        out = Path(sys.argv[sys.argv.index("--out") + 1])
        out.mkdir(parents=True, exist_ok=True)
    {"pre": precip, "mask": mask, "snow": snow, "pud": pud}[which](run, out)
