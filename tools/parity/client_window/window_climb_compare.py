#!/usr/bin/env python3
"""The stock's pictures of the window climb beside ours, with a heat map of the difference: for each update both sides took a picture of, the box round the body of
the stock's picture (tests/oracle/traversal/window_shots.lua, `shots/climb_<in|out>_<N>.png`) and of ours (window_climb_drawn.py, `ours_<in|out>_<N>.png`) go through
tools/imgdiff.py, and one sheet shows stock, ours and the heat map side by side.

    python3 tools/parity/client_window/window_climb_compare.py STOCK_SHOTS_DIR OURS_DIR [--out DIR] [--pair SIDE:STOCK_UPDATE:OURS_UPDATE ...]

Without `--pair` the updates both folders have are paired by number (the stock's number counts from the update the climb state began, ours from the pick of the
menu entry, whose climb begins one update later: pair 1 with 0 to match the first). The box is BOX pixels round the middle of the screen, where both clients draw
the played character. Output: DIR/<side>_<update>.png (the sheet), DIR/summary.json (rmse, ssim and changed share per pair). Python 3.11+, numpy and Pillow.
"""
import argparse
import json
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import imgdiff  # noqa: E402

BOX = (585, 230, 725, 440)       # left, top, right, bottom: the body and the window frame, clear of the windows of the interface the stock leaves open
SCALE = 3
DEFAULT_OUT = ROOT / ".local" / "engine" / "window_climb_compare"


def numbers(folder, pattern):
    found = {}
    for path in sorted(Path(folder).glob("*.png")):
        match = re.fullmatch(pattern, path.stem)
        if match:
            found[(match.group(1), int(match.group(2)))] = path
    return found


def crop(path, out):
    Image.open(path).convert("RGB").crop(BOX).save(out)
    return out


def sheet(stock_crop, ours_crop, heat_path, out):
    images = [Image.open(p).convert("RGB") for p in (stock_crop, ours_crop, heat_path)]
    images = [image.resize((image.width * SCALE, image.height * SCALE), Image.NEAREST) for image in images]
    canvas = Image.new("RGB", (sum(image.width for image in images) + 8, images[0].height), (255, 255, 255))
    x = 0
    for image in images:
        canvas.paste(image, (x, 0))
        x += image.width + 4
    canvas.save(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--pair", action="append", default=[])
    args = parser.parse_args()
    stock = numbers(args.stock, r"climb_(in|out)_(\d+)")
    ours = numbers(args.ours, r"ours_(in|out)_(\d+)")
    pairs = []
    for item in args.pair:
        side, a, b = item.split(":")
        pairs.append(((side, int(a)), (side, int(b))))
    if not pairs:
        pairs = [(key, key) for key in sorted(stock) if key in ours]
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    summary = []
    for stock_key, ours_key in pairs:
        if stock_key not in stock or ours_key not in ours:
            print(f"missing: stock {stock_key} ours {ours_key}")
            continue
        name = f"{stock_key[0]}_{stock_key[1]:03d}_{ours_key[1]:03d}"
        stock_crop = crop(stock[stock_key], out / f"stock_{name}.png")
        ours_crop = crop(ours[ours_key], out / f"ours_{name}.png")
        verdict = imgdiff.compare(stock_crop, ours_crop, out_root=out / "reports", run_id=name, use_sidecars=False)
        sheet(stock_crop, ours_crop, out / "reports" / name / "heatmap.png", out / f"{name}.png")
        whole = verdict.get("metrics", verdict)
        summary.append({"pair": name, "verdict": {key: whole.get(key) for key in ("rmse_percent", "ssim", "changed_percent")}})
        print(name, summary[-1]["verdict"])
    (out / "summary.json").write_text(json.dumps(summary, indent=1))


if __name__ == "__main__":
    main()
