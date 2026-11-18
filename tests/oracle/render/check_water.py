#!/usr/bin/env python3
"""Water pictures, stock against ours, by square class (spec/render/water.md, harness section).

    python3 tests/oracle/render/check_water.py STOCK_RUN OURS_DIR [SHOT...] [--json OUT] [--heat DIR]

STOCK_RUN is a golden run of the screens oracle (`.local/golden/screens/<run>`), OURS_DIR the output of `vanilla_offscreen` for the same scenes
(`<shot>.png`, `<shot>.json`). Each shot is `<scene>__<phase>`; without a shot name every shot of the scenes `r_wat_*` that both sides have is compared.
The squares of the window are read from the install's map files (reference reader `tools/oracle/pzmap.py`) and put in classes; the pixels of a square are
the inner 80 percent of its floor diamond (the diamond's own edge belongs to the neighbour as much as to it):

  deep      a water square with no land square within 4 squares (all the water the shader draws, no shore)
  shallow   a water square (no floor over it) with a land square within 4 squares
  shore     a land square whose floor is one of the blends_natural sprites and that has a water square among its eight neighbours
  deck      a square with water and a floor over it (a pier, a bridge)
  land      every other square

Per class and shot: the pixels, the mean colour of stock and ours, the mean absolute difference, the RMSE (percent of 255), and the stock's own
standard deviation of luma (its texture: a flat picture has near 0). `--heat DIR` writes a heat map per shot (absolute luma difference, 0 to 64 scaled to
white) with the class outlines. Reference code of a spec writer, not engine code. Python 3.11+, numpy and Pillow.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "screens"
WATER_SPRITES = {"blends_natural_02_0", "blends_natural_02_5", "blends_natural_02_6", "blends_natural_02_7"}
RADIUS = 14             # squares around the player that are classified (a 1280 by 720 picture at zoom 1 holds about 10 by 12)
LAND_NEAR = 4           # squares: how far land may lie from a water square for it to be shallow
INNER = 0.8             # share of the floor diamond that belongs to a square
CLASSES = ("deep", "shallow", "shore", "deck", "land")


def read_squares(folder, x0, x1, y0, y1):
    """{(x, y): [sprite names]} on level 0 for the window, from the lot files."""
    out = {}
    for wy in range(y0 // 8, y1 // 8 + 1):
        for wx in range(x0 // 8, x1 // 8 + 1):
            cx, cy = wx // pzmap.CELL_CHUNKS, wy // pzmap.CELL_CHUNKS
            pack = folder.pack(cx, cy)
            if pack is None:
                continue
            squares, _, _ = pzmap.read_chunk(pack, folder.header(cx, cy), wx - cx * pzmap.CELL_CHUNKS, wy - cy * pzmap.CELL_CHUNKS)
            for (lx, ly, z), tiles in squares.items():
                if z == 0:
                    out[(wx * 8 + lx, wy * 8 + ly)] = tiles
    return out


def classify(squares, px, py):
    """{(x, y): class} for the squares within RADIUS of (px, py)."""
    def water(p):
        return any(s in WATER_SPRITES for s in squares.get(p, ()))

    def deck(p):
        return water(p) and any(s not in WATER_SPRITES and not s.startswith(("blends_natural", "d_plants", "vegetation")) and s.startswith(("floors", "location_community", "carpentry", "location_trailer")) for s in squares.get(p, ()))

    def land_near(p):
        return any(squares.get((p[0] + dx, p[1] + dy)) and not water((p[0] + dx, p[1] + dy)) for dx in range(-LAND_NEAR, LAND_NEAR + 1) for dy in range(-LAND_NEAR, LAND_NEAR + 1))

    out = {}
    for x in range(px - RADIUS, px + RADIUS + 1):
        for y in range(py - RADIUS, py + RADIUS + 1):
            p = (x, y)
            tiles = squares.get(p)
            if not tiles:
                continue
            if deck(p):
                out[p] = "deck"
            elif water(p):
                out[p] = "shallow" if land_near(p) else "deep"
            elif any(s.startswith("blends_natural") for s in tiles) and any(water((x + dx, y + dy)) for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
                out[p] = "shore"
            else:
                out[p] = "land"
    return out


def north_corner(side, p):
    """Pixel of the north corner of square p, from the sidecar's grid points."""
    cam = side["projection"]["camera"]
    zoom = cam["zoom"]
    pts = {r[0]: r for r in side["projection"]["points"]}
    base = pts["grid:0,0"]
    bx, by = base[1], base[2]
    return base[8] + (p[0] - bx - (p[1] - by)) * 64 / zoom, base[9] + (p[0] - bx + (p[1] - by)) * 32 / zoom, zoom


def class_masks(side, classes, shape):
    """{class: boolean mask of the pixels of its squares' inner diamonds}."""
    h, w = shape
    yy, xx = np.mgrid[0:h, 0:w]
    masks = {c: np.zeros(shape, bool) for c in CLASSES}
    for p, c in classes.items():
        nx, ny, zoom = north_corner(side, p)
        half_w, half_h = 64 / zoom, 32 / zoom
        cx, cy = nx, ny + half_h
        if cx < -half_w or cx > w + half_w or cy < -half_h or cy > h + half_h:
            continue
        masks[c] |= (np.abs(xx - cx) / half_w + np.abs(yy - cy) / half_h) <= INNER
    return masks


def luma(a):
    return a[..., 0] * 0.299 + a[..., 1] * 0.587 + a[..., 2] * 0.114


def compare(stock_png, ours_png, stock_side, folder, heat_dir=None):
    a = np.asarray(Image.open(stock_png).convert("RGB")).astype(float)
    b = np.asarray(Image.open(ours_png).convert("RGB")).astype(float)
    cam = stock_side["projection"]["camera"]
    px, py = int(cam["px"]), int(cam["py"])
    squares = read_squares(folder, px - RADIUS - 2, px + RADIUS + 2, py - RADIUS - 2, py + RADIUS + 2)
    classes = classify(squares, px, py)
    masks = class_masks(stock_side, classes, a.shape[:2])
    rows = {}
    la, lb = luma(a), luma(b)
    for c in CLASSES:
        m = masks[c]
        n = int(m.sum())
        if n < 200:
            continue
        d = a[m] - b[m]
        rows[c] = {"pixels": n, "stock_rgb": a[m].mean(0).round(1).tolist(), "ours_rgb": b[m].mean(0).round(1).tolist(),
                   "mean_abs_diff": round(float(np.abs(d).mean()), 2), "rmse_percent": round(float(100 * np.sqrt((d ** 2).mean()) / 255), 2),
                   "stock_luma_std": round(float(la[m].std()), 2), "ours_luma_std": round(float(lb[m].std()), 2)}
    if heat_dir:
        heat = np.clip(np.abs(la - lb) / 64, 0, 1)
        img = np.stack([heat, heat * 0.4, 1 - heat], -1) * 255
        for c, col in (("shore", (255, 255, 0)), ("deck", (0, 255, 0))):
            m = masks[c]
            edge = m & ~np.roll(m, 1, 0) | m & ~np.roll(m, 1, 1)
            img[edge] = col
        Path(heat_dir).mkdir(parents=True, exist_ok=True)
        Image.fromarray(img.astype(np.uint8)).save(Path(heat_dir) / (Path(stock_png).stem + "_heat.png"))
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("stock_run")
    ap.add_argument("ours_dir")
    ap.add_argument("shots", nargs="*")
    ap.add_argument("--json")
    ap.add_argument("--heat")
    args = ap.parse_args()
    stock = GOLDEN / args.stock_run if not Path(args.stock_run).exists() else Path(args.stock_run)
    ours = Path(args.ours_dir)
    folder = pzmap.MapFolder(ROOT / ".local" / "oracle-install" / "media" / "maps" / "Muldraugh, KY")
    shots = args.shots or sorted(p.stem for p in stock.glob("r_wat_*.png") if (ours / p.name).exists())
    result = {}
    for shot in shots:
        side = json.loads((stock / f"{shot}.json").read_text())
        rows = compare(stock / f"{shot}.png", ours / f"{shot}.png", side, folder, args.heat)
        result[shot] = rows
        print(shot)
        for c, r in rows.items():
            print(f"  {c:8s} px {r['pixels']:6d}  stock {r['stock_rgb']}  ours {r['ours_rgb']}  |d| {r['mean_abs_diff']:6.2f}  rmse% {r['rmse_percent']:5.2f}  luma std stock {r['stock_luma_std']:5.2f} ours {r['ours_luma_std']:5.2f}")
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=1) + "\n")


if __name__ == "__main__":
    main()
