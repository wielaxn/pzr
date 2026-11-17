#!/usr/bin/env python3
"""Reads a wind run (tests/oracle/wind/run_wind.py) and compares the stock's sway with the reference model (model_sway.py) and the pictures.

    python3 tests/oracle/wind/analyze_wind.py series RUN_ID        # the probe's time series against the model, per label class and wind
    python3 tests/oracle/wind/analyze_wind.py shear RUN_ID SCENE   # the picture shear of every object against the probe's value at the grab (trees and plants)
    python3 tests/oracle/wind/analyze_wind.py selftest             # the shear estimator on synthetic pictures

Runs are read from .local/golden/screens/RUN_ID/ (windprobe.txt, the pictures and their sidecars).
"""
import json
import statistics
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import model_sway  # noqa: E402

GOLDEN = ROOT / ".local" / "golden" / "screens"
# label prefix -> (tree-like class, wind type): trees and bushes move as the tree-like class, grass and plants as the plain one
CLASSES = {"t1": (True, 1), "t2": (True, 2), "t3": (True, 3), "b1": (True, 1), "b2": (True, 2), "g1": (False, 1), "g2": (False, 2), "g3": (False, 3), "p2": (False, 2)}


def parse_probe(path):
    """Rows: dict(ms, tick, mult, wtf, wi, wa, objs={label_with_column: (x1, y1, x2, y2)}); an object a label has several of keeps the first."""
    rows, header = [], None
    for line in Path(path).read_text().splitlines():
        f = line.split("|")
        if f[0] == "H":
            header = line
        elif f[0] == "R" and len(f) >= 8:
            objs = {}
            for part in f[7].split(";"):
                if not part:
                    continue
                label, idx, vals = part.split(":")
                if label not in objs:
                    objs[label] = tuple(float(v) if v != "?" else float("nan") for v in vals.split(","))
            rows.append({"ms": int(f[1]), "tick": int(f[2]), "mult": float(f[3]), "wtf": float(f[4]), "wi": float(f[5]), "wa": float(f[6]), "objs": objs})
    return header, rows


def class_of(label):
    return CLASSES[label[:2]]


def pct(values, q):
    values = sorted(values)
    return values[min(len(values) - 1, int(q * len(values)))] if values else float("nan")


def series_report(run):
    header, rows = parse_probe(GOLDEN / run / "windprobe.txt") if (GOLDEN / run / "windprobe.txt").exists() else parse_probe(GOLDEN / "discarded" / run / "windprobe.txt")
    print("header:", header, "rows:", len(rows))
    by = defaultdict(list)
    for r in rows:
        for label, v in r["objs"].items():
            by[(label[:2], round(r["wi"], 2), 1 if r["wa"] >= 0 else -1)].append((r, label, v))
    print("class wind angle | n  mean|x1| p95 max   mean x1 | mean|y1| | wind tick final mean | x1==x2 | model mean|x| p95 max (wind = the probe's gust series)")
    for (cls, wi, ang), items in sorted(by.items()):
        xs = [v[0] for _, _, v in items]
        ys = [v[1] for _, _, v in items]
        same = all(abs(v[0] - v[2]) < 1e-4 for _, _, v in items)
        wtf = statistics.fmean(r["wtf"] for r, _, _ in items)
        tree_like, wt = CLASSES[cls]
        # model: the gust series of the probe's rows (one row per `every` updates), every row stepped `every` updates
        model_x = []
        seen = {}
        for r, label, _ in items:
            seen.setdefault(label, []).append(r)
        for label, rs in seen.items():
            eff = model_sway.Effect(tree_like, wt, __import__("random").Random(hash(label) & 0xFFFF))
            for r in rs:
                for _ in range(2):
                    eff.step(r["wtf"], float(ang))
                model_x.append(eff.value[0])
        mx = [abs(v) for v in model_x]
        print(f"{cls} {wi:4.2f} {ang:+d} | {len(xs):6d} {statistics.fmean(abs(v) for v in xs):.4f} {pct([abs(v) for v in xs], .95):.4f} {max(abs(v) for v in xs):.4f} "
              f"{statistics.fmean(xs):+.4f} | {statistics.fmean(abs(v) for v in ys):.4f} | {wtf:.3f} | {same} | "
              f"{statistics.fmean(mx) if mx else float('nan'):.4f} {pct(mx, .95):.4f} {max(mx) if mx else float('nan'):.4f}")


def estimate_top_shift(ref, pic, x0, x1, y0, y1, max_shift=80, chunk=16):
    """The horizontal shift of the top of an object against its reference picture, in pixels (positive to the right), by a sheared fit.
    ref, pic: 2-D float arrays (grey); the band is columns x0..x1, rows y0..y1 (top to bottom). For each chunk of rows the integer shift with the smallest
    squared difference is found; a line through (row, shift) fixed to zero at the bottom row gives the top shift."""
    rows, shifts, weights = [], [], []
    for ya in range(y0, y1 - chunk + 1, chunk):
        r = ref[ya:ya + chunk, x0:x1]
        if r.std() < 3.0:
            continue
        best, best_cost = 0, None
        for s in range(-max_shift, max_shift + 1):
            xa, xb = x0 + s, x1 + s
            if xa < 0 or xb > pic.shape[1]:
                continue
            p = pic[ya:ya + chunk, xa:xb]
            cost = float(((p - r) ** 2).mean())
            if best_cost is None or cost < best_cost:
                best, best_cost = s, cost
        rows.append(ya + chunk / 2)
        shifts.append(-best)      # the band moved by +s in the picture means the picture content sits s to the right: shift of content = s
        weights.append(r.std())
    if len(rows) < 3:
        return float("nan"), 0
    rows = np.array(rows)
    shifts = -np.array(shifts, float)
    w = np.array(weights)
    t = (y1 - rows) / float(y1 - y0)          # 1 at the top row, 0 at the bottom
    slope = float((w * t * shifts).sum() / (w * t * t).sum())
    return slope, len(rows)



# ---------------------------------------------------------------- sprites and their place in a picture
_SPRITES = {}


def sprite(name):
    """The sub-texture of the install's pack as (RGBA array, offset x, offset y, frame width, frame height); read as data, never stored."""
    if not _SPRITES:
        sys.path.insert(0, str(ROOT / "tools" / "oracle"))
        import pzpack
        import io
        for f in sorted((ROOT / ".local" / "oracle-install" / "media" / "texturepacks").glob("*.pack")):
            try:
                _, pages = pzpack.read_pack(f)
            except Exception:
                continue
            for pg in pages:
                img = None
                for n, x, y, w, h, ox, oy, fw, fh in pg["subs"]:
                    if n in WANTED:
                        if img is None:
                            img = Image.open(io.BytesIO(pg["png"])).convert("RGBA")
                        _SPRITES[n] = (np.asarray(img.crop((x, y, x + w, y + h))).astype(float), ox, oy, fw, fh)
    return _SPRITES[name]


WANTED = {"e_virginiapine_1_3", "e_americanlinden_1_3", "e_americanholly_1_3", "e_newgrass_1_0", "e_newgrass_1_8", "e_newgrass_1_16", "f_bushes_1_0", "f_bushes_1_8", "d_plants_1_0"}


def locate(pic, name, zoom, guess_x, guess_y, radius=14):
    """Where the sprite's trimmed rectangle sits in the picture (left, top, width, height of the drawn rectangle) by a search of the best match around the guess
    (the guess is the pixel of the square's centre: the search window is +-radius pixels around where the frame's top left should be for the usual anchor)."""
    rgba, ox, oy, fw, fh = sprite(name)
    h, w = rgba.shape[:2]
    sw, sh = max(1, round(w / zoom)), max(1, round(h / zoom))
    small = np.asarray(Image.fromarray(rgba.astype(np.uint8)).resize((sw, sh), Image.BILINEAR)).astype(float)
    alpha = small[..., 3] > 128
    grey = small[..., :3].mean(axis=2)
    best, best_cost = None, None
    pg = pic.mean(axis=2) if pic.ndim == 3 else pic
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            left = int(round(guess_x - fw / zoom / 2 + ox / zoom)) + dx
            top = int(round(guess_y - 224 / zoom + oy / zoom)) + dy
            if left < 0 or top < 0 or left + sw > pg.shape[1] or top + sh > pg.shape[0]:
                continue
            patch = pg[top:top + sh, left:left + sw]
            a, b = patch[alpha], grey[alpha]
            if a.size < 20:
                continue
            cost = float(((a - a.mean()) / (a.std() + 1e-6) - (b - b.mean()) / (b.std() + 1e-6)).__pow__(2).mean())
            if best_cost is None or cost < best_cost:
                best, best_cost = (left, top, sw, sh), cost
    return best, best_cost


# ---------------------------------------------------------------- the pictures against the probe
SPRITE_OF = {"t1": "e_virginiapine_1_3", "t2": "e_americanlinden_1_3", "t3": "e_americanholly_1_3", "g1": "e_newgrass_1_0", "g2": "e_newgrass_1_8", "g3": "e_newgrass_1_16",
             "b2": "f_bushes_1_0", "b1": "f_bushes_1_8", "p2": "d_plants_1_0"}


def read_run(run):
    base = GOLDEN / run if (GOLDEN / run).exists() else GOLDEN / "discarded" / run
    return base


def calibrate(sidecar):
    """Linear map from a square's (x, y) to the screen pixel of its north corner, from the sidecar's probed points: pixel = a x + b y + c."""
    pts = sidecar["projection"]["points"]
    xs = np.array([[p[1], p[2], 1.0] for p in pts])
    px = np.array([p[6] for p in pts])
    py = np.array([p[7] for p in pts])
    cx = np.linalg.lstsq(xs, px, rcond=None)[0]
    cy = np.linalg.lstsq(xs, py, rcond=None)[0]
    return cx, cy


def probe_values(rows, label, t0, t1, pad=100):
    sel = [r["objs"][label] for r in rows if t0 - pad <= r["ms"] <= t1 + pad and label in r["objs"]]
    if not sel:
        return None
    x = [v[0] for v in sel]
    return {"x1": statistics.fmean(x), "spread": max(x) - min(x), "y1": statistics.fmean(v[1] for v in sel), "y2": statistics.fmean(v[3] for v in sel), "n": len(sel)}


def shear_report(run, scene_name):
    base = read_run(run)
    _, rows = parse_probe(base / "windprobe.txt")
    scene = json.loads((HERE / "scenes" / f"{scene_name}.json").read_text())
    labels = {(p["x"], p["y"]): p["label"] for p in scene["probe_labels"]}
    ref_png = base / f"{scene_name}__w000_0.png"
    ref = np.asarray(Image.open(ref_png).convert("RGB")).astype(float)
    refgrey = ref.mean(axis=2)
    side0 = json.loads((base / f"{scene_name}__w000_0.json").read_text())
    zoom = side0["zoom"]
    cx, cy = calibrate(side0)
    placed = {}
    for (x, y), label in labels.items():
        nx, ny = cx @ [x, y, 1.0], cy @ [x, y, 1.0]
        center = (nx, ny + 32.0 / zoom)          # the square's centre: 32 / zoom below the north corner
        name = SPRITE_OF[label[:2]]
        rect, cost = locate(ref, name, zoom, center[0], center[1], radius=30)
        placed[label] = (name, rect, cost)
    print("placed (name, left, top, w, h, cost):")
    for label, (name, rect, cost) in sorted(placed.items()):
        print("  ", label, name, rect, None if cost is None else round(cost, 2))
    out = []
    for sc in sorted(base.glob(f"{scene_name}__*.json")):
        phase = sc.stem.split("__")[1]
        if phase == "w000_0":
            continue
        side = json.loads(sc.read_text())
        pic = np.asarray(Image.open(base / f"{sc.stem}.png").convert("RGB")).astype(float).mean(axis=2)
        t0, t1 = side["grab_ms"]
        for label, (name, rect, cost) in placed.items():
            if rect is None or cost is None or cost > 0.9:
                continue
            pv = probe_values(rows, label, t0, t1)
            if pv is None:
                continue
            left, top, w, h = rect
            _, ox, oy, fw, fh = sprite(name)
            tree = label[0] == "t"
            if tree:
                y0, y1 = top - oy / zoom, top - oy / zoom + fh / zoom
                predicted = pv["x1"] * 128.0 / zoom
            else:
                y0, y1 = top, top + h
                predicted = pv["x1"] * (w * zoom) / zoom * 1.0
            half = int(max(w, 128 / zoom) * 0.5 + 0.65 * 128 / zoom) + 4
            mid = left + w // 2
            est, n = estimate_top_shift(refgrey, pic, max(0, mid - half), min(pic.shape[1], mid + half), int(max(0, y0)), int(min(pic.shape[0], y1)), max_shift=int(0.7 * 128 / zoom))
            out.append((phase, label, tree, predicted, est, n, pv["spread"], pv["x1"], pv["y1"], pv["y2"]))
    print("phase label tree | predicted top shift px | measured px | chunks | spread of x1 over the grab | x1 | y1 y2")
    for o in out:
        print(f"{o[0]:9s} {o[1]:6s} {str(o[2]):5s} | {o[3]:+7.1f} | {o[4]:+7.1f} | {o[5]:3d} | {o[6]:.4f} | {o[7]:+.4f} | {o[8]:+.4f} {o[9]:+.4f}")
    for kind in (True, False):
        pts = [(o[3], o[4]) for o in out if o[2] == kind and o[6] < 0.004 and abs(o[3]) > 2 and not np.isnan(o[4])]
        if len(pts) >= 3:
            p = np.array(pts)
            slope = float((p[:, 0] * p[:, 1]).sum() / (p[:, 0] ** 2).sum())
            rms = float(np.sqrt(((p[:, 1] - slope * p[:, 0]) ** 2).mean()))
            corr = float(np.corrcoef(p[:, 0], p[:, 1])[0, 1])
            print(f"{'trees' if kind else 'plain'}: {len(pts)} stable objects, measured = {slope:.3f} x predicted, rms {rms:.2f} px, correlation {corr:.3f}")


def selftest():
    rng = np.random.default_rng(1)
    base = rng.integers(0, 255, (300, 220)).astype(float)
    base[:20] = 0
    for top in (-40, -10, 0, 25, 60):
        pic = np.zeros_like(base)
        for y in range(300):
            s = int(round(top * (1 - (y - 20) / 280.0)))
            pic[y] = np.roll(base[y], s)
        est, n = estimate_top_shift(base, pic, 70, 150, 20, 300)
        print(f"top shift {top:+4d}: estimated {est:+7.1f} ({n} chunks)")


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "selftest"
    if cmd == "series":
        series_report(sys.argv[2])
    elif cmd == "shear":
        shear_report(sys.argv[2], sys.argv[3])
    elif cmd == "selftest":
        selftest()
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
