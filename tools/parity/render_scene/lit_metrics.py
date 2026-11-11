#!/usr/bin/env python3
"""The owner's lighting metric: ours against the stock, per region, with the renderer's noise floor beside it.

    python3 tools/parity/render_scene/lit_metrics.py --engine DIR --golden RUN [--noise-engine DIR --noise-golden RUN]
                                                     [--shot NAME ...] [--classes DIR] [--json OUT]

For every shot that both folders hold, prints the mean absolute error per channel (R / G / B), the share of pixels whose largest channel
differs by more than 2 levels, and the 99th percentile of the largest channel difference, over the pixels that are lit in either picture
(largest channel above `--lit-min`, default 8) and the same split by region when the engine run holds `<shot>.classes.png` (made by
`vanilla_offscreen --classes`: one grey value per pixel, the kind of the sprite that is drawn there, see CLASS_NAMES). The shares of
pixels that are black in one picture and lit in the other are listed separately: they are errors of the seen region, not of the light.
`--noise-engine` and `--noise-golden` name the same scene with the lighting off in both (the renderer's own difference); its numbers are
printed under each row as the floor the lit numbers are compared with. Pillow and numpy.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
SCREENS = ROOT / ".local" / "golden" / "screens"

# The grey value of the classes image, as `crates/plugins/runtime/renderer/shared/src/logic/lighting/sprite_light.rs` (`SpriteRole`) writes it.
CLASS_STEP = 32
CLASS_NAMES = {0: "background", 1: "floor", 2: "wall", 3: "object", 4: "tree", 5: "ground cover", 6: "lamp glow", 7: "character"}
LEVEL_STEP = 2
EDGE_RADIUS = 1


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(np.int16)


def lit_mask(a, b, lit_min):
    return (a.max(axis=2) > lit_min) | (b.max(axis=2) > lit_min)


def row(ours, stock, mask):
    """MAE per channel, share over LEVEL_STEP, p99 of the largest channel error, pixel count."""
    n = int(mask.sum())
    if n == 0:
        return None
    diff = np.abs(ours - stock)[mask]
    worst = diff.max(axis=1)
    return {
        "pixels": n,
        "mae": [round(float(diff[:, c].mean()), 2) for c in range(3)],
        "over2": round(100.0 * float((worst > LEVEL_STEP).mean()), 1),
        "p99": int(np.percentile(worst, 99)),
        "bias": [round(float((ours - stock)[mask][:, c].mean()), 2) for c in range(3)],
    }


def edge_mask(classes):
    """Pixels whose class differs from a neighbour within EDGE_RADIUS: sprite edges."""
    edge = np.zeros(classes.shape, bool)
    for dy in range(-EDGE_RADIUS, EDGE_RADIUS + 1):
        for dx in range(-EDGE_RADIUS, EDGE_RADIUS + 1):
            shifted = np.roll(np.roll(classes, dy, axis=0), dx, axis=1)
            edge |= shifted != classes
    return edge


def regions(classes):
    if classes is None:
        return {}
    edge = edge_mask(classes)
    out = {}
    for value, name in CLASS_NAMES.items():
        if value:
            out[name] = (classes == value) & ~edge
    out["sprite edges"] = edge & (classes > 0)
    return out


def fmt(r):
    if r is None:
        return "no pixels"
    return (f"{r['pixels']:>8} px  MAE {r['mae'][0]:5.2f} / {r['mae'][1]:5.2f} / {r['mae'][2]:5.2f}   >2 levels {r['over2']:5.1f} %   "
            f"p99 {r['p99']:3d}   bias {r['bias'][0]:+.2f} / {r['bias'][1]:+.2f} / {r['bias'][2]:+.2f}")


def shot_names(engine, golden, wanted):
    names = sorted(p.stem for p in Path(engine).glob("*.png") if not p.stem.endswith(".classes") and (Path(golden) / p.name).exists())
    return [n for n in names if not wanted or n in wanted]


def measure(engine, golden, name, lit_min, classes_dir):
    ours = load(Path(engine) / f"{name}.png")
    stock = load(Path(golden) / f"{name}.png")
    if ours.shape != stock.shape:
        return {"error": f"size {ours.shape} against {stock.shape}"}
    lit = lit_mask(ours, stock, lit_min)
    both = (ours.max(axis=2) > lit_min) & (stock.max(axis=2) > lit_min)
    result = {
        "lit in either": row(ours, stock, lit),
        "lit in both": row(ours, stock, both),
        "black in ours, lit in the stock %": round(100.0 * float(((ours.max(axis=2) <= lit_min) & (stock.max(axis=2) > lit_min)).mean()), 2),
        "lit in ours, black in the stock %": round(100.0 * float(((ours.max(axis=2) > lit_min) & (stock.max(axis=2) <= lit_min)).mean()), 2),
    }
    class_path = Path(classes_dir or engine) / f"{name}.classes.png"
    if class_path.exists():
        classes = (np.asarray(Image.open(class_path).convert("L")).astype(np.int16) + CLASS_STEP // 2) // CLASS_STEP
        for region, region_mask in regions(classes).items():
            result[f"region {region}"] = row(ours, stock, region_mask & both)
    return result


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", required=True)
    ap.add_argument("--golden", required=True, help="a run id under .local/golden/screens or a folder")
    ap.add_argument("--noise-engine")
    ap.add_argument("--noise-golden")
    ap.add_argument("--shot", action="append", default=[])
    ap.add_argument("--noise-shot", help="the shot of the noise run to print beside each shot (default: the same name)")
    ap.add_argument("--classes")
    ap.add_argument("--lit-min", type=int, default=8)
    ap.add_argument("--json")
    args = ap.parse_args()
    golden = args.golden if "/" in args.golden else str(SCREENS / args.golden)
    noise_golden = None
    if args.noise_golden:
        noise_golden = args.noise_golden if "/" in args.noise_golden else str(SCREENS / args.noise_golden)
    report = {}
    for name in shot_names(args.engine, golden, args.shot):
        result = measure(args.engine, golden, name, args.lit_min, args.classes)
        report[name] = result
        print(f"== {name}")
        if "error" in result:
            print("  ", result["error"])
            continue
        for key, value in result.items():
            print(f"  {key:34}", fmt(value) if isinstance(value, dict) or value is None else value)
    if args.noise_engine and noise_golden:
        noise_name = args.noise_shot
        for name in shot_names(args.noise_engine, noise_golden, [noise_name] if noise_name else args.shot):
            result = measure(args.noise_engine, noise_golden, name, args.lit_min, args.classes)
            report[f"noise:{name}"] = result
            print(f"== noise floor {name}")
            for key, value in result.items():
                print(f"  {key:34}", fmt(value) if isinstance(value, dict) or value is None else value)
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
