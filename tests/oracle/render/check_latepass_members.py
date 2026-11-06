#!/usr/bin/env python3
"""Which sprites are drawn 0.44 pixel lower with a bilinear read (spec/render/edges-and-shadows.md E3; question R-latepass-members).

    python3 tests/oracle/render/check_latepass_members.py RUN [SHOT ...] [--min-votes N] [--by sprite|family|class]

For every object of every listed square of level 0 the sprite's pack pixels are placed at the S1 position (objects.md P1) and two predictions of the
scene picture (the stock frame put back through the final pass, check_edges.py) are made: the sprite at the whole-pixel place, and the sprite moved down by
0.44 with a premultiplied bilinear read. Only pixels that are opaque in both predictions and differ by more than 30 (sum of channels) take part
("votes"); a vote goes to the prediction that is nearer the stock pixel by 25 or more. A sprite instance is `shifted` when at least 80 percent of its
votes (and at least --min-votes, default 25) go to the 0.44 prediction, `plain` when at most 20 percent do, `unclear` otherwise. A sprite hidden by
others, faded, or alike in both predictions has too few votes and is left out. The sprites are then listed with their tile properties (newest tiles_dump
golden: flags and properties; tileGeometry.txt: Translucent) so that a membership rule can be read off. Python 3.11+, numpy, Pillow.
"""
import argparse
import collections
import glob
import json
import re
import sys

import numpy as np

from common import ROOT, Run, Sprites
from check_edges import scene_picture, shift_down

sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pztilecompanion as comp  # noqa: E402

MEDIA = ROOT / ".local" / "oracle-install" / "media"
SHIFT = 0.44
DIFF = 30
NEAR = 25


def tile_data():
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "tiles_dump" / "*" / "snapshots.jsonl")))
    out = {}
    for line in open(runs[-1]):
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = (set(d["flags"]), {k: v for k, v in d["props"]}, d["values"])
    geom = comp.read_geometry(str(MEDIA / "tileGeometry.txt"))
    translucent = {k for k, v in geom.items() if v["props"] and v["props"].get("Translucent") == "true"}
    return out, translucent


def predictions(rgba):
    """(plain colours, plain alpha, shifted colours, shifted alpha) with the shifted ones premultiplied-bilinear, sprite frame padded by one row."""
    h, w = rgba.shape[:2]
    pad = np.zeros((h + 2, w, 4), float)
    pad[1:h + 1] = rgba
    alpha = pad[..., 3:4] / 255.0
    pre = np.concatenate([pad[..., :3] * alpha, alpha], axis=2)
    moved = shift_down(pre, SHIFT)
    a = moved[..., 3:4]
    col = np.where(a > 1e-6, moved[..., :3] / np.maximum(a, 1e-6), 0)
    return pad[..., :3], pad[..., 3], col, a[..., 0] * 255


def vote(img, rgba, left, top):
    h, w = rgba.shape[:2]
    c0, a0, c1, a1 = predictions(rgba)
    top -= 1
    if left < 0 or top < 0 or left + w > img.shape[1] or top + h + 2 > img.shape[0]:
        return 0, 0
    frame = img[top:top + h + 2, left:left + w]
    ok = (a0 >= 254) & (a1 >= 254) & (np.abs(c0 - c1).sum(2) > DIFF)
    d0, d1 = np.abs(frame - c0).sum(2), np.abs(frame - c1).sum(2)
    to_shift = ok & (d1 + NEAR < d0)
    to_plain = ok & (d0 + NEAR < d1)
    return int(to_shift.sum()), int(to_plain.sum())


def object_class(name, listing, tiles, translucent):
    alpha = listing.split("#")[0].split(":")
    if len(alpha) > 2 and (float(alpha[1]) < 1.0 or float(alpha[2]) < 1.0):
        return "fading"
    m = re.match(r"(.*)_(\d+)$", name)
    if m and (m.group(1), int(m.group(2)) % 8, int(m.group(2)) // 8) in translucent:
        return "geometry Translucent"
    flags = tiles.get(name, (set(),))[0]
    if flags & {"windowW", "windowN"}:
        return "window"
    if flags & {"doorW", "doorN"}:
        return "door"
    return "other"


def family(name):
    return re.sub(r"_\d+$", "", name)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("run")
    ap.add_argument("shots", nargs="*")
    ap.add_argument("--min-votes", type=int, default=25)
    ap.add_argument("--by", default="family", choices=["sprite", "family"])
    args = ap.parse_args()
    run, sprites = Run(args.run), Sprites()
    tiles, translucent = tile_data()
    shots = args.shots or [n for n in run.sidecars if run.sidecars[n].get("visibility") and "squares" in run.sidecars[n]["visibility"]]
    per = collections.defaultdict(lambda: collections.Counter())
    classes = collections.defaultdict(lambda: collections.Counter())
    for shot in shots:
        side = run.sidecars[shot]
        cam = side["projection"]["camera"]
        img = scene_picture(run.image(shot))
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            if z != 0:
                continue
            cx, cy = 64 * (x - y) - cam["offX"], 32 * (x + y) - cam["offY"]
            for o in objs.split("|"):
                name = o.split(":")[0]
                if name.startswith(("floors_", "blends_")) or name == "WorldInventoryItem":
                    continue
                tex = sprites.get(name)
                if tex is None:
                    continue
                rgba, ox, oy, _, _ = tex
                s, p = vote(img, rgba, int(round(cx - 64 + ox)), int(round(cy - 192 + oy)))
                if s + p < args.min_votes:
                    continue
                key = name if args.by == "sprite" else family(name)
                kind = "shifted" if s >= 0.8 * (s + p) else ("plain" if s <= 0.2 * (s + p) else "unclear")
                classes[object_class(name, o, tiles, translucent)][kind] += 1
                per[key][kind] += 1
                per[key]["votes_shift"] += s
                per[key]["votes_plain"] += p
    print(f"{'sprite or family':<44}{'shifted':>8}{'plain':>7}{'unclear':>8}  translucent  flags / properties of the first sprite")
    totals = collections.Counter()
    for key in sorted(per, key=lambda k: (-per[k]["shifted"], k)):
        c = per[key]
        first = key if key in tiles else next((n for n in tiles if family(n) == key), None)
        meta = ""
        trans = "-"
        if first:
            flags, props, _ = tiles[first]
            m = re.match(r"(.*)_(\d+)$", first)
            trans = "yes" if (m.group(1), int(m.group(2)) % 8, int(m.group(2)) // 8) in translucent else "no"
            meta = ",".join(sorted(flags))[:60] + " | " + ",".join(sorted(props))[:70]
        print(f"{key:<44}{c['shifted']:>8}{c['plain']:>7}{c['unclear']:>8}  {trans:<11}  {meta}")
        totals.update({k: c[k] for k in ("shifted", "plain", "unclear")})
    print("instances:", dict(totals))
    print("\nby class (class rule: alpha or target alpha below 1; else geometry Translucent; else window; else door; else other)")
    for cls in ("fading", "geometry Translucent", "window", "door", "other"):
        c = classes[cls]
        print(f"  {cls:<22}shifted {c['shifted']:>4}  plain {c['plain']:>4}  unclear {c['unclear']:>4}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
