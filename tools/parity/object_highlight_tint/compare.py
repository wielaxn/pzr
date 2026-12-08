#!/usr/bin/env python3
"""Ours against the stock inside the tinted object (task OBJ-HIGHLIGHT-5): the BEFORE numbers and the gate's measure.

    python3 tools/parity/object_highlight_tint/compare.py STOCK_RUN OURS_RUN [--json OUT] [--montage DIR] 

Both runs hold `shots/tn<N>_<a|b>_nat_<none|sel>_<a|b|c>.png` (stock: tests/oracle/ui/probes/HL_tint_nat.lua; ours: tools/parity/client_window/tint_alpha_window.py; the character beside the container, behind it `a`, in front `b`, the container as the game fades it). For each target and state the
region is the stock's tinted object (sel against none by more than 12 of 255 in some channel, pixels that move between the stock's repeats left out). Per state:
  stock_noise_rms   rms difference between two repeats of the stock's sel picture over the region: what two stock runs of one state differ by
  none_offset       mean (ours - stock) of the unselected picture over the region: how far the scenes themselves agree (light, fade, sprite)
  sel_offset        the same for the selected picture; tint_offset = sel_offset - none_offset: the part that is the tint's
  sel_rms           rms of (ours - stock) of the selected picture; none_rms likewise
  darker            tint_offset per channel, in 255ths (negative: ours darker than the stock's)
The three numbers an implementer must bring inside the stock's noise are tint_offset (all channels), sel_rms and the share of pixels beyond 3 times the stock's noise rms.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

NOISE_LEVEL = 8
OBJECT_LEVEL = 12
PLAIN_AGREE = 14         # unselected pictures of ours and the stock agree within this (255ths) at a pixel: the pixel is used
REPS = ("a", "b", "c")
LOOT_BOX = (60, 500, 0, 245)   # x0, x1, y0, y1: the loot window of the stock's pictures (top left); ours has none open


def load(shots, n, state, kind):
    frames = []
    for rep in REPS:
        path = shots / f"tn{n}_{state}_{kind}_{rep}.png"
        if not path.exists():
            return None, None
        frames.append(np.asarray(Image.open(path).convert("RGB"), dtype=np.float64))
    stack = np.stack(frames)
    return stack, (stack.max(axis=0) - stack.min(axis=0)).max(axis=2)


def rms(values):
    return float(np.sqrt((values ** 2).mean())) if values.size else float("nan")


def compare_state(stock_shots, ours_shots, n, state):
    s_none, s_none_noise = load(stock_shots, n, state, "none")
    s_sel, s_sel_noise = load(stock_shots, n, state, "sel")
    o_none, o_none_noise = load(ours_shots, n, state, "none")
    o_sel, o_sel_noise = load(ours_shots, n, state, "sel")
    if any(x is None for x in (s_none, s_sel, o_none, o_sel)):
        return None
    stable = (s_none_noise <= NOISE_LEVEL) & (s_sel_noise <= NOISE_LEVEL) & (o_none_noise <= NOISE_LEVEL) & (o_sel_noise <= NOISE_LEVEL)
    region = (np.abs(s_sel.mean(axis=0) - s_none.mean(axis=0)).max(axis=2) > OBJECT_LEVEL) & stable
    region[:60] = False
    region[LOOT_BOX[2]:LOOT_BOX[3], LOOT_BOX[0]:LOOT_BOX[1]] = False
    # only where the two unselected pictures agree (the character is another person in ours, the fade and the sprite may differ): what is left is the tint
    region &= np.abs(o_none.mean(axis=0) - s_none.mean(axis=0)).max(axis=2) <= PLAIN_AGREE
    if region.sum() < 50:
        return {"pixels": int(region.sum())}
    sm_none, sm_sel = s_none.mean(axis=0)[region], s_sel.mean(axis=0)[region]
    om_none, om_sel = o_none.mean(axis=0)[region], o_sel.mean(axis=0)[region]
    stock_noise = rms(s_sel[0][region] - s_sel[1][region]) / np.sqrt(2)      # one picture's noise (the difference of two has twice the variance)
    none_offset = (om_none - sm_none).mean(axis=0)
    sel_offset = (om_sel - sm_sel).mean(axis=0)
    beyond = (np.abs(om_sel - sm_sel).max(axis=1) > 3 * max(stock_noise, 1.0)).mean()
    return {"pixels": int(region.sum()), "stock_noise_rms": round(stock_noise, 2),
            "none_offset": [round(float(v), 2) for v in none_offset], "sel_offset": [round(float(v), 2) for v in sel_offset],
            "tint_offset": [round(float(v), 2) for v in (sel_offset - none_offset)],
            "none_rms": round(rms(om_none - sm_none), 2), "sel_rms": round(rms(om_sel - sm_sel), 2),
            "share_beyond_3_noise": round(float(beyond), 3),
            "stock_sel_mean": [round(float(v), 1) for v in sm_sel.mean(axis=0)], "ours_sel_mean": [round(float(v), 1) for v in om_sel.mean(axis=0)]}


def slope(x, y):
    d = float((x * x).sum())
    return float((x * y).sum() / d) if d > 0 else float("nan")


def blend_reading(stock_shots, ours_shots, stand):
    """Where the difference comes from: the fade of the container (ours against the stock's held-alpha pictures at the same camera), the tint's blend with that fade, and the tint's colour.
    S, T, bg = the stock's container plain at alpha 1, tinted at alpha 1, and hidden (alpha 0): the same camera as ours (same stand square).
      f   per picture: the fade alpha in `none = f * S + (1 - f) * bg`
      g   per picture: `sel - none = g * (T - S)`; the stock's tint blends with the fade when g = f (the model `drawn = (1 - f) bg + f T`); g/f = 1 is the blend of the stock
      dT  ours: ((sel - none) / f) - (T - S) in each channel: ours' tinted colour minus the stock's at full alpha (negative: darker)"""
    s_bg, _ = load(stock_shots, stand, "f000", "none")
    s_plain, _ = load(stock_shots, stand, "f100", "none")
    s_tint, _ = load(stock_shots, stand, "f100", "sel")
    s_none, s_none_noise = load(stock_shots, stand, "nat", "none")
    s_sel, s_sel_noise = load(stock_shots, stand, "nat", "sel")
    o_none, o_none_noise = load(ours_shots, stand, "nat", "none")
    o_sel, o_sel_noise = load(ours_shots, stand, "nat", "sel")
    if any(x is None for x in (s_bg, s_plain, s_tint, s_none, s_sel, o_none, o_sel)):
        return None
    bg, plain, tint = s_bg.mean(axis=0), s_plain.mean(axis=0), s_tint.mean(axis=0)
    noise = (s_none_noise <= NOISE_LEVEL) & (s_sel_noise <= NOISE_LEVEL) & (o_none_noise <= NOISE_LEVEL) & (o_sel_noise <= NOISE_LEVEL)
    region = (np.abs(tint - plain).max(axis=2) > OBJECT_LEVEL) & (np.abs(plain - bg).max(axis=2) > 24) & noise
    region[:60] = False
    region[LOOT_BOX[2]:LOOT_BOX[3], LOOT_BOX[0]:LOOT_BOX[1]] = False
    region &= np.abs(o_none.mean(axis=0) - s_none.mean(axis=0)).max(axis=2) <= PLAIN_AGREE
    if region.sum() < 50:
        return {"pixels": int(region.sum())}
    d_obj = (plain - bg)[region]
    d_tint = (tint - plain)[region]
    out = {"pixels": int(region.sum())}
    for name, none, sel in (("stock", s_none.mean(axis=0), s_sel.mean(axis=0)), ("ours", o_none.mean(axis=0), o_sel.mean(axis=0))):
        f = slope(d_obj, (none - bg)[region])
        g = slope(d_tint, (sel - none)[region])
        out[name] = {"f": round(f, 3), "g": round(g, 3), "g_over_f": round(g / f, 3) if f > 0.05 else None}
        if name == "ours" and f > 0.05:
            out["dT_ours_minus_stock_at_full_alpha"] = [round(float(v), 2) for v in (((sel - none)[region] / f) - d_tint).mean(axis=0)]
            out["rms_of_that"] = round(float(np.sqrt(((((sel - none)[region] / f) - d_tint) ** 2).mean())), 2)
    return out


def montage(stock_shots, ours_shots, n, state, out):
    s_none, _ = load(stock_shots, n, state, "none")
    s_sel, _ = load(stock_shots, n, state, "sel")
    o_none, _ = load(ours_shots, n, state, "none")
    o_sel, _ = load(ours_shots, n, state, "sel")
    if any(x is None for x in (s_none, s_sel, o_none, o_sel)):
        return
    mask = np.abs(s_sel.mean(axis=0) - s_none.mean(axis=0)).max(axis=2) > OBJECT_LEVEL
    mask[:60] = False
    mask[LOOT_BOX[2]:LOOT_BOX[3], LOOT_BOX[0]:LOOT_BOX[1]] = False
    ys, xs = np.where(mask)
    if not len(ys):
        return
    y0, y1, x0, x1 = max(0, ys.min() - 12), ys.max() + 12, max(0, xs.min() - 12), xs.max() + 12
    crop = lambda a: a.mean(axis=0)[y0:y1, x0:x1]
    diff = np.clip(np.abs(crop(o_sel) - crop(s_sel)) * 6, 0, 255)
    top = np.concatenate([crop(s_sel), crop(o_sel), diff], axis=1)
    bottom = np.concatenate([crop(s_none), crop(o_none), np.clip(np.abs(crop(o_none) - crop(s_none)) * 6, 0, 255)], axis=1)
    picture = Image.fromarray(np.concatenate([top, bottom], axis=0).astype(np.uint8))
    picture = picture.resize((picture.width * 3, picture.height * 3), Image.NEAREST)
    Path(out).mkdir(parents=True, exist_ok=True)
    picture.save(Path(out) / f"target{n}_{state}_stock_ours_diff.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--json")
    parser.add_argument("--montage")
    args = parser.parse_args()
    stock_shots, ours_shots = Path(args.stock) / "shots", Path(args.ours) / "shots"
    stands = sorted({"_".join(p.name.split("_")[:2])[2:] for p in ours_shots.glob("tn*_nat_none_a.png")})
    out = {}
    for stand in stands:
        result = compare_state(stock_shots, ours_shots, stand, "nat")
        if result is not None:
            result["blend"] = blend_reading(stock_shots, ours_shots, stand)
            out[stand] = result
            if args.montage:
                montage(stock_shots, ours_shots, stand, "nat", args.montage)
    print(json.dumps(out, indent=1))
    if args.json:
        Path(args.json).write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
