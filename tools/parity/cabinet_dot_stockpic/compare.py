#!/usr/bin/env python3
"""Gate of the dot on the green upper wall cabinets (queue task BUG-CABINET-DOT): our picture against the stock's at the six places where a depth-picture texel of the upper-cabinet
sprite holds grey 0 (the 2 by 2 texels of the shared depth cell that are the knob tip). Python 3.11+, Pillow and numpy.

    python3 tools/parity/cabinet_dot_stockpic/compare.py [--stock DIR] [--ours DIR] [--before DIR] [--json OUT]

--stock  the screens oracle run of the scenes r_cabdot_own_lit (default: the newest `.local/golden/screens/cabdot-own-*`)
--ours   `python3 tools/parity/client_window/window_checks.py cabdot` output (default `.local/ui/ours_today/cabdot`, pictures `shots/cd_<100|050>_<a|b|c>.png`)
--before the same output taken before the change; given, the pixels that differ from it outside the six blocks are counted (other sprites must not change)

Both sides put the camera on the square 10907,10032 at 1280 by 720, so the six blocks are at fixed places: zoom 1 (2 by 2 pixels) at (510,255), (574,223), (638,191); zoom 0.5 (4 by 4) at
(380,151), (508,87), (636,23). Per block and repeat: the largest channel difference over the block's pixels between ours and the stock's first repeat. Pass: at most TOLERANCE of 255
(the stock's repeat spread is 1 of 255 and ours against the stock's door colour differs by 2 to 3 of the world's own lighting; the dot is 104 to 148, so the gate has no room for it).
Exit 0 pass, 1 fail, 3 a picture is missing.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
TOLERANCE = 16
BLOCKS = {"100": [(510, 255, 2), (574, 223, 2), (638, 191, 2)], "050": [(380, 151, 4), (508, 87, 4), (636, 23, 4)]}
REPEATS = "abc"


def load(path):
    return np.array(Image.open(path).convert("RGB")).astype(int)


def newest_stock():
    runs = sorted((ROOT / ".local" / "golden" / "screens").glob("cabdot-own-*"))
    return runs[-1] if runs else None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock")
    ap.add_argument("--ours", default=str(ROOT / ".local" / "ui" / "ours_today" / "cabdot"))
    ap.add_argument("--before")
    ap.add_argument("--json")
    args = ap.parse_args()
    stock_dir = Path(args.stock) if args.stock else newest_stock()
    ours_dir = Path(args.ours)
    try:
        stock = {z: [load(stock_dir / f"r_cabdot_own_lit__z{z}_{r}.png") for r in REPEATS] for z in BLOCKS}
        ours = {z: [load(ours_dir / "shots" / f"cd_{z}_{r}.png") for r in REPEATS] for z in BLOCKS}
        before = {z: [load(Path(args.before) / "shots" / f"cd_{z}_{r}.png") for r in REPEATS] for z in BLOCKS} if args.before else None
    except (OSError, AttributeError) as error:
        print(f"missing picture: {error}")
        return 3
    result, failed = {"tolerance": TOLERANCE, "blocks": [], "stock_dir": str(stock_dir), "ours_dir": str(ours_dir)}, False
    for z, blocks in BLOCKS.items():
        spread = max(int(np.abs(stock[z][0] - stock[z][i]).max()) for i in (1, 2))
        print(f"zoom {z}: stock repeat spread {spread} of 255 over the whole picture")
        for (x, y, n) in blocks:
            for i, r in enumerate(REPEATS):
                o, s = ours[z][i][y:y + n, x:x + n], stock[z][i][y:y + n, x:x + n]
                worst = int(np.abs(o - s).max())
                ok = worst <= TOLERANCE
                failed |= not ok
                print(f"  block ({x},{y}) {n}x{n} repeat {r}: ours mean {o.mean(axis=(0, 1)).round().astype(int).tolist()} stock mean {s.mean(axis=(0, 1)).round().astype(int).tolist()} worst channel difference {worst} {'ok' if ok else 'FAIL'}")
                result["blocks"].append({"zoom": z, "x": x, "y": y, "repeat": r, "worst": worst, "ok": ok})
        if before:
            keep = np.ones(before[z][0].shape[:2], bool)
            for (x, y, n) in blocks:
                keep[y - 1:y + n + 1, x - 1:x + n + 1] = False
            changed = [int(((np.abs(ours[z][i] - before[z][i]).max(axis=2) > 0) & keep).sum()) for i in range(3)]
            print(f"  pixels that differ from the picture before the change outside the blocks (they must be the other grey-0 texels only, to look at): {changed}")
            result.setdefault("changed_outside", {})[z] = changed
    print("PASS" if not failed else "FAIL")
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=1))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
