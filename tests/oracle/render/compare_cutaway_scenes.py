#!/usr/bin/env python3
"""Our offscreen renderer against the stock for the cut-away scenes `ca_*` (spec/render/cutout-audit.md part K): the cut flags square by square and the share of
pixels that differ by more than 24 of 255.

    python3 tests/oracle/render/compare_cutaway_scenes.py RUN [SCENE ...] [--own-sight] [--out DIR] [--no-render] [--sheets]

RUN is a golden screenshot run (`.local/golden/screens/RUN`: ca-g1, ca-g3, ca-g4, ca-g6, ...). The scenes are rendered by `vanilla_offscreen` (release build, profile faithful,
offscreen, no window, no audio) with the stock's could-see and can-see flags (`--stock-sight RUN`; `--own-sight` uses our own sight instead) and the doors as the stock
listing of each shot has them (`scene_door_states.py`). Output goes to `.local/engine/cutaway/RUN` unless `--out` says otherwise. With `--no-render` the pictures
already there are compared. `--sheets` writes stock | ours | difference sheets to `<out>/sheets/`.
Prints one line per scene: stock flags, our flags, squares only the stock has, squares only we have, squares with other bits, the share of pixels that differ.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"
OFFSCREEN = ROOT / "crates" / "target" / "release" / "examples" / "vanilla_offscreen"
PIXEL_THRESHOLD = 24


def run_folder(run):
    folder = GOLDEN / run
    return folder if folder.exists() else GOLDEN / "discarded" / run


def scene_names(run, wanted):
    names = sorted(p.stem for p in run_folder(run).glob("ca_*.png")) if not wanted else wanted
    return [n for n in names if (run_folder(run) / f"{n}.png").exists()]


def render(run, names, out, own_sight):
    doors = out / "doors"
    subprocess.run([sys.executable, str(ROOT / "tests/oracle/render/scene_door_states.py"), run, str(doors), *names], check=True)
    command = [str(OFFSCREEN), "--out", str(out), "--run-id", f"cutaway-{run}", "--profile", "faithful", "--door-states-dir", str(doors)]
    if not own_sight:
        command += ["--stock-sight", str(run_folder(run))]
    for name in names:
        command += ["--scene", str(ROOT / "tools/oracle/screen_scenes" / f"{name}.json")]
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if done.returncode not in (0, 1):
        sys.exit(done.stderr[-2000:])


def stock_flags(listing):
    fields = listing.get("cut_fields")
    column = fields.index("cutflag") if fields else 3
    return {(r[0], r[1], r[2]): r[column] for r in listing["cuts"] if r[column]}


def our_flags(path):
    return {(r[0], r[1], r[2]): r[3] for r in json.loads(path.read_text())["cuts"] if r[3]}


def compare(run, name, out, sheets):
    stock = json.loads((run_folder(run) / f"{name}.json").read_text())["visibility"]
    stock_cut, our_cut = stock_flags(stock), our_flags(out / f"{name}.squares.json")
    a = np.asarray(Image.open(run_folder(run) / f"{name}.png").convert("RGB")).astype(int)
    b = np.asarray(Image.open(out / f"{name}.png").convert("RGB")).astype(int)
    if a.shape != b.shape:
        return f"{name:<20} size differs {a.shape} {b.shape}"
    difference = np.abs(a - b).max(axis=2)
    share = (difference > PIXEL_THRESHOLD).mean() * 100
    if sheets:
        write_sheet(out / "sheets" / f"{name}.png", a, b, difference)
    only_stock, only_ours = set(stock_cut) - set(our_cut), set(our_cut) - set(stock_cut)
    other_bits = [k for k in set(stock_cut) & set(our_cut) if stock_cut[k] != our_cut[k]]
    return (f"{name:<20} stock {len(stock_cut):>3} ours {len(our_cut):>3} stock-only {len(only_stock):>3} ours-only {len(only_ours):>3} "
            f"bits {len(other_bits):>2} px {share:5.2f}%")


def write_sheet(path, a, b, difference):
    path.parent.mkdir(parents=True, exist_ok=True)
    heat = np.zeros_like(a, dtype=np.uint8)
    heat[..., 0] = np.clip(difference * 4, 0, 255)
    heat[..., 1] = (difference > PIXEL_THRESHOLD) * 255
    sheet = np.concatenate([a.astype(np.uint8), b.astype(np.uint8), heat], axis=1)
    Image.fromarray(sheet).resize((sheet.shape[1] // 2, sheet.shape[0] // 2)).save(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run")
    parser.add_argument("scenes", nargs="*")
    parser.add_argument("--own-sight", action="store_true")
    parser.add_argument("--out")
    parser.add_argument("--no-render", action="store_true")
    parser.add_argument("--sheets", action="store_true")
    args = parser.parse_args()
    out = Path(args.out) if args.out else ROOT / ".local" / "engine" / "cutaway" / args.run
    names = scene_names(args.run, args.scenes)
    if not args.no_render:
        render(args.run, names, out, args.own_sight)
    for name in names:
        print(compare(args.run, name, out, args.sheets))


if __name__ == "__main__":
    main()
