#!/usr/bin/env python3
"""Where the character's depth lies against a depth-pictured wall piece (spec/render/models-scene.md, rules MS-D*; question R-chardepth).

    python3 tests/oracle/anim/check_chardepth.py RUN_ID [--scene r_order] [--dump OUT.json]

Reads the golden frames of scene r_order (the player visible or hidden at the places A to D of its tile, with one wall piece
on the player's square or a neighbour) as check_order.py does, finds the pixels where the character's changed pixels and the wall
piece's changed pixels overlap and whose two colours differ clearly, tells from the combined frame which of the two the
stock shows, and attaches to every such pixel: u = pixel rows above the feet row, dx = pixel columns from the feet column, and
rel = the wall pixel's depth key (tile x + y + 2 z + 4 (1 - grey / 255), draw-order.md O2) minus the feet's x + y. Then it
prints, per row band, how the winner depends on rel: a character depth that is one plane would give a clean threshold per band.
Python 3.11+, numpy, Pillow; reads golden output under .local/ (not committed).
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "oracle" / "render"))
from common import Run, changed_mask  # noqa: E402
from check_order import shifted  # noqa: E402
from check_depth_pairs import preset_cells  # noqa: E402

FEET = (640, 416)                  # the feet pixel at zoom 1, 1280 by 720 (projection C1, C3)
PLACES = {"A": (0.5, 0.5), "B": (0.5, 0.95), "C": (0.95, 0.5), "D": (0.5, 0.05)}
CONFIGS = {"c1_N_here": (0, 0, "N"), "c2_N_south1": (0, 1, "N"), "c3_W_here": (0, 0, "W"), "c4_W_east1": (1, 0, "W"),
           "c5_N_south2": (0, 2, "N"), "c6_N_north1": (0, -1, "N")}


def parse_config(cfg):
    """Config names of scene r_order (CONFIGS) or of scene r_char_depth: <N|W>_<tx>_<ty> with m for a minus sign."""
    if cfg in CONFIGS:
        return CONFIGS[cfg]
    parts = cfg.split("_")
    if len(parts) == 3 and parts[0] in ("N", "W"):
        return int(parts[1].replace("m", "-")), int(parts[2].replace("m", "-")), parts[0]
    return None
MIN_DIFF = 40
MARGIN = 20


def pixels(run, scene, cells):
    out = []
    pre = scene + "__"
    names = set(run.names(pre))
    for short in sorted(n[len(pre):] for n in names):
        if short.startswith("wallonly") or "empty" in short:
            continue
        place, cfg = short.split("_", 1)
        if parse_config(cfg) is None or place not in PLACES:
            continue
        wall_n, base_n, vis_n = pre + "wallonly_" + cfg, pre + f"{place}_empty_hidden", pre + f"{place}_empty_visible"
        if not (wall_n in names and base_n in names and vis_n in names):
            continue
        cam_a, cam_p = run.camera(wall_n), run.camera(pre + short)
        dx_cam, dy_cam = int(cam_a["offX"] - cam_p["offX"]), int(cam_a["offY"] - cam_p["offY"])
        base, vis, both = run.image(base_n), run.image(vis_n), run.image(pre + short)
        wall = shifted(run.image(wall_n), dx_cam, dy_cam)
        pm, wm = changed_mask(base, vis), changed_mask(base, wall)
        sel = pm & wm & (np.abs(vis - wall).max(axis=2) > 14) & (np.abs(vis - wall).sum(axis=2) > MIN_DIFF)
        dp, dw = np.abs(both - vis).sum(axis=2), np.abs(both - wall).sum(axis=2)
        ox, oy = PLACES[place]
        tx, ty, kind = parse_config(cfg)
        corner = (FEET[0] + 64 * ((tx - ox) - (ty - oy)), FEET[1] + 32 * ((tx - ox) + (ty - oy)))
        idx, grey = cells[kind]
        for y, x in zip(*np.nonzero(sel)):
            char_wins, wall_wins = dp[y, x] + MARGIN < dw[y, x], dw[y, x] + MARGIN < dp[y, x]
            if not (char_wins or wall_wins):
                continue
            fy, fx = int(y - (corner[1] - 192)), int(x - (corner[0] - 64))
            if not (0 <= fy < 256 and 0 <= fx < 128) or idx[fy, fx] == 0:
                continue
            key = tx + ty + 4 * (1 - grey[fy, fx] / 255)
            out.append((place, cfg, FEET[1] - y, x - FEET[0], key - (ox + oy), bool(char_wins)))
    return out


def fit(px):
    """Best rule 'the body wins when rel < a + b * (2 u / 192)' over a grid; prints it for all pixels and per place."""
    u = np.array([p[2] for p in px], float)
    rel = np.array([p[4] for p in px], float)
    win = np.array([p[5] for p in px])
    places = np.array([p[0] for p in px])
    best = None
    for b in np.linspace(-1.0, 3.0, 41):
        for a in np.linspace(-6.0, 6.0, 121):
            acc = ((rel < a + b * 2 * u / 192) == win).mean()
            if best is None or acc > best[0]:
                best = (acc, a, b)
    print(f"best single rule over all {len(px)} pixels: body wins when rel < {best[1]:+.2f} + {best[2]:.2f} * 2u/192, agreement {best[0]:.4f}"
          f" (always-wall: {1 - win.mean():.4f})")
    for place in sorted(set(places)):
        m = places == place
        bestp = None
        for a in np.linspace(-6.0, 6.0, 241):
            acc = ((rel[m] < a + best[2] * 2 * u[m] / 192) == win[m]).mean()
            if bestp is None or acc > bestp[0]:
                bestp = (acc, a)
        print(f"  place {place}: n {int(m.sum())}, body wins {win[m].mean():.2f}; with the slope fixed, best offset {bestp[1]:+.2f} agreement {bestp[0]:.4f}")


def report(px):
    print(f"{len(px)} decided overlap pixels; character shows in {sum(p[5] for p in px)}")
    by = {}
    for p in px:
        by.setdefault((p[0], p[1]), []).append(p)
    for (place, cfg), ps in sorted(by.items()):
        rel = np.array([p[4] for p in ps])
        win = np.array([p[5] for p in ps])
        print(f"{place} {cfg:12s} n={len(ps):5d} char wins {win.mean():.2f}  rel of char-win pixels {rel[win].min() if win.any() else float('nan'):+.2f}..{rel[win].max() if win.any() else float('nan'):+.2f}"
              f"  rel of wall-win pixels {rel[~win].min() if (~win).any() else float('nan'):+.2f}..{rel[~win].max() if (~win).any() else float('nan'):+.2f}")
    print("per row band (rows above the feet), all configs: best single threshold on rel (char wins when rel < t)")
    u = np.array([p[2] for p in px])
    rel = np.array([p[4] for p in px])
    win = np.array([p[5] for p in px])
    for lo in range(-16, 128, 16):
        m = (u >= lo) & (u < lo + 16)
        if m.sum() < 30:
            continue
        ts = np.linspace(rel[m].min() - 0.01, rel[m].max() + 0.01, 400)
        acc = [((rel[m] < t) == win[m]).mean() for t in ts]
        k = int(np.argmax(acc))
        print(f"  u {lo:4d}..{lo + 15:4d} n={m.sum():5d} char wins {win[m].mean():.2f}  best t {ts[k]:+.2f} accuracy {acc[k]:.3f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--scene", default="r_order")
    ap.add_argument("--dump")
    args = ap.parse_args()
    px = pixels(Run(args.run), args.scene, preset_cells())
    report(px)
    fit(px)
    if args.dump:
        Path(args.dump).write_text(json.dumps([[p[0], p[1], int(p[2]), int(p[3]), float(p[4]), bool(p[5])] for p in px]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
