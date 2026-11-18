#!/usr/bin/env python3
"""The colour the stock draws for an outline colour set with setOutlineHighlightCol (shots `oc_*` and `oa_*` of tests/oracle/ui/probes/HL_outline_colours.lua).

    python3 tools/parity/object_highlight_outline/colours.py .local/ui/hl_pane-RUN [--json OUT.json]

For each colour of the sweep the picture with the outline is compared with `oc_off` (the same door without it); the solid colour is the most common colour among the changed pixels
(the outline is two or three whole pixels wide, so the middle of the line is one flat colour). The table gives: the colour as set, the packed answer of getOutlineHighlightCol, the
colour drawn, the number of changed pixels, and for the attached-flag pairs the changed-pixel counts. Python 3.11+, Pillow and numpy.
"""
import argparse
import json
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image

CHANGED = 12
WORLD_TOP, WORLD_LEFT, WORLD_RIGHT, WORLD_BOTTOM = 245, 70, 1100, 640


def load(path):
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int32)


def changed_mask(a, b):
    mask = np.abs(a - b).max(axis=2) > CHANGED
    mask[:WORLD_TOP] = False
    mask[WORLD_BOTTOM:] = False
    mask[:, :WORLD_LEFT] = False
    mask[:, WORLD_RIGHT:] = False
    return mask


def solid(a, mask):
    colours = Counter(map(tuple, a[mask].tolist()))
    return colours.most_common(1)[0] if colours else (None, 0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run", type=Path)
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()
    shots = args.run / "shots"
    rows = {}
    for line in (args.run / "mod_output.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("tag") == "colour":
            rows[row["d"]["i"]] = row["d"]
    base = load(shots / "oc_off.png")
    report = {"colours": [], "attached": {}}
    for i, d in sorted(rows.items()):
        pic = load(shots / f"oc_{i:02d}.png")
        mask = changed_mask(pic, base)
        colour, count = solid(pic, mask)
        report["colours"].append({"set": [d["r"], d["g"], d["b"], d["a"]], "packed": d["packed"], "drawn": colour, "of_pixels": count, "changed": int(mask.sum())})
        print(f"set {d['r']:.2f} {d['g']:.2f} {d['b']:.2f} a={d['a']:.2f}  packed {d['packed'] & 0xffffffff:08x}  drawn {colour}  ({count} of {int(mask.sum())} changed)")
    for kind in ("door", "window"):
        try:
            none, off, on = (load(shots / f"oa_{kind}_{w}.png") for w in ("none", "off", "on"))
        except FileNotFoundError:
            continue
        report["attached"][kind] = {"outline_off_attached": int(changed_mask(off, none).sum()), "outline_on_attached": int(changed_mask(on, none).sum()),
                                    "attached_adds": int(changed_mask(on, off).sum())}
        print(kind, report["attached"][kind])
    if args.json:
        args.json.write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
