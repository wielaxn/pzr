#!/usr/bin/env python3
"""Tree fade half way (spec tree-fade.md TF12): the picture of a tree whose fade value is frozen part way by the game's slow motion.

The scene `r_tf_slow` (tools/oracle/screen_scenes/make_render_scenes.py) holds an ordinary tree at (4, 4) of the near place and the game at 1/64
speed; its phases put the hidden player at the far place (the tree is whole), then at the near place (the tree is flagged, its fade value falls
by 0.0225 / 64 a frame), then back. The client mod lists the tree's own fade and crown numbers at every frame of every phase (`fade` lines of
mod_output.jsonl). This script pairs each shot with the numbers of the last frame before it was taken and solves the tree's pixels per
check_tree_fade.py: the share of a pixel's colour change from the background, over the change a whole tree gives.

    check_tree_slow.py RUN [--table-from RUN:SCENE]

Backgrounds: the frames of `r_tf_slownt` (the same scene without the tree, so the same black squares of never-seen ground at the same moments). Prints per shot: the numbers (fade, crown), the median alpha over the pixels of the tree inside the zone, the share of
pixels at alpha under 0.15, the strength of the outline (median darkness of the pixels the outline rule gives 0.9 or more).
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import Run, Sprites  # noqa: E402
import check_tree_fade as T  # noqa: E402
import check_tree_mask as M  # noqa: E402

NEAR = (4, 4)      # the tree's place from the near place
FAR = (-2, -2)     # and from the far place (the player 6 squares south-east of the near place)


def fade_series(run, scene):
    """{phase index: [(ms, fade, crown), ...]} of the first tree row of every `fade` line of the run's client log (mod_output.jsonl, or the scratch
    file of a run still under way)."""
    out = {}
    path = run.dir / "mod_output.jsonl"
    if not path.exists():
        return out
    for line in path.read_text().splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row.get("kind") != "fade" or row.get("scene") != scene:
            continue
        for obj in row["objs"]:
            if len(obj) >= 9 and obj[7] is not None:
                out.setdefault(row["phase"], []).append((int(row["ms"]), obj[7], obj[8]))
    return out


def state_at(series, ms):
    """The (fade, crown) of the tree at time ms, interpolated between the two frames that surround it."""
    if not series:
        return None, None
    before = [r for r in series if r[0] <= ms]
    after = [r for r in series if r[0] >= ms]
    if not before or not after:
        r = series[0] if not before else series[-1]
        return r[1], r[2]
    a, b = before[-1], after[0]
    t = 0.0 if b[0] == a[0] else (ms - a[0]) / (b[0] - a[0])
    return a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("--table-from", default="tf-grid-1:r_tf_ord")
    a = ap.parse_args()
    run, sprites = Run(a.run), Sprites()
    tab_run, tab_scene = a.table_from.split(":")
    tab_ref = Run(tab_run)
    table = T.colour_table(tab_ref, tab_scene, "ord", tab_ref.image(f"{tab_scene}__bg"))
    mask = M.load_mask()
    phases = sorted(f.stem.split("__", 1)[1] for f in run.dir.glob("r_tf_slow__*.png"))
    order = ["rest"] + [f"out_{i:02d}" for i in range(12)] + [f"in_{i:02d}" for i in range(12)]
    series = fade_series(run, "r_tf_slow")
    print(f"{'shot':8s} {'fade':>8s} {'crown':>7s} {'median alpha':>13s} {'share<0.15':>11s} {'pixels':>7s}")
    for idx, phase in enumerate([p for p in order if p in phases]):
        near = phase.startswith("out")
        place = NEAR if near else FAR
        bg = run.image(f"r_tf_slownt__{phase}")       # the same moment of the same scene without the tree: the same black squares
        # the camera of a far shot is the far place's: the tree's pixels are placed from that camera
        dx, dy = place
        x, y, rgb = M.inner_pixels(sprites, T.TREE_SPRITES["ord"], dx, dy, 1.0)
        colour = np.stack([[table[c].get(int(v), np.nan) for v in rgb[:, c]] for c in range(3)], axis=1)
        frame = run.image(f"r_tf_slow__{phase}")
        d_tree, d_seen = colour - bg[y, x], frame[y, x] - bg[y, x]
        den = (d_tree * d_tree).sum(axis=1)
        good = np.isfinite(den) & (den >= T.MIN_CONTRAST ** 2 / 3) & (bg[y, x].sum(axis=1) > 60)
        # the tree blocks sight, so the ground behind it is black in the frame with the tree and not in the one without: keep the rows where the
        # ground beside the tree is as bright in both frames (ratio of the sums 0.97 to 1.03), where the fog of never-seen squares does not reach
        left, right = int(x.min()) - 40, int(x.max()) + 40
        rows_ok = np.zeros(frame.shape[0], bool)
        for yy in np.unique(y):
            a_, b_ = frame[yy, left:left + 40].sum(), bg[yy, left:left + 40].sum()
            c_, d_ = frame[yy, right - 40:right].sum(), bg[yy, right - 40:right].sum()
            rows_ok[yy] = b_ > 0 and d_ > 0 and 0.97 <= a_ / b_ <= 1.03 and 0.97 <= c_ / d_ <= 1.03
        good &= rows_ok[y]
        alpha = (d_seen * d_tree).sum(axis=1)[good] / den[good]
        px, py = x[good], y[good]
        inzone = M.predict(mask, px, py)
        grab = run.sidecars.get(f"r_tf_slow__{phase}", {}).get("grab_ms")
        f_, c_ = state_at(series.get(idx + 1), int(grab[-1])) if grab else (None, None)
        fade = f"{f_:.4f}" if f_ is not None else "?"
        crown = f"{c_:.3f}" if c_ is not None else "?"
        sel = alpha[inzone] if inzone.any() else alpha
        if sel.size == 0:
            print(f"{phase:8s} no clear rows")
            continue
        print(f"{phase:8s} {fade:>8s} {crown:>7s} {np.median(sel):13.4f} {np.mean(sel < 0.15):11.3f} {sel.size:7d}")


if __name__ == "__main__":
    main()
