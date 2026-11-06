"""Geometric hypotheses for the boundary rule (spec/render/vision.md V23): rays from the player's centre to sample points of the target square against the
solid squares as geometric boxes.  Only for scenes whose blockers are whole squares (solid or blocksight objects), such as r_vis_diag_s.

samples: 'centre' the middle of the target; 'corners' the four corners; 'all' corners and centre; 'any' means a target is seen when one sample ray is clear,
otherwise all sample rays must be clear.  `touch`: a ray that only touches a blocker's boundary is blocked (True) or passes (False).
"""
from fractions import Fraction as F

SAMPLES = {"centre": [(F(1, 2), F(1, 2))], "corners": [(F(0), F(0)), (F(1), F(0)), (F(0), F(1)), (F(1), F(1))],
           "inner": [(F(1, 4), F(1, 4)), (F(3, 4), F(1, 4)), (F(1, 4), F(3, 4)), (F(3, 4), F(3, 4))]}
SAMPLES["all"] = SAMPLES["corners"] + SAMPLES["centre"]
SAMPLES["inner5"] = SAMPLES["inner"] + SAMPLES["centre"]


def segment_hits_box(p, q, box, touch):
    """Does the segment p to q meet the box (x0, y0, x1, y1)? Interior only unless touch."""
    (x0, y0, x1, y1) = box
    t0, t1 = F(0), F(1)
    dx, dy = q[0] - p[0], q[1] - p[1]
    for (d, lo, hi, s) in ((dx, x0, x1, p[0]), (dy, y0, y1, p[1])):
        if d == 0:
            if (s < lo or s > hi) if touch else (s <= lo or s >= hi):
                return False
        else:
            a, b = (lo - s) / d, (hi - s) / d
            if a > b:
                a, b = b, a
            t0, t1 = max(t0, a), min(t1, b)
    return (t0 <= t1) if touch else (t0 < t1)


def visible(player, target, blockers, samples="centre", mode="all", touch=False):
    start = (F(player[0]) + F(1, 2), F(player[1]) + F(1, 2))
    results = []
    for (u, v) in SAMPLES[samples]:
        end = (F(target[0]) + u, F(target[1]) + v)
        clear = True
        for b in blockers:
            if b == target or b == player:
                continue
            if segment_hits_box(start, end, (F(b[0]), F(b[1]), F(b[0] + 1), F(b[1] + 1)), touch):
                clear = False
                break
        results.append(clear)
    return any(results) if mode == "any" else all(results)
