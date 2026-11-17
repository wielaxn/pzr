#!/usr/bin/env python3
"""Gates of the weather drawing tasks W5 to W7 (spec/render/weather-draw.md WD2 to WD8, tasks in docs/plans/agent-queue.md): our offscreen pictures of the scenes
r_wx_pre and r_wx_zoom against the stock's pictures of run wx-1 and wx-2.

    cargo run -p pz-render-vanilla --release --example vanilla_offscreen -- --profile faithful --seed pzr --scene r_wx_pre --scene r_wx_zoom --out .local/engine/wx --run-id wx
    python3 tests/oracle/weather/check_weather_draw.py precip [--ours DIR]   # lighter pixels of rain and snow per phase against the stock, within 10 percent
    python3 tests/oracle/weather/check_weather_draw.py slant                 # the slant of the streaks at the wind angle +1 and -1, within 5 degrees of the stock
    python3 tests/oracle/weather/check_weather_draw.py cloud                 # the mean of the picture at cloud 1.0, within 0.05 of the stock
    python3 tests/oracle/weather/check_weather_draw.py zoom                  # the median streak extent at every zoom
    python3 tests/oracle/weather/check_weather_draw.py fog                   # the radial alpha table of WD7 within 0.05
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import analyze_wx as A  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
OURS = ROOT / ".local" / "engine" / "wx"
STOCK = "wx-1"
STOCK_ZOOM = "wx-2"
UNSEEN_LUMINANCE = 30
TEXT_ROWS, TEXT_COLUMNS = 60, 420
PRECIP_TOLERANCE = 0.10
SLANT_TOLERANCE_DEGREES = 5.0
CLOUD_TOLERANCE = 0.05
RADIAL_TOLERANCE = 0.05


def ours(scene, phase, folder=None):
    path = (folder or OURS) / f"{scene}__{phase}.png"
    return np.asarray(Image.open(path).convert("RGB")).astype(float)


def stock(run, scene, phase):
    return A.load(run, scene, phase)


def lighter(picture, base):
    """Pixels lighter than the clear picture by more than 10 grey levels, the tip text of the stock's loading screen at the top left left out."""
    d = A.lum(picture) - A.lum(base)
    d[:TEXT_ROWS, :TEXT_COLUMNS] = 0
    return int((d > 10).sum())


def precip(folder):
    ok = True
    print(f"{'phase':12s} {'stock':>8s} {'ours':>8s} {'ratio':>6s}")
    base_s, base_o = stock(STOCK, "r_wx_pre", "base"), ours("r_wx_pre", "base", folder)
    for phase in ("rain025", "rain050", "rain075", "rain100", "snow025", "snow050", "snow100", "rain080_w0", "rain080_w100", "snow080_w0"):
        s = lighter(stock(STOCK, "r_wx_pre", phase), base_s)
        o = lighter(ours("r_wx_pre", phase, folder), base_o)
        ratio = o / max(s, 1)
        good = abs(ratio - 1) <= PRECIP_TOLERANCE
        ok &= good
        print(f"{phase:12s} {s:8d} {o:8d} {ratio:6.2f} {'ok' if good else 'FAIL'}")
    return ok


def angles(picture, base):
    d = A.lum(picture) - A.lum(base)
    values = A.streak_angles(d > 10)
    return float(np.median(values)) if values else float("nan"), len(values)


def slant(folder):
    ok = True
    base_s, base_o = stock(STOCK, "r_wx_pre", "base"), ours("r_wx_pre", "base", folder)
    for phase in ("rain080_ap", "rain080_an", "rain080_ap50"):
        s, ns = angles(stock(STOCK, "r_wx_pre", phase), base_s)
        o, no = angles(ours("r_wx_pre", phase, folder), base_o)
        good = abs(s - o) <= SLANT_TOLERANCE_DEGREES
        ok &= good
        print(f"{phase:12s} stock {s:6.1f} ({ns}) ours {o:6.1f} ({no}) {'ok' if good else 'FAIL'}")
    return ok


def cloud(folder):
    ok = True
    for phase in ("cloud100", "cloud050_w100"):
        s = stock(STOCK, "r_wx_pre", phase).mean() / stock(STOCK, "r_wx_pre", "base").mean()
        o = ours("r_wx_pre", phase, folder).mean() / ours("r_wx_pre", "base", folder).mean()
        good = abs(s - o) <= CLOUD_TOLERANCE
        ok &= good
        print(f"{phase:14s} mean ratio stock {s:.3f} ours {o:.3f} {'ok' if good else 'FAIL'}")
    return ok


def zoom(folder):
    ok = True
    print("zoom: median streak shape size (pixels) of the lighter pixels, rain 0.8")
    for z, tag in ((0.5, "z05"), (1.5, "z15"), (2.0, "z20"), (2.5, "z25")):
        s_base = stock(STOCK_ZOOM, "r_wx_zoom", f"base_{tag}")
        o_base = ours("r_wx_zoom", f"base_{tag}", folder)
        sizes_s = A.components((A.lum(stock(STOCK_ZOOM, "r_wx_zoom", f"rain080_{tag}")) - A.lum(s_base)) > 10)
        sizes_o = A.components((A.lum(ours("r_wx_zoom", f"rain080_{tag}", folder)) - A.lum(o_base)) > 10)
        ms, mo = float(np.median(sizes_s)), float(np.median(sizes_o))
        good = abs(mo - ms) <= 0.3 * ms
        ok &= good
        print(f"zoom {z}: stock median {ms:5.1f} ({len(sizes_s)} streaks) ours {mo:5.1f} ({len(sizes_o)}) {'ok' if good else 'FAIL'}")
    return ok


RINGS = [(0.0, 0.06), (0.06, 0.12), (0.12, 0.18), (0.18, 0.24), (0.24, 0.42), (0.42, 0.54), (0.54, 0.66), (0.66, 0.72)]


def radial_alpha(fogged, clear, keep=None):
    """The effective alpha of the veil by ring of the normalised distance from the centre: 1 - slope of the fogged picture on the clear picture."""
    h, w = clear.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    d = np.hypot((xx + 0.5) / w - 0.5, (yy + 0.5) / h - 0.5)
    mask = np.ones((h, w), dtype=bool)
    mask[:TEXT_ROWS, :TEXT_COLUMNS] = False        # the tip text at the top left
    if keep is not None:
        mask &= keep
    out = []
    for lo, hi in RINGS:
        m = (d >= lo) & (d < hi) & mask
        x, y = A.lum(clear)[m], A.lum(fogged)[m]
        slope = float(np.polyfit(x, y, 1)[0]) if x.std() > 1 else float("nan")
        out.append(1 - slope)
    return out


def fog(folder):
    ok = True
    base_s, base_o = stock(STOCK, "r_wx_pre", "base"), ours("r_wx_pre", "base", folder)
    keep = (A.lum(base_s) > UNSEEN_LUMINANCE) & (A.lum(base_o) > UNSEEN_LUMINANCE)    # the stock's picture is black where the player has not seen
    print("ring alpha  " + " ".join(f"{lo:.2f}-{hi:.2f}" for lo, hi in RINGS))
    for phase in ("fog025", "fog050", "fog075", "fog100"):
        s = radial_alpha(stock(STOCK, "r_wx_pre", phase), base_s, keep)
        o = radial_alpha(ours("r_wx_pre", phase, folder), base_o, keep)
        worst = max(abs(a - b) for a, b in zip(s, o))
        good = worst <= RADIAL_TOLERANCE
        ok &= good
        print(f"{phase} stock " + " ".join(f"{v:9.2f}" for v in s))
        print(f"{phase} ours  " + " ".join(f"{v:9.2f}" for v in o) + f"   worst {worst:.3f} {'ok' if good else 'FAIL'}")
    return ok


BUILDING = (10692, 9378, 8, 9)       # the house of r_wx_mask: its first square and its size in squares
MASK_PHASES = (("in_rain100", "in_base"), ("out_rain100", "out_base"), ("in_snow100", "in_base"), ("out_snow100", "out_base"))
MASK_TOLERANCE_PER_THOUSAND = 3.0


def building_region(offset, shape):
    """The pixels of the building's floor diamonds and the same swept up 96 pixels, for a picture whose camera offset is `offset` (exact units)."""
    from PIL import ImageDraw
    image = Image.new("L", (shape[1], shape[0]), 0)
    draw = ImageDraw.Draw(image)
    x0, y0, width, depth = BUILDING
    for x in range(x0, x0 + width):
        for y in range(y0, y0 + depth):
            cx, cy = 64 * (x - y) - offset[0], 32 * (x + y) - offset[1]
            for lift in range(0, 97, 4):
                draw.polygon([(cx, cy - lift), (cx + 64, cy + 32 - lift), (cx, cy + 64 - lift), (cx - 64, cy + 32 - lift)], fill=255)
    return np.asarray(image) > 0


def mask(folder):
    import json
    ok = True
    for phase, base in MASK_PHASES:
        side = json.loads((A.ROOT / STOCK / f"r_wx_mask__{base}.json").read_text())["projection"]["camera"]
        region = building_region((side["offX"], side["offY"]), (720, 1280))
        row = []
        for who in ("stock", "ours"):
            get = (lambda sc, ph: stock(STOCK, sc, ph)) if who == "stock" else (lambda sc, ph: ours(sc, ph, folder))
            d = A.lum(get("r_wx_mask", phase)) - A.lum(get("r_wx_mask", base))
            d[:TEXT_ROWS, :TEXT_COLUMNS] = 0
            row.append((1000 * (d[region] > 10).mean(), 1000 * (d[~region] > 10).mean()))
        good = all(abs(a - b) <= MASK_TOLERANCE_PER_THOUSAND for a, b in zip(row[0], row[1])) and (row[1][0] < row[1][1] or phase.startswith("out"))
        ok &= good
        print(f"{phase:12s} per thousand lighter: stock in-region {row[0][0]:5.1f} outside {row[0][1]:5.1f}   ours in-region {row[1][0]:5.1f} outside {row[1][1]:5.1f} {'ok' if good else 'FAIL'}")
    return ok


if __name__ == "__main__":
    which = sys.argv[1] if len(sys.argv) > 1 else "precip"
    folder = Path(sys.argv[sys.argv.index("--ours") + 1]) if "--ours" in sys.argv else None
    passed = {"precip": precip, "slant": slant, "cloud": cloud, "zoom": zoom, "fog": fog, "mask": mask}[which](folder)
    sys.exit(0 if passed else 1)
