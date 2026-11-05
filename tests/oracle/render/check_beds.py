#!/usr/bin/env python3
"""Per-bed (and per multi-tile furniture) comparison of stock and our frames (spec/render/objects.md B1 to B4).

    python3 tests/oracle/render/check_beds.py STOCK_RUN OURS_DIR [--prefix furniture_bedding] [--scenes r_int_...]

For every object of the sprite family in the stock objinfo listing (level 0): the sprite name per tile, the tile's place in the sprite grid
(SpriteGridPos of the newest tiles_dump golden), facing and group; whether our squares sidecar (`<scene>.squares.json`) lists the same sprite name for the tile;
and pixels. In the pixels only the sprite's own opaque pixels (alpha 255, eroded by 1) count and only those that the stock frame shows as this sprite
(colour within 12 of 255 of the sprite through the colour curve F1, final-pass blur ignored by a 3 by 3 median): `stock_vis` of them, `ours_same` of those
have the same colour in our frame (our frame draws the bed there), `ours_other` do not (something else is drawn over the bed in ours: a wall, a table, a faded piece).
Run `python3 check_beds.py int-g2 DIR` for the beds, `--prefix furniture_seating_indoor` for sofas and chairs, etc.
"""
import argparse, json, re, sys
import numpy as np
from PIL import Image
from common import Run, Sprites
from check_object_placement import curve, erode

ROOT = __import__("pathlib").Path(__file__).resolve().parents[3]


def props():
    runs = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("*/snapshots.jsonl"))
    out = {}
    for line in runs[-1].read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = dict(d["props"])
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("ours")
    ap.add_argument("--prefix", default="furniture_bedding")
    ap.add_argument("--scenes", nargs="*")
    args = ap.parse_args()
    run, sp, pr = Run(args.run), Sprites(), props()
    ours_dir = __import__("pathlib").Path(args.ours)
    scenes = args.scenes or sorted(n for n in run.sidecars if n.startswith("r_int_") and "items" not in n)
    tot = [0, 0, 0, 0, 0]
    print(f"{'scene':<16}{'square':<12}{'sprite':<32}{'face':<5}{'grid':<6}{'group':<14}{'name':<5}{'mask':>6}{'vis':>6}{'same':>6}{'other':>6}  alpha")
    for sc in scenes:
        side = run.sidecars[sc]
        cam = side["projection"]["camera"]
        st = run.image(sc).astype(float)
        ou = np.asarray(Image.open(ours_dir / f"{sc}.png").convert("RGB")).astype(float)
        names = {(x, y, z): re.split(r"[|+]", o) for x, y, z, o in json.loads((ours_dir / f"{sc}.squares.json").read_text())["squares"]}
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            if z != 0:
                continue
            for o in objs.split("|"):
                head, _, extra = o.partition("#")
                name, alpha = head.split(":")[0], head.split(":")[1] if ":" in head else ""
                if not name.startswith(args.prefix):
                    continue
                tex = sp.get(name)
                if tex is None:
                    continue
                rgba, ox, oy, _, _ = tex
                h, w = rgba.shape[:2]
                left = int(round(64 * (x - y) - cam["offX"] - 64 + ox))
                top = int(round(32 * (x + y) - cam["offY"] - 192 + oy))
                if left < 0 or top < 0 or left + w > 1280 or top + h > 720:
                    continue
                mask = erode(rgba[..., 3] == 255, 1)
                ref = curve(rgba[..., :3].astype(float))
                a, b = st[top:top + h, left:left + w], ou[top:top + h, left:left + w]
                vis = mask & (np.abs(a - ref).max(axis=2) < 12)
                same = vis & (np.abs(b - ref).max(axis=2) < 12)
                p = pr.get(name, {})
                nm = name in names.get((x, y, z), [])
                print(f"{sc:<16}{f'{x},{y}':<12}{name:<32}{p.get('Facing', '-'):<5}{p.get('SpriteGridPos', '-'):<6}{p.get('GroupName', '-'):<14}{'yes' if nm else 'NO':<5}"
                      f"{int(mask.sum()):>6}{int(vis.sum()):>6}{int(same.sum()):>6}{int(vis.sum() - same.sum()):>6}  {alpha}")
                tot[0] += 1; tot[1] += nm; tot[2] += int(vis.sum()); tot[3] += int(same.sum())
    print(f"tiles {tot[0]}, same sprite name in ours {tot[1]}, stock-visible sprite pixels {tot[2]}, of them drawn alike in ours {tot[3]} ({100 * tot[3] / max(tot[2], 1):.1f} percent)")


if __name__ == "__main__":
    main()
