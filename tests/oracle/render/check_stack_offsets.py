#!/usr/bin/env python3
"""Render height offsets of stacked objects (spec/render/objects.md, rule P2), against the offsets the stock client reports.

    python3 tests/oracle/render/check_stack_offsets.py RUN [SCENE...]
    python3 tests/oracle/render/check_stack_offsets.py RUN [SCENE...] --other OURS_DIR
    python3 tests/oracle/render/check_stack_offsets.py RUN [SCENE...] --pixels OURS_DIR

With `--other` the offsets our renderer reports (`<scene>.squares.json`, key `lifts`, the height offset of every object of a square in list order)
are compared with the stock's own `ry` of the same objects, square by square; squares whose object lists differ (items, erosion, content the map does
not hold) are counted apart and left out. Prints how many nonzero stock offsets ours reproduces and the pixel error (2 per unit) of the others.

Needs a run recorded with the scene key objinfo (r_int_*): each object lists `sf` (the Surface its sprite holds on the client, the
tile definition's value or the tileGeometry.txt override) and `ry` (the render height offset the game gives it). The prediction walks
each square's objects in order: an object that is a table (IsTable, not a counter top) or a table top (IsTableTop) gets
  offset = (offset of the table before it + that table's Surface) - own Surface      when a table came before it
  offset = - own Surface                                                              otherwise
where own Surface is the object's Surface only when it has IsSurfaceOffset (else 0); an object with IsTable becomes the table for
those after it. The tile properties come from the newest local tiles_dump golden. Prints agreement over all objects.
"""
import json
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"


def props():
    runs = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("*/snapshots.jsonl"))
    out = {}
    for line in runs[-1].read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = {k for k, _ in d["props"]}
    return out


def stock_objects(objs, pr):
    """(name, ry) of the stock's objects of a square that are tile objects (floor items and unknown sprites are left out)."""
    out = []
    for o in objs.split("|"):
        head, _, extra = o.partition("#")
        name = head.split(":")[0]
        if name == "WorldInventoryItem" or name not in pr:
            continue
        kv = dict(p.split("=", 1) for p in extra.split(";") if "=" in p)
        out.append((name, float(kv.get("ry", 0))))
    return out


def count_ours(run, scenes, ours_dir):
    """(objects compared, nonzero stock offsets, of them reproduced, objects that differ), silently; `run` is the golden run folder."""
    return compare_with_ours(run, scenes, ours_dir, quiet=True)


def compare_with_ours(run, scenes, ours_dir, quiet=False):
    pr = props()
    nonzero = reproduced = compared = other = 0
    wrong = []
    for scene in scenes:
        side = json.loads((run / f"{scene}.json").read_text())
        mine = json.loads((Path(ours_dir) / f"{scene}.squares.json").read_text())
        names = {(x, y, z): [o.split("+")[0] for o in text.split("|")] if text else [] for x, y, z, text in mine["squares"]}
        lifts = {(x, y, z): [int(v) for v in text.split("|")] if text else [] for x, y, z, text in mine["lifts"]}
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            stock = stock_objects(objs, pr)
            ours = list(zip(names.get((x, y, z), []), lifts.get((x, y, z), [])))
            if [n for n, _ in stock] != [n for n, _ in ours if n in pr]:
                other += 1
                continue
            ours = [(n, v) for n, v in ours if n in pr]
            for (name, want), (_, got) in zip(stock, ours):
                compared += 1
                if want != 0:
                    nonzero += 1
                    reproduced += got == want
                if got != want:
                    wrong.append((scene, x, y, name, want, got))
    if quiet:
        return compared, nonzero, reproduced, len(wrong)
    print(f"{compared} objects compared (squares with another object list left out: {other}); of {nonzero} nonzero stock offsets {reproduced} reproduced;"
          f" {len(wrong)} objects differ (largest error {max((abs(w[4] - w[5]) * 2 for w in wrong), default=0):.0f} px)")
    for w in wrong[:15]:
        print("  differs:", w)
    return not wrong


def pixel_alignment(run_id, scenes, ours_dir):
    """Per object the stock lifts (`ry` not 0): the best whole-pixel shift between the stock frame and ours over the sprite's opaque pixels
    (the sprite drawn at its S1 position moved up by 2 ry). Both frames pass the same final pass, so a lift of ours that is right gives shift (0, 0)."""
    from PIL import Image, ImageFilter
    from common import Run, Sprites
    sprites = Sprites()
    stock_run = Run(run_id)
    rows = []
    for scene in scenes:
        side = stock_run.sidecars[scene]
        cam = side["projection"]["camera"]
        stock = stock_run.image(scene).astype(float)
        ours = np.asarray(Image.open(Path(ours_dir) / f"{scene}.png").convert("RGB")).astype(float)
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            if z != 0:
                continue
            for o in objs.split("|"):
                head, _, extra = o.partition("#")
                name = head.split(":")[0]
                kv = dict(p.split("=", 1) for p in extra.split(";") if "=" in p)
                ry = float(kv.get("ry", 0))
                tex = sprites.get(name) if ry != 0 else None
                if tex is None:
                    continue
                rgba, ox, oy, _, _ = tex
                mask = np.asarray(Image.fromarray(((rgba[..., 3] == 255) * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(5))) > 0
                if mask.sum() < 30:
                    continue
                h, w = rgba.shape[:2]
                left = int(round(64 * (x - y) - cam["offX"] - 64 + ox))
                top = int(round(32 * (x + y) - cam["offY"] - 192 + oy - 2 * ry))
                errors = {}
                for sy in range(-3, 4):
                    for sx in range(-3, 4):
                        x0, y0 = left + sx, top + sy
                        if x0 < 0 or y0 < 0 or x0 + w > stock.shape[1] or y0 + h > stock.shape[0]:
                            continue
                        diff = np.abs(stock[y0:y0 + h, x0:x0 + w] - ours[top:top + h, left:left + w]).max(axis=2)[mask]
                        errors[(sx, sy)] = float(np.median(diff))
                if errors:
                    best = min(errors, key=errors.get)
                    rows.append((scene, name, f"{x},{y}", ry, best, errors[best], errors.get((0, 0))))
    return rows


def print_alignment(rows):
    print(f"{'scene':<16}{'sprite':<44}{'square':<13}{'ry':>4}  best shift  err  err at 0")
    for scene, name, square, ry, best, err, err0 in rows:
        print(f"{scene:<16}{name:<44}{square:<13}{ry:>4.0f}  {str(best):<10}{err:>5.1f} {err0:>6.1f}")
    visible = [r for r in rows if r[6] is not None and r[6] < 12]
    off = [r for r in visible if r[4] != (0, 0)]
    print(f"{len(rows)} lifted objects, {len(visible)} clearly visible (error at 0 under 12 of 255), {len(off)} of those not aligned at shift (0, 0)")


def main():
    args = sys.argv[1:]
    if "--pixels" in args:
        i = args.index("--pixels")
        ours_dir = args[i + 1]
        args = args[:i] + args[i + 2:]
        scenes = args[1:] or sorted(p.stem for p in (GOLDEN / args[0]).glob("r_int_*.json") if "items" not in p.stem)
        print_alignment(pixel_alignment(args[0], scenes, ours_dir))
        return
    ours_dir = None
    if "--other" in args:
        i = args.index("--other")
        ours_dir = args[i + 1]
        args = args[:i] + args[i + 2:]
    run = GOLDEN / args[0]
    scenes = args[1:] or sorted(p.stem for p in run.glob("r_int_*.json") if "items" not in p.stem)
    if ours_dir:
        sys.exit(0 if compare_with_ours(run, scenes, ours_dir) else 1)
    pr = props()
    agree = total = nonzero = 0
    bad = []
    for scene in scenes:
        side = json.loads((run / f"{scene}.json").read_text())
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            table = None            # (offset, surface) of the last table on the square
            for o in objs.split("|"):
                head, _, extra = o.partition("#")
                name = head.split(":")[0]
                if name == "WorldInventoryItem" or name not in pr:
                    continue
                kv = dict(p.split("=", 1) for p in extra.split(";") if "=" in p)
                surface = int(float(kv.get("sf", 0)))
                p = pr[name]
                got = float(kv.get("ry", 0))
                want = 0.0
                stackable = ("IsTable" in p and "CounterTop" not in p and "Countertop" not in p) or "IsTableTop" in p
                if stackable:
                    own = surface if "IsSurfaceOffset" in p else 0
                    want = (table[0] + table[1] - own) if table else -own
                if "IsTable" in p:
                    table = (want if stackable else 0.0, surface)
                total += 1
                agree += got == want
                nonzero += got != 0
                if got != want and len(bad) < 10:
                    bad.append((scene, x, y, name, got, want))
    print(f"{agree} of {total} objects have the predicted offset ({nonzero} of them nonzero in the stock)")
    for b in bad:
        print("  differs:", b)


if __name__ == "__main__":
    main()
