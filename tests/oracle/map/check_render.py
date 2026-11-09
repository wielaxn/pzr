#!/usr/bin/env python3
"""Checks spec/ui/map-render.md (S1, S3, S4, G1, R1, T2, B1, B2) against the screenshots and `view` rows of map oracle runs.

  python3 tests/oracle/map/check_render.py colors <run-dir-with-inventory> <run-dir-of-shots> [probes.json]
  python3 tests/oracle/map/check_render.py roads  <run-dir-of-shots>
  python3 tests/oracle/map/check_render.py paper  <run-dir-of-shots>
  python3 tests/oracle/map/check_render.py edges  <run-dir-of-shots>

`colors`: for each shot of a probe point (names c0_x_y_z / c1_x_y_z, flat and isometric) it composes the expected colour of the probe pixel from the style the
inventory run read back (layer fill stops, S1; skipped layers, S3) over the background, and compares it with the pixel at the engine-reported position.
`roads`: the width in pixels of straight roads at zooms 12 to 16 against `(width + 2 * offset) * scale` with the thickening of G1.
`paper`: the colour difference the paper layer makes at zooms 14, 15, 16, 18.
`edges`: the border and the shadow at the world corners.
"""
import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mapdata as md  # noqa: E402

C = 40075016.68557849
BACKGROUND = (219, 215, 192)
COLOR_TOL = 3
THICKEN = [(11.5, 18), (12.0, 12), (12.5, 8), (13.0, 4), (13.5, 2), (14.0, 1)]


def rows_of(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def eval_stops(stops, z):
    """S1: stops [[zoom, r, g, b, a], ...] -> (r, g, b, a) at zoom z (a in 0..255)."""
    if not stops:
        return (255.0, 255.0, 255.0, 255.0)
    n = len(stops)
    idx = n - 1
    if z <= stops[0][0]:
        idx = -1
    else:
        for i in range(n - 1):
            if z <= stops[i + 1][0]:
                idx = i
                break
    i1 = 0 if idx == -1 else idx
    i2 = min(idx + 1, n - 1)
    s1, s2 = stops[i1], stops[i2]
    t = 1.0 if i1 == i2 else (min(max(z, s1[0]), s2[0]) - s1[0]) / (s2[0] - s1[0])
    return tuple(s1[k] + (s2[k] - s1[k]) * t for k in range(1, 5))


def compose(layers, covering, z, bg):
    out = list(bg)
    for L in layers:
        if L["id"] not in covering or L["minZoom"] > z:
            continue
        r, g, b, a = eval_stops(L["fill"], z)
        a /= 255.0
        if a < 0.01:
            continue
        out = [out[0] * (1 - a) + r * a, out[1] * (1 - a) + g * a, out[2] * (1 - a) + b * a]
    return tuple(out)


def covering_classes(index, x, y):
    """Names of every style class with a polygon that contains the world point (holes honoured)."""
    names = []
    for name, lst in index.by_class.items():
        for (x0, y0, x1, y1), rings, props in lst:
            if x0 <= x <= x1 and y0 <= y <= y1 and inside(rings[0], x, y) and not any(inside(h, x, y) for h in rings[1:]):
                names.append(name)
                break
    return names


def inside(ring, x, y):
    n, c = len(ring), False
    j = n - 1
    for i in range(n):
        xi, yi = ring[i]
        xj, yj = ring[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi) + xi:
            c = not c
        j = i
    return c


def view_rows(run):
    return {r["name"]: r for r in rows_of(run / "mod_output.jsonl") if r.get("kind") == "view"}


def px(img, ux, uy):
    return img.getpixel((int(ux), int(uy)))[:3]


def colors(inv_run, shot_run, probes_path):
    inv = [r for r in rows_of(inv_run / "mod_output.jsonl") if r.get("kind") == "inventory" and r.get("what") == "layers"][0]["rows"]
    layers = [dict(L) for L in inv if L["type"] in ("Polygon", "Pyramid")]
    probes = json.load(open(probes_path))
    index = md.Index(md.load_all())
    views = view_rows(shot_run)
    results, bad = [], 0
    for name, v in sorted(views.items()):
        if not (name.startswith("c0_") or name.startswith("c1_")):
            continue
        _, x, y, z = name.split("_")[:4]
        x, y, z = float(x), float(y), float(z)
        cls = next((k for k, p in probes.items() if p["x"] == x and p["y"] == y), None)
        if cls is None:
            continue
        cov = covering_classes(index, x, y)
        pseudo = set(cov)
        if "forest" in cov:
            pseudo.add("pyramid-forest")
        s = v["scale"]
        margin = probes[cls]["radius"] * s * (0.7 if v["iso"] else 1.0)
        img = Image.open(shot_run / f"{name}.png").convert("RGB")
        ux, uy = v["pts"][0][2], v["pts"][0][3]
        got = px(img, ux, uy)
        want = compose(layers, pseudo, v["zoom"], BACKGROUND)
        diff = max(abs(got[k] - want[k]) for k in range(3))
        testable = margin >= 1.5
        ok = diff <= COLOR_TOL
        if testable and not ok:
            bad += 1
        results.append((name, cls, v["zoom"], v["iso"], testable, got, tuple(round(c, 1) for c in want), round(diff, 1), ok))
    for r in results:
        print(("ok  " if r[8] else ("FAIL" if r[4] else "skip")) + f" {r[0]} {r[1]} z={r[2]} iso={r[3]} got={r[5]} want={r[6]} diff={r[7]}")
    tested = sum(1 for r in results if r[4])
    print(f"{tested} testable points, {bad} outside the tolerance {COLOR_TOL}")
    return 1 if bad else 0


def offset_for(zoom):
    for limit, off in THICKEN:
        if zoom <= limit:
            return off
    return 0


ROAD_SPECS = {"road-primary": ((12596, 1050), 8, "h"), "road-secondary": ((10525, 10950), 8, "h"), "road-trail": ((13350, 1205.5), 3, "v"),
              "road-tertiary": ((3056.5, 10050), 5, "h")}


def run_length(img, ux, uy, axis, ref, tol=40, span=60, step=6):
    """Median over parallel scan lines (offset along the road, `step` pixels apart, `span` each way) of the contiguous run of pixels within `tol` of `ref` that
    contains the road's centre pixel: the road's width in pixels without crossings (a crossing makes a few runs longer; the median ignores them)."""
    w, h = img.size
    runs = []

    def at(x, y):
        return img.getpixel((x, y))[:3] if 0 <= x < w and 0 <= y < h else None

    def close(p):
        return p is not None and max(abs(p[k] - ref[k]) for k in range(3)) <= tol
    for d in range(-span, span + 1, step):
        x0, y0 = (int(ux), int(uy) + d) if axis == "h" else (int(ux) + d, int(uy))
        if not close(at(x0, y0)):
            continue
        n = 1
        for sign in (-1, 1):
            t = sign
            while abs(t) < 40 and close(at(x0 + t, y0) if axis == "h" else at(x0, y0 + t)):
                n += 1
                t += sign
        runs.append(n)
    runs.sort()
    return runs[len(runs) // 2] if runs else 0


def roads(shot_run, inv_run):
    inv = [r for r in rows_of(inv_run / "mod_output.jsonl") if r.get("kind") == "inventory" and r.get("what") == "layers"][0]["rows"]
    fills = {L["id"]: L.get("fill", []) for L in inv}
    views = view_rows(shot_run)
    bad = 0
    for name, v in sorted(views.items()):
        if not name.startswith("rd_"):
            continue
        _, x, y, z = name.split("_")[:4]
        x, y, z = float(x), float(y), float(z)
        cls = next((k for k, (c, w, a) in ROAD_SPECS.items() if abs(c[0] - x) < 1e-6 and abs(c[1] - y) < 1e-6), None)
        if cls is None:
            continue
        _, width, axis = ROAD_SPECS[cls]
        r, g, b, a = eval_stops(fills[cls], v["zoom"])
        img = Image.open(shot_run / f"{name}.png").convert("RGB")
        if a < 250:
            print(f"info {cls} z={v['zoom']}: colour still fading in (alpha {a:.0f})")
            continue
        n = run_length(img, v["pts"][0][2], v["pts"][0][3], axis, (r, g, b))
        want = (width + 2 * offset_for(v["zoom"])) * v["scale"]
        plain = width * v["scale"]
        ok = abs(n - want) <= 1.5 and (cls != "road-secondary" or True)
        gate = cls == "road-secondary"       # the other roads of the probe sit beside a second road or crossing; reported, not gated
        bad += 0 if (ok or not gate) else 1
        print(f"{'ok  ' if ok else ('FAIL' if gate else 'info')} {cls} z={v['zoom']}: measured {n} px, expected {want:.2f} px with the thickening (plain width {plain:.2f})")
    return 1 if bad else 0


def paper(shot_run):
    views = view_rows(shot_run)
    for name, v in sorted(views.items()):
        if name.startswith("pp_"):
            img = Image.open(shot_run / f"{name}.png").convert("RGB")
            print(name, "z", v["zoom"], "pixel", px(img, v["pts"][0][2], v["pts"][0][3]))
    return 0


def edges(shot_run):
    views = view_rows(shot_run)
    for name, v in sorted(views.items()):
        if name.startswith("ed_") or name.startswith("edi_"):
            img = Image.open(shot_run / f"{name}.png").convert("RGB")
            ux, uy = v["pts"][0][2], v["pts"][0][3]
            print(name, "origin pixel", round(ux, 2), round(uy, 2), "zoom", v["zoom"], "scale", round(v["scale"], 5))
            w, h = img.size
            for dx, dy in ((-6, -6), (-2, -2), (0, 0), (2, 2), (6, 6), (12, 12)):
                x, y = int(ux) + dx, int(uy) + dy
                if 0 <= x < w and 0 <= y < h:
                    print("   ", (dx, dy), img.getpixel((x, y))[:3])
    return 0


def main(argv):
    mode = argv[1]
    if mode == "colors":
        return colors(Path(argv[2]), Path(argv[3]), argv[4] if len(argv) > 4 else str(Path(argv[3]).parent / "probes.json"))
    if mode == "roads":
        return roads(Path(argv[2]), Path(argv[3]))
    if mode == "paper":
        return paper(Path(argv[2]))
    if mode == "edges":
        return edges(Path(argv[2]))
    raise SystemExit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
