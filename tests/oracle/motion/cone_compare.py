#!/usr/bin/env python3
"""The cone probe's fatigue and circle series on the stock against the same series on our engine (spec/render/vision.md V27, V38, V18).

    cargo test --release -p pz-animation --test look_series      # writes .local/engine/cone_series/fatigue/mod_output.jsonl
    python3 tests/oracle/motion/cone_compare.py STOCK_LOOK_RUN [STOCK_CIRCLE_RUN] [--ours .local/engine/cone_series]

STOCK_LOOK_RUN is a run of cone.lua (`.local/motion/cone-...`; its fat_* series gives the stock's cone widths), STOCK_CIRCLE_RUN a run of
cone_circle.lua. The cone's half angle at the 11 tiredness levels is checked against the law of V27 (within 1 degree), and the near circle's
bracket at the 16 levels against V18. The look angle and the axis of the flags are checked by the Rust tests (`pz-animation` `torso_twist`
and `look_series`, `pz-vision` `look_replay`) against the face probe's own traces. Exit status 0 only when every check holds. Needs numpy.
"""
import argparse
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cone_report as cr  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
HALF_LIMIT = 1.0
STEP = cr.STEP
THETAS = np.arange(int(360 / STEP)) * STEP
FIT_HALF = 74.7
OWN_SQUARE_MAX = 0.58


def fit_axis(sq, half=FIT_HALF):
    """The cone axis with the fewest wrong squares at the half angle; the middle of the tied run (as cone_report.fit_axis, with numpy)."""
    if not sq:
        return None
    angles = np.array([a for a, _, _ in sq])
    seen = np.array([s for _, _, s in sq])
    diff = (angles[None, :] - THETAS[:, None] + 180.0) % 360.0 - 180.0
    wrong = ((np.abs(diff) <= half) != seen[None, :]).sum(axis=1)
    ties = THETAS[wrong == wrong.min()]
    ref = ties[0]
    rel = (ties - ref + 180.0) % 360.0 - 180.0
    return (ref + (rel.min() + rel.max()) / 2.0) % 360.0


def cone_value(f):
    """The cone value of V16 for the tiredness stat f (on foot, nothing else wrong)."""
    return 144.0 - 72.0 * f - (36.0 if f >= 1.0 else 0.0)


def law_half(value):
    """V27: the half angle in degrees of the cone of the given value."""
    return math.degrees(math.acos(1.0688 - value / 180.0))


def half_bracket(c, axis_degrees):
    """The half angles consistent with the flags of a sample for a known axis: (largest angle of a seen square, smallest of an unseen one)."""
    return cr.fit_half(cr.squares(c, cr.R_MIN, cr.R_MAX), axis_degrees)


def width_checks(stock_run, ours_run):
    """The law of V27 must lie in the bracket the flags give for the cone's half angle, widened by the tolerance (the bracket is as wide as the
    squares' angular spacing at 5 to 9 squares; the stock's own fit puts it at a mid that is inside it as well)."""
    _, s_cs, _ = cr.load(stock_run)
    _, o_cs, _ = cr.load(ours_run)
    ok = True
    print(f"\n{'fatigue':>7} {'law':>7} {'stock mid':>9} | {'ours bracket':>15}   (the law of V27 within {HALF_LIMIT} degree of ours' bracket)")
    for tag in sorted(t for t in o_cs if t.startswith("fat_")):
        f = float(tag.split("_")[1])
        c = o_cs[tag][max(o_cs[tag])]
        lo, hi = half_bracket(c, cr.vec_angle(c["lx"], c["ly"]))
        stock = float("nan")
        if tag in s_cs:
            sc = s_cs[tag][max(s_cs[tag])]
            sq = cr.squares(sc, cr.R_MIN, cr.R_MAX)
            slo, shi = cr.fit_half(sq, fit_axis(sq, 70.0))
            stock = (slo + shi) / 2.0
        law = law_half(cone_value(f))
        good = lo - HALF_LIMIT <= law <= hi + HALF_LIMIT
        ok &= good
        print(f"{f:7.2f} {law:7.1f} {stock:9.1f} | {lo:6.1f} to {hi:5.1f}{'' if good else '  <-- the law is outside'}")
    return ok


def circle_brackets(run):
    """Per level: the largest centre distance of a seen square and the smallest of an unseen one among the could-see squares outside the cone."""
    _, cs, _ = cr.load(run)
    levels = {}
    for tag in cs:
        if not tag.startswith("circ_"):
            continue
        _, f, _, _ = tag.split("_")
        n = max(cs[tag])
        c = cs[tag][n]
        look = cr.vec_angle(c["lx"], c["ly"])
        far = cr.squares(c, 5.0, 9.3)
        _, hi = cr.fit_half(far, look)
        seen, unseen = levels.setdefault(float(f), ([], []))
        for a, d, s in cr.squares(c, 0.0, 5.0):
            # the player's own square is always seen and sits at a centre distance of up to 0.57; the table leaves it out
            if d < OWN_SQUARE_MAX or abs(cr.angdiff(a, look)) <= hi + 3.0:
                continue
            (seen if s else unseen).append(d)
    return {f: (max(v[0], default=0.0), min(v[1], default=99.0)) for f, v in levels.items()}


def circle_checks(stock_run, ours_run):
    ours = circle_brackets(ours_run)
    stock = circle_brackets(stock_run) if stock_run else {}
    ok = True
    print(f"\n{'fatigue':>7} {'D(1-e)':>7} | {'stock seen/unseen':>19} | {'ours seen/unseen':>19}   (ours: the radius lies between them)")
    for f in sorted(ours):
        d = 3.5 - f
        e = 2.5 * max(0.0, f - 0.6)
        radius = d * (1 - e)
        s_seen, s_unseen = stock.get(f, (float("nan"), float("nan")))
        o_seen, o_unseen = ours[f]
        # V18's table has a largest seen distance only up to 0.725: from 0.75 the seen squares near the cone are in the cone's near part
        good = radius <= o_unseen + 1e-9 and (f > 0.725 or o_seen <= radius + 1e-9)
        ok &= good
        print(f"{f:7.3f} {radius:7.3f} | {s_seen:8.3f} / {s_unseen:8.3f} | {o_seen:8.3f} / {o_unseen:8.3f}{'' if good else '  <-- the radius is outside'}")
    return ok


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("stock_look")
    ap.add_argument("stock_circle", nargs="?")
    ap.add_argument("--ours", default=str(ROOT / ".local" / "engine" / "cone_series"))
    a = ap.parse_args()
    ours = Path(a.ours)
    ok = width_checks(a.stock_look, ours / "fatigue")
    ok &= circle_checks(a.stock_circle, ours / "fatigue")
    print("\nall checks hold" if ok else "\nA CHECK FAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
