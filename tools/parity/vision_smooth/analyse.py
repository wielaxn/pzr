#!/usr/bin/env python3
"""Measures the lag and smoothing of the stock's vision cone from a capture of tools/parity/vision_smooth/stock.py.

    python3 tools/parity/vision_smooth/analyse.py .local/golden/vision_smooth/<set> [--scenarios turn90_aim_r0,...] [--json OUT.json]

Per scenario (turns by the aim button or by keys, walks, pans, the doorway) it prints, in updates (60 a second) from the trigger the scenario has:

  trigger     the update the command is given (the script), the update the look vector first moves (a turn), the position first moves (a walk), the
              camera first moves (a pan), and the response time of the player's body (what the animation adds before the cone can follow)
  block       the updates at which the block of can-see / could-see flags of the box changes, the gaps between them (a staircase: the stock's flags are
              refreshed by the lighting thread, not every update), and the phase of the refreshes
  lag         how old the flags are: for each whole lag L the share of the squares between 4.5 and 12 squares from the player whose can-see flag equals the
              cone test (the half angle of the cone, 74.4 degrees) of the player's place and look L updates earlier; the best lag and its share
  entry/exit  per square that the cone's turn or walk brings in (or takes out): the update the stock flips its can-see flag minus the update the cone test of
              the CURRENT place and look says it should; median, quartiles, extremes
  fresh       a square never seen that comes into the cone: the updates from its can-see flip to its seen flag, its dark multiplier and target reaching 1 and its
              light reaching its final value, and the commonest run of values (the multiplier and light are steps, not fades)
  pan         the camera's offsets against the update: first move, 63 % and 95 % of the way, the rate, and whether any flag, multiplier or light changed
  door        the cut-away objects of the doorway: alpha and target alpha per object, when the target moves against the flag of its square, the frames the
              alpha takes to reach it and its step per drawn frame

Several repeats of one scenario family (`_r0`, `_r1`, ...) are pooled and the spread between them is printed (the stock's noise). Python 3.11+, numpy."""
import argparse
import json
import math
import re
import sys
from collections import Counter
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import series  # noqa: E402

HALF_DEG = 74.4                 # the cone's half angle at the rest value of the darkness (vision.md V27, V37 b)
R_MIN, R_MAX = 4.5, 12.0        # squares used for the flags' comparison: outside the near circle and the forced squares ahead, inside the box
MAX_LAG = 16
LOOK_MOVES_DEG = 0.5
MOVES_SQUARES = 0.01
CAM_MOVES_PX = 0.5


def family(name):
    return re.sub(r"_r\d+$", "", name)


def quantiles(values):
    v = np.asarray([x for x in values if x is not None and not np.isnan(x)], float)
    if len(v) == 0:
        return None
    return {"n": int(len(v)), "min": float(v.min()), "q1": float(np.percentile(v, 25)), "median": float(np.median(v)), "q3": float(np.percentile(v, 75)),
            "max": float(v.max()), "mean": float(v.mean())}


def fmt_q(q):
    if q is None:
        return "-"
    return f"n={q['n']} median {q['median']:.1f} (q1 {q['q1']:.1f}, q3 {q['q3']:.1f}; min {q['min']:.0f}, max {q['max']:.0f})"


# ------------------------------------------------------------------ the cone test
def cone_inside(run, px, py, look_deg, half=HALF_DEG):
    """(inside, distance) of every box square for a player at (px, py) looking at look_deg (world degrees, atan2(y, x))."""
    dx, dy = run.sx - px, run.sy - py
    dist = np.hypot(dx, dy)
    ang = np.abs(series.wrap180(series.bearing_deg(dx, dy) - look_deg))
    return ang <= half, dist


def annulus(run, px, py):
    dist = np.hypot(run.sx - px, run.sy - py)
    return (dist >= R_MIN) & (dist <= R_MAX) & run.exists[0]


def agreement_by_lag(run, u0, u1, lags=range(0, MAX_LAG + 1)):
    """For each lag L: the mean over updates u0..u1 of the share of annulus squares whose can-see flag equals the cone test of the place and look of update u - L."""
    x, y, look = run.col("x"), run.col("y"), run.look_deg()
    out = {}
    for L in lags:
        shares = []
        for u in range(max(u0, L), min(u1, run.updates - 1) + 1):
            if np.isnan(look[u - L]):
                continue
            inside, _ = cone_inside(run, x[u - L], y[u - L], look[u - L])
            sel = annulus(run, x[u], y[u])
            shares.append(float(np.mean(inside[sel] == run.can[u][sel])))
        out[L] = float(np.mean(shares)) if shares else float("nan")
    return out


def best_lag(agree):
    best = max(agree, key=lambda L: (agree[L] if not math.isnan(agree[L]) else -1, -L))
    return best, agree[best]


def fractional_lag(agree):
    """The lag at the centre of mass of the loss in share (a parabola through the best lag and its two neighbours)."""
    L, _ = best_lag(agree)
    if L == 0 or L == max(agree):
        return float(L)
    a, b, c = agree[L - 1], agree[L], agree[L + 1]
    den = a - 2 * b + c
    return float(L) if den == 0 else L + 0.5 * (a - c) / den


# ------------------------------------------------------------------ triggers
def script_lines(name):
    import scenarios
    return scenarios.catalog()[name][0]


def triggers(run):
    """The command update (from the script), the update the look moves, the player moves and the camera moves, in update numbers of the scenario."""
    if "cmd" in run.header:                 # rows made from an old probe run (from_coneface.py): the header names the command
        lines = [{"updates": run.updates}]
        head = lines[0]
    else:
        lines = script_lines(run.name)
        head = lines[0]
    cmds = [run.header["cmd"]] if "cmd" in run.header else []
    for l in lines[1:]:
        if l.get("u", -1) >= 0 and ("keys" in l or "button" in l or "mouse" in l):
            if l.get("keys") == "" or l.get("button") == "none":
                continue
            cmds.append(l["u"])
    cmd = (cmds[1] if len(cmds) > 1 else None) if run.name.startswith("keyturn") else (cmds[0] if cmds else None)
    t = {"cmd": cmd, "updates": head["updates"]}
    look = run.look_deg()
    x, y = run.col("x"), run.col("y")
    ox, oy = run.col("ox"), run.col("oy")
    c0 = cmd if cmd is not None else 0
    base = max(c0 - 1, 0)
    for u in range(base, run.updates):
        if abs(series.wrap180(look[u] - look[base])) > LOOK_MOVES_DEG:
            t["look"] = u
            break
    for u in range(base, run.updates):
        if math.hypot(x[u] - x[base], y[u] - y[base]) > MOVES_SQUARES:
            t["move"] = u
            break
    for u in range(max(c0 - 2, 0), run.updates):
        if math.hypot(ox[u] - ox[max(c0 - 2, 0)], oy[u] - oy[max(c0 - 2, 0)]) > CAM_MOVES_PX:
            t["cam"] = u
            break
    return t


# ------------------------------------------------------------------ flag blocks
def block_changes(run, u0=0):
    """Updates (index into rows) at which the can-see or could-see block of the box differs from the update before."""
    out = []
    for u in range(max(u0, 1), run.updates):
        if not np.array_equal(run.can[u], run.can[u - 1]) or not np.array_equal(run.could[u], run.could[u - 1]):
            out.append(u)
    return out


def gaps(changes):
    return [b - a for a, b in zip(changes, changes[1:])]


# ------------------------------------------------------------------ entries and exits
def entry_exit_delays(run, u0, u1):
    """Per annulus square whose can-see flag flips between u0 and u1: (kind, observed update - the update the cone test of the current place and look first says so)."""
    x, y, look = run.col("x"), run.col("y"), run.look_deg()
    n = run.updates
    inside = np.zeros((n, run.h, run.w), bool)
    sel = np.zeros((n, run.h, run.w), bool)
    for u in range(n):
        if np.isnan(look[u]):
            inside[u] = inside[u - 1] if u else False
            sel[u] = sel[u - 1] if u else False
            continue
        inside[u], _ = cone_inside(run, x[u], y[u], look[u])
        sel[u] = annulus(run, x[u], y[u])
    result = []
    for yy in range(run.h):
        for xx in range(run.w):
            if not sel[u0:u1 + 1, yy, xx].all():
                continue
            flag = run.can[:, yy, xx]
            ideal = inside[:, yy, xx]
            if flag[u0] == ideal[u0] and flag[u0] != flag[u1]:
                pass
            # entry: ideal goes False -> True once in the window; exit: True -> False
            for kind, a, b in (("entry", False, True), ("exit", True, False)):
                iu = next((u for u in range(u0 + 1, u1 + 1) if ideal[u - 1] == a and ideal[u] == b), None)
                if iu is None or flag[u0] != a:
                    continue
                ou = next((u for u in range(u0 + 1, run.updates) if flag[u - 1] == a and flag[u] == b), None)
                if ou is not None:
                    result.append((kind, ou - iu, xx, yy))
    return result


# ------------------------------------------------------------------ fresh squares: what follows the flag
def fresh_sequences(run, u0):
    """Squares not seen at u0 that become can-see afterwards: per square the updates from the can-see flip to the seen flag, to dm == 1, tdm == 1 and the final light,
    and the run-length encoded sequence of (dm, tdm, light level in eighths of the final) from the first update any of them differs."""
    out = []
    n = run.updates
    for yy in range(run.h):
        for xx in range(run.w):
            if not run.exists[0, yy, xx] or run.seen[u0, yy, xx]:
                continue
            can = run.can[:, yy, xx]
            flip = next((u for u in range(u0 + 1, n) if can[u] and not can[u - 1]), None)
            if flip is None:
                continue
            seen_at = next((u for u in range(u0, n) if run.seen[u, yy, xx]), None)
            dm1 = next((u for u in range(u0, n) if run.dm[u, yy, xx] >= 0.999), None)
            td1 = next((u for u in range(u0, n) if run.tdm[u, yy, xx] >= 0.999), None)
            final = int(run.lum[-1, yy, xx])
            lum_full = next((u for u in range(u0, n) if final > 0 and run.lum[u, yy, xx] >= 0.95 * final), None)
            could_at = next((u for u in range(u0, n) if run.could[u, yy, xx]), None)
            seq = []
            for u in range(max(flip - 8, u0), min(flip + 40, n)):
                lvl = round(8 * int(run.lum[u, yy, xx]) / final) if final else 0
                item = (round(float(run.dm[u, yy, xx]), 2), round(float(run.tdm[u, yy, xx]), 2), lvl, bool(run.seen[u, yy, xx]))
                if not seq or seq[-1][0] != item:
                    seq.append([item, 1])
                else:
                    seq[-1][1] += 1
            out.append({"x": xx + run.x0, "y": yy + run.y0, "flip": flip, "could": None if could_at is None else could_at - flip,
                        "seen": None if seen_at is None else seen_at - flip, "dm1": None if dm1 is None else dm1 - flip,
                        "tdm1": None if td1 is None else td1 - flip, "lum": None if lum_full is None else lum_full - flip, "seq": seq})
    return out


def leaving_squares_unchanged(run, u0, u1):
    """Seen squares that lose can-see between u0 and u1: how many changed their light or multiplier at all (the stock: none)."""
    kept, changed = 0, 0
    for yy in range(run.h):
        for xx in range(run.w):
            if run.seen[u0, yy, xx] and run.can[u0, yy, xx] and not run.can[u1, yy, xx]:
                same = (run.lum[u0:u1 + 1, yy, xx] == run.lum[u0, yy, xx]).all() and (run.dm[u0:u1 + 1, yy, xx] == run.dm[u0, yy, xx]).all()
                kept += same
                changed += not same
    return kept, changed


# ------------------------------------------------------------------ camera
def camera_profile(run, t_cam, hold_end):
    """The offsets' distance from their start, per update from the first move; the updates to 63 % and 95 % of the value at hold_end."""
    ox, oy = run.col("ox"), run.col("oy")
    base = max(t_cam - 2, 0)
    d = np.hypot(ox - ox[base], oy - oy[base])
    top = d[min(hold_end, run.updates - 1)]
    out = {"top_px": float(top)}
    if top > 1:
        out["to63"] = next((u - t_cam for u in range(t_cam, run.updates) if d[u] >= 0.63 * top), None)
        out["to95"] = next((u - t_cam for u in range(t_cam, run.updates) if d[u] >= 0.95 * top), None)
        out["rate_first_20"] = float((d[min(t_cam + 20, run.updates - 1)] - d[t_cam]) / 20.0)
    return out


# ------------------------------------------------------------------ reports
def report_turn_or_walk(run):
    t = triggers(run)
    u_start = t.get("look") if "turn" in run.name else t.get("move")
    if "keyturn" in run.name:
        u_start = t.get("look")
    r = {"trigger": t}
    if u_start is None:
        r["note"] = "no response found"
        return r
    u0 = max(u_start - 25, 10)         # the first updates of a scenario hold the light's own start
    u1 = min(u_start + 140, run.updates - 1)
    r["fresh_share_at_start"] = float(np.mean(~run.seen[u0][run.exists[0]]))
    ch = block_changes(run, u0)
    ch_in = [c for c in ch if c <= u1]
    r["block_changes_after_trigger"] = [c - u_start for c in ch_in if c >= u_start - 5][:60]
    r["gap_hist"] = dict(sorted(Counter(gaps([c for c in ch_in if c >= u_start - 5])).items()))
    agree = agreement_by_lag(run, u_start - 5, u_start + 90)
    L, share = best_lag(agree)
    r["lag"] = {"best": L, "share": share, "fractional": fractional_lag(agree), "by_lag": {k: round(v, 3) for k, v in agree.items()}}
    ee = entry_exit_delays(run, u0, u1)
    r["entry_delays"] = [d for k, d, _, _ in ee if k == "entry"]
    r["exit_delays"] = [d for k, d, _, _ in ee if k == "exit"]
    r["fresh"] = fresh_sequences(run, u0)
    r["leaving_kept_changed"] = leaving_squares_unchanged(run, u0, u1)
    look = run.look_deg()
    r["look_turn_deg_per_update"] = round(float(np.nanmax(np.abs(series.wrap180(np.diff(look[u_start:u_start + 30]))))), 2) if u_start + 5 < run.updates else None
    r["hitches"] = run.hitches()
    return r


def report_pan(run):
    t = triggers(run)
    r = {"trigger": t}
    if "cam" not in t:
        r["note"] = "the camera did not move"
        return r
    lines = script_lines(run.name)
    release = next((l["u"] for l in lines if l.get("button") == "none" and l.get("u", -1) > 0), None)
    r["camera_press"] = camera_profile(run, t["cam"], release - 1 if release else run.updates - 1)
    if release is not None:
        ox, oy = run.col("ox"), run.col("oy")
        base = max(t["cam"] - 2, 0)
        d = np.hypot(ox - ox[base], oy - oy[base])
        peak = d[release - 1]
        r["return_to_5pct"] = next((u - release for u in range(release, run.updates) if d[u] <= 0.05 * peak), None)
    ch = block_changes(run, max(t["cam"] - 5, 1))
    r["flag_block_changes_during_pan"] = len(ch)
    r["lum_changes"] = int(np.sum(run.lum[-1] != run.lum[t["cam"]]))
    r["dm_changes"] = int(np.sum(run.dm[-1] != run.dm[t["cam"]]))
    r["hitches"] = run.hitches()
    return r


def object_key(o):
    return (o[0], o[1], o[3], o[4])



def fade_runs(series_by):
    """Every run of consecutive updates in which an object's alpha moves in one direction: direction, step per update (median over the run), length in updates, the
    alpha before and after, the class of the object. A first appearance (alpha 1 listed before the object was ever drawn, then 0.056 or 0.112) starts a run."""
    runs = []
    for key, s in series_by.items():
        us = sorted(s)
        alp = [s[u][0] for u in us]
        i = 1
        while i < len(us):
            if alp[i] is None or alp[i - 1] is None or abs(alp[i] - alp[i - 1]) < 1e-4:
                i += 1
                continue
            sign = 1 if alp[i] > alp[i - 1] else -1
            j = i
            steps = []
            while j < len(us) and alp[j] is not None and alp[j - 1] is not None and (alp[j] - alp[j - 1]) * sign > 1e-4:
                steps.append(abs(alp[j] - alp[j - 1]))
                j += 1
            runs.append({"object": f"{key[0]},{key[1]}#{key[2]} {key[3]}", "class": s[us[0]][2], "start": us[i], "dir": sign, "len": len(steps),
                         "step_median": float(np.median(steps)), "from": alp[i - 1], "to": alp[j - 1], "target": s[us[min(j, len(us) - 1)]][1]})
            i = j
    return runs

def report_door(run):
    t = triggers(run)
    r = {"trigger": t, "hitches": run.hitches()}
    series_by = {}
    for row in run.objs:
        for o in row["o"]:
            series_by.setdefault(object_key(o), {})[row["su"]] = (o[6], o[7], o[5])
    moved = []
    for key, s in series_by.items():
        us = sorted(s)
        target = [s[u][1] for u in us]
        alpha = [s[u][0] for u in us]
        if target and (max(t_ for t_ in target if t_ is not None) - min(t_ for t_ in target if t_ is not None) > 0.01
                       or max(a for a in alpha if a is not None) - min(a for a in alpha if a is not None) > 0.01):
            moved.append((key, s))
    rows = []
    for key, s in moved:
        us = sorted(s)
        tgt = [s[u][1] for u in us]
        alp = [s[u][0] for u in us]
        tgt_changes = [(us[i], tgt[i - 1], tgt[i]) for i in range(1, len(us)) if tgt[i] is not None and tgt[i - 1] is not None and abs(tgt[i] - tgt[i - 1]) > 0.005]
        alp_changes = [(us[i], alp[i - 1], alp[i]) for i in range(1, len(us)) if alp[i] is not None and alp[i - 1] is not None and abs(alp[i] - alp[i - 1]) > 0.0005]
        xx, yy = key[0] - run.x0, key[1] - run.y0
        flag_changes = []
        if 0 <= xx < run.w and 0 <= yy < run.h:
            for u in range(1, run.updates):
                if run.can[u, yy, xx] != run.can[u - 1, yy, xx] or run.could[u, yy, xx] != run.could[u - 1, yy, xx]:
                    flag_changes.append((u, "can" if run.can[u, yy, xx] != run.can[u - 1, yy, xx] else "could", bool(run.can[u, yy, xx]), bool(run.could[u, yy, xx])))
        rows.append({"object": f"{key[0]},{key[1]}#{key[2]} {key[3]}", "kind": s[us[0]][2], "target_changes": tgt_changes[:8],
                     "alpha_first": alp_changes[0] if alp_changes else None, "alpha_last": alp_changes[-1] if alp_changes else None,
                     "alpha_updates": len(alp_changes), "flag_changes": flag_changes[:8]})
    r["moving_objects"] = rows
    r["fade_runs"] = fade_runs(series_by)
    # fade steps per drawn frame
    frames = {}
    for fr in run.frames:
        for o in fr.get("o", []):
            frames.setdefault(object_key(o), []).append((fr["f"], o[6], o[7]))
    steps = []
    for key, lst in frames.items():
        for i in range(1, len(lst)):
            if lst[i][1] is not None and lst[i - 1][1] is not None and abs(lst[i][1] - lst[i - 1][1]) > 1e-5:
                steps.append((round(lst[i][1] - lst[i - 1][1], 4), "to" if lst[i][2] is not None else "", lst[i][2]))
    r["frame_alpha_steps"] = dict(Counter(s[0] for s in steps).most_common(12))
    r["frames_logged"] = len(run.frames)
    return r


def report(run):
    if run.name.startswith("pan"):
        return report_pan(run)
    if run.name.startswith("door"):
        return report_door(run)
    return report_turn_or_walk(run)


# ------------------------------------------------------------------ printing
def print_turn_or_walk(name, r):
    t = r["trigger"]
    print(f"\n== {name}: command at update {t.get('cmd')}, look moves at {t.get('look')}, position moves at {t.get('move')}, camera at {t.get('cam')} (hitches {r.get('hitches')})")
    if "note" in r:
        print("   ", r["note"])
        return
    print(f"   squares unseen at the start of the window: {100 * r['fresh_share_at_start']:.0f} % of the box")
    print(f"   look turns at most {r.get('look_turn_deg_per_update')} degrees an update in the first 30")
    lg = r["lag"]
    print(f"   lag of the can-see flags: best whole lag {lg['best']} updates ({100 * lg['share']:.1f} % of the squares agree), fractional {lg['fractional']:.2f}; share by lag "
          + " ".join(f"{k}:{100 * v:.0f}" for k, v in list(lg["by_lag"].items())[:13]))
    print(f"   flag block changes at (updates from the response, first 20): {r['block_changes_after_trigger'][:20]}")
    print(f"   gaps between block changes: {r['gap_hist']}")
    print(f"   entry delays (observed minus current-look rule): {fmt_q(quantiles(r['entry_delays']))}")
    print(f"   exit delays: {fmt_q(quantiles(r['exit_delays']))}")
    f = r["fresh"]
    if f:
        print(f"   fresh squares coming into the cone: {len(f)}; from can-see flip: could {fmt_q(quantiles([x['could'] for x in f]))}")
        print(f"      seen flag {fmt_q(quantiles([x['seen'] for x in f]))}")
        print(f"      dark multiplier at 1 {fmt_q(quantiles([x['dm1'] for x in f]))}; target at 1 {fmt_q(quantiles([x['tdm1'] for x in f]))}; light at 95 % {fmt_q(quantiles([x['lum'] for x in f]))}")
        common = Counter(json.dumps([[list(i[0]), i[1]] for i in x["seq"]]) for x in f).most_common(3)
        for text, n in common:
            print(f"      sequence x{n}: {text[:230]}")
    print(f"   seen squares that leave the cone: light and multiplier kept / changed = {r['leaving_kept_changed']}")


def print_pan(name, r):
    t = r["trigger"]
    print(f"\n== {name}: command at {t.get('cmd')}, camera moves at {t.get('cam')} (hitches {r.get('hitches')})")
    if "note" in r:
        print("   ", r["note"])
        return
    print(f"   camera press: {r['camera_press']}; return to 5 % of the peak after the release: {r.get('return_to_5pct')} updates")
    print(f"   flag block changes during the pan {r['flag_block_changes_during_pan']}, squares whose light changed {r['lum_changes']}, multiplier {r['dm_changes']}")


def print_door(name, r):
    print(f"\n== {name}: command {r['trigger'].get('cmd')}, position moves at {r['trigger'].get('move')} (hitches {r['hitches']}); frames logged {r['frames_logged']}")
    print(f"   alpha steps per drawn frame (value: count): {r['frame_alpha_steps']}")
    groups = {}
    for fr in r["fade_runs"]:
        if fr["len"] < 3:
            continue
        key = ("up" if fr["dir"] > 0 else "down", round(fr["step_median"], 3))
        groups.setdefault(key, []).append(fr)
    print("   runs of an alpha moving one way for 3 updates or more, by direction and step per update (count, median length, first start, classes):")
    for (d, step), frs in sorted(groups.items(), key=lambda kv: -len(kv[1]))[:8]:
        print(f"      {d:4s} {step:6.3f} per update: {len(frs)} runs, median length {int(np.median([f['len'] for f in frs]))}, from {frs[0]['from']:.2f} to {frs[0]['to']:.2f}, classes {sorted({f['class'] for f in frs})[:5]}")
    for o in r["moving_objects"][:0]:
        print(f"   {o['object']:50s} {o['kind']:10s} target changes {o['target_changes'][:4]} alpha {o['alpha_first']} .. {o['alpha_last']} ({o['alpha_updates']} updates) flags {o['flag_changes'][:4]}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dir", type=Path)
    ap.add_argument("--scenarios", default="")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--include-unclean", action="store_true", help="also the scenarios whose capture had more than 3 steps off the display's rate")
    args = ap.parse_args()
    names = [p.stem for p in sorted(args.dir.glob("*.jsonl"))]
    if args.scenarios:
        names = [n for n in names if n in args.scenarios.split(",")]
    meta = json.loads((args.dir / "meta.json").read_text()) if (args.dir / "meta.json").exists() else {}
    out = {}
    for name in names:
        info = (meta.get("scenarios") or {}).get(name, {})
        if info and not info.get("clean", True) and not args.include_unclean:
            print(f"\n-- {name}: not clean in the capture ({info}); skipped")
            continue
        run = series.load(args.dir / f"{name}.jsonl")
        r = report(run)
        out[name] = r
        if name.startswith("pan"):
            print_pan(name, r)
        elif name.startswith("door"):
            print_door(name, r)
        else:
            print_turn_or_walk(name, r)
    fam = {}
    for name, r in out.items():
        if "lag" in r:
            fam.setdefault(family(name), []).append(r)
    for f, rs in fam.items():
        print(f"\n## {f}: {len(rs)} repeats")
        print("   best lag per repeat:", [r["lag"]["best"] for r in rs], "fractional", [round(r["lag"]["fractional"], 2) for r in rs])
        print("   entry delay pooled:", fmt_q(quantiles([d for r in rs for d in r["entry_delays"]])))
        print("   exit delay pooled: ", fmt_q(quantiles([d for r in rs for d in r["exit_delays"]])))
        print("   gap histograms:", [r["gap_hist"] for r in rs])
    if args.json:
        args.json.write_text(json.dumps(out, indent=1, default=lambda o: o if not isinstance(o, np.generic) else o.item()) + "\n")


if __name__ == "__main__":
    main()
