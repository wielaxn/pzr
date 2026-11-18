#!/usr/bin/env python3
"""Prints the sharpness and colour numbers of the stock's pictures against ours, per scene and zoom, character only.

    python3 tools/parity/char_sharp_colour/report.py --stock DIR --ours DIR [--scene r_charlook_bare_off ...] [--json FILE]
"""
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure  # noqa: E402

ZOOMS = ("z100", "z075", "z050", "z025")
BLOCK = {"z100": 1, "z075": 1, "z050": 2, "z025": 4}
COLUMNS = ("pixels", "gradient", "laplacian_variance", "unique_colours_per_1000", "blockiness", "block_ratio", "partly_covered_per_boundary_pixel")


def pair(directory, scene, zoom):
    visible = Path(directory) / f"{scene}__{zoom}_visible.png"
    hidden = Path(directory) / f"{scene}__{zoom}_hidden.png"
    return (visible, hidden) if visible.exists() and hidden.exists() else None


def colour_text(colours, name):
    entry = colours.get(name)
    return "-" if not entry else "%5.1f %5.1f %5.1f (n %d)" % (*entry["srgb"], entry["n"])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--stock", required=True)
    parser.add_argument("--ours", required=True)
    parser.add_argument("--scene", action="append", required=True)
    parser.add_argument("--json")
    args = parser.parse_args()
    result = {}
    for scene in args.scene:
        for zoom in ZOOMS:
            sides = {}
            for side, directory in (("stock", args.stock), ("ours", args.ours)):
                files = pair(directory, scene, zoom)
                if files:
                    sides[side] = measure.measure(*files, block=BLOCK[zoom])
            if len(sides) < 2:
                continue
            result[f"{scene}__{zoom}"] = sides
            print(f"== {scene} {zoom}")
            for column in COLUMNS:
                print(f"   {column:36s} stock {sides['stock'][column]:>10}   ours {sides['ours'][column]:>10}")
            for name in ("skin", "hair", "underwear", "other"):
                print(f"   {name:10s} stock {colour_text(sides['stock']['colours'], name):34s} ours {colour_text(sides['ours']['colours'], name)}")
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
