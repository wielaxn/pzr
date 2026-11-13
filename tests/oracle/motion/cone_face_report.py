#!/usr/bin/env python3
"""Checker of the face probe (tests/oracle/motion/cone_face.lua): which angle the vision cone's axis equals, and with what lag.

    python3 tests/oracle/motion/cone_face_report.py RUN_DIR AGENT_DIR                 # the table of every case
    python3 tests/oracle/motion/cone_face_report.py RUN_DIR AGENT_DIR --tag aimseq_stand --every 5      # one case per update
    python3 tests/oracle/motion/cone_face_report.py RUN_DIR AGENT_DIR --calibrate                       # which update the agent's lines belong to

RUN_DIR is the `.local/motion/<run>` folder of the probe, AGENT_DIR the output folder of the java agent `bonetrace.jar` (`trace.jsonl`).
Angles are world angles in degrees, atan2(y, x): 0 east, 90 south. Everything is put on the clock of the motion mod's update number n: a quantity "at n"
is what a Lua call reads at the start of update n (the world after update n - 1). The agent's lines carry the number the script had set when they
were read; the last line of number k is the world after update k, so it belongs to n = k + 1.
The cone axis of an update is fitted to the can-see flags of the could-see squares 5.0 to 9.3 squares away (the axis with the fewest wrong squares at the
half angle HALF; ties: the middle), as tests/oracle/motion/cone_report.py does. Candidates the axis is compared with, per update:
  look      the Lua look vector                      body      the body angle of the animation player (agent)
  face      body + head bone heading (+ offset)      shoulder  body + shoulder bone heading (+ offset)
  neck, pelvis                                        fwd       the keyed forward direction (Lua)
  pointer   the aim vector (Lua; the pointer's world direction while the aim input is held)
  twist, stwist  body + twist angle, body + shoulder twist angle (the animation player's own numbers)
For each candidate the lag (whole updates, 0 to MAXLAG) with the smallest root mean square difference to the axis, and that difference. The bone candidates
have a constant offset (the pose's own head-to-body offset): the offset is the circular mean of the difference at the best lag and is printed.
Python 3.11+, numpy.
"""
import argparse
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np

HALF_BLOCK = 9
SIDE = 2 * HALF_BLOCK + 1
R_MIN, R_MAX = 5.0, 9.3
HALF = 74.4
GRID = np.arange(0.0, 360.0, 0.5)
MAXLAG = 20
BONES = ["Dummy01", "Bip01", "Bip01_Pelvis", "Bip01_Spine", "Bip01_Spine1", "Bip01_Neck", "Bip01_Head"]
ANGLE_NAMES = ["angle", "targetAngle", "twistAngle", "shoulderTwistAngle", "targetTwistAngle", "maxTwistAngle", "excessTwist", "shoulderTwistWeight",
               "angleStepDelta", "angleTwistDelta"]


def wrap(a):
    return (np.asarray(a, float) + 180.0) % 360.0 - 180.0


def vec_angle(x, y):
    if x is None or y is None or (abs(x) < 1e-9 and abs(y) < 1e-9):
        return float("nan")
    return math.degrees(math.atan2(y, x)) % 360.0


def bone_heading(m9):
    """Heading (degrees) of a bone: atan2(x, z) of the horizontal part of its local -Z axis carried by its model matrix. `m9` is the upper 3 by 3 of the
    16 fields in the order m00 m01 m02 m10 ...; the matrix is the transpose of the fields, so the axis is minus the third column of the fields."""
    return math.degrees(math.atan2(-m9[2], -m9[8]))


def load_run(run):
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


MIN_DWELL_NS = 4_000_000     # a pose that stays under 4 ms is a half-made one (the agent read while the update was writing the matrices)


def load_trace(agent_dir):
    """n -> the settled pose made in update n (the agent's line whose state then stayed for at least MIN_DWELL_NS). The pose is written just before the
    script's marker moves from n to n + 1, so a Lua call at the start of update n + 1 reads it."""
    lines = []
    for line in open(Path(agent_dir) / "trace.jsonl"):
        try:
            lines.append(json.loads(line))
        except ValueError:
            continue
    runs = []
    for d in lines:
        key = (tuple(d["a"]), tuple(map(tuple, d["b"])))
        if runs and runs[-1][0] == key:
            continue
        runs.append((key, d))
    out, dwell_of = {}, {}
    for i, (key, d) in enumerate(runs[:-1]):
        dwell = runs[i + 1][1]["t"] - d["t"]
        if dwell < MIN_DWELL_NS:
            continue
        n = int(d["n"])
        if dwell > dwell_of.get(n, 0):
            out[n], dwell_of[n] = d, dwell
    return out, None


def squares(c, rmin=R_MIN, rmax=R_MAX):
    out = []
    px, py = c["x"], c["y"]
    for i, (s, k) in enumerate(zip(c["see"], c["could"])):
        if k != "1":
            continue
        dy, dx = divmod(i, SIDE)
        sx, sy = c["bx"] + dx - HALF_BLOCK + 0.5, c["by"] + dy - HALF_BLOCK + 0.5
        dist = math.hypot(sx - px, sy - py)
        if rmin <= dist <= rmax:
            out.append((math.degrees(math.atan2(sy - py, sx - px)) % 360.0, s == "1"))
    return out


def fit_axis(sq, half=HALF):
    """(axis, wrong, tie width): the axis whose cone has the fewest wrong squares; None when fewer than 6 squares."""
    if len(sq) < 6:
        return float("nan"), -1, 0.0
    ang = np.array([a for a, _ in sq])
    seen = np.array([s for _, s in sq])
    d = np.abs(wrap(ang[None, :] - GRID[:, None]))
    wrong = ((d <= half) != seen[None, :]).sum(axis=1)
    m = wrong.min()
    ties = GRID[wrong == m]
    ref = ties[0]
    rel = wrap(ties - ref)
    return (ref + (rel.min() + rel.max()) / 2.0) % 360.0, int(m), float(rel.max() - rel.min())


def half_range(sq, axis):
    seen = [abs(wrap(a - axis)) for a, s in sq if s]
    unseen = [abs(wrap(a - axis)) for a, s in sq if not s]
    return (max(seen) if seen else 0.0), (min(unseen) if unseen else 180.0)


def pick_state(last, n, look):
    """The agent's pose that the Lua reads of update n belong to: normally the one made in update n - 1; when the update ran just after the script's marker moved
    the pose is filed one update later (or earlier), so the neighbour whose body angle plus twist equals the Lua look vector is taken when the usual one does not."""
    order = (n - 1, n, n - 2)
    if look == look:
        for k in order:
            a = last.get(k)
            if a and abs(float(wrap(look - math.degrees(a["a"][0] + a["a"][2])))) < 0.02:
                return a
    return last.get(n - 1)


class Case:
    """Every per-update series of one tag, on the clock n (the start of update n)."""

    def __init__(self, tag, cs, rows, events, last):
        self.tag, self.events = tag, events
        self.ns = sorted(cs)
        self.n = np.array(self.ns)
        nan = float("nan")
        S = {k: np.full(len(self.ns), nan) for k in ("axis", "wrong", "look", "pointer", "fwd", "lua_body", "lua_anim", "body", "twist", "stwist", "tgt", "maxtw",
                                                      "head", "neck", "spine1", "spine", "pelvis", "aim", "tf", "half_lo", "half_hi", "px", "py", "step")}
        for i, n in enumerate(self.ns):
            c = cs[n]
            axis, wrong, _ = fit_axis(squares(c))
            S["axis"][i], S["wrong"][i] = axis, wrong
            if axis == axis:
                S["half_lo"][i], S["half_hi"][i] = half_range(squares(c), axis)
            S["look"][i] = vec_angle(c.get("lx"), c.get("ly"))
            S["pointer"][i] = vec_angle(c.get("ax"), c.get("ay"))
            S["px"][i], S["py"][i] = c["x"], c["y"]
            r = rows.get(n)
            if r:
                p = r["p"]
                S["fwd"][i] = vec_angle(p.get("fx"), p.get("fy"))
                S["lua_body"][i] = p.get("ang") if p.get("ang") is not None else nan
                S["lua_anim"][i] = p.get("aa") if p.get("aa") is not None else nan
                S["tf"][i] = r.get("tf") if r.get("tf") is not None else nan
            a = pick_state(last, n, S["look"][i])
            if a:
                ang = a["a"]
                S["body"][i] = math.degrees(ang[0]) % 360.0
                S["twist"][i] = math.degrees(ang[2])
                S["stwist"][i] = math.degrees(ang[3])
                S["tgt"][i] = math.degrees(ang[1]) % 360.0
                S["maxtw"][i] = math.degrees(ang[5])
                S["aim"][i] = 1.0 if a["aim"] else 0.0
                S["step"][i] = ang[8]
                for key, bi in (("pelvis", 2), ("spine", 3), ("spine1", 4), ("neck", 5), ("head", 6)):
                    S[key][i] = bone_heading(a["b"][bi])
        self.S = S
        self.S["twist_look"] = (S["body"] + S["twist"]) % 360.0
        self.S["stwist_look"] = (S["body"] + S["stwist"]) % 360.0

    def event_n(self, name):
        for e in self.events:
            if e["ev"] == name:
                return e["n"]
        return None

    def candidate(self, name):
        """(series in world degrees, is_bone): bone candidates are body plus the bone's heading."""
        S = self.S
        if name in ("head", "neck", "spine1", "spine", "pelvis"):
            return (S["body"] + S[name]) % 360.0, True
        return S[name], False


def shifted(series, k):
    out = np.full_like(series, float("nan"))
    if k == 0:
        return series.copy()
    out[k:] = series[:-k]
    return out


def lag_fit(axis, cand, bone, skip=10, maxlag=MAXLAG):
    """(best lag, rms, offset, rms at lag 0) of axis[n] against cand[n - lag]; `bone` candidates get a constant offset removed."""
    best = None
    table = []
    for k in range(maxlag + 1):
        c = shifted(cand, k)
        d = wrap(axis - c)
        ok = ~np.isnan(d)
        ok[:skip + k] = False
        if ok.sum() < 20:
            table.append(float("nan"))
            continue
        x = d[ok]
        off = 0.0
        if bone:
            off = math.degrees(math.atan2(np.mean(np.sin(np.radians(x))), np.mean(np.cos(np.radians(x)))))
            x = wrap(x - off)
        rms = float(np.sqrt(np.mean(x * x)))
        table.append(rms)
        if best is None or rms < best[1]:
            best = (k, rms, off)
    if best is None:
        return None
    return best + (table[0],)


CANDIDATES = ["look", "twist_look", "stwist_look", "body", "head", "neck", "spine1", "spine", "pelvis", "fwd", "tgt", "pointer"]


def sq_stats(axis, cand, bone, lag, skip=10, offset=None):
    """(sum of squares, count, offset) of axis[n] - cand[n - lag] over the updates with both; the offset of a bone candidate is the circular mean unless given."""
    d = wrap(axis - shifted(cand, lag))
    ok = ~np.isnan(d)
    ok[:skip + lag] = False
    if ok.sum() < 5:
        return 0.0, 0, 0.0
    x = d[ok]
    off = 0.0
    if bone:
        off = offset if offset is not None else math.degrees(math.atan2(np.mean(np.sin(np.radians(x))), np.mean(np.cos(np.radians(x)))))
        x = wrap(x - off)
    return float((x * x).sum()), int(ok.sum()), off


GROUPS = [("turn walk/run/sprint", lambda t: t.startswith("turn_") and not t.startswith("turn_stand")),
          ("turn stand", lambda t: t.startswith("turn_stand")),
          ("aim seq standing", lambda t: t == "aimseq_stand"),
          ("aim seq walking/running", lambda t: t in ("aimseq_walk", "aimseq_run")),
          ("pointer circle", lambda t: t.startswith("circ_")),
          ("aim released", lambda t: t.startswith(("rel_", "relearly_")))]


def pooled(cases, lags=(0, 4, 5, 6, 7, 8, 9, 12)):
    """Pooled root mean square (degrees) of the axis against each candidate at fixed lags, per group of cases; bone candidates with their pooled offset."""
    for gname, pick in GROUPS:
        tags = [t for t in sorted(cases) if pick(t)]
        if not tags:
            continue
        print(f"== {gname}  ({len(tags)} cases, {sum(len(cases[t].n) for t in tags)} updates)")
        print(f"{'candidate':12s} " + " ".join(f"{'lag ' + str(k):>8s}" for k in lags) + "   offset")
        for name in CANDIDATES:
            cells, offs = [], []
            for k in lags:
                tot, cnt = 0.0, 0
                # one offset per group and lag for the bone candidates: the pooled circular mean
                xs = []
                for t in tags:
                    cand, bone = cases[t].candidate(name)
                    d = wrap(cases[t].S["axis"] - shifted(cand, k))
                    ok = ~np.isnan(d)
                    ok[:10 + k] = False
                    xs.append(d[ok])
                x = np.concatenate(xs) if xs else np.array([])
                if len(x) < 5:
                    cells.append(f"{'-':>8s}")
                    continue
                off = 0.0
                if cases[tags[0]].candidate(name)[1]:
                    off = math.degrees(math.atan2(np.mean(np.sin(np.radians(x))), np.mean(np.cos(np.radians(x)))))
                    x = wrap(x - off)
                cells.append(f"{math.sqrt(np.mean(x * x)):8.1f}")
                offs.append(off)
            print(f"{name:12s} " + " ".join(cells) + (f"   {np.mean(offs):6.1f}" if offs and cases[tags[0]].candidate(name)[1] else ""))


def bracket(cases, cs_all, names=("look", "head", "body", "spine1"), lags=(6, 7)):
    """Per group and candidate: with the candidate (lagged) taken as the axis, the share of updates whose flags are consistent with some half angle
    (the widest seen square is not wider than the narrowest unseen one), and the middle of the bracket where they are."""
    for gname, pick in GROUPS:
        tags = [t for t in sorted(cases) if pick(t)]
        if not tags:
            continue
        print(f"== {gname}: share of updates whose flags fit one cone half angle round the candidate (lagged), and the median half angle bracket")
        for name in names:
            for k in lags:
                ok = total = 0
                los, his = [], []
                for t in tags:
                    case = cases[t]
                    cand, _ = case.candidate(name)
                    lagged = shifted(cand, k)
                    if name in ("head", "spine1", "neck", "spine", "pelvis"):
                        pass
                    for i, n in enumerate(case.n):
                        if i < 10 + k or lagged[i] != lagged[i]:
                            continue
                        c = dict(cs_all[t][n])
                        old = cs_all[t].get(n - k)
                        if old is None:
                            continue
                        c["x"], c["y"] = old["x"], old["y"]      # the flags are worked out from the place of the same update as the axis
                        sq = squares(c)
                        if len(sq) < 6:
                            continue
                        lo, hi = half_range(sq, lagged[i])
                        total += 1
                        if lo <= hi:
                            ok += 1
                            los.append(lo)
                            his.append(hi)
                if total:
                    print(f"   {name:8s} lag {k}: consistent {ok / total:6.3f} of {total:5d}   median bracket {np.median(los) if los else float('nan'):5.1f} to {np.median(his) if his else float('nan'):5.1f}")


def case_rows(case, window=None):
    S = case.S
    lo, hi = window if window else (case.n[0], case.n[-1])
    sel = (case.n >= lo) & (case.n <= hi)
    axis = np.where(sel, S["axis"], np.nan)
    out = {}
    for name in CANDIDATES:
        cand, bone = case.candidate(name)
        res = lag_fit(axis, np.where(sel, cand, np.nan) if False else cand, bone)
        out[name] = res
    return out


def print_table(cases, only=None):
    print(f"{'case':26s} {'n':>5s} | " + " | ".join(f"{c:>17s}" for c in CANDIDATES))
    print(f"{'':26s} {'':>5s} | " + " | ".join(f"{'lag rms off':>17s}" for _ in CANDIDATES))
    for tag in sorted(cases):
        if only and not tag.startswith(only):
            continue
        case = cases[tag]
        r = case_rows(case)
        cells = []
        for name in CANDIDATES:
            v = r[name]
            if v is None:
                cells.append(f"{'-':>17s}")
            else:
                k, rms, off, rms0 = v
                cells.append(f"{k:3d} {rms:5.1f} {off:6.1f}   ")
        print(f"{tag:26s} {len(case.n):5d} | " + " | ".join(cells))


def timeline(case, every, start=None, stop=None):
    S = case.S
    t0 = case.event_n("switch") or case.event_n("case_begin")
    print(f"== {case.tag}  (switch/begin at n={t0})")
    cols = ["axis", "look", "twist_look", "stwist_look", "body", "head", "spine1", "pointer", "fwd"]
    print(f"{'n-t0':>6s} " + " ".join(f"{c:>9s}" for c in cols) + "   head_hd spine1_hd twist  stwist")
    for i, n in enumerate(case.n):
        if (n - t0) % every:
            continue
        if start is not None and n - t0 < start or stop is not None and n - t0 > stop:
            continue
        f = lambda v: f"{v:9.1f}" if v == v else "        -"
        head = case.candidate("head")[0][i]
        print(f"{n - t0:6d} " + " ".join(f(S[c][i]) if c in S else f(case.candidate(c)[0][i]) for c in cols)
              + f"   {S['head'][i]:7.1f} {S['spine1'][i]:8.1f} {S['twist'][i]:6.1f} {S['stwist'][i]:6.1f}")


def calibrate(cases, last):
    """The agent's angle of line k (the world after update k) against the Lua reads at n = k and n = k + 1: the offset that makes them agree says which."""
    print("calibration of the clock: the agent's look angle (body + twist) of lines k against the Lua look vector of n = k + j")
    for j in (0, 1, 2):
        errs = []
        for case in cases.values():
            lk = dict(zip(case.n.tolist(), case.S["look"].tolist()))
            for k, a in last.items():
                n = k + j
                if n in lk and lk[n] == lk[n]:
                    ag = (math.degrees(a["a"][0] + a["a"][2])) % 360.0
                    errs.append(abs(float(wrap(lk[n] - ag))))
        errs = np.array(errs)
        print(f"  j={j}: {len(errs)} pairs, median abs diff {np.median(errs):.4f} deg, share under 0.05 deg {np.mean(errs < 0.05):.3f}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("run")
    ap.add_argument("agent")
    ap.add_argument("--tag")
    ap.add_argument("--every", type=int, default=5)
    ap.add_argument("--start", type=int)
    ap.add_argument("--stop", type=int)
    ap.add_argument("--calibrate", action="store_true")
    ap.add_argument("--prefix")
    ap.add_argument("--pooled", action="store_true")
    ap.add_argument("--bracket", action="store_true")
    a = ap.parse_args()
    rows, cs, events = load_run(a.run)
    last, first = load_trace(a.agent)
    tags = [a.tag] if a.tag else sorted(cs)
    cases = {t: Case(t, cs[t], rows[t], events[t], last) for t in tags if t in cs}
    if a.calibrate:
        calibrate(cases, last)
        return 0
    if a.tag:
        timeline(cases[a.tag], a.every, a.start, a.stop)
        r = case_rows(cases[a.tag])
        for name, v in r.items():
            print(name, v)
        return 0
    if a.pooled:
        pooled(cases)
        return 0
    if a.bracket:
        bracket(cases, cs)
        return 0
    print_table(cases, a.prefix)
    return 0


if __name__ == "__main__":
    sys.exit(main())
