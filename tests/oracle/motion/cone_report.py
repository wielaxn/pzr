#!/usr/bin/env python3
"""Checker of the cone probe (tests/oracle/motion/cone.lua): the vision cone's axis against the body angle and the look vector, per update, and the
near circle and cone width against tiredness.

    python3 tests/oracle/motion/cone_report.py .local/motion/<run>              # all parts
    python3 tests/oracle/motion/cone_report.py .local/motion/<run> --tag turn_run_E_S --every 5

Angles are world angles in degrees, atan2(y, x): 0 = east (+x), 90 = south (+y). The cone axis of an update is fitted to the can-see flags of the
squares 5.0 to 9.3 squares from the player (beyond the near circle) that could be seen: the axis with the fewest wrong squares at the cone's half
angle, the middle of the axes that tie. The half angle comes from the settled flags before the first key (the same fit over the half angle).
Standard library only.
"""
import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

HALF_BLOCK = 9
SIDE = 2 * HALF_BLOCK + 1
R_MIN, R_MAX = 5.0, 9.3
STEP = 0.25


def load(run):
    rows, cs, events = defaultdict(dict), defaultdict(dict), defaultdict(list)
    for line in open(Path(run) / "mod_output.jsonl"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("kind") == "row":
            rows[d["tag"]][d["n"]] = d
        elif d.get("ev") == "cs":
            cs[d["tag"]][d["n"]] = d
        elif d.get("ev"):
            events[d.get("tag")].append(d)
    return rows, cs, events


def squares(c, rmin=R_MIN, rmax=R_MAX):
    """(angle, distance, seen) of the squares of the sample that could be seen, in the ring rmin..rmax around the player."""
    out = []
    px, py = c["x"], c["y"]
    for i, (s, k) in enumerate(zip(c["see"], c["could"])):
        if k != "1":
            continue
        dy, dx = divmod(i, SIDE)
        sx, sy = c["bx"] + dx - HALF_BLOCK + 0.5, c["by"] + dy - HALF_BLOCK + 0.5
        dist = math.hypot(sx - px, sy - py)
        if rmin <= dist <= rmax:
            out.append((math.degrees(math.atan2(sy - py, sx - px)) % 360.0, dist, s == "1"))
    return out


def angdiff(a, b):
    return (a - b + 180.0) % 360.0 - 180.0


def fit_axis(sq, half):
    """The axis (degrees) whose cone of the given half angle has the fewest wrong squares; returns (axis, wrong, tie_width)."""
    best, wrongs = None, []
    steps = int(360 / STEP)
    for i in range(steps):
        th = i * STEP
        w = sum(1 for a, _, seen in sq if (abs(angdiff(a, th)) <= half) != seen)
        wrongs.append(w)
    m = min(wrongs)
    ties = [i * STEP for i, w in enumerate(wrongs) if w == m]
    # the ties form one run (maybe across 0): take the middle of the run
    ref = ties[0]
    rel = [angdiff(t, ref) for t in ties]
    mid = (ref + (min(rel) + max(rel)) / 2.0) % 360.0
    return mid, m, max(rel) - min(rel)


def fit_half(sq, axis):
    """The half angle range (lo, hi) consistent with the flags for a known axis: seen squares all within, unseen all outside."""
    seen = [abs(angdiff(a, axis)) for a, _, s in sq if s]
    unseen = [abs(angdiff(a, axis)) for a, _, s in sq if not s]
    lo = max(seen) if seen else 0.0
    hi = min(unseen) if unseen else 180.0
    return lo, hi


def vec_angle(x, y):
    if x is None or y is None or (abs(x) < 1e-9 and abs(y) < 1e-9):
        return None
    return math.degrees(math.atan2(y, x)) % 360.0


def timeline(tag, rows, cs, events, every, half):
    ev = {e["ev"]: e["n"] for e in events.get(tag, []) if e["ev"] in ("switch", "end", "turn_begin", "aim_begin")}
    t0 = ev.get("switch")
    print(f"== {tag}  (switch at update {t0})")
    print(f"{'n-switch':>8} {'body':>7} {'anim':>7} {'look':>7} {'aim':>7} {'cone':>7} {'wrong':>5} {'cone-body':>9} {'cone-look':>9} {'half_lo':>7} {'half_hi':>7}")
    out = []
    for n in sorted(cs[tag]):
        c = cs[tag][n]
        r = rows[tag].get(n)
        sq = squares(c)
        axis, wrong, tie = fit_axis(sq, half)
        body = r["p"].get("ang") if r else None
        anim = r["p"].get("aa") if r else None
        look = vec_angle(c.get("lx"), c.get("ly"))
        aim = vec_angle(c.get("ax"), c.get("ay"))
        lo, hi = fit_half(sq, axis)
        out.append((n, body, anim, look, aim, axis, wrong, lo, hi))
        if t0 is not None and (n - t0) % every == 0 or t0 is None and n % every == 0:
            f = lambda v: f"{v:7.1f}" if v is not None else "      -"
            d1 = f"{angdiff(axis, body):9.1f}" if body is not None else "        -"
            d2 = f"{angdiff(axis, look):9.1f}" if look is not None else "        -"
            print(f"{n - (t0 or 0):8d} {f(body)} {f(anim)} {f(look)} {f(aim)} {axis:7.1f} {wrong:5d} {d1} {d2} {lo:7.1f} {hi:7.1f}")
    return out, t0


def delays(out, t0, key_index, turn_deg):
    """Updates after the switch until the series (index key_index of the tuples) has covered 50 and 90 percent of the turn, and its last value."""
    series = [(n - t0, v[key_index]) for n, *v in [(o[0],) + o[1:] for o in out] if False] if False else []
    series = [(o[0] - t0, o[key_index]) for o in out if o[key_index] is not None and o[0] >= t0]
    if not series:
        return None
    base = None
    for n, v in [(o[0] - t0, o[key_index]) for o in out if o[key_index] is not None and o[0] < t0][-1:]:
        base = v
    if base is None:
        return None
    res = {}
    for frac in (0.1, 0.5, 0.9):
        res[frac] = next((n for n, v in series if abs(angdiff(v, base)) >= frac * turn_deg), None)
    res["end"] = series[-1][1]
    res["base"] = base
    return res


def tired(cs, events):
    print("== tiredness: near circle and cone width")
    print(f"{'fatigue':>7} {'effective':>9} {'detection':>9} {'axis':>6} {'half_lo':>7} {'half_hi':>7} | circle: largest seen / smallest unseen centre distance outside the cone (squares)")
    for tag in sorted(t for t in cs if t.startswith("fat_")):
        n = max(cs[tag])
        c = cs[tag][n]
        e = [x for x in events.get(tag, []) if x["ev"] == "fat"][0]
        sq_far = squares(c, R_MIN, R_MAX)
        # the axis is the look direction (east) here; fit it with the widest cone consistent
        axis, wrong, tie = fit_axis(sq_far, 70.0)
        lo, hi = fit_half(sq_far, axis)
        near = squares(c, 0.5, 5.0)
        outside = [(d, s) for a, d, s in near if abs(angdiff(a, axis)) > hi + 1.0]
        seen_d = max([d for d, s in outside if s], default=0.0)
        unseen_d = min([d for d, s in outside if not s], default=99.0)
        print(f"{e['fatigue']:7.2f} {e['effective'] or 0:9.3f} {e['detection'] or 0:9.3f} {axis:6.1f} {lo:7.1f} {hi:7.1f} | {seen_d:5.2f} / {unseen_d:5.2f}  (wrong {wrong}, outside squares {len(outside)})")


def circle(cs, events):
    """Near circle against tiredness from tests/oracle/motion/cone_circle.lua: per fatigue level the largest centre distance seen and the smallest not seen,
    among the squares that could be seen and lie outside the cone (more than the half angle + 3 degrees from the look vector)."""
    print("== near circle against tiredness (distances from the player's exact place to the square's centre)")
    print(f"{'fatigue':>7} {'effective':>9} {'detection':>9} {'half':>6} | {'seen max':>8} {'unseen min':>10} {'samples':>7}  per facing: seen max / unseen min")
    levels = defaultdict(list)
    for tag in cs:
        if tag.startswith("circ_"):
            _, f, face, _ = tag.split("_")
            levels[float(f)].append((face, tag))
    eff = {e["fatigue"]: e for t in events.values() for e in t if e.get("ev") == "fat"}
    for f in sorted(levels):
        seen_all, un_all, per = [], [], defaultdict(lambda: ([], []))
        halves = []
        for face, tag in levels[f]:
            n = max(cs[tag])
            c = cs[tag][n]
            look = vec_angle(c["lx"], c["ly"])
            far = squares(c, 5.0, 9.3)
            lo, hi = fit_half(far, look)
            halves.append((lo + hi) / 2)
            for a, d, s in squares(c, 0.0, 5.0):
                if d < 0.4 or abs(angdiff(a, look)) <= hi + 3.0:
                    continue
                (seen_all if s else un_all).append(d)
                per[face][0 if s else 1].append(d)
        e = eff.get(f, {})
        faces = "  ".join(f"{k}: {max(v[0], default=0):.2f} / {min(v[1], default=99):.2f}" for k, v in sorted(per.items()))
        print(f"{f:7.3f} {e.get('effective') or 0:9.3f} {e.get('detection') or 0:9.3f} {sum(halves) / len(halves):6.1f} | {max(seen_all, default=0):8.3f} {min(un_all, default=99):10.3f} {len(levels[f]):7d}  {faces}")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("run")
    ap.add_argument("--tag")
    ap.add_argument("--every", type=int, default=10)
    ap.add_argument("--half", type=float, default=74.7)
    ap.add_argument("--part", choices=("turn", "aim", "tired", "all"), default="all")
    ap.add_argument("--circle", action="store_true", help="the run of cone_circle.lua: the near circle against tiredness")
    a = ap.parse_args()
    rows, cs, events = load(a.run)
    if a.circle:
        circle(cs, events)
        return 0
    tags = [a.tag] if a.tag else sorted(t for t in cs if t.startswith(("turn_", "aim_")))
    if a.part in ("turn", "aim", "all"):
        for tag in tags:
            if a.part == "turn" and not tag.startswith("turn_") or a.part == "aim" and not tag.startswith("aim_"):
                continue
            out, t0 = timeline(tag, rows, cs, events, a.every, a.half)
            if t0 is not None:
                turn = 90.0 if tag.endswith("_S") and "E_S" in tag else 180.0 if "E_W" in tag else 90.0
                for name, idx in (("body", 1), ("look", 3), ("cone", 5)):
                    d = delays(out, t0, idx, turn)
                    print(f"   {name}: {d}")
    if a.part in ("tired", "all"):
        tired(cs, events)


if __name__ == "__main__":
    sys.exit(main())
