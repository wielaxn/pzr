#!/usr/bin/env python3
"""Measure the outline round a highlighted container in the pictures of one stock run of tests/oracle/ui/probes/HL_pane.lua.

    python3 tools/parity/object_highlight_outline/measure.py .local/ui/hl_pane-RUN [--json OUT.json] [--montage DIR]

Pictures `hp_<round>_<case>_<a|b>.png` (round `A_z100`, `B_z100`, `A_fog`, `A_z050`, `A_z025`, `A_z200`; case `none`, `sel`, `sel_no`, `hover`):
  noise   : |sel_a - sel_b|                     the same state twice (the character's idle motion, the light)
  outline : sel_a against sel_no_a              the tint is in both, so the difference is the outline of the selected container
  hover   : hover_a against none_a              the outline of the hovered button alone (no tint)
The outline's alpha at a pixel is the projection of (picture - base) on (outline colour - base), cut to 0 to 1; its colour is the colour of the
pixels with alpha near 1; its width is read where the outline runs straight up and down (a run along a row, the sum of the alpha over it).
The loot window's rectangle and the strip above it are left out. Python 3.11+, Pillow and numpy.
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image

OUTLINE_SELECTED = (249, 142, 28)      # packed -14905607 of the stock's object colour 0.98, 0.56, 0.11, cut to bytes
OUTLINE_HOVER = (127, 255, 255)        # packed -129 of the floor-item colour 0.5, 1, 1
CHANGED = 24                           # a pixel counts as changed above this largest channel difference (of 255)
WORLD_TOP = 245                        # the loot window ends at y 240; the clock and speed buttons are at the right edge
WORLD_RIGHT = 1100
WORLD_LEFT = 70
HIGH_ALPHA = 0.9
RUN_ALPHA = 0.04
STRAIGHT_ROWS = 4                      # a run is on a vertical side when the run's centre does not move over this many rows each way
STRAIGHT_DRIFT = 0.35


def load(shots, name):
    return np.asarray(Image.open(shots / f"hp_{name}.png").convert("RGB"), dtype=np.float32)


WORLD_BOTTOM = 640                     # the hotbar lies below
WORLD_BOX = None                       # (left, top, right, bottom) of the part of a larger window to measure, set by --world-box


def world_mask(shape):
    mask = np.zeros(shape[:2], dtype=bool)
    if WORLD_BOX:
        left, top, right, bottom = WORLD_BOX
        mask[top:bottom, left:right] = True
        return mask
    mask[WORLD_TOP:, WORLD_LEFT:WORLD_RIGHT] = True
    mask[WORLD_BOTTOM:, :] = False  # the hotbar
    return mask


def alpha_map(picture, base, colour):
    c = np.asarray(colour, dtype=np.float32)
    delta = c[None, None, :] - base
    denom = np.maximum((delta * delta).sum(axis=2), 1.0)
    return np.clip(((picture - base) * delta).sum(axis=2) / denom, 0.0, 1.0)


def straight_runs(alpha):
    """Widths of the outline along rows where it runs up and down: [(row, x_centre, width)]."""
    rows = {}
    for y in range(alpha.shape[0]):
        xs = np.nonzero(alpha[y] > RUN_ALPHA)[0]
        if xs.size == 0:
            continue
        groups = np.split(xs, np.nonzero(np.diff(xs) > 1)[0] + 1)
        rows[y] = [(float((alpha[y, g] * g).sum() / alpha[y, g].sum()), float(alpha[y, g].sum()), int(g.size)) for g in groups]
    out = []
    for y, runs in rows.items():
        for cx, width, span in runs:
            neighbours = [min(rows.get(y + dy, []), key=lambda r: abs(r[0] - cx), default=None) for dy in range(-STRAIGHT_ROWS, STRAIGHT_ROWS + 1) if dy]
            if all(n is not None and abs(n[0] - cx) <= STRAIGHT_DRIFT for n in neighbours):
                out.append((y, cx, width, span))
    return out


def measure_case(shots, rnd, case, base_case, colour):
    try:
        pic = load(shots, f"{rnd}_{case}_a")
        base = load(shots, f"{rnd}_{base_case}_a")
        noise_b = load(shots, f"{rnd}_{case}_b")
    except FileNotFoundError:
        return None
    mask = world_mask(pic.shape)
    changed = (np.abs(pic - base).max(axis=2) > CHANGED) & mask
    noise = int(((np.abs(pic - noise_b).max(axis=2) > CHANGED) & mask).sum())
    alpha = alpha_map(pic, base, colour) * changed
    if not changed.any():
        return {"changed_pixels": 0, "noise_pixels": noise}
    ys, xs = np.nonzero(changed)
    high = alpha > HIGH_ALPHA
    core = pic[high].mean(axis=0).round(1).tolist() if high.any() else None
    runs = straight_runs(alpha)
    widths = np.array([r[2] for r in runs]) if runs else np.array([])
    spans = np.array([r[3] for r in runs]) if runs else np.array([])
    peak = float(alpha.max())
    ratio = (pic[changed].mean(axis=0) / np.maximum(base[changed].mean(axis=0), 1.0)).round(3).tolist()
    return {
        "changed_pixels": int(changed.sum()), "noise_pixels": noise, "mean_ratio_changed": ratio, "mean_colour_changed": pic[changed].mean(axis=0).round(1).tolist(), "bbox": [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())],
        "coverage_sum": round(float(alpha.sum()), 1), "peak_alpha": round(peak, 3), "core_colour": core, "pixels_alpha_over_0.9": int(high.sum()),
        "straight_rows": len(runs),
        "width_median": round(float(np.median(widths)), 2) if widths.size else None,
        "width_p10_p90": [round(float(np.percentile(widths, 10)), 2), round(float(np.percentile(widths, 90)), 2)] if widths.size else None,
        "span_median_pixels": float(np.median(spans)) if spans.size else None,
    }


def montage(shots, rnd, out_dir, scale=4):
    names = [f"{rnd}_{c}_a" for c in ("none", "sel", "sel_no", "hover")]
    try:
        pics = [Image.open(shots / f"hp_{n}.png").convert("RGB") for n in names]
    except FileNotFoundError:
        return
    base, sel = np.asarray(pics[0], dtype=np.float32), np.asarray(pics[1], dtype=np.float32)
    ys, xs = np.nonzero((np.abs(sel - base).max(axis=2) > CHANGED) & world_mask(base.shape))
    if xs.size == 0:
        return
    pad = 20
    box = (max(0, int(xs.min()) - pad), max(0, int(ys.min()) - pad), min(1280, int(xs.max()) + pad), min(720, int(ys.max()) + pad))
    w, h = (box[2] - box[0]) * scale, (box[3] - box[1]) * scale
    sheet = Image.new("RGB", (w * 2 + 8, h * 2 + 8), (40, 40, 40))
    for i, im in enumerate(pics):
        sheet.paste(im.crop(box).resize((w, h), Image.NEAREST), ((i % 2) * (w + 8), (i // 2) * (h + 8)))
    out_dir.mkdir(parents=True, exist_ok=True)
    sheet.save(out_dir / f"montage_{rnd}.png")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", type=Path)
    ap.add_argument("--json", type=Path)
    ap.add_argument("--montage", type=Path)
    ap.add_argument("--world-box", type=lambda t: tuple(int(v) for v in t.split(",")), help="L,T,R,B: the part of a window other than 1280 by 720 to measure (default: the constants for 1280 by 720)")
    args = ap.parse_args()
    global WORLD_BOX
    WORLD_BOX = args.world_box
    shots = args.run / "shots"
    rounds = sorted({p.name[3:].rsplit("_", 2)[0] for p in shots.glob("hp_*_sel_a.png")})
    report = {}
    for rnd in rounds:
        report[rnd] = {
            "selected_outline": measure_case(shots, rnd, "sel", "sel_no", OUTLINE_SELECTED),
            "hover_outline": measure_case(shots, rnd, "hover", "none", OUTLINE_HOVER),
            "selected_tint_only": measure_case(shots, rnd, "sel_no", "none", OUTLINE_SELECTED),
        }
        if args.montage:
            montage(shots, rnd, args.montage)
    for rnd, r in report.items():
        for k, v in r.items():
            if v:
                print(f"{rnd:8s} {k:20s} {json.dumps(v)}")
    if args.json:
        args.json.write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
