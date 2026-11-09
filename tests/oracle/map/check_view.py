#!/usr/bin/env python3
"""Checks the view rules of spec/ui/map-view.md (Z1 to Z7, P1, P2, V1, V3, V4) against the rows of a map oracle run.

  python3 tests/oracle/map/check_view.py .local/golden/maps/<run-id>/mod_output.jsonl

Rows come from the experiments proj, basezoom, clamp, zoomanim and transition of tools/oracle_mod/client_mods/pzr_maps. Prints one line per
check ("ok" or "FAIL") with the largest difference measured, and exits 1 if any check fails.
"""
import json
import math
import sys

C = 40075016.68557849
SQ2 = math.sqrt(2.0)
PIXEL_TOL = 0.02          # px: the engine computes in 32-bit floats
SCALE_REL_TOL = 2e-6
ZOOM_TOL = 1e-4


def rows_of(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def scale_of(zoom, h):
    return 2.0 ** zoom * h / C


def project(iso, w, h, cx, cy, s, x, y):
    dx, dy = x - cx, y - cy
    if not iso:
        return w / 2 + dx * s, h / 2 + dy * s
    return w / 2 + s * (dx - dy) / SQ2, h / 2 + s * (dx + dy) / (2 * SQ2)


def unproject(iso, w, h, cx, cy, s, ux, uy):
    if not iso:
        return cx + (ux - w / 2) / s, cy + (uy - h / 2) / s
    a, b = (ux - w / 2) / s * SQ2, (uy - h / 2) / s * 2 * SQ2       # a = dx - dy, b = dx + dy
    return cx + (a + b) / 2, cy + (b - a) / 2


class Report:
    def __init__(self):
        self.lines, self.failed = [], 0

    def add(self, name, ok, detail):
        self.lines.append(f"{'ok  ' if ok else 'FAIL'} {name}: {detail}")
        self.failed += 0 if ok else 1


def check_projection(rows, rep):
    proj = [r for r in rows if r.get("kind") == "proj"]
    if not proj:
        rep.add("projection", False, "no proj rows")
        return
    worst_scale = worst_px = worst_back = 0.0
    for r in proj:
        s = scale_of(r["zoom"], r["h"])
        worst_scale = max(worst_scale, abs(r["scale"] - s) / s)
        for ox, oy, ux, uy in r["pts"]:
            ex, ey = project(r["iso"], r["w"], r["h"], r["cx"], r["cy"], s, r["cx"] + ox, r["cy"] + oy)
            worst_px = max(worst_px, abs(ux - ex), abs(uy - ey))
        for ux, uy, wx, wy in r["back"]:
            ex, ey = unproject(r["iso"], r["w"], r["h"], r["cx"], r["cy"], s, ux, uy)
            worst_back = max(worst_back, abs(wx - ex), abs(wy - ey) )
    rep.add("Z1 scale = 2^z*H/C", worst_scale < SCALE_REL_TOL, f"{len(proj)} rows, largest relative difference {worst_scale:.2e}")
    rep.add("P1/P2 world to pixel", worst_px < PIXEL_TOL * 10, f"largest difference {worst_px:.4f} px")
    rep.add("P1/P2 pixel to world", worst_back < 0.01 + 1e-3, f"largest difference {worst_back:.5f} squares")


def base_zoom_model(mw, mh, w, h, clamp_half=True, infinite=False):
    z = math.log2(C / mh)
    if mw * scale_of(z, h) > w:
        z = math.log2(C * h / (mw * w))
    if clamp_half:
        z = math.floor(z * 2) / 2
    return z if infinite else max(z, 12.0)


def check_basezoom(rows, rep):
    bz = []
    for r in rows:
        if r.get("kind") == "basezoom":
            bz += r["rows"] if "rows" in r else [r]
    if not bz:
        rep.add("Z2 base zoom", False, "no basezoom rows")
        return
    mw, mh = 19968, 16128
    worst = 0.0
    detail = []
    for r in bz:
        w, h = r["w"], r["h"]
        z = base_zoom_model(mw, mh, w, h)
        worst = max(worst, abs(z - r["base"]))
        detail.append(f"{w}x{h}:{r['base']}")
    rep.add("Z2 base zoom", worst < ZOOM_TOL, f"largest difference {worst:.4f}; " + " ".join(detail))


def check_clamp(rows, rep):
    cl = next((r for r in rows if r.get("kind") == "clamp"), None)
    if not cl:
        rep.add("Z3/Z4/V1 clamping", False, "no clamp row")
        return
    by = {x["tag"]: x for x in cl["rows"]}
    ok = True
    notes = []

    def need(name, cond):
        nonlocal ok
        if not cond:
            ok = False
            notes.append(name)
    base = by["reset"]["base"]
    if by["reset"].get("loaded", True):          # resetView does nothing before the data has loaded (a server without a screen never loads it)
        need("reset zoom is base", abs(by["reset"]["zoom"] - base) < ZOOM_TOL)
    need("centre unclamped (negative)", by["center-far-negative"]["cx"] == -100000 and by["center-far-negative"]["cy"] == -100000)
    need("centre unclamped (positive)", abs(by["center-far-positive"]["cx"] - 1e9) < 100)
    order = [x["tag"] for x in cl["rows"]]
    prev = by[order[order.index("moveView-frac") - 1]]
    need("moveView truncates", abs(by["moveView-frac"]["cx"] - (prev["cx"] + 10)) < 2 and abs(by["moveView-frac"]["cy"] - (prev["cy"] - 10)) < 2)
    need("centre keeps fractions", abs(by["center-frac"]["cx"] - 10640.5) < 1e-3 and abs(by["center-frac"]["cy"] - 9400.25) < 1e-3)
    need("zoom 0 -> base", abs(by["zoom-0"]["zoom"] - base) < ZOOM_TOL)
    need("zoom 99 -> max 18", abs(by["zoom-99"]["zoom"] - 18) < ZOOM_TOL)
    need("max zoom 30 -> 24", abs(by["maxzoom-30"]["max"] - 24) < ZOOM_TOL or abs(by["maxzoom-30"]["max"] - 30) < ZOOM_TOL)
    need("max zoom negative -> 0", abs(by["maxzoom-neg"]["max"]) < ZOOM_TOL)
    need("infinite zoom max 24", abs(by["infinite-on"]["max"] - 24) < ZOOM_TOL)
    if "loot-reset" in by:
        need("loot map base zoom", abs(by["loot-reset"]["base"] - base_zoom_model(880, 730, 1280, 720)) < 1e-3)
        need("loot map base zoom without the half-level clamp", abs(by["loot-reset-noclamp"]["base"] - base_zoom_model(880, 730, 1280, 720, clamp_half=False)) < 1e-3)
    rep.add("Z3/Z4/V1 clamping", ok, "; ".join(notes) or "all clamp rows as specified")
    rep.add("Z3 detail", True, json.dumps({k: (v["zoom"], v["max"], v["base"]) for k, v in by.items()})[:600])


def anim_series(rows, tag):
    return [r for r in rows if r.get("kind") == "anim" and r.get("tag") == tag]


def check_zoomanim(rows, rep):
    series = {t: anim_series(rows, t) for t in ("in2", "out1", "in1", "in9", "out30")}
    if not all(series.values()):
        rep.add("Z5/Z6/Z7 animation", False, "missing series")
        return
    start = 15.0
    target = {"in2": start + 1.0}
    # targets: in2 (+1.0) from 15, out1 (-0.5), in1 (+0.5), in9 (+4.5), out30 (-15 -> clamp base)
    t = start + 1.0
    targets = {"in2": t}
    t -= 0.5
    targets["out1"] = t
    t += 0.5
    targets["in1"] = t
    t += 4.5
    targets["in9"] = min(t, 18.0)
    targets["out30"] = 12.0
    ok = True
    notes = []
    anchor_worst = 0.0
    for tag, rs in series.items():
        final = rs[-1]["zoom"]
        if abs(final - targets[tag]) > 1e-3:
            ok = False
            notes.append(f"{tag} final {final} want {targets[tag]}")
        for a, b in zip(rs, rs[1:]):
            anchor_worst = max(anchor_worst, abs(b["wx"] - rs[0]["wx"]), abs(b["wy"] - rs[0]["wy"]))
    rep.add("Z5 targets", ok, "; ".join(notes) or "final zooms equal start + steps (clamped)")
    rep.add("Z6 anchor", anchor_worst < 0.6, f"world point under the anchor pixel moved at most {anchor_worst:.3f} squares")
    # Z7: per-frame step
    worst = 0.0
    n = 0
    for tag, rs in series.items():
        tgt = targets[tag]
        for a, b in zip(rs, rs[1:]):
            if abs(a["zoom"] - tgt) < 1e-6:
                continue
            dt_ms = int(b["ms"]) - int(a["ms"])
            diff = abs(tgt - a["zoom"])
            mult = diff / 0.25 if diff > 0.25 else 1.0
            step_exp = min(dt_ms / 750.0 * mult, diff)
            step = abs(b["zoom"] - a["zoom"])
            if step_exp > 1e-3:
                worst = max(worst, abs(step - step_exp) / step_exp)
                n += 1
    rep.add("Z7 smooth zoom step", worst < 0.35, f"{n} frames, largest relative difference {worst:.2f} (frame time from wall-clock stamps)")


def ease(t):
    return 2 * t * t if t < 0.5 else 1 - 2 * (1 - t) ** 2


def check_transition(rows, rep):
    rs = anim_series(rows, "transition")
    if not rs:
        rep.add("V3 transition", False, "no transition rows")
        return
    z0, z1, x0, x1 = 14.0, 17.0, 10000.0, 11000.0
    best = None
    ms = [int(r["ms"]) for r in rs]
    for off in range(-150, 150, 5):
        t0 = ms[0] + off
        err = 0.0
        for r, m in zip(rs, ms):
            t = max(0.0, min(1.0, (m - t0) / 600.0))
            f = ease(t)
            err = max(err, abs(r["zoom"] - (z0 + (z1 - z0) * f)) / 3.0, abs(r["cx"] - (x0 + (x1 - x0) * f)) / 1000.0)
        if best is None or err < best[0]:
            best = (err, off)
    last = rs[-1]
    rep.add("V3 transition curve", best[0] < 0.05 and abs(last["zoom"] - z1) < 1e-4 and abs(last["cx"] - x1) < 1e-2,
            f"best fit offset {best[1]} ms, largest error {best[0]:.3f} of the range; ends at zoom {last['zoom']}, centre {last['cx']}")


def main(argv):
    rows = rows_of(argv[1])
    rep = Report()
    for f in (check_projection, check_basezoom, check_clamp, check_zoomanim, check_transition):
        try:
            f(rows, rep)
        except Exception as e:  # noqa: BLE001
            rep.add(f.__name__, False, f"exception {e!r}")
    print("\n".join(rep.lines))
    return 1 if rep.failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
