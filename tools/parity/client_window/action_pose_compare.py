#!/usr/bin/env python3
"""Stock pictures of the action poses against ours (queue ANIM-HELD task A; spec/sim/action-animations.md AA-A, AA-D).

    python3 tools/parity/client_window/action_pose_compare.py STOCK_SHOTS OURS_DIR [--out DIR] [--pose eat ...]

STOCK_SHOTS is the `shots` folder of a run of tests/oracle/player_motion/action_poses.lua (`pose_<name>_SE.png` and `pose_<name>_SE_bg.png`, the same frame with the player
hidden), OURS_DIR the output of tools/parity/client_window/action_pose_drawn.py (`pose_<name>_SE.png` and `nobody.png`). The body of each side is the set of pixels that
differ from its frame without the body by more than BODY_LEVEL grey levels; both bodies are cut out and laid on flat grey over the same box round the middle of the
window (the character stands in the middle on both sides; the worlds behind them differ). Per pose it prints the pixels of both bodies, their overlap (iou, and the best
iou after a whole-pixel shift of ours), the centroids and bounding boxes, and the RMSE and luma SSIM of the grey pictures (tools/imgdiff.py), and writes a sheet
`<pose>.png`: stock | ours | where the two bodies differ (red: stock only, green: ours only) | difference heat map. The same measures between the idle pose and the pose, on
each side, say how much the pose changed the body on that side (the pose must change ours as much as the stock's). Pillow and numpy.
"""
import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import imgdiff  # noqa: E402

BODY_LEVEL = 12
BOX_HALF_WIDTH = 150
BOX_ABOVE = 200
BOX_BELOW = 100
GREY = 128
MAX_SHIFT = 6


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(np.int16)


def box_of(image):
    height, width = image.shape[:2]
    return (width // 2 - BOX_HALF_WIDTH, height // 2 - BOX_ABOVE, width // 2 + BOX_HALF_WIDTH, height // 2 + BOX_BELOW)


def crop(image, box):
    left, top, right, bottom = box
    return image[top:bottom, left:right]


def body_mask(with_body, without):
    return np.abs(with_body - without).max(axis=2) > BODY_LEVEL


def cutout(with_body, mask):
    out = np.full(with_body.shape, GREY, dtype=np.int16)
    out[mask] = with_body[mask]
    return out


def centroid(mask):
    ys, xs = np.nonzero(mask)
    return (float(xs.mean()), float(ys.mean())) if len(xs) else (float("nan"), float("nan"))


def bounds(mask):
    ys, xs = np.nonzero(mask)
    return (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())) if len(xs) else None


def iou(a, b):
    union = np.logical_or(a, b).sum()
    return float(np.logical_and(a, b).sum() / union) if union else 1.0


def best_shift(a, b):
    """The whole-pixel shift of b that gives the best iou with a, and that iou."""
    best = (iou(a, b), 0, 0)
    for dy in range(-MAX_SHIFT, MAX_SHIFT + 1):
        for dx in range(-MAX_SHIFT, MAX_SHIFT + 1):
            score = iou(a, np.roll(np.roll(b, dy, axis=0), dx, axis=1))
            if score > best[0]:
                best = (score, dx, dy)
    return best


def measures(a, b):
    """The RMSE in percent of the full range and the mean luma SSIM of two pictures of one size (tools/imgdiff.py)."""
    rmse = float(np.sqrt(np.mean((a - b) ** 2)) / 255.0 * 100.0)
    return rmse, float(imgdiff.ssim_map(a, b).mean())


def sheet(stock_cut, ours_cut, stock_mask, ours_mask, path):
    only_stock = np.logical_and(stock_mask, ~ours_mask)
    only_ours = np.logical_and(ours_mask, ~stock_mask)
    both = np.logical_and(stock_mask, ours_mask)
    overlay = np.full(stock_cut.shape, 40, dtype=np.int16)
    overlay[both] = (200, 200, 200)
    overlay[only_stock] = (230, 40, 40)
    overlay[only_ours] = (40, 200, 60)
    heat = np.abs(stock_cut - ours_cut).max(axis=2)
    heat_rgb = np.stack([np.clip(heat * 3, 0, 255)] * 3, axis=2)
    tiles = [stock_cut, ours_cut, overlay, heat_rgb]
    picture = np.concatenate([np.clip(tile, 0, 255).astype(np.uint8) for tile in tiles], axis=1)
    Image.fromarray(picture).resize((picture.shape[1] * 2, picture.shape[0] * 2), Image.NEAREST).save(path)


def bodies(stock_dir, ours_dir, pose):
    stock = load(stock_dir / f"pose_{pose}_SE.png")
    stock_bg = load(stock_dir / f"pose_{pose}_SE_bg.png")
    ours = load(ours_dir / f"pose_{pose}_SE.png")
    nobody = load(ours_dir / "nobody.png")
    box = box_of(stock)
    stock_mask = body_mask(crop(stock, box), crop(stock_bg, box))
    ours_mask = body_mask(crop(ours, box_of(ours)), crop(nobody, box_of(nobody)))
    return crop(stock, box), stock_mask, crop(ours, box_of(ours)), ours_mask


def describe(name, mask):
    return f"{name} {int(mask.sum()):5d} px centroid ({centroid(mask)[0]:.1f}, {centroid(mask)[1]:.1f}) box {bounds(mask)}"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("stock")
    ap.add_argument("ours")
    ap.add_argument("--out", default=str(ROOT / ".local" / "renders" / "action_pose"))
    ap.add_argument("--pose", action="append")
    args = ap.parse_args()
    stock_dir, ours_dir, out = Path(args.stock), Path(args.ours), Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    poses = args.pose or sorted({p.name[len("pose_"):-len("_SE.png")] for p in stock_dir.glob("pose_*_SE.png") if (ours_dir / p.name).exists()})
    idle = bodies(stock_dir, ours_dir, "idle") if "idle" in poses else None
    for pose in poses:
        stock_pic, stock_mask, ours_pic, ours_mask = bodies(stock_dir, ours_dir, pose)
        stock_cut, ours_cut = cutout(stock_pic, stock_mask), cutout(ours_pic, ours_mask)
        score, dx, dy = best_shift(stock_mask, ours_mask)
        rmse, ssim = measures(stock_cut, ours_cut)
        print(f"{pose:12s} iou {iou(stock_mask, ours_mask):.3f}  best shift ({dx},{dy}) iou {score:.3f}  rmse {rmse:.2f}%  ssim {ssim:.3f}")
        print("   " + describe("stock", stock_mask))
        print("   " + describe("ours ", ours_mask))
        if idle is not None and pose != "idle":
            change_stock = 1.0 - iou(stock_mask, idle[1])
            change_ours = 1.0 - iou(ours_mask, idle[3])
            print(f"   the pose changed the body against idle by (1 - iou): stock {change_stock:.3f}, ours {change_ours:.3f}")
        sheet(stock_cut, ours_cut, stock_mask, ours_mask, out / f"{pose}.png")
    print(f"sheets in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
