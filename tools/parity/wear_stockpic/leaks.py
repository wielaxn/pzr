#!/usr/bin/env python3
"""The leak of a covered garment: how many pixels the stock (and ours) draw of a garment that another one covers (queue BUG-CLOTHING-OVERLAP-STOCK, spec/render/clothing-layers.md).

    python3 tools/parity/wear_stockpic/leaks.py [--stock RUN ...] [--ours DIR] [--scene NAME ...] [--out DIR] [--json FILE] [--report-only] [--self-test]

A scene of `r_wear_layers_*` has a `leaks` key: pairs of states `with` (the covered item and the outer one worn) and `without` (the same, the covered item taken off, the outer one stays).
Each state is shot several times (the scene's cycle repeats). For a pair, on one side:
  cross   the pixels (inside BODY_BOX, over BODY_LEVEL of 255 apart) that differ between a shot of `with` and a shot of `without`, the mean over every such pair of shots;
  noise   the same between two shots of one state (the mean over the pairs of `with` and of `without`): the idle animation cannot be paused, so the body moves a little between shots;
  net     cross - noise: what the covered garment adds to the picture. A shot pair of one state is the stock's own spread; the largest number of any pair is `noise_max`.
  inner   the same three numbers over the pixels at least INNER_MARGIN pixels inside the bodies' union (the edge of the body, which the animation moves, left out).
The stock may be given several runs (--stock, repeatable: the launches of the scene): each launch is measured alone (the stock's idle pose differs between launches) and the leak and flicker of the stock are the mean over the launches, each listed.
The leak is the median `blob` cross (the median, not the mean: a shot in which the stock's idle animation moves a limb further differs by thousands of pixels from every other) (the pixels of the opened difference mask: BLOB_OPENING takes the thin outlines of the body's small moves away, so the stock's noise is 0 to 20); `flicker` is the median `blob` noise (a state shot twice differs: ours flickers where two meshes fight). `ceiling` is the gate of the implementer task: leak at most max(2 x stock leak, stock leak + 150 pixels) and flicker at most the stock's flicker + 150, from the first launch. Python 3.11+, numpy, Pillow.
"""
import argparse
import json
import sys
import tomllib
from itertools import combinations
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare as C  # noqa: E402

ROOT = C.ROOT
SCENE_DIR, GOLDEN, BODY_BOX = C.SCENE_DIR, C.GOLDEN, C.BODY_BOX
BODY_LEVEL = 24                  # channel difference that makes a pixel "different" (the body mask's own level is 12: the shots of one state differ by the animation, so more is asked here)
INNER_MARGIN = 4
INSIDE_MARGIN = 3
BLOB_OPENING = 2                 # the opening (erode then dilate) of the difference mask: thin outlines of an animation move go, a patch of garment stays
CEILING_FACTOR, CEILING_EXTRA = 2.0, 150
SHEET_SCALE = 2


def erode(mask, steps):
    out = mask.copy()
    for _ in range(steps):
        grown = out.copy()
        grown[1:, :] &= out[:-1, :]
        grown[:-1, :] &= out[1:, :]
        grown[:, 1:] &= out[:, :-1]
        grown[:, :-1] &= out[:, 1:]
        out = grown & out
    return out


def dilate(mask, steps):
    out = mask.copy()
    for _ in range(steps):
        grown = out.copy()
        grown[1:, :] |= out[:-1, :]
        grown[:-1, :] |= out[1:, :]
        grown[:, 1:] |= out[:, :-1]
        grown[:, :-1] |= out[:, 1:]
        out = grown
    return out


def opened(mask, steps=BLOB_OPENING):
    """The parts of a mask thicker than about twice `steps` pixels: the thin lines that the body's small moves between two shots draw along its outline are gone."""
    return dilate(erode(mask, steps), steps)


def different(a, b):
    """The pixels of the body box over BODY_LEVEL apart between two frames."""
    return np.abs(C.crop(a) - C.crop(b)).max(axis=2) > BODY_LEVEL


def body_union(a, b, nobody):
    """The pixels either frame shows of the body (the body's mask: C.body_of), or the whole box when the scene has no frame without the body."""
    if nobody is None:
        return np.ones(C.crop(a).shape[:2], dtype=bool)
    return C.body_of(a, nobody)[0] | C.body_of(b, nobody)[0]


def pair_numbers(a, b, nobody, inside=None):
    """(all pixels, inner pixels, difference mask, blob pixels) of one pair of shots; `inside` (a mask of the body box) leaves out everything outside it."""
    union = body_union(a, b, nobody)
    diff = different(a, b) & union
    if inside is not None:
        diff &= inside
    inner = diff & erode(union, INNER_MARGIN)
    return int(diff.sum()), int(inner.sum()), diff, int(opened(diff).sum())


def mean(values):
    return float(np.mean(values)) if len(values) else 0.0


def leak_numbers(withs, withouts, nobody, inside=None):
    """Cross, noise and net of one pair of states on one side: `withs` and `withouts` are lists of frames."""
    cross = [pair_numbers(a, b, nobody, inside) for a in withs for b in withouts]
    noise = [pair_numbers(a, b, nobody, inside) for group in (withs, withouts) for a, b in combinations(group, 2)]
    out = {"shots": [len(withs), len(withouts)]}
    for index, key in ((0, "total"), (1, "inner"), (3, "blob")):
        cross_mean, noise_mean = mean([c[index] for c in cross]), mean([n[index] for n in noise])
        out[key] = {"cross": round(cross_mean, 1), "cross_median": float(np.median([c[index] for c in cross])) if cross else 0.0, "noise_median": float(np.median([n[index] for n in noise])) if noise else 0.0,
                    "cross_min": min((c[index] for c in cross), default=0), "cross_max": max((c[index] for c in cross), default=0), "noise": round(noise_mean, 1),
                    "noise_max": max((n[index] for n in noise), default=0), "net": round(cross_mean - noise_mean, 1)}
    best = max(range(len(cross)), key=lambda i: cross[i][3]) if cross else None
    out["_best_pair"] = (best // len(withouts), best % len(withouts)) if best is not None else None
    out["_cross_diffs"] = [c[2] for c in cross]
    return out


def ceiling(stock_net):
    return max(CEILING_FACTOR * stock_net, stock_net + CEILING_EXTRA)


def frames_of(folder, scene, state):
    """The shots of a state: every phase of the scene with that `state` label whose picture is in the folder."""
    frames = []
    for ph in scene["phases"]:
        if ph.get("state") == state:
            frame = C.load(folder, f"{scene['name']}__{ph['name']}")
            if frame is not None:
                frames.append(frame)
    return frames


def sheet(path, stock, ours, title):
    """Stock | ours, each: shot with, shot without, the pixels that differ (white), at SHEET_SCALE."""
    tiles = []
    for side in (stock, ours):
        if side is None or side["pair"] is None:
            continue
        a, b, mask = side["pair"]
        tiles += [C.crop(a), C.crop(b), np.repeat((mask * 255)[:, :, None], 3, axis=2)]
    if not tiles:
        return
    height, width = tiles[0].shape[0] * SHEET_SCALE, tiles[0].shape[1] * SHEET_SCALE
    canvas = Image.new("RGB", (width * 3, height * (len(tiles) // 3)))
    for index, tile in enumerate(tiles):
        canvas.paste(Image.fromarray(tile.clip(0, 255).astype(np.uint8)).resize((width, height), Image.NEAREST), ((index % 3) * width, (index // 3) * height))
    ImageDraw.Draw(canvas).text((4, 4), f"{title}: row 1 stock, row 2 ours; with | without | differing pixels", fill=(255, 255, 0))
    canvas.save(path)


def states_of(scene):
    """The distinct state labels of a scene, in the order they first appear."""
    seen = []
    for ph in scene["phases"]:
        if ph.get("state") and ph["state"] not in seen:
            seen.append(ph["state"])
    return seen


def montage(scene, stock_dir, ours_dir, path, crop=(0, 0, 0, 0)):
    """One picture per scene to look at: the first shot of every state, the stock's in the top row, ours below; the body box cropped by `crop` (left, top, right, bottom) pixels."""
    rows = []
    for folder in (stock_dir, ours_dir):
        if folder is None:
            continue
        tiles = []
        for state in states_of(scene):
            frames = frames_of(folder, scene, state)
            if frames:
                box = C.crop(frames[0])
                left, top, right, bottom = crop
                tiles.append(box[top:box.shape[0] - bottom, left:box.shape[1] - right])
        if tiles:
            rows.append(tiles)
    if not rows:
        return
    h, w = rows[0][0].shape[:2]
    canvas = Image.new("RGB", (w * max(len(r) for r in rows), h * len(rows)))
    draw = ImageDraw.Draw(canvas)
    for r, tiles in enumerate(rows):
        for c, tile in enumerate(tiles):
            canvas.paste(Image.fromarray(tile.clip(0, 255).astype(np.uint8)), (c * w, r * h))
    for c, state in enumerate(states_of(scene)):
        draw.text((c * w + 3, 3), state, fill=(255, 255, 0))
    canvas.save(path)


def silhouette(frames_of_outer, frames_of_bare, nobody):
    """Where the outer garment is, from its shots against the bare ones: the union of the thick parts of what differs, taken in by INSIDE_MARGIN pixels (the animation's slack)."""
    mask = None
    for a in frames_of_outer:
        for b in frames_of_bare:
            part = opened(different(a, b) & body_union(a, b, nobody))
            mask = part if mask is None else (mask | part)
    return None if mask is None else erode(mask, INSIDE_MARGIN)


def side_result(folders, scene, leak, nobody_of):
    """The numbers of one side over its launches: the pooled shots and, per launch, the net. A leak with `inside` {"outer": state, "against": state} counts only the pixels inside the
    silhouette of the outer garment (the legs that show below a jacket are not a leak of the trousers)."""
    withs, withouts, per_launch, outer, bare = [], [], [], [], []
    for folder in folders:
        w, wo = frames_of(folder, scene, leak["with"]), frames_of(folder, scene, leak["without"])
        if "inside" in leak:
            outer += frames_of(folder, scene, leak["inside"]["outer"])
            bare += frames_of(folder, scene, leak["inside"]["against"])
        withs += w
        withouts += wo
    if not withs or not withouts:
        return None
    inside = silhouette(outer, bare, nobody_of(folders[0])) if "inside" in leak else None
    for folder in folders:
        w, wo = frames_of(folder, scene, leak["with"]), frames_of(folder, scene, leak["without"])
        if w and wo:
            per_launch.append(leak_numbers(w, wo, nobody_of(folder), inside)["blob"]["net"])
    result = leak_numbers(withs, withouts, nobody_of(folders[0]), inside)
    result["net_per_launch"] = per_launch
    if result["_best_pair"] is not None:
        i, j = result["_best_pair"]
        result["pair"] = (withs[i], withouts[j], result["_cross_diffs"][i * len(withouts) + j])
    else:
        result["pair"] = None
    return result


def run(stock_dirs, ours_dir, scene_names, out_dir, pictures=True):
    out_dir.mkdir(parents=True, exist_ok=True)
    report = []
    for name in scene_names:
        scene = json.loads((SCENE_DIR / f"{name}.json").read_text())
        scene["name"] = name
        keyed = bool(scene.get("ours_keys"))

        def stock_nobody(folder, name=name):
            return C.load(folder, f"{name}__nobody")

        def ours_nobody(folder, keyed=keyed):
            return None if keyed else C.load(folder, "nobody")

        if pictures and stock_dirs:
            montage(scene, next((d for d in stock_dirs if (d / f"{name}__nobody.png").exists() or any(d.glob(f"{name}__*.png"))), stock_dirs[0]), ours_dir, out_dir / f"{name}__states.png", crop=(40, 40, 40, 60))
        for leak in scene.get("leaks", []):
            per_launch = [r for r in (side_result([d], scene, leak, stock_nobody) for d in stock_dirs) if r is not None]
            stock = per_launch[0] if per_launch else None
            ours = side_result([ours_dir], scene, leak, ours_nobody) if ours_dir else None
            row = {"scene": name, "leak": leak["name"], "with": leak["with"], "without": leak["without"]}
            for label, side in (("stock", stock), ("ours", ours)):
                row[label] = None if side is None else {k: v for k, v in side.items() if not k.startswith("_") and k != "pair"}
            if stock:
                # a launch is taken alone: the stock's idle pose differs between launches (a woman's most), which would read as a garment
                row["leak_stock_launches"] = [r["blob"]["cross_median"] for r in per_launch]
                row["flicker_stock_launches"] = [r["blob"]["noise_median"] for r in per_launch]
                row["leak_stock"], row["flicker_stock"] = float(np.mean(row["leak_stock_launches"])), float(np.mean(row["flicker_stock_launches"]))
                row["ceiling"], row["flicker_ceiling"] = round(ceiling(row["leak_stock"]), 1), round(row["flicker_stock"] + CEILING_EXTRA, 1)
                if ours:
                    row["leak_ours"], row["flicker_ours"] = ours["blob"]["cross_median"], ours["blob"]["noise_median"]
                    row["ours_within_ceiling"] = row["leak_ours"] <= row["ceiling"] and row["flicker_ours"] <= row["flicker_ceiling"]
            report.append(row)
            sheet(out_dir / f"{name}__{leak['with'].replace('+', '_')}__minus__{leak['without'].replace('+', '_') or 'bare'}.png", stock, ours, f"{name}: {leak['name']}")
    return report


def describe(row):
    def side(s):
        if s is None:
            return "n/a"
        t, i, b = s["total"], s["inner"], s["blob"]
        extra = f" launches {s['net_per_launch']}" if len(s.get("net_per_launch", [])) > 1 else ""
        return (f"BLOB median cross {b['cross_median']:6.0f} mean {b['cross']:7.1f} [{b['cross_min']}..{b['cross_max']}] noise median {b['noise_median']:5.0f} mean {b['noise']:6.1f} max {b['noise_max']:5d} | all net {t['net']:7.1f} (cross {t['cross']:7.1f} noise {t['noise']:6.1f} "
                f"max {t['noise_max']:5d}) | inner net {i['net']:7.1f}{extra}")
    gate = "" if "ours_within_ceiling" not in row else ("  OURS WITHIN" if row["ours_within_ceiling"] else "  OURS OVER")
    short = ""
    if "leak_stock" in row:
        launches = f" (launches {row['leak_stock_launches']})" if len(row["leak_stock_launches"]) > 1 else ""
        short = f"\n      LEAK stock {row['leak_stock']:.0f}{launches}  ours {row.get('leak_ours', float('nan')):.0f}  ceiling {row['ceiling']:.0f} | FLICKER stock {row['flicker_stock']:.0f}  ours {row.get('flicker_ours', float('nan')):.0f}  ceiling {row['flicker_ceiling']:.0f}{gate}"
    return f"  {row['scene']:34s} {row['leak']}\n      stock {side(row['stock'])}\n      ours  {side(row['ours'])}{short}"


def self_test():
    """Equal frames leak nothing; a patch of 100 pixels is found as the net."""
    rng = np.random.default_rng(1)
    base = np.full((720, 1280, 3), 90, dtype=np.int16)
    withs = [base.copy() for _ in range(3)]
    for frame in withs:
        frame[300:310, 600:610] = 200
    withouts = [base.copy() for _ in range(3)]
    found = leak_numbers(withs, withouts, None)
    assert found["total"]["net"] == 100.0 and found["total"]["noise"] == 0.0, found
    noisy = [f + rng.integers(0, 3, f.shape).astype(np.int16) for f in withouts]
    assert leak_numbers(withouts, noisy, None)["total"]["net"] == 0.0
    assert ceiling(40) == 190 and ceiling(500) == 1000
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", action="append", help="a stock run folder under .local/golden/screens (repeatable); default: the runs of tools/parity/wear_stockpic/scenario.toml [layers] stock_runs")
    ap.add_argument("--ours", default=None, help="our pictures (capture_ours.py --out DIR)")
    ap.add_argument("--scene", action="append")
    ap.add_argument("--out", default=str(ROOT / ".local" / "renders" / "wear" / "leaks"))
    ap.add_argument("--json")
    ap.add_argument("--report-only", action="store_true", help="exit 0 whatever ours does (the gate of the implementer task is exit 0 without it)")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    runs = [GOLDEN / r for r in (args.stock or tomllib.loads((HERE / "scenario.toml").read_text())["layers"]["stock_runs"])]
    scenes = args.scene or sorted(p.stem for p in SCENE_DIR.glob("r_wear_layers_*.json"))
    scenes = [s for s in scenes if any((d / f"{s}__nobody.png").exists() for d in runs)]
    report = run([d for d in runs if d.exists()], Path(args.ours) if args.ours else None, scenes, Path(args.out))
    print("\n".join(describe(r) for r in report))
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=1, default=float))
    over = [r for r in report if r.get("ours_within_ceiling") is False]
    print(f"\nrows with a leak or flicker of ours over its ceiling: {len(over)} of {len(report)}")
    return 0 if args.report_only or not over else 1


if __name__ == "__main__":
    sys.exit(main())
