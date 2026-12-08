#!/usr/bin/env python3
"""Contact sheets of the shove pictures: one row per trial, one column per shot, ours and the stock's side by side.

    python3 tests/oracle/bug_swing_shove/sheet.py --ours DIR --stock DIR --out OUT_DIR [--trials S_hands_none,S_hands_aim] [--box 640,350,120]

`--ours` is a folder of ours_run.py (`shots/NAME@OFFSET.png`, OFFSET the nominal update after the shove key went down, by the wall clock; the real update and clip time are in ours.json), `--stock` a folder of the stock run
(`shots/NAME@OFFSET.png`, the world paused after the update OFFSET steps after the asked key step). `--box X,Y,R` crops the square of half-side R round the character's place on the
screen (the character stands at about 640,350 in a 1280 by 720 window while the camera is at rest; the camera pans toward the pointer while the aim input or the pan key is held,
so `--centres NAME=X,Y;...` names the place for those rows). Needs Pillow.
"""
import argparse
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw


def pictures(folder, pattern):
    found = {}
    for path in sorted(Path(folder, "shots").glob("*.png")):
        match = re.match(pattern, path.stem)
        if match and not path.stem.endswith("_bg"):
            found.setdefault(match.group(1), []).append((int(match.group(2)), path))
    return found


def clip_labels(folder, side):
    """{picture name: "update/clip time"} for the pictures of a run: ours from `shots` of ours.json (the update the grab happened at and its clip time), the stock from the row of the paused update."""
    import json
    path = Path(folder, "ours.json" if side == "ours" else "stock.json")
    if not path.exists():
        return {}
    labels = {}
    for trial in json.loads(path.read_text())["trials"]:
        if side == "ours":
            for name, facts in trial.get("shots", {}).items():
                clip = next((c for c in facts["clips"] if "Shove" in c[0]), None)
                labels[name] = f"u{facts['update']} t{clip[1]:.2f}" if clip else f"u{facts['update']}"
        else:
            press = next((s["step"][0] for s in trial["steps"] if s["step"][1] == "key" and s["step"][2] == "space" and s["step"][3]), None)
            offset = int(trial["name"].split("@")[1]) if "@" in trial["name"] else None
            if press is None or offset is None:
                continue
            row = next((r for r in trial["rows"] if r["n"] == press + offset), None)
            clip = next((c for layer in row["layers"] for node in layer["nodes"] for c in node["clips"] if "Shove" in c[0]), None) if row else None
            labels[trial["name"]] = f"u{press + offset} t{clip[1]:.2f}" if clip else f"u{press + offset}"
    return labels


def crop(path, box, centre=None):
    x, y, r = box
    if centre:
        x, y = centre
    return Image.open(path).convert("RGB").crop((x - r, y - r, x + r, y + r))


def sheet(label, rows, box, scale, centres, labels):
    r = box[2]
    side = 2 * r * scale
    columns = max(len(row) for _, row in rows)
    image = Image.new("RGB", (columns * side + 90, len(rows) * side), (30, 30, 30))
    draw = ImageDraw.Draw(image)
    for line, (name, row) in enumerate(rows):
        centre = centres.get(name)
        draw.text((4, line * side + 4), name, fill=(255, 255, 0))
        for column, (offset, path) in enumerate(row):
            tile = crop(path, box, centre).resize((side, side), Image.NEAREST)
            image.paste(tile, (90 + column * side, line * side))
            draw.text((94 + column * side, line * side + 4), labels.get(path.stem, str(offset)), fill=(0, 255, 255))
    return image


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--ours", default="")
    parser.add_argument("--stock", default="")
    parser.add_argument("--out", required=True)
    parser.add_argument("--trials", default="")
    parser.add_argument("--box", default="640,350,110", type=lambda t: tuple(int(v) for v in t.split(",")))
    parser.add_argument("--scale", type=int, default=2)
    parser.add_argument("--centres", default="", help="NAME=X,Y;NAME=X,Y: where the character stands on the screen in that row's pictures (the camera pans with the pan input, so it is not always the middle)")
    args = parser.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    wanted = [t for t in args.trials.split(",") if t]
    centres = {k: tuple(int(v) for v in xy.split(",")) for k, xy in (item.split("=") for item in args.centres.split(";") if item)}
    for side, folder, pattern in (("ours", args.ours, r"(.+)@(\d+)"), ("stock", args.stock, r"(.+)@(\d+)")):
        if not folder:
            continue
        found = pictures(folder, pattern)
        names = [n for n in sorted(found) if not wanted or n in wanted]
        if not names:
            continue
        rows = [(n, sorted(found[n])) for n in names]
        sheet(side, rows, args.box, args.scale, centres, clip_labels(folder, side)).save(out / f"{side}_sheet.png")
        print(f"{side}: {len(rows)} rows -> {out / (side + '_sheet.png')}")


if __name__ == "__main__":
    sys.exit(main())
