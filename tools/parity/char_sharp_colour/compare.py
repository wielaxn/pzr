#!/usr/bin/env python3
"""The gate of the sharpness and colour of the played character: per scene and zoom, ours against the stock's picture, with the ceilings in `limits.json`.

    python3 tools/parity/char_sharp_colour/compare.py --stock DIR --ours DIR [--ours-equal-tint DIR] [--report-only] [--json FILE]

The ceilings are measured results with a margin, not parity (tier `free`): the rows say where each number stood when they were set. A row fails when a measure is worse than its ceiling.
Colour rows need ours held at the stock's desaturation (`capture_ours.py --desaturation`), and are compared in CIELAB (delta E 76) per region.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure  # noqa: E402
import place  # noqa: E402

LIMITS = Path(__file__).with_name("limits.json")
BLOCK = {"z100": 1, "z075": 1, "z050": 2, "z025": 4}
WHITE = np.array([0.95047, 1.0, 1.08883])


def lab(srgb):
    linear = measure.to_linear(np.array(srgb, dtype=float))
    xyz = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]]) @ linear / WHITE
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.array([116 * f[1] - 16, 500 * (f[0] - f[1]), 200 * (f[1] - f[2])])


def delta_e(a, b):
    return float(np.linalg.norm(lab(a) - lab(b)))


def edge_share(visible_path, hidden_path):
    """The share of the silhouette band's pixels that are partly covered (coverage 0.2 to 0.8), and the share fully covered (above 0.95)."""
    visible, hidden = measure.load(visible_path), measure.load(hidden_path)
    mask = measure.body_mask(visible, hidden)
    interior = measure.erode(mask, 3).astype(float)[..., None]
    local = measure.box_blur(visible * interior, 9) / np.maximum(measure.box_blur(interior[..., 0], 9)[..., None], 1e-6)
    band = measure.dilate(mask, 2) & ~measure.erode(mask, 2)
    direction = local - hidden
    norm = (direction ** 2).sum(2)
    use = band & (norm > 40.0 ** 2)
    alpha = (((visible - hidden) * direction).sum(2) / np.maximum(norm, 1e-6))[use]
    return float(((alpha > 0.2) & (alpha < 0.8)).mean()), float((alpha > 0.95).mean())


def rows(stock, ours, scene, zoom, equal_tint):
    files = {side: place.masks.__globals__["Path"](directory) / f"{scene}__{zoom}_" for side, directory in (("stock", stock), ("ours", ours))}
    paths = {side: (Path(str(base) + "visible.png"), Path(str(base) + "hidden.png")) for side, base in files.items()}
    if not all(p.exists() for pair in paths.values() for p in pair):
        return None
    s, o = (measure.measure(*paths[side], block=BLOCK[zoom]) for side in ("stock", "ours"))
    (s_mid, s_full), (o_mid, o_full) = (edge_share(*paths[side]) for side in ("stock", "ours"))
    stock_mask, ours_mask = (place.masks(directory, scene, zoom) for directory in (stock, ours))
    ys = np.nonzero(stock_mask.any(1))[0]
    cut = int(ys.min() + 0.8 * (ys.max() - ys.min()))
    stock_mask[cut:] = False
    ours_mask[cut:] = False
    _, dx, dy = place.best_shift(stock_mask, ours_mask, 6)
    out = {
        "block_ratio": (o["block_ratio"], s["block_ratio"]),
        "gradient_ratio": (o["gradient"] / max(s["gradient"], 1e-6), 1.0),
        "edge_mid_share": (o_mid, s_mid),
        "edge_full_share": (o_full, s_full),
        "best_shift": (abs(dx) + abs(dy), 0),
    }
    if equal_tint:
        for region in ("skin", "hair", "underwear"):
            a, b = s["colours"].get(region), o["colours"].get(region)
            if a and b:
                out[f"delta_e_{region}"] = (delta_e(a["srgb"], b["srgb"]), 0.0)
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--stock", required=True)
    parser.add_argument("--ours", required=True)
    parser.add_argument("--scene", action="append")
    parser.add_argument("--equal-tint", action="store_true", help="ours was held at the stock's desaturation: compare colours too")
    parser.add_argument("--report-only", action="store_true")
    parser.add_argument("--json")
    args = parser.parse_args()
    limits = json.loads(LIMITS.read_text()) if LIMITS.exists() else {}
    failed = 0
    report = {}
    for scene in args.scene or ["r_charlook_bare_off"]:
        for zoom in ("z100", "z075", "z050", "z025"):
            row = rows(args.stock, args.ours, scene, zoom, args.equal_tint)
            if row is None:
                continue
            report[f"{scene}__{zoom}"] = row
            for name, (ours_value, stock_value) in row.items():
                ceiling = limits.get(f"{scene}__{zoom}", {}).get(name)
                bad = ceiling is not None and ours_value > ceiling
                failed += bad
                print(f"{scene} {zoom} {name:18s} ours {ours_value:8.3f} stock {stock_value:8.3f} ceiling {ceiling if ceiling is not None else '-':>8} {'FAIL' if bad else ''}")
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=1))
    return 0 if args.report_only or failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
