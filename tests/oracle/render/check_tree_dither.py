#!/usr/bin/env python3
"""Is the half-way fade of a tree one uniform alpha or a dissolve? Histogram of the solved per-pixel alpha of the shots of `r_tf_slow`.

Same solving as check_tree_slow.py. For every shot prints the tree's fade value, then the share of its in-zone pixels in ten alpha bins.
One uniform alpha is one peak at the fade value; a dissolve is two peaks (near the floor and near 1) mixed in the ratio of the fade value.

    check_tree_dither.py RUN [--table-from RUN:SCENE]
"""
import argparse
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import Run, Sprites  # noqa: E402
import check_tree_fade as T  # noqa: E402
import check_tree_mask as M  # noqa: E402
import check_tree_slow as S  # noqa: E402


def shot_alpha(run, sprites, table, phase, place, scene="r_tf_slow", zoom=1.0):
    bg = run.image(f"{scene}nt__{phase}")
    x, y, rgb = M.inner_pixels(sprites, T.TREE_SPRITES["ord"], place[0], place[1], zoom)
    colour = np.stack([[table[c].get(int(v), np.nan) for v in rgb[:, c]] for c in range(3)], axis=1)
    frame = run.image(f"{scene}__{phase}")
    d_tree, d_seen = colour - bg[y, x], frame[y, x] - bg[y, x]
    den = (d_tree * d_tree).sum(axis=1)
    good = np.isfinite(den) & (den >= T.MIN_CONTRAST ** 2 / 3) & (bg[y, x].sum(axis=1) > 60)
    left, right = int(x.min()) - 40, int(x.max()) + 40
    rows_ok = np.zeros(frame.shape[0], bool)
    for yy in np.unique(y):
        a_, b_ = frame[yy, left:left + 40].sum(), bg[yy, left:left + 40].sum()
        ok = b_ > 0 and 0.97 <= a_ / b_ <= 1.03
        if right <= frame.shape[1]:        # a tree at the window's edge has no ground to check on its right
            c_, d_ = frame[yy, right - 40:right].sum(), bg[yy, right - 40:right].sum()
            ok = ok and d_ > 0 and 0.97 <= c_ / d_ <= 1.03
        rows_ok[yy] = ok
    good &= rows_ok[y]
    alpha = (d_seen * d_tree).sum(axis=1)[good] / den[good]
    return x[good], y[good], alpha


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--table-from", default="tf-grid-1:r_tf_ord")
    ap.add_argument("--scene", default="r_tf_slow")
    ap.add_argument("--zoom", type=float, default=1.0)
    ap.add_argument("--spot", default="4,4", help="the tree's place from the near place; from the far place it is 6 squares less on both axes")
    a = ap.parse_args()
    near = tuple(int(v) for v in a.spot.split(","))
    far = (near[0] - 6, near[1] - 6)
    run, sprites = Run(a.run), Sprites()
    tab_run, tab_scene = a.table_from.split(":")
    tab_ref = Run(tab_run)
    table = T.colour_table(tab_ref, tab_scene, "ord", tab_ref.image(f"{tab_scene}__bg"))
    if a.zoom != 1.0:   # the sprite colours as the picture shows them at this zoom, from the grid run's unfaded frame
        tag = f"z{int(a.zoom * 100):03d}"
        table = M.whole_table(tab_ref, sprites, "r_tf_zoom_ord", "ord", a.zoom, tab_ref.image(f"r_tf_zoom_ord__{tag}_bg"))
    mask = M.load_mask()
    phases = sorted(f.stem.split("__", 1)[1] for f in run.dir.glob(f"{a.scene}__*.png"))
    order = ["rest"] + [f"out_{i:02d}" for i in range(12)] + [f"in_{i:02d}" for i in range(12)]
    series = S.fade_series(run, a.scene)
    edges = np.linspace(-0.05, 1.05, 12)
    print("bins of alpha: " + " ".join(f"{e:5.2f}" for e in edges[:-1]))
    shots = {}
    for idx, phase in enumerate([p for p in order if p in phases]):
        place = near if phase.startswith("out") else far
        px, py, alpha = shot_alpha(run, sprites, table, phase, place, a.scene, a.zoom)
        inzone = M.predict(mask, px, py)
        grab = run.sidecars.get(f"{a.scene}__{phase}", {}).get("grab_ms")
        f_, _ = S.state_at(series.get(idx + 1), int(grab[-1])) if grab else (None, None)
        shots[phase] = (dict(zip(zip(px.tolist(), py.tolist()), alpha.tolist())), f_, inzone)
        hist, _ = np.histogram(alpha, bins=edges)
        print(f"{phase:7s} fade {f_ if f_ is None else round(f_, 3)!s:>6s} n={alpha.size:5d} zone-share(mask)={inzone.mean():.2f} "
              + " ".join(f"{h / max(alpha.size, 1):5.2f}" for h in hist))
    # The zone of the settled shot (fade 0.05): the pixels at alpha under 0.5. For each mid-fade shot of the fade-out, how many pixels sit
    # where that zone puts them: alpha near the fade value inside it, near 1 outside it.
    settled = shots.get("out_05")
    if settled:
        zone = {k: v < 0.5 for k, v in settled[0].items()}
        print("fade-out against the settled zone (share of pixels whose alpha is nearer the fade value than 1 where the settled shot says zone):")
        for phase, (alphas, f_, _) in shots.items():
            if not phase.startswith("out") or f_ is None or f_ < 0.1:
                continue
            keys = [k for k in alphas if k in zone]
            inside = np.array([zone[k] for k in keys])
            seen = np.array([alphas[k] for k in keys])
            nearer_fade = np.abs(seen - f_) < np.abs(seen - 1.0)
            print(f"{phase:7s} fade {f_:.3f} pixels {len(keys):5d} zone {inside.mean():.2f}  agree {np.mean(nearer_fade == inside):.3f}  "
                  f"alpha inside: median {np.median(seen[inside]):.3f}  outside: median {np.median(seen[~inside]) if (~inside).any() else float('nan'):.3f}")


if __name__ == "__main__":
    main()
