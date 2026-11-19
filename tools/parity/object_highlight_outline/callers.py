#!/usr/bin/env python3
"""Numbers of the highlight probes H2, H4(b), H6 and H8 (tests/oracle/ui/probes/HL_callers.lua; spec/QUESTIONS.md "OBJ-HIGHLIGHT callers").

    python3 tools/parity/object_highlight_outline/callers.py RUN_FOLDER [--part h2|h4|h6|h8|all]

h2: the rows of the one-argument setters (the four players' flags frame by frame).  h4: the world menu on a corpse (the pointer scan).
h6, h8: the pictures `hc_<case>_off` and `hc_<case>_on` of the run: the pixels that changed (a channel moved by more than 12 of 255) in the whole picture and in a box of 160 pixels round
the object's screen point, the bounding box of the change, the mean per-channel change over the changed pixels, and for h8 how much of the curtain's changed pixels lie inside the window's.
Needs numpy and PIL (the repository's python has both).
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

THRESHOLD = 12
BOX = 160


def rows_of(folder, tag):
    out = []
    with open(Path(folder) / "mod_output.jsonl") as f:
        for line in f:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("tag") == tag or r.get("ev") == tag:
                out.append(r)
    return out


def probe_rows(folder, tag):
    out = []
    with open(Path(folder) / "mod_output.jsonl") as f:
        for line in f:
            try:
                r = json.loads(line)
            except ValueError:
                continue
            if r.get("kind") == "probe" and r.get("tag") == tag:
                out.append(r)
    return out


def h2(folder):
    for r in probe_rows(folder, "h2"):
        d = r.get("data", r)
        print(f"{d['case']:<46} before on {d['before_on']} att {d['before_att']} any {d['before_any']}")
        for i, frame in enumerate(d["series"].split(" ; ")):
            print(f"    frame {i}: on/att/any/highlighted = {frame}")
        if d.get("err"):
            print("    ERROR", d["err"])


def h4(folder):
    for r in probe_rows(folder, "h4_corpse"):
        d = r.get("data", r)
        print({k: v for k, v in d.items()})


def load(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(np.int16)


def change(off, on):
    diff = np.abs(on - off).max(axis=2)
    mask = diff > THRESHOLD
    return diff, mask


def summarize(name, off, on, point):
    diff, mask = change(off, on)
    n = int(mask.sum())
    if n == 0:
        print(f"{name:<28} changed 0")
        return mask
    ys, xs = np.where(mask)
    delta = (on - off)[mask].mean(axis=0)
    inbox = 0
    if point:
        x, y = point
        inbox = int(mask[max(0, int(y) - BOX):int(y) + BOX, max(0, int(x) - BOX):int(x) + BOX].sum())
    print(f"{name:<28} changed {n:>6}  in box {inbox:>6}  bbox x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()}  mean change r,g,b {delta[0]:+.1f} {delta[1]:+.1f} {delta[2]:+.1f}")
    return mask


def pairs(folder, rows, tags):
    shots = Path(folder) / "shots"
    masks = {}
    for tag in tags:
        off, on = shots / f"hc_{tag}_off.png", shots / f"hc_{tag}_on.png"
        if not off.exists() or not on.exists():
            print(f"{tag:<28} no pictures")
            continue
        pt = None
        masks[tag] = summarize(tag, load(off), load(on), pt)
    return masks


def h6(folder):
    for r in probe_rows(folder, "h6"):
        print({k: v for k, v in r.get("data", r).items()})
    masks = pairs(folder, None, ["h6_remembered", "h6_unseen"])
    return masks


def h8(folder):
    for r in probe_rows(folder, "h8"):
        print({k: v for k, v in r.get("data", r).items()})
    masks = pairs(folder, None, ["h8_with_window", "h8_with_curtain", "h8_without_window"])
    w, c = masks.get("h8_with_window"), masks.get("h8_with_curtain")
    if w is not None and c is not None and c.sum():
        inside = int((w & c).sum())
        print(f"curtain's changed pixels inside the window's: {inside}/{int(c.sum())}; window's own changed pixels outside the curtain's: {int((w & ~c).sum())}/{int(w.sum())}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folder")
    ap.add_argument("--part", default="all")
    args = ap.parse_args()
    parts = {"h2": h2, "h4": h4, "h6": h6, "h8": h8}
    for n in (parts if args.part == "all" else [args.part]):
        print(f"\n===== {n} =====")
        parts[n](args.folder)


if __name__ == "__main__":
    sys.exit(main())
