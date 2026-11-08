#!/usr/bin/env python3
"""Colour bias and masked error of our render against the stock screenshots (harness render_scene, report only).

    python3 tools/parity/render_scene/bias.py ROWS.json [--engine DIR] [--golden-root DIR]

ROWS.json is the `--json` output of compare.py. Per scene (shots pooled) it prints the mean signed difference of the colour
channels (ours minus stock, 0 to 255) and the RMSE, both over all pixels and over the pixels that are not part of a black
area of the stock picture (squares the stock never showed, which depend on where the session looked before and are not
the renderer's to reproduce). A systematic brightness or colour difference shows as a mean that stays away from 0 over many
scenes. Pillow and numpy.
"""
import argparse
import collections
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"
ENGINE_DIR = engine_out(ROOT) / "render_scene"
BLACK_LEVEL = 2          # a stock pixel with every channel at most this is black
BLACK_GROW_PIXELS = 3    # the black area is grown by this, so its soft edge and dark shadows next to it are left out


def black_area(stock):
    black = (stock.max(axis=2) <= BLACK_LEVEL).astype(np.uint8) * 255
    grown = Image.fromarray(black).filter(ImageFilter.MaxFilter(2 * BLACK_GROW_PIXELS + 1))
    return np.asarray(grown) > 0


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(float)


def shot_numbers(stock, ours):
    diff = ours - stock
    kept = ~black_area(stock)
    return {
        "pixels": diff.shape[0] * diff.shape[1],
        "black": int((~kept).sum()),
        "bias": diff[kept].sum(axis=0),
        "sq_all": float((diff ** 2).sum()),
        "sq_kept": float((diff[kept] ** 2).sum()),
        "kept": int(kept.sum()),
        "close_kept": int((np.abs(diff[kept]).max(axis=1) <= 16).sum()),
    }


def pooled(rows, golden_root, engine):
    by_scene = collections.OrderedDict()
    for row in rows:
        stock = load(Path(golden_root) / row["run"] / f"{row['shot']}.png")
        ours = load(Path(engine) / f"{row['shot']}.png")
        by_scene.setdefault(row["scene"], []).append(shot_numbers(stock, ours))
    return by_scene


def summarize(scene, shots):
    pixels = sum(s["pixels"] for s in shots)
    kept = sum(s["kept"] for s in shots)
    bias = sum(s["bias"] for s in shots) / max(kept, 1)
    rmse_all = 100 * np.sqrt(sum(s["sq_all"] for s in shots) / (3 * pixels)) / 255
    rmse_kept = 100 * np.sqrt(sum(s["sq_kept"] for s in shots) / (3 * max(kept, 1))) / 255
    close = 100 * sum(s["close_kept"] for s in shots) / max(kept, 1)
    black = 100 * sum(s["black"] for s in shots) / pixels
    return (f"{scene:16s} {len(shots):3d} shots  black {black:5.1f}%  rmse all {rmse_all:5.2f}  rmse outside black {rmse_kept:5.2f}  "
            f"within 16/255 {close:5.1f}%  bias R {bias[0]:+5.2f} G {bias[1]:+5.2f} B {bias[2]:+5.2f}")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("rows")
    parser.add_argument("--engine", default=str(ENGINE_DIR))
    parser.add_argument("--golden-root", default=str(GOLDEN_ROOT))
    args = parser.parse_args(argv)
    rows = json.loads(Path(args.rows).read_text())["rows"]
    for scene, shots in pooled(rows, args.golden_root, args.engine).items():
        print(summarize(scene, shots))
    return 0


if __name__ == "__main__":
    sys.exit(main())
