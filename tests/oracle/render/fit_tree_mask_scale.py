#!/usr/bin/env python3
"""Which scale does the see-through picture have at each zoom (spec tree-fade.md TF5)?

For the shots of ordinary trees at one zoom (scenes `r_tf_mask*`, `r_tf_zoom_ord`, `r_tf_box*`), the share of clearly faded or clearly whole pixels
that agree with the picture predicted at each scale `kappa` (picture texels per window pixel times two: 1 is a picture fixed in window pixels,
the zoom factor a picture fixed in world units):

    fit_tree_mask_scale.py RUN SCENE [SCENE...] [--table-from RUN:SCENE]
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import Run, Sprites  # noqa: E402
import check_tree_fade as T  # noqa: E402
import check_tree_mask as M  # noqa: E402

KAPPAS = (0.25, 0.4, 0.5, 0.6, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0, 2.5)


def shots(run, scene, sprites, table_from):
    """(zoom, x, y, faded) for every clear pixel of every flagged-place shot of a scene."""
    ref = Run(table_from.split(":")[0]) if table_from else None
    tables = {}
    for phase in sorted(T.phases_of(run, scene)):
        info = T.parse(phase)
        if not info or info[1] < 0 or info[2] < 0:
            continue
        kind, dx, dy, zoom = info
        bg_key = f"{scene}__bg" if zoom == 1.0 else f"{scene}__z{int(zoom * 100):03d}_bg"
        if not (run.dir / f"{bg_key}.png").exists():
            continue
        bg = run.image(bg_key)
        if (kind, zoom) not in tables:
            tables[(kind, zoom)] = (T.colour_table(ref, table_from.split(":")[1], kind, ref.image(f"{table_from.split(':')[1]}__bg")) if ref
                                    else M.whole_table(run, sprites, scene, kind, zoom, bg))
        table = tables[(kind, zoom)]
        x, y, rgb = M.inner_pixels(sprites, T.TREE_SPRITES[kind], dx, dy, zoom)
        colour = np.stack([[table[c].get(int(v), np.nan) for v in rgb[:, c]] for c in range(3)], axis=1)
        frame = run.image(f"{scene}__{phase}")
        d_tree, d_seen = colour - bg[y, x], frame[y, x] - bg[y, x]
        den = (d_tree * d_tree).sum(axis=1)
        good = np.isfinite(den) & (den >= T.MIN_CONTRAST ** 2 / 3)
        alpha = (d_seen * d_tree).sum(axis=1)[good] / den[good]
        x, y = x[good], y[good]
        clear = ((alpha >= M.COVERED_BELOW) & (alpha < M.FADED_BELOW)) | (alpha > M.WHOLE_ABOVE)
        if clear.sum() >= 200:
            yield zoom, phase, x[clear], y[clear], alpha[clear] < M.FADED_BELOW


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("scenes", nargs="+")
    ap.add_argument("--table-from")
    a = ap.parse_args()
    run, sprites, mask = Run(a.run), Sprites(), M.load_mask()
    by_zoom = {}
    for scene in a.scenes:
        for zoom, phase, x, y, faded in shots(run, scene, sprites, a.table_from):
            by_zoom.setdefault(zoom, []).append((phase, x, y, faded))
    for zoom, items in sorted(by_zoom.items()):
        row = []
        for kappa in KAPPAS:
            ok = n = 0
            for _, x, y, faded in items:
                ok += (M.predict(mask, x, y, kappa) == faded).sum()
                n += faded.size
            row.append(f"{kappa:g}:{ok / n:.3f}")
        print(f"zoom {zoom:g} ({sum(i[3].size for i in items)} pixels, {len(items)} shots): " + "  ".join(row))


if __name__ == "__main__":
    main()
