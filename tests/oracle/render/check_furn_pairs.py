#!/usr/bin/env python3
"""Which of two furniture pieces on neighbouring squares is on top where their pictures overlap (spec/render/objects.md D1 to D4).

    python3 tests/oracle/render/check_furn_pairs.py RUN [--scene r_furn_pairs] [--ours DIR]

Scene r_furn_pairs (tools/oracle/screen_scenes/make_render_scenes.py): frames `alone_<sprite>` (one sprite on the reference square) and
`<key>_<dx>_<dy>` (sprite A on the reference square, sprite B at the offset square). B's pixels at the offset square are the
`alone_B` frame shifted by the exact projection offset (64 (dx - dy), 32 (dx + dy)). In every pixel where both are opaque and of
different colour the pair frame shows one of them; the one nearer in colour is the winner. Printed per frame: the share of overlap
pixels in which B is on top, and the prediction of the painter-order model (the sprite whose square comes later in the order
y, then x, is on top, B on top when dy > 0 or dy = 0 and dx > 0; for a tie of squares the later added). With --ours DIR the same
numbers are printed for our frames, which must have the same names.
"""
import argparse
import sys

import numpy as np
from PIL import Image

from common import GOLDEN

MIN_OVERLAP = 30
MARGIN = 60          # sum of channel differences by which the winner's colour must be nearer than the loser's


def load(dirpath, name):
    return np.asarray(Image.open(dirpath / f"{name}.png").convert("RGB")).astype(np.int32)


def shifted(img, dx, dy):
    """The picture moved by (dx, dy) pixels; uncovered pixels are -1000."""
    out = np.full_like(img, -1000)
    h, w = img.shape[:2]
    sx0, sx1 = max(0, -dx), min(w, w - dx)
    sy0, sy1 = max(0, -dy), min(h, h - dy)
    out[sy0 + dy:sy1 + dy, sx0 + dx:sx1 + dx] = img[sy0:sy1, sx0:sx1]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--ours")
    ap.add_argument("--scene", default="r_furn_pairs")
    args = ap.parse_args()
    sys.path.insert(0, str(GOLDEN.parents[2] / "tools" / "oracle" / "screen_scenes"))
    import make_render_scenes as m   # the pair table

    run_dir = GOLDEN / args.run
    dirs = [("stock", run_dir)] + ([("ours", __import__("pathlib").Path(args.ours))] if args.ours else [])
    base = {tag: load(d, f"{args.scene}__base") for tag, d in dirs}
    print(f"{'pair':<12}{'dx':>3}{'dy':>3}  overlap  " + "  ".join(f"B on top ({tag})" for tag, _ in dirs) + "   painter model")
    totals = {tag: [0, 0] for tag, _ in dirs}
    for key, (a, b, _) in m.FURN_PAIRS.items():
        for dx in range(-m.FURN_RANGE, m.FURN_RANGE + 1):
            for dy in range(-m.FURN_RANGE, m.FURN_RANGE + 1):
                if (dx, dy) == (0, 0):
                    continue
                cells = []
                predicted = 1 if (dy > 0 or (dy == 0 and dx > 0)) else 0
                for tag, d in dirs:
                    try:
                        pair = load(d, f"{args.scene}__{key}_{dx:+d}_{dy:+d}")
                        a_img = load(d, f"{args.scene}__alone_{a}")
                        b_img = load(d, f"{args.scene}__alone_{b}")
                    except FileNotFoundError:
                        cells.append("missing")
                        continue
                    b_img_abs = shifted(b_img, 64 * (dx - dy), 32 * (dx + dy))
                    a_changed = np.abs(a_img - base[tag]).max(axis=2) > 24
                    b_changed = (np.abs(b_img_abs - base[tag]).max(axis=2) > 24) & (b_img_abs[..., 0] > -500)
                    overlap = a_changed & b_changed
                    da = np.abs(pair - a_img).sum(axis=2)
                    db = np.abs(pair - b_img_abs).sum(axis=2)
                    differ = np.abs(a_img - b_img_abs).sum(axis=2) > 2 * MARGIN
                    sel = overlap & differ & (np.abs(da - db) > MARGIN)
                    n = int(sel.sum())
                    if n < MIN_OVERLAP:
                        cells.append(f"{n:>4} px, too few")
                        continue
                    b_top = int((db < da)[sel].sum())
                    cells.append(f"{n:>4} px, {b_top / n:5.2f}")
                    totals[tag][0] += int(round(b_top)) if predicted == 1 else n - b_top
                    totals[tag][1] += n
                print(f"{key:<12}{dx:>+3d}{dy:>+3d}  " + "  ".join(f"{c:<22}" for c in cells) + f"   B on top: {'yes' if predicted else 'no'}")
    for tag, (ok, n) in totals.items():
        print(f"{tag}: pixels agreeing with the painter-order model {ok} of {n} ({100 * ok / max(n, 1):.1f} percent)")


if __name__ == "__main__":
    main()
