#!/usr/bin/env python3
"""A table per zoom level, stock against ours, the camera still and (stock: at a fraction of a square; ours: while a key is held) moving: how sharp the world is, how sharp the body is,
how dark the ground shadow is.

    python3 tools/parity/char_sharp_colour/levels.py --stock DIR --ours DIR [--scene r_charlook_levels_lit] [--json FILE]

World sharpness: gradient energy, Laplacian variance and the block ratio at the level's block size of the luma of the frame outside the body's box (a margin of one body height round it), the same
region on both sides. Body sharpness (still frames, a frame with and one without the body): the measures of `measure.py`. Shadow: the pixels the body's frame darkens against the one without it by
more than 8 of 255 below the feet row, their count and mean darkening (share of the frame without the body).
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure  # noqa: E402
import recording_metric  # noqa: E402

WINDOW = (1280, 720)
LEVELS = ("z250", "z225", "z200", "z175", "z150", "z125", "z100", "z075", "z050", "z025")


def zoom_of(tag):
    return int(tag[1:]) / 100.0


def world_numbers(frame, box, zoom, margin=None):
    """The sharpness of the world region of a frame: everything but a margin round the body's box (box: x0, x1, y0, y1; None for a frame whose body is unknown)."""
    luma = measure.luma(frame)
    keep = np.ones(luma.shape, dtype=bool)
    keep[:60] = keep[-60:] = False
    keep[:, :60] = keep[:, -60:] = False
    if box is not None:
        x0, x1, y0, y1 = box
        margin = margin if margin is not None else (y1 - y0)
        keep[max(y0 - margin, 0):y1 + margin, max(x0 - margin, 0):x1 + margin] = False
    gx = np.zeros_like(luma)
    gy = np.zeros_like(luma)
    gx[:, 1:-1] = (luma[:, 2:] - luma[:, :-2]) / 2
    gy[1:-1] = (luma[2:] - luma[:-2]) / 2
    lap = np.zeros_like(luma)
    lap[1:-1, 1:-1] = luma[:-2, 1:-1] + luma[2:, 1:-1] + luma[1:-1, :-2] + luma[1:-1, 2:] - 4 * luma[1:-1, 1:-1]
    inside = measure.erode(keep, 1)
    block = max(1, round(1.0 / zoom)) if zoom < 1 else 1
    return {
        "gradient": round(float(np.hypot(gx, gy)[inside].mean()), 3),
        "laplacian_variance": round(float(lap[inside].var()), 1),
        "block_ratio": round(measure.block_ratio(frame, inside, block), 2) if block > 1 else 1.0,
    }


def body_numbers(visible, hidden, mask, zoom):
    """The measures of `measure.py` over a mask cut to the body's box (the lit scene's vision and cut-away change far from the body when it is hidden)."""
    return {
        "pixels": int(mask.sum()),
        "gradient": round(measure.gradient_energy(visible, mask), 3),
        "laplacian_variance": round(measure.laplacian_variance(visible, mask), 1),
        "block_ratio": round(measure.block_ratio(visible, mask, max(1, round(1 / zoom)) if zoom < 1 else 1), 2),
    }


def zoom_of_mask(mask):
    """The zoom a mask was made for, from the height of its box (a body is 115 pixels tall at zoom 1)."""
    ys = np.nonzero(mask.any(1))[0]
    return 115.0 / max(ys.max() - ys.min(), 1) if len(ys) else 1.0


def shadow_numbers(visible, hidden, mask):
    ys, xs = np.nonzero(mask)
    if len(ys) == 0:
        return {"pixels": 0, "darkening": 0.0}
    feet_row = int(ys.min() + 0.85 * (ys.max() - ys.min()))
    rows = np.arange(visible.shape[0])[:, None] >= feet_row
    lv, lh = measure.luma(visible), measure.luma(hidden)
    near = np.zeros(mask.shape, dtype=bool)
    x0, x1, y0, y1 = body_box(zoom_of_mask(mask))
    near[max(y0, 0):y1, max(x0, 0):x1] = True
    dark = (lh - lv > 8.0) & rows & ~mask & near
    if not dark.any():
        return {"pixels": 0, "darkening": 0.0}
    return {"pixels": int(dark.sum()), "darkening": round(float(((lh - lv)[dark] / np.maximum(lh[dark], 1.0)).mean()), 3)}


def shadow_total(visible_path, hidden_path, zoom):
    """The ground shadow's darkness summed over the ground round the feet (the body and two pixels round it left out): the darkening of each pixel against the frame
    without the body, as a share of it, summed, in window pixels. Equal totals are equal shadows however the shadow is drawn."""
    visible, hidden = measure.load(visible_path), measure.load(hidden_path)
    luma_v, luma_h = measure.luma(visible), measure.luma(hidden)
    body = measure.dilate(measure.body_mask(visible, hidden), 2)
    fx, fy = WINDOW[0] / 2, WINDOW[1] / 2 + 56 / zoom
    ys, xs = np.mgrid[0:visible.shape[0], 0:visible.shape[1]]
    near = (abs(xs - fx) < 110 / zoom) & (ys > fy - 60 / zoom) & (ys < fy + 60 / zoom)
    dark = np.clip(1 - luma_v / np.maximum(luma_h, 1), 0, 1)
    return float(dark[near & ~body].sum())


def body_box(zoom, window=None):
    """Where the played body stands in a picture of `zoom` (the feet 56 pixels below the window's middle at zoom 1, the body 115 pixels tall and 42 wide, its shadow round the feet):
    x0, x1, y0, y1 in window pixels with a margin (`window`: the picture's size, default WINDOW)."""
    window = window or WINDOW
    feet = (window[0] / 2, window[1] / 2 + 56.0 / zoom)
    return (int(feet[0] - 80 / zoom), int(feet[0] + 80 / zoom), int(feet[1] - 140 / zoom), int(feet[1] + 60 / zoom))


def level_row(directory, scene, tag, moving, with_hidden=True):
    base = Path(directory) / f"{scene}__{tag}{'m' if moving else ''}_"
    visible_path = Path(str(base) + "visible.png")
    if not visible_path.exists():
        return None
    visible = measure.load(visible_path)
    hidden_path = Path(str(base) + "hidden.png")
    zoom = zoom_of(tag)
    row = {}
    if with_hidden and hidden_path.exists():
        hidden = measure.load(hidden_path)
        x0, x1, y0, y1 = body_box(zoom)
        inside = np.zeros(visible.shape[:2], dtype=bool)
        inside[max(y0, 0):y1, max(x0, 0):x1] = True
        mask = measure.body_mask(visible, hidden) & inside
        row["world"] = world_numbers(hidden, (x0, x1, y0, y1), zoom, margin=40)
        row["body"] = body_numbers(visible, hidden, mask, zoom)
        row["shadow"] = shadow_numbers(visible, hidden, mask)
    else:
        row["world"] = world_numbers(visible, (540, 740, 260, 460), zoom, margin=150)
    return row


def world_agreement(stock_hidden, ours_hidden, zoom):
    """The sharpness of the world of ours against the stock's on the pixels where the two pictures show the same thing (the low-pass luma within 8 of 255; a cut-away, a fading
    object or another light is not a difference of sharpness): the mean high-pass energy of the stock, of ours and their ratio, and the share of pixels compared."""
    s, o = measure.luma(measure.load(stock_hidden)), measure.luma(measure.load(ours_hidden))
    low = lambda a: measure.box_blur(a[..., None], 7)[..., 0]
    (ls, lo) = (low(s), low(o))
    keep = np.ones(s.shape, dtype=bool)
    keep[:40] = keep[-40:] = False
    keep[:, :40] = keep[:, -40:] = False
    x0, x1, y0, y1 = body_box(zoom)
    keep[max(y0 - 60, 0):y1 + 60, max(x0 - 60, 0):x1 + 60] = False
    same = (np.abs(ls - lo) < 8) & keep
    stock_energy, ours_energy = float(np.abs(s - ls)[same].mean()), float(np.abs(o - lo)[same].mean())
    return {"stock": round(stock_energy, 3), "ours": round(ours_energy, 3), "ratio": round(ours_energy / stock_energy, 3), "compared": round(float(same.sum() / keep.sum()), 2)}


def shadow_ring(visible_path, hidden_path, zoom):
    """The darkest and the 20th percentile pixel of the ground round the feet, as the share of the same pixel of the frame without the body (the body's own pixels are
    in the ring, so only the dark end is read): 1 is no shadow."""
    v, h = measure.luma(measure.load(visible_path)), measure.luma(measure.load(hidden_path))
    fx, fy = WINDOW[0] // 2, int(WINDOW[1] // 2 + 56 / zoom)
    ratio = (v / np.maximum(h, 1.0))[int(fy - 6 / zoom):int(fy + 30 / zoom), int(fx - 45 / zoom):int(fx + 45 / zoom)]
    low, mid = np.percentile(ratio, [5, 20])
    return {"darkest": round(float(low), 2), "p20": round(float(mid), 2)}


def main():
    global WINDOW
    parser = argparse.ArgumentParser()
    parser.add_argument("--stock", required=True)
    parser.add_argument("--ours", required=True)
    parser.add_argument("--scene", default="r_charlook_levels_lit")
    parser.add_argument("--json")
    parser.add_argument("--window", default="1280x720", help="the window's size WxH of both sides' frames")
    args = parser.parse_args()
    WINDOW = tuple(int(n) for n in args.window.split("x"))
    table = {}
    print(f"per level, the camera still ({args.scene}, {args.window}): world high-pass energy ours/stock on equal pixels | body block ratio, gradient stock/ours | shadow darkest, p20 stock/ours | recording metric char/world stock, ours | body interior detail ratio | shadow total ratio")
    for tag in LEVELS:
        zoom = zoom_of(tag)
        files = {side: {k: Path(d) / f"{args.scene}__{tag}_{k}.png" for k in ("visible", "hidden")} for side, d in (("stock", args.stock), ("ours", args.ours))}
        if not all(p.exists() for side in files.values() for p in side.values()):
            continue
        world = world_agreement(files["stock"]["hidden"], files["ours"]["hidden"], zoom)
        rows = {}
        for side in ("stock", "ours"):
            visible, hidden = measure.load(files[side]["visible"]), measure.load(files[side]["hidden"])
            x0, x1, y0, y1 = body_box(zoom)
            inside = np.zeros(visible.shape[:2], dtype=bool)
            inside[max(y0, 0):y1, max(x0, 0):x1] = True
            body = body_numbers(visible, hidden, measure.body_mask(visible, hidden) & inside, zoom)
            rows[side] = {"body": body, "shadow": shadow_ring(files[side]["visible"], files[side]["hidden"], zoom),
                          "shadow_total": shadow_total(files[side]["visible"], files[side]["hidden"], zoom)}
        recording = {side: recording_metric.numbers(files[side]["visible"]) for side in ("stock", "ours")}
        table[tag] = {"world": world, **rows, "recording": recording}
        s, o = rows["stock"], rows["ours"]
        print(f"{tag}  world {world['ratio']:5.3f} ({world['compared']:.0%} of pixels) | body block {s['body']['block_ratio']:5.2f} {o['body']['block_ratio']:5.2f}  gradient {s['body']['gradient']:6.2f} {o['body']['gradient']:6.2f} | "
              f"shadow darkest {s['shadow']['darkest']:.2f} {o['shadow']['darkest']:.2f}  p20 {s['shadow']['p20']:.2f} {o['shadow']['p20']:.2f} | "
              f"char/world {recording['stock']['ratio']:5.2f} {recording['ours']['ratio']:5.2f} | "
              f"body detail (Laplacian variance) ours/stock {o['body']['laplacian_variance'] / max(s['body']['laplacian_variance'], 1e-6):4.2f} | shadow total ours/stock {o['shadow_total'] / max(s['shadow_total'], 1e-6):4.2f}")
    if args.json:
        Path(args.json).write_text(json.dumps(table, indent=1))


if __name__ == "__main__":
    main()
