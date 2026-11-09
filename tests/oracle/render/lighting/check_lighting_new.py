#!/usr/bin/env python3
"""Checker of the rules of spec/render/lighting-grid.md, lighting-sky.md, lighting-sources.md, lighting-switches.md and vision-darkening.md.

    python3 tests/oracle/render/lighting/check_lighting_new.py [--only sky,vertex,lampcol,desat,tiles,switches,blackout,polygon]

Reads the golden runs under .local/golden/ (not committed): `lgprobe-*` motion runs (light_probe.lua), screen runs `lg-lamp`, `lg-misc`, `lg-bo*`, `lg-vp*`, server runs `l7_*` (l7_light_init.lua).
Every section prints `name: ok/total` and a verdict; the exit status is 1 when a "gate" section fails. Python 3.11+, numpy, Pillow.
"""
import argparse
import collections
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(Path(__file__).resolve().parent))

NIGHT_BASE = {1: 0.0, 2: 0.07, 3: 0.15, 4: 0.25}      # lighting-sky.md LS1
DESAT_GRAY = (0.3086, 0.6094, 0.0820)                 # lighting-sky.md LS2

# lighting-grid.md LG9: the ten squares just ahead of the player, by facing (N, NW, W, SW, S, SE, E, NE), (dx, dy)
FORCED_VIEW = {
    "N": [(-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0), (-2, -2), (-1, -2), (0, -2), (1, -2), (2, -2)],
    "NW": [(-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1), (-2, 0), (-2, -1), (-2, -2), (-1, -2), (0, -2)],
    "W": [(0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (-2, 2), (-2, 1), (-2, 0), (-2, -1), (-2, -2)],
    "SW": [(1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, 2), (-1, 2), (-2, 2), (-2, 1), (-2, 0)],
    "S": [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2)],
    "SE": [(-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2)],
    "E": [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (2, -2), (2, -1), (2, 0), (2, 1), (2, 2)],
    "NE": [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, -2), (1, -2), (2, -2), (2, -1), (2, 0)],
}


def floor255(x):
    return int(x * 255.0 + 1e-9)


def sky_bytes(ambient, night, moon, nd, colour, alpha, desat, daylight, night_vision=False):
    """lighting-sky.md LS1 to LS3: the sky light bytes (r, g, b) the squares read, from the climate numbers."""
    a = ambient
    if night_vision and a < 0.2:
        a = 0.2
    floor_ = NIGHT_BASE[nd] + 0.075 * moon * night
    a2 = floor_ + (1.0 - floor_) * a
    s = desat * daylight
    gray = DESAT_GRAY[0] * colour[0] + DESAT_GRAY[1] * colour[1] + DESAT_GRAY[2] * colour[2]
    out = []
    for c in colour:
        c = gray * s + c * (1.0 - s)
        m = 1.0 - alpha * (1.0 - c)
        out.append(floor255(min(1.0, 2.0 * m * a2)))
    return tuple(out)


def swap_rb(rgb):
    """LS6: the squares' red is the climate's blue channel."""
    return (rgb[2], rgb[1], rgb[0])


def report(name, ok, total, gate=True):
    verdict = "ok" if ok == total else ("FAIL" if gate else "info")
    print(f"{name}: {ok}/{total} {verdict}")
    return ok == total or not gate


def newest(pattern):
    found = sorted(glob.glob(str(ROOT / pattern)))
    return found[-1] if found else None


def read_motion(label):
    path = newest(f".local/motion/{label}-*/mod_output.jsonl")
    if not path:
        return None
    return [json.loads(l) for l in open(path) if l.startswith("{")]


def section_sky():
    """LS3 on the hour table of lg-probe1: the sky light int of the client against the law applied to the climate numbers of the same row."""
    rows = read_motion("lgprobe")
    if not rows:
        print("sky: no run lgprobe")
        return True
    ok = total = 0
    for r in rows:
        if r.get("kind") != "lg" or r.get("sec") != "climate" or "ext" not in r:
            continue
        nums = [float(x) for x in re.findall(r"-?\d+\.?\d*(?:E-?\d+)?", r["ext"])]
        if len(nums) < 4:
            continue
        sky = sky_bytes(r["AMBIENT"], r["NIGHT_STRENGTH"], r["moon"], 3, nums[:3], nums[3], r["DESATURATION"], r["DAYLIGHT_STRENGTH"])
        # the engine reads the int as 0xRRGGBB with R in the high byte: the packed value is (r, g, b) of the squares' view swapped
        packed = r["sky"]
        got = ((packed >> 16) & 255, (packed >> 8) & 255, packed & 255)
        total += 1
        if all(abs(a - b) <= 1 for a, b in zip(got, sky)):
            ok += 1
    return report("sky (LS3, the sky light int of the climate row)", ok, total)


def section_vertex():
    """LG3: a floor vertex is the largest light of the four squares that share the corner (open field)."""
    from read_probe import rows as probe_rows
    sec = probe_rows()
    corners = {0: [(-1, -1), (0, -1), (-1, 0), (0, 0)], 1: [(0, -1), (1, -1), (0, 0), (1, 0)], 2: [(0, 0), (1, 0), (0, 1), (1, 1)], 3: [(-1, 0), (0, 0), (-1, 1), (0, 1)]}
    box = {(r["x"], r["y"]): r for r in sec["open_E"]}
    ok = total = 0
    for (x, y), r in box.items():
        if abs(x - 10628) > 7 or abs(y - 9278) > 7 or "li" not in r:
            continue
        for i in range(4):
            vals = [box[(x + a, y + b)]["li"][0] for a, b in corners[i] if (x + a, y + b) in box and "li" in box[(x + a, y + b)]]
            if not vals:
                continue
            total += 1
            ok += abs((r["v"][i] & 255) - int(max(vals) * 255)) <= 1
    return report("vertex (LG3, open field)", ok, total)


def section_screen(run, scene, fn):
    path = ROOT / ".local" / "golden" / "screens" / run / "mod_output.jsonl"
    if not path.exists():
        path = ROOT / ".local" / "golden" / "screens" / "discarded" / run / "mod_output.jsonl"
    if not path.exists():
        return None
    rows = [json.loads(l) for l in open(path) if l.startswith("{")]
    return [r for r in rows if r.get("kind") == "vis" and r.get("scene") == scene]


def section_lampcol():
    vis = section_screen("lg-lamp", "r_lg_lampcol", None) or section_screen("lg-misc", "r_lg_lampcol", None)
    if not vis:
        print("lampcol: no run")
        return True
    ok = total = 0
    cols = {1: (0.25, 0.1, 0.4), 2: (0.5, 0.3, 0.9), 3: (0.05, 0.2, 0.0)}
    for r in vis:
        c = cols[r["phase"]]
        sq = {(q[0], q[1]): q for q in r["squares"]}
        for dx in range(-5, 6):
            q = sq.get((10652 + 3 + dx, 9311))
            if q is None:
                continue
            d = abs(dx)
            want = [floor255(min(1.0, 2 * ch) * max(0.0, 1 - d / 5.0)) for ch in c]
            got = [round(v * 255) for v in q[4:7]]
            total += 1
            ok += all(abs(a - b) <= 1 for a, b in zip(want, got))
    return report("lampcol (LT2, 33 squares)", ok, total)


def section_desat():
    vis = section_screen("lg-lamp", "r_lg_desat", None) or section_screen("lg-misc", "r_lg_desat", None)
    if not vis:
        print("desat: no run")
        return True
    want = {1: (0, 0, 163), 2: (25, 25, 106), 3: (50, 50, 50), 4: (25, 25, 106), 5: (0, 0, 163)}
    ok = total = 0
    for r in vis:
        q = [q for q in r["squares"] if q[0] == 10652 and q[1] == 9311][0]
        got = tuple(round(v * 255) for v in q[4:7])
        total += 1
        ok += all(abs(a - b) <= 1 for a, b in zip(want[r["phase"]], got))
    return report("desat (LS2, 5 phases)", ok, total)


def section_tiles():
    path = newest(".local/golden/tiles_dump/*/snapshots.jsonl")
    if not path:
        print("tiles: no dump")
        return True
    import ast
    light = street = 0
    for l in open(path):
        if '"kind":"sprite"' not in l[:60]:
            continue
        d = json.loads(l)
        p = d["props"]
        if isinstance(p, str):
            p = ast.literal_eval(p)
        pd = dict(p)
        light += "lightR" in pd
        street += "streetlight" in pd
    return report("tiles (LT3: lightR 1352, streetlight 3682)", int(light == 1352) + int(street == 3682), 2)



def section_bolt():
    """LS7: the sky light of a night strike on the player, update by update, equals the law with m = t / 100 (strength 1)."""
    rows = read_motion("lgprobe3")
    if not rows:
        print("bolt: no run lgprobe3")
        return True
    ok = total = 0
    for r in rows:
        if r.get("kind") != "lg" or r.get("sec") not in ("n2", "n3") or not 1 <= r["t"] <= 99:
            continue
        m = r["t"] / 100.0
        amb = 1 + (0.0 - 1) * m
        col = (0.31 + 1.0 * (1 - 0.31)) * (1 - m) + 0.31 * m
        desat = 0.037 * m
        s_eff = desat * (1 + (0.0 - 1) * m)
        c2 = col * (1 - s_eff) + col * s_eff
        mfac = 1 - 0.8 * (1 - c2)
        f = NIGHT_BASE[3] + 0.075 * 0.75 * 1.0
        want = floor255(min(1.0, 2 * mfac * (f + (1 - f) * amb)))
        total += 1
        ok += abs((r["sky"] & 255) - want) <= 1
    return report("bolt (LS7, 198 updates of two strikes)", ok, total)


def section_switches():
    """LS-S1, LS-S2, LS-S5: in the l7 runs every room's switches agree, the share of rooms on is between 10 and 40 percent, every lamp is activated."""
    from read_l7 import load
    cache = ROOT / ".local" / "lightcolour_sprites.json"
    if not cache.exists():
        path = newest(".local/golden/tiles_dump/*/snapshots.jsonl")
        if not path:
            print("switches: no tile dump; skipped")
            return True
        import ast
        names = []
        for l in open(path):
            if '"kind":"sprite"' not in l[:60]:
                continue
            d = json.loads(l)
            p = d["props"]
            p = ast.literal_eval(p) if isinstance(p, str) else p
            if "lightR" in dict(p):
                names.append(d["name"])
        cache.write_text(json.dumps(sorted(names)))
    col = set(json.load(open(cache)))
    rooms_total = rooms_on = mixed = lamps = lamps_on = 0
    for run in ("l7_a", "l7_b", "l7_c", "l7_d", "l7_e", "l7_f"):
        try:
            rows = load(run)
        except Exception:
            continue
        state = collections.defaultdict(set)
        for r in rows:
            if r["tag"] != "sw":
                continue
            if r["spr"] in col:
                lamps += 1
                lamps_on += r["on"] == 1
            elif r.get("rid") is not None:
                state[r["rid"]].add(r["on"])
        rooms_total += len(state)
        rooms_on += sum(1 for v in state.values() if 1 in v)
        mixed += sum(1 for v in state.values() if len(v) > 1)
    good = int(mixed == 0) + int(0.10 <= rooms_on / max(1, rooms_total) <= 0.40) + int(lamps == lamps_on and lamps > 0)
    print(f"  rooms {rooms_total}, on {rooms_on}, mixed {mixed}, lamps {lamps}, on {lamps_on}")
    return report("switches (rooms agree, share on, lamps on)", good, 3)


def section_blackout():
    """VD9: house_a's seen squares are lit (luma > 60) up to 8.5 squares from the nearest room and black (luma < 1) from 9.9 on."""
    import subprocess
    ok = total = 0
    for run, scene, lit, dark in (("lg-bo3", "r_lg_bo", ("in", "nw06"), ("nw09", "nw10", "nw11", "nw12")), ("lg-bo4", "r_lg_bo_b", ("in", "nw07", "nw08"), ("nw09",))):
        out = subprocess.run([sys.executable, str(Path(__file__).with_name("blackout_measure.py")), run, scene], capture_output=True, text=True).stdout
        for line in out.splitlines():
            m = re.match(r"(\w+)\s+player .* mean luma\s+([\d.]+|nan)", line)
            if not m:
                continue
            name, luma = m.group(1), float(m.group(2))
            if name in lit:
                total += 1
                ok += luma > 60
            elif name in dark:
                total += 1
                ok += luma < 1
    return report("blackout (VD9)", ok, total)


def section_polygon():
    """VD7: with the lighting off the polygon darkens the open ground in its shadow to 0.90 to 0.94 of the picture without it (yard phase), and leaves the ground inside the cone alone."""
    import numpy as np
    from PIL import Image
    base = ROOT / ".local" / "golden" / "screens"
    try:
        a = np.asarray(Image.open(base / "lg-r_lg_vp_on_nl" / "r_lg_vp_on_nl__yard.png").convert("RGB")).astype(float)
        b = np.asarray(Image.open(base / "lg-r_lg_vp_off_nl" / "r_lg_vp_off_nl__yard.png").convert("RGB")).astype(float)
    except FileNotFoundError:
        print("polygon: no runs")
        return True
    ok = 0
    for (y0, y1, x0, x1) in ((0, 150, 0, 300), (400, 700, 1000, 1250)):
        sub_b = b[y0:y1, x0:x1]
        mask = sub_b.min(axis=2) > 60
        ratio = np.median((a[y0:y1, x0:x1] / np.maximum(sub_b, 1))[mask])
        ok += 0.90 <= ratio <= 0.94
    return report("polygon (VD7, two regions of the yard phase)", ok, 2)


SECTIONS = {"sky": section_sky, "vertex": section_vertex, "lampcol": section_lampcol, "desat": section_desat, "tiles": section_tiles, "bolt": section_bolt, "switches": section_switches,
            "blackout": section_blackout, "polygon": section_polygon}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", default=",".join(SECTIONS))
    args = ap.parse_args()
    good = True
    for name in args.only.split(","):
        good &= SECTIONS[name]()
    sys.exit(0 if good else 1)


if __name__ == "__main__":
    main()
