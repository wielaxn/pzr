#!/usr/bin/env python3
"""Exact comparison of our offscreen render's sidecars with the stock screenshot oracle's (harness render_projection).

    python3 tools/parity/render_projection/compare.py [--golden-root DIR] [--engine DIR] [--show N] [--json OUT]
    python3 tools/parity/render_projection/compare.py --self-test

For every shot of the golden runs listed in scenario.toml ([compare] runs) the engine's sidecar `<shot>.json` is compared
with the stock sidecar as docs/dev/tool-formats.md section 1.3 says: the resolved scene (selected keys), resolution, zoom,
game time, phase, zombie count, `projection.camera` (per-key tolerance classes), every probed square of `projection.points`
by (label, x, y, z) (iso numbers exact, exact and pixel positions within 0.05, target 0), the linear fit, and the checks
of our side. Climate numbers are compared with the tolerance of scenario.toml. `visibility` is not compared yet (the
renderer lists it as unsupported). Exit status 0 only when there is no difference. Python 3.11+, standard library only.
"""
import argparse
import collections
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
HERE = Path(__file__).resolve().parent
GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"
ENGINE_DIR = engine_out(ROOT) / "render_projection"

SCENE_KEYS = ("x", "y", "z", "zoom", "hour", "weather", "ui", "player", "facing", "ox", "oy", "resolution", "name",
              "shot_name", "objects", "probes")
STALE_KEYS = ("name", "x", "y", "z")           # a golden shot taken from a scene file that has changed since
EXACT_CAMERA = ("screenW", "screenH", "left", "top", "width", "height")
CAMERA_TOLERANCE = {"offX": 0.05, "offY": 0.05, "zoom": 0.001, "hour": 0.001, "px": 0.001, "py": 0.001, "pz": 0.001,
                    "playerAlpha": 0.01, "fog": 0.01, "cloud": 0.01, "precipitation": 0.01, "wind": 0.01}
CLIMATE_KEYS = ("daylight", "night", "globalLight")
POSITION_TOLERANCE = 0.05
FIT_RESIDUAL_LIMIT = 0.5
HOUR_TOLERANCE = 0.001
# Checks of our side that are explained when the sidecar names the object kinds it did not draw.
OBJECT_CHECKS = ("objects_placed", "objects_seen_by_client")


def load_sidecars(folder):
    """{shot name: sidecar} of the `*.json` files of a folder, without meta.json and the extra `*.squares.json`."""
    found = {}
    for path in sorted(Path(folder).glob("*.json")):
        if path.name == "meta.json" or path.name.endswith(".squares.json"):
            continue
        found[path.stem] = json.loads(path.read_text())
    return found


def close(a, b, tolerance):
    try:
        return abs(float(a) - float(b)) <= tolerance
    except (TypeError, ValueError):
        return a == b


def is_stale(gold, ours):
    """The golden shot was taken from a different scene file than ours (the scene changed after the run)."""
    g, o = gold.get("scene") or {}, ours.get("scene") or {}
    return any(g.get(k) != o.get(k) for k in STALE_KEYS)


def compare_scene(gold, ours):
    g, o = gold.get("scene") or {}, ours.get("scene") or {}
    diffs = []
    for key in SCENE_KEYS:
        gv, ov = g.get(key), o.get(key)
        if isinstance(gv, (int, float)) and not isinstance(gv, bool) and isinstance(ov, (int, float)):
            if not close(gv, ov, 1e-9):
                diffs.append(f"scene.{key}: stock {gv!r} ours {ov!r}")
        elif gv != ov:
            diffs.append(f"scene.{key}: stock {gv!r} ours {ov!r}")
    for key in ("resolution", "phase", "zombies_in_world"):
        if gold.get(key) != ours.get(key):
            diffs.append(f"{key}: stock {gold.get(key)!r} ours {ours.get(key)!r}")
    if not close(gold.get("zoom"), ours.get("zoom"), 0.001):
        diffs.append(f"zoom: stock {gold.get('zoom')} ours {ours.get('zoom')}")
    gt, ot = gold.get("game_time") or {}, ours.get("game_time") or {}
    if not close(gt.get("hour"), ot.get("hour"), HOUR_TOLERANCE):
        diffs.append(f"game_time.hour: stock {gt.get('hour')} ours {ot.get('hour')}")
    for key in ("start_month", "start_day"):
        if gt.get(key) != ot.get(key):
            diffs.append(f"game_time.{key}: stock {gt.get(key)} ours {ot.get(key)}")
    return diffs


def compare_camera(gold, ours, climate_tolerance, spread):
    g = (gold.get("projection") or {}).get("camera") or {}
    o = (ours.get("projection") or {}).get("camera") or {}
    diffs = []
    for key, gv in g.items():
        ov = o.get(key)
        if key in EXACT_CAMERA:
            ok = gv == ov
        elif key in CLIMATE_KEYS:
            spread[key] = max(spread.get(key, 0.0), abs(float(gv) - float(ov if ov is not None else 1e9)))
            ok = close(gv, ov, climate_tolerance)
        else:
            ok = close(gv, ov, CAMERA_TOLERANCE.get(key, 0.001))
        if not ok:
            diffs.append(f"camera.{key}: stock {gv} ours {ov}")
    return diffs


def point_table(sidecar):
    points = (sidecar.get("projection") or {}).get("points") or []
    return {(p[0], p[1], p[2], p[3]): p for p in points}


def compare_points(gold, ours, worst):
    g, o = point_table(gold), point_table(ours)
    diffs = []
    for key, gp in g.items():
        op = o.get(key)
        if op is None:
            diffs.append(f"point {key[0]} ({key[1]},{key[2]},{key[3]}): missing on our side")
            continue
        if gp[4:6] != op[4:6]:
            diffs.append(f"point {key[0]}: iso stock {gp[4:6]} ours {op[4:6]}")
        for name, index in (("exact_x", 6), ("exact_y", 7), ("pixel_x", 8), ("pixel_y", 9)):
            delta = abs(float(gp[index]) - float(op[index]))
            worst[name] = max(worst.get(name, 0.0), delta)
            if delta > POSITION_TOLERANCE:
                diffs.append(f"point {key[0]}: {name} stock {gp[index]} ours {op[index]}")
    for key in o:
        if key not in g:
            diffs.append(f"point {key[0]} ({key[1]},{key[2]},{key[3]}): only on our side")
    return diffs


def compare_fit(gold, ours):
    g = (gold.get("projection") or {}).get("fit") or {}
    o = (ours.get("projection") or {}).get("fit") or {}
    diffs = []
    for axis in ("x", "y"):
        for key in ("per_square_x", "per_square_y"):
            if (g.get(axis) or {}).get(key) != (o.get(axis) or {}).get(key):
                diffs.append(f"fit.{axis}.{key}: stock {(g.get(axis) or {}).get(key)} ours {(o.get(axis) or {}).get(key)}")
        if not close((g.get(axis) or {}).get("offset"), (o.get(axis) or {}).get("offset"), POSITION_TOLERANCE):
            diffs.append(f"fit.{axis}.offset: stock {(g.get(axis) or {}).get('offset')} ours {(o.get(axis) or {}).get('offset')}")
    for name, side in (("stock", g), ("ours", o)):
        if not float(side.get("max_residual_px", 1e9)) < FIT_RESIDUAL_LIMIT:
            diffs.append(f"fit.max_residual_px {name}: {side.get('max_residual_px')} not below {FIT_RESIDUAL_LIMIT}")
    return diffs


def compare_checks(ours):
    """Every check of our side must be ok; the object checks are explained by an `unsupported` entry for objects."""
    explained = any(u.startswith("objects:") for u in ours.get("unsupported") or [])
    diffs = []
    for check in ours.get("checks") or []:
        if check.get("ok"):
            continue
        if check.get("check") in OBJECT_CHECKS and explained:
            continue
        diffs.append(f"check {check.get('check')} failed on our side: {check.get('detail')}")
    return diffs


def compare_shot(gold, ours, climate_tolerance, spread, worst):
    diffs = compare_scene(gold, ours)
    diffs += compare_camera(gold, ours, climate_tolerance, spread)
    diffs += compare_points(gold, ours, worst)
    diffs += compare_fit(gold, ours)
    diffs += compare_checks(ours)
    if ours.get("producer") != "pzr" or ours.get("format") != "pzr-scene-sidecar/1":
        diffs.append(f"format/producer: {ours.get('format')!r} {ours.get('producer')!r}")
    return diffs


def run(golden_root, engine, runs, allowed_stale, climate_tolerance, show):
    engine_shots = load_sidecars(engine)
    spread, worst, unsupported = {}, {}, collections.Counter()
    compared = stale = vis_listed = 0
    failures = []
    for run_id in runs:
        for shot, gold in load_sidecars(Path(golden_root) / run_id).items():
            label = f"{run_id}/{shot}"
            ours = engine_shots.get(shot)
            if ours is None:
                failures.append((label, ["no sidecar from our renderer"]))
                continue
            if is_stale(gold, ours):
                stale += 1
                if label not in allowed_stale:
                    failures.append((label, ["scene differs from the golden one and is not in [compare] stale"]))
                continue
            compared += 1
            vis_listed += bool(gold.get("visibility"))
            unsupported.update(u.split(" (")[0].split(":")[0] for u in ours.get("unsupported") or [])
            diffs = compare_shot(gold, ours, climate_tolerance, spread, worst)
            if diffs:
                failures.append((label, diffs))
    return {"compared": compared, "stale": stale, "failures": failures, "spread": spread, "worst": worst,
            "unsupported": dict(unsupported), "vis_listed": vis_listed}


def report(result, show):
    for label, diffs in result["failures"][:show]:
        print(f"DIFF {label}: {len(diffs)} difference(s)")
        for d in diffs[:5]:
            print(f"    {d}")
    worst = result["worst"]
    print(f"{result['compared']} shots compared, {result['stale']} stale golden shots skipped (scene file changed since "
          f"the run), {len(result['failures'])} with differences")
    print("largest position difference over all points (target 0): " +
          ", ".join(f"{k} {v:g}" for k, v in sorted(worst.items())))
    print("largest climate difference (stock runs differ among themselves): " +
          ", ".join(f"{k} {v:.4f}" for k, v in sorted(result["spread"].items())))
    print(f"scene features our renderer named unsupported (not compared here): {result['unsupported']}; "
          f"{result['vis_listed']} shots carry a stock visibility listing, which is not compared yet")


def self_test():
    point = lambda x, ex: ["grid:0,0", x, 20, 0, 64 * (x - 20), 32 * (x + 20), ex, 384, ex, 384.0]
    sidecar = lambda ex: {
        "format": "pzr-scene-sidecar/1", "producer": "pzr", "resolution": "1280x720", "zoom": 1, "phase": None,
        "zombies_in_world": 0, "game_time": {"hour": 12, "start_month": 7, "start_day": 9},
        "scene": {"x": 10, "y": 20, "z": 0, "zoom": 1, "name": "s", "objects": []},
        "projection": {"camera": {"offX": 5, "offY": 6, "zoom": 1, "screenW": 1280, "screenH": 720, "daylight": 0.85},
                       "points": [point(10, ex)],
                       "fit": {"x": {"per_square_x": 64, "per_square_y": -64, "offset": -5},
                               "y": {"per_square_x": 32, "per_square_y": 32, "offset": -6}, "max_residual_px": 0}},
        "checks": [{"check": "png_size", "ok": True, "detail": ""}], "unsupported": []}
    spread, worst = {}, {}
    assert compare_shot(sidecar(640), sidecar(640), 0.02, spread, worst) == []
    assert any("exact_x" in d for d in compare_shot(sidecar(640), sidecar(641), 0.02, spread, worst))
    other = sidecar(640)
    other["projection"]["camera"]["daylight"] = 0.9
    assert any("daylight" in d for d in compare_shot(sidecar(640), other, 0.02, spread, worst))
    other = sidecar(640)
    other["checks"] = [{"check": "png_not_blank", "ok": False, "detail": "x"}]
    assert any("png_not_blank" in d for d in compare_shot(sidecar(640), other, 0.02, spread, worst))
    moved = sidecar(640)
    moved["scene"]["x"] = 11
    assert is_stale(sidecar(640), moved)
    print("self-test ok")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--golden-root", default=str(GOLDEN_ROOT))
    parser.add_argument("--engine", default=str(ENGINE_DIR))
    parser.add_argument("--show", type=int, default=10, help="how many failing shots to list")
    parser.add_argument("--json", help="write the result as JSON")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    table = tomllib.loads((HERE / "scenario.toml").read_text())["compare"]
    result = run(args.golden_root, args.engine, table["runs"], set(table.get("stale", [])),
                 float(table["climate_tolerance"]), args.show)
    report(result, args.show)
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=1, default=str) + "\n")
    return 1 if result["failures"] or not result["compared"] else 0


if __name__ == "__main__":
    sys.exit(main())
