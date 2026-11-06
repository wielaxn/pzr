#!/usr/bin/env python3
"""Image diff: compare two screenshots (and their sidecar JSONs) and say how far apart they are.

    python3 tools/imgdiff.py A.png B.png [--id NAME] [--max-rmse 5] [--min-ssim 0.9] [--max-changed 20]
                             [--max-region-rmse 8] [--max-position-delta 0] [--scenario FILE.toml]
    python3 tools/imgdiff.py --self-test

A is the reference (the stock client's golden), B is the candidate (our render). The sidecar of each image is
`<name>.json` beside it (the screens.py format, `projection.points` and `projection.camera`); give another with
`--sidecar-a/--sidecar-b`, or turn the lookup off with `--no-sidecar`.

Output goes to `.local/reports/imgdiff/<id>/` (`--out-root` changes the root): `report.html` (open it in a browser: A, B,
swipe, overlay, heatmap, region grid, position table), `verdict.json` (machine verdict), `overlay.png`, `heatmap.png`,
`a.png`, `b.png`. Exit status: 0 pass (or no thresholds given), 1 fail, 2 usage or input error.

Metrics (all on RGB, 8 bit; "percent" means percent of the full 0..255 range):
  rmse_percent     root-mean-square error over all pixels and channels, 100 * sqrt(mean((a-b)^2)) / 255. The headline
                   number: one figure, it punishes a few large errors more than many small ones, and it is the figure
                   already used in the docs (GPU against software GL on the same scene: about 4 percent). 0 is
                   identical; two different flat colours across the whole frame is far above 50.
  ssim             structural similarity of the luma (Rec. 601), 8x8 sliding window, the usual constants, mean over all
                   windows; 1.0 is identical. It is the perceptual-ish check: a frame shifted by a pixel or a missing
                   sprite lowers it a lot while a uniform brightness change barely does, the opposite of RMSE.
  changed_percent  share of pixels whose largest channel difference is above `--pixel-tol` (default 16 of 255). It
                   tells "tiny differences everywhere" (low RMSE, high changed) from "a few big patches".
  region scores    the same three numbers per cell of a grid (`--grid CxR`, default 4x4) and per `--region name=x,y,w,h`.
                   `--max-region-rmse` makes every region answer for itself so one wrong sprite cannot hide in a mean.
  positions        per sidecar point (label, x, y, z): the difference B minus A of pixel_x/pixel_y (and exact_x/exact_y),
                   in pixels. `--max-position-delta 0` demands exact equality; points present on one side only fail too.

Ignored pixels: `compare(..., ignore_rects=[(x, y, w, h)])` leaves rectangles out of every score (RMSE and changed share over the
other pixels, SSIM windows that touch them dropped, regions likewise), for a part of a picture that is not content, such as the red
ERROR box of the stock client. The verdict lists the rectangles, the count of ignored pixels and `rmse_percent_unmasked`.

Thresholds: a check passes when the value is within its limit (<= for errors, >= for ssim). Limits come from the command
line, or from a scenario file given with `--scenario`, whose `[imgdiff]` table uses the option names with underscores
(`max_rmse_percent`, `min_ssim`, `max_changed_percent`, `max_region_rmse_percent`, `min_region_ssim`,
`max_position_delta_px`, `pixel_tol`, `grid = "4x4"`, and `[imgdiff.regions]` as `name = [x, y, w, h]`). The command line
wins. Without any limit the verdict is `"pass": null` (report only). Standard library plus Pillow and numpy (both
installed on this machine; the tool stops with a clear message when they are missing). Self-test: `--self-test`.
"""
import argparse
import datetime
import json
import math
import re
import sys
import tomllib
from pathlib import Path

try:
    import numpy as np
    from PIL import Image, ImageDraw
except ImportError as error:  # pragma: no cover
    sys.exit(f"imgdiff needs Pillow and numpy: {error}")

sys.path.insert(0, str(Path(__file__).resolve().parent))
import imgdiff_html  # noqa: E402

REPO = Path(__file__).resolve().parent.parent
DEFAULT_OUT_ROOT = REPO / ".local" / "reports" / "imgdiff"
FULL_RANGE = 255.0
PIXEL_TOL_DEFAULT = 16
SSIM_WINDOW = 8
SSIM_C1 = (0.01 * FULL_RANGE) ** 2
SSIM_C2 = (0.03 * FULL_RANGE) ** 2
HEAT_FULL_SCALE_DEFAULT = 0.25  # an RMS channel difference of 25 percent of the range is white in the heatmap
LUMA_WEIGHTS = (0.299, 0.587, 0.114)
POSITION_FIELDS = ("pixel_x", "pixel_y", "exact_x", "exact_y")
POINT_COLUMNS = ("label", "x", "y", "z", "iso_x", "iso_y", "exact_x", "exact_y", "pixel_x", "pixel_y")
SCENE_FIELDS = ("resolution", "zoom")
CAMERA_FIELDS = ("offX", "offY", "zoom", "screenW", "screenH", "hour", "daylight", "night", "globalLight", "px", "py", "pz")
# threshold name -> (command-line flag, direction); "max" means value <= limit, "min" means value >= limit.
THRESHOLDS = {
    "max_rmse_percent": "max", "min_ssim": "min", "max_changed_percent": "max",
    "max_region_rmse_percent": "max", "min_region_ssim": "min", "max_position_delta_px": "max",
}


class InputError(Exception):
    """A bad argument or unreadable file: exit status 2."""


# ---------------------------------------------------------------- pixels

def load_rgb(path):
    """The picture as an int16 array (height, width, 3); transparency is dropped."""
    try:
        with Image.open(path) as image:
            return np.asarray(image.convert("RGB"), dtype=np.int16)
    except (OSError, ValueError) as error:
        raise InputError(f"cannot read image {path}: {error}") from error


def luma(rgb):
    return sum(weight * rgb[:, :, channel] for channel, weight in enumerate(LUMA_WEIGHTS)).astype(np.float64)


def window_sums(plane, size):
    """Sum over every size x size window of a 2D float array, using an integral image."""
    integral = np.zeros((plane.shape[0] + 1, plane.shape[1] + 1))
    integral[1:, 1:] = plane.cumsum(0).cumsum(1)
    return integral[size:, size:] - integral[:-size, size:] - integral[size:, :-size] + integral[:-size, :-size]


def ssim_map(rgb_a, rgb_b):
    """Structural similarity per window (array of shape (h-k+1, w-k+1)), k = SSIM_WINDOW or the smaller side."""
    a, b = luma(rgb_a), luma(rgb_b)
    size = min(SSIM_WINDOW, a.shape[0], a.shape[1])
    count = size * size
    mean_a, mean_b = window_sums(a, size) / count, window_sums(b, size) / count
    var_a = window_sums(a * a, size) / count - mean_a ** 2
    var_b = window_sums(b * b, size) / count - mean_b ** 2
    covariance = window_sums(a * b, size) / count - mean_a * mean_b
    numerator = (2 * mean_a * mean_b + SSIM_C1) * (2 * covariance + SSIM_C2)
    denominator = (mean_a ** 2 + mean_b ** 2 + SSIM_C1) * (var_a + var_b + SSIM_C2)
    return numerator / denominator


# Ignored pixels (`ignore_rects`, a list of (x, y, w, h)): a part of one picture that is not content, such as the red ERROR box
# the stock client draws over a screenshot. They count in no score: RMSE and the changed share are taken over the other pixels
# only, and an SSIM window that touches an ignored pixel is left out of the mean.

def ignore_mask(shape, rects):
    """Boolean (height, width) array, True where a pixel is ignored; None when nothing is ignored."""
    if not rects:
        return None
    mask = np.zeros(shape[:2], dtype=bool)
    for x, y, w, h in rects:
        mask[max(0, y):max(0, y + h), max(0, x):max(0, x + w)] = True
    return mask if mask.any() else None


def ignored_windows(mask, size):
    """Boolean array of the SSIM map's shape, True for a window that holds an ignored pixel."""
    return window_sums(mask.astype(np.float64), size) > 0.5


def rmse_percent(diff, ignore=None):
    kept = diff if ignore is None else diff[~ignore]
    return 100.0 * math.sqrt(float(np.mean(kept.astype(np.float64) ** 2))) / FULL_RANGE if kept.size else 0.0


def changed_percent(diff, pixel_tol, ignore=None):
    changed = diff.max(axis=2) > pixel_tol
    return 100.0 * float(np.mean(changed if ignore is None else changed[~ignore])) if changed.size else 0.0


def score_block(diff, ssim, pixel_tol, ignore=None, ssim_ignore=None):
    """The three scores of one rectangle: diff is (h, w, 3), ssim the matching slice of the SSIM map (maybe empty);
    `ignore` and `ssim_ignore` are the matching slices of the ignore mask and of the ignored SSIM windows."""
    kept_ssim = ssim if ssim_ignore is None else ssim[~ssim_ignore]
    return {
        "rmse_percent": rmse_percent(diff, ignore),
        "ssim": float(kept_ssim.mean()) if kept_ssim.size else None,
        "changed_percent": changed_percent(diff, pixel_tol, ignore),
        "pixels": int(diff.shape[0] * diff.shape[1]) - (0 if ignore is None else int(ignore.sum())),
    }


def whole_image_scores(rgb_a, rgb_b, ssim, pixel_tol, ignore=None):
    diff = np.abs(rgb_a - rgb_b)
    ssim_ignore = None if ignore is None else ignored_windows(ignore, rgb_a.shape[0] - ssim.shape[0] + 1)
    scores = score_block(diff, ssim, pixel_tol, ignore, ssim_ignore)
    kept = diff if ignore is None else diff[~ignore]
    scores["rmse_percent_by_channel"] = [rmse_percent(diff[:, :, c:c + 1], ignore) for c in range(3)]
    scores["mean_abs_percent"] = 100.0 * float(kept.mean()) / FULL_RANGE if kept.size else 0.0
    scores["max_channel_diff"] = int(kept.max()) if kept.size else 0
    if ignore is not None:
        scores["rmse_percent_unmasked"] = rmse_percent(diff)
        scores["ignored_pixels"] = int(ignore.sum())
    return scores


# ---------------------------------------------------------------- regions

def parse_grid(text):
    match = re.fullmatch(r"(\d+)x(\d+)", str(text))
    if not match or int(match[1]) < 1 or int(match[2]) < 1:
        raise InputError(f"bad grid {text!r}, want COLSxROWS such as 4x4")
    return int(match[1]), int(match[2])


def grid_regions(width, height, columns, rows):
    """Named rectangles (x, y, w, h) that tile the image; the name is r<row>c<col>, counting from 0 at the top left."""
    xs = [round(i * width / columns) for i in range(columns + 1)]
    ys = [round(i * height / rows) for i in range(rows + 1)]
    return {f"r{row}c{col}": (xs[col], ys[row], xs[col + 1] - xs[col], ys[row + 1] - ys[row])
            for row in range(rows) for col in range(columns)}


def parse_region(text):
    match = re.fullmatch(r"([\w.:-]+)=(\d+),(\d+),(\d+),(\d+)", text)
    if not match:
        raise InputError(f"bad region {text!r}, want name=x,y,w,h")
    return match[1], tuple(int(match[i]) for i in range(2, 6))


def region_scores(rgb_a, rgb_b, ssim, regions, pixel_tol, ignore=None):
    """Scores per named rectangle, clipped to the image. A window of the SSIM map belongs to the region holding its corner."""
    height, width = rgb_a.shape[:2]
    ssim_ignore = None if ignore is None else ignored_windows(ignore, height - ssim.shape[0] + 1)
    result = {}
    for name, (x, y, w, h) in regions.items():
        x0, y0, x1, y1 = max(0, x), max(0, y), min(width, x + w), min(height, y + h)
        if x1 <= x0 or y1 <= y0:
            raise InputError(f"region {name} lies outside the {width}x{height} image")
        diff = np.abs(rgb_a[y0:y1, x0:x1] - rgb_b[y0:y1, x0:x1])
        entry = score_block(diff, ssim[y0:y1, x0:x1], pixel_tol,
                            None if ignore is None else ignore[y0:y1, x0:x1],
                            None if ssim_ignore is None else ssim_ignore[y0:y1, x0:x1])
        entry.update(x=x0, y=y0, w=x1 - x0, h=y1 - y0)
        result[name] = entry
    return result


# ---------------------------------------------------------------- sidecars

def sidecar_path_for(image_path):
    candidate = Path(image_path).with_suffix(".json")
    return candidate if candidate.is_file() else None


def read_sidecar(path):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise InputError(f"cannot read sidecar {path}: {error}") from error


def sidecar_points(sidecar):
    """{(label, x, y, z[, #n]): {field: number}} from the sidecar's projection points."""
    points = {}
    for row in (sidecar.get("projection") or {}).get("points", []):
        record = dict(zip(POINT_COLUMNS, row))
        key = (record["label"], record["x"], record["y"], record["z"])
        while key in points:  # the same square probed under the same label twice
            key = key + ("#",)
        points[key] = {name: record[name] for name in POSITION_FIELDS + ("iso_x", "iso_y")}
    return points


def compare_points(points_a, points_b):
    """Per point difference B minus A for every point on both sides, plus the labels found on one side only."""
    rows = []
    for key in sorted(points_a.keys() & points_b.keys(), key=str):
        a, b = points_a[key], points_b[key]
        dx, dy = b["pixel_x"] - a["pixel_x"], b["pixel_y"] - a["pixel_y"]
        rows.append({
            "label": key[0], "x": key[1], "y": key[2], "z": key[3],
            "a": [a["pixel_x"], a["pixel_y"]], "b": [b["pixel_x"], b["pixel_y"]],
            "dx": dx, "dy": dy, "distance": math.hypot(dx, dy),
            "exact_dx": b["exact_x"] - a["exact_x"], "exact_dy": b["exact_y"] - a["exact_y"],
        })
    rows.sort(key=lambda row: -row["distance"])
    label = lambda key: f"{key[0]} ({key[1]},{key[2]},{key[3]})"  # noqa: E731
    return {
        "matched": len(rows),
        "only_in_a": sorted(label(k) for k in points_a.keys() - points_b.keys()),
        "only_in_b": sorted(label(k) for k in points_b.keys() - points_a.keys()),
        "max_distance_px": max((row["distance"] for row in rows), default=0.0),
        "nonzero": sum(1 for row in rows if row["distance"] > 0),
        "points": rows,
    }


def compare_numbers(dict_a, dict_b, fields):
    """Fields that differ between two flat dictionaries, as {field: [a, b]}."""
    return {f: [dict_a.get(f), dict_b.get(f)] for f in fields if dict_a.get(f) != dict_b.get(f)}


def compare_sidecars(sidecar_a, sidecar_b):
    camera = lambda s: (s.get("projection") or {}).get("camera") or {}  # noqa: E731
    scene = lambda s: s.get("scene") or {}  # noqa: E731
    result = compare_points(sidecar_points(sidecar_a), sidecar_points(sidecar_b))
    result["camera_differences"] = compare_numbers(camera(sidecar_a), camera(sidecar_b), CAMERA_FIELDS)
    result["scene_differences"] = compare_numbers({**scene(sidecar_a), **sidecar_a}, {**scene(sidecar_b), **sidecar_b},
                                                  SCENE_FIELDS)
    return result


# ---------------------------------------------------------------- pictures

def heat_colors(strength):
    """Black, purple, red, yellow, white along 0..1, as uint8 RGB."""
    stops = np.array([0.0, 0.25, 0.5, 0.75, 1.0])
    ramp = {0: [0, 90, 255, 255, 255], 1: [0, 0, 30, 220, 255], 2: [0, 120, 40, 0, 255]}
    return np.stack([np.interp(strength, stops, ramp[c]) for c in range(3)], axis=-1).astype(np.uint8)


def heatmap_image(rgb_a, rgb_b, full_scale):
    diff = np.abs(rgb_a - rgb_b).astype(np.float64) / FULL_RANGE
    strength = np.clip(np.sqrt((diff ** 2).mean(axis=2)) / full_scale, 0.0, 1.0)
    return Image.fromarray(heat_colors(strength), "RGB")


def overlay_image(rgb_a, rgb_b, pixel_tol, position_rows):
    """Half and half blend of A and B, pixels over the tolerance tinted red, sidecar points drawn
    (green = A, magenta = B, yellow line between them when they differ)."""
    blend = (rgb_a.astype(np.float64) + rgb_b) / 2 * 0.7
    changed = np.abs(rgb_a - rgb_b).max(axis=2) > pixel_tol
    blend[changed] = blend[changed] * 0.4 + np.array([255.0, 40.0, 40.0]) * 0.6
    image = Image.fromarray(blend.astype(np.uint8), "RGB")
    draw = ImageDraw.Draw(image)
    for row in position_rows:
        (ax, ay), (bx, by) = row["a"], row["b"]
        if row["distance"] > 0:
            draw.line([ax, ay, bx, by], fill=(255, 230, 0), width=1)
        draw.ellipse([ax - 3, ay - 3, ax + 3, ay + 3], outline=(60, 255, 60))
        draw.line([bx - 3, by, bx + 3, by], fill=(255, 0, 255))
        draw.line([bx, by - 3, bx, by + 3], fill=(255, 0, 255))
    return image


# ---------------------------------------------------------------- verdict

def build_checks(thresholds, metrics, regions, positions, sidecars_present):
    """One entry per configured limit: {name, value, limit, direction, pass, detail}."""
    checks = []

    def add(name, value, limit, direction, detail=""):
        ok = value is not None and (value <= limit if direction == "max" else value >= limit)
        checks.append({"name": name, "value": value, "limit": limit, "direction": direction, "pass": bool(ok),
                       "detail": detail})

    if "max_rmse_percent" in thresholds:
        add("rmse_percent", metrics["rmse_percent"], thresholds["max_rmse_percent"], "max")
    if "min_ssim" in thresholds:
        add("ssim", metrics["ssim"], thresholds["min_ssim"], "min")
    if "max_changed_percent" in thresholds:
        add("changed_percent", metrics["changed_percent"], thresholds["max_changed_percent"], "max")
    if "max_region_rmse_percent" in thresholds and regions:
        worst = max(regions.items(), key=lambda item: item[1]["rmse_percent"])
        add("worst_region_rmse_percent", worst[1]["rmse_percent"], thresholds["max_region_rmse_percent"], "max", worst[0])
    if "min_region_ssim" in thresholds and regions:
        scored = [item for item in regions.items() if item[1]["ssim"] is not None]
        worst = min(scored, key=lambda item: item[1]["ssim"])
        add("worst_region_ssim", worst[1]["ssim"], thresholds["min_region_ssim"], "min", worst[0])
    if "max_position_delta_px" in thresholds:
        add_position_checks(add, thresholds["max_position_delta_px"], positions, sidecars_present)
    return checks


def add_position_checks(add, limit, positions, sidecars_present):
    if not sidecars_present or positions is None:
        add("position_delta_px", None, limit, "max", "no sidecar pair to compare")
        return
    worst = positions["points"][0]["label"] if positions["points"] and positions["max_distance_px"] > 0 else ""
    add("position_delta_px", positions["max_distance_px"], limit, "max", worst)
    unmatched = len(positions["only_in_a"]) + len(positions["only_in_b"])
    add("unmatched_points", unmatched, 0, "max", ", ".join((positions["only_in_a"] + positions["only_in_b"])[:5]))


def gather_thresholds(args, scenario_table):
    """Limits from the scenario table, overridden by the command line."""
    limits = {name: scenario_table[name] for name in THRESHOLDS if name in scenario_table}
    flags = {"max_rmse_percent": args.max_rmse, "min_ssim": args.min_ssim, "max_changed_percent": args.max_changed,
             "max_region_rmse_percent": args.max_region_rmse, "min_region_ssim": args.min_region_ssim,
             "max_position_delta_px": args.max_position_delta}
    limits.update({name: value for name, value in flags.items() if value is not None})
    return limits


def load_scenario(path):
    if not path:
        return {}
    try:
        with open(path, "rb") as handle:
            return tomllib.load(handle).get("imgdiff", {})
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise InputError(f"cannot read scenario {path}: {error}") from error


# ---------------------------------------------------------------- comparison

def report_id(path_a, path_b):
    def short(path):
        path = Path(path)
        return f"{path.parent.name}_{path.stem}" if path.parent.name else path.stem
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%S")
    return re.sub(r"[^\w.-]+", "-", f"{short(path_a)}-vs-{short(path_b)}-{stamp}")


def compare(path_a, path_b, *, out_root=DEFAULT_OUT_ROOT, run_id=None, thresholds=None, sidecar_a=None,
            sidecar_b=None, use_sidecars=True, pixel_tol=PIXEL_TOL_DEFAULT, grid="4x4", regions=None,
            heat_scale=HEAT_FULL_SCALE_DEFAULT, embed=True, ignore_rects=None):
    """Runs the whole comparison, writes the report folder and returns the verdict dictionary. `ignore_rects` lists (x, y, w, h)
    rectangles that count in no score (see "Ignored pixels"); the verdict names them and the unmasked RMSE."""
    thresholds = dict(thresholds or {})
    rgb_a, rgb_b = load_rgb(path_a), load_rgb(path_b)
    run_id = run_id or report_id(path_a, path_b)
    out_dir = Path(out_root) / run_id
    out_dir.mkdir(parents=True, exist_ok=True)
    verdict = {"tool": "imgdiff", "version": 1, "id": run_id, "a": str(path_a), "b": str(path_b),
               "created_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
               "size_a": list(rgb_a.shape[1::-1]), "size_b": list(rgb_b.shape[1::-1]),
               "thresholds": thresholds, "pixel_tol": pixel_tol}
    if rgb_a.shape != rgb_b.shape:
        return finish_mismatch(verdict, out_dir, path_a, path_b)

    ignore = ignore_mask(rgb_a.shape, ignore_rects)
    verdict["ignored_rects"] = [list(rect) for rect in (ignore_rects or [])] if ignore is not None else []
    ssim = ssim_map(rgb_a, rgb_b)
    metrics = whole_image_scores(rgb_a, rgb_b, ssim, pixel_tol, ignore)
    columns, rows = parse_grid(grid)
    all_regions = {**grid_regions(rgb_a.shape[1], rgb_a.shape[0], columns, rows), **(regions or {})}
    region_result = region_scores(rgb_a, rgb_b, ssim, all_regions, pixel_tol, ignore)
    positions, sidecar_files = sidecar_comparison(path_a, path_b, sidecar_a, sidecar_b, use_sidecars)
    checks = build_checks(thresholds, metrics, region_result, positions, positions is not None)

    pictures = {"a": Image.fromarray(rgb_a.astype(np.uint8), "RGB"), "b": Image.fromarray(rgb_b.astype(np.uint8), "RGB"),
                "overlay": overlay_image(rgb_a, rgb_b, pixel_tol, positions["points"] if positions else []),
                "heatmap": heatmap_image(rgb_a, rgb_b, heat_scale)}
    for name, picture in pictures.items():
        picture.save(out_dir / f"{name}.png")
    verdict.update(metrics=metrics, regions=region_result, sidecars=sidecar_files, positions=positions, checks=checks,
                   pass_=(all(c["pass"] for c in checks) if checks else None), heat_full_scale=heat_scale)
    write_outputs(verdict, out_dir, embed)
    return verdict


def sidecar_comparison(path_a, path_b, sidecar_a, sidecar_b, use_sidecars):
    """(comparison or None, {"a": path, "b": path}). Both sidecars must exist for a comparison."""
    if not use_sidecars:
        return None, {}
    found_a = Path(sidecar_a) if sidecar_a else sidecar_path_for(path_a)
    found_b = Path(sidecar_b) if sidecar_b else sidecar_path_for(path_b)
    if not (found_a and found_b):
        return None, {"a": str(found_a) if found_a else None, "b": str(found_b) if found_b else None}
    return compare_sidecars(read_sidecar(found_a), read_sidecar(found_b)), {"a": str(found_a), "b": str(found_b)}


def finish_mismatch(verdict, out_dir, path_a, path_b):
    """Different sizes cannot be compared pixel by pixel: a failing verdict and a page that says so."""
    verdict["checks"] = [{"name": "same_size", "value": verdict["size_b"], "limit": verdict["size_a"],
                          "direction": "equal", "pass": False, "detail": "image sizes differ"}]
    verdict.update(pass_=False, metrics=None, regions={}, sidecars={}, positions=None)
    write_outputs(verdict, out_dir, True)
    return verdict


def write_outputs(verdict, out_dir, embed):
    out = dict(verdict)
    out["pass"] = out.pop("pass_")
    (out_dir / "verdict.json").write_text(json.dumps(out, indent=1, default=str) + "\n")
    images = {name: (out_dir / f"{name}.png") for name in ("a", "b", "overlay", "heatmap") if (out_dir / f"{name}.png").exists()}
    (out_dir / "report.html").write_text(imgdiff_html.render(out, images, embed))
    verdict["report"] = str(out_dir / "report.html")


# ---------------------------------------------------------------- command line

def build_parser():
    parser = argparse.ArgumentParser(description="Compare two screenshots; see the module docstring.")
    parser.add_argument("a", nargs="?", help="reference image (PNG)")
    parser.add_argument("b", nargs="?", help="candidate image (PNG)")
    parser.add_argument("--id", help="report folder name (default: from the file names and the time)")
    parser.add_argument("--out-root", default=str(DEFAULT_OUT_ROOT), help="parent of the report folder")
    parser.add_argument("--scenario", help="TOML file with an [imgdiff] table of limits and regions")
    parser.add_argument("--max-rmse", type=float, help="limit for rmse_percent")
    parser.add_argument("--min-ssim", type=float, help="lowest allowed ssim")
    parser.add_argument("--max-changed", type=float, help="limit for changed_percent")
    parser.add_argument("--max-region-rmse", type=float, help="limit for the worst region's rmse_percent")
    parser.add_argument("--min-region-ssim", type=float, help="lowest allowed ssim of the worst region")
    parser.add_argument("--max-position-delta", type=float, help="limit for the largest sidecar pixel difference (0 = exact)")
    parser.add_argument("--pixel-tol", type=int, help=f"channel difference counted as changed (default {PIXEL_TOL_DEFAULT})")
    parser.add_argument("--grid", help="region grid COLSxROWS (default 4x4)")
    parser.add_argument("--region", action="append", default=[], metavar="NAME=X,Y,W,H", help="extra named region")
    parser.add_argument("--heat-scale", type=float, help="RMS channel difference (0..1) shown as white in the heatmap")
    parser.add_argument("--sidecar-a")
    parser.add_argument("--sidecar-b")
    parser.add_argument("--no-sidecar", action="store_true", help="do not look for or compare sidecar JSONs")
    parser.add_argument("--no-embed", action="store_true", help="report.html links the PNGs instead of embedding them")
    parser.add_argument("--json", action="store_true", help="print the verdict JSON instead of the summary")
    parser.add_argument("--self-test", action="store_true", help="run the built-in tests (no game needed)")
    return parser


def options_from(args):
    table = load_scenario(args.scenario)
    regions = {name: tuple(box) for name, box in (table.get("regions") or {}).items()}
    regions.update(parse_region(text) for text in args.region)
    return dict(
        thresholds=gather_thresholds(args, table), regions=regions,
        pixel_tol=args.pixel_tol if args.pixel_tol is not None else table.get("pixel_tol", PIXEL_TOL_DEFAULT),
        grid=args.grid or table.get("grid", "4x4"),
        heat_scale=args.heat_scale if args.heat_scale is not None else table.get("heat_scale", HEAT_FULL_SCALE_DEFAULT),
        sidecar_a=args.sidecar_a, sidecar_b=args.sidecar_b, use_sidecars=not args.no_sidecar, embed=not args.no_embed)


def print_summary(verdict):
    metrics = verdict["metrics"]
    if metrics is None:
        print(f"FAIL: image sizes differ, {verdict['size_a']} against {verdict['size_b']}")
    else:
        print(f"rmse {metrics['rmse_percent']:.3f} %   ssim {metrics['ssim']:.4f}   "
              f"changed {metrics['changed_percent']:.2f} %   max channel diff {metrics['max_channel_diff']}")
        positions = verdict["positions"]
        if positions:
            print(f"positions: {positions['matched']} matched, {positions['nonzero']} differ, "
                  f"max {positions['max_distance_px']:.3f} px, {len(positions['only_in_a'])} only in A, "
                  f"{len(positions['only_in_b'])} only in B")
        worst = max(verdict["regions"].items(), key=lambda item: item[1]["rmse_percent"])
        print(f"worst region {worst[0]}: rmse {worst[1]['rmse_percent']:.3f} %")
    for check in verdict["checks"]:
        print(f"  {'ok  ' if check['pass'] else 'FAIL'} {check['name']}: {check['value']} "
              f"(limit {check['direction']} {check['limit']}) {check['detail']}")
    state = {True: "PASS", False: "FAIL", None: "REPORT ONLY (no limits given)"}[verdict["pass_"]]
    print(f"{state}\nreport: {verdict['report']}")


def main(argv=None):
    args = build_parser().parse_args(argv)
    if args.self_test:
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        import imgdiff_selftest
        return imgdiff_selftest.run()
    if not (args.a and args.b):
        print("need two images (or --self-test)", file=sys.stderr)
        return 2
    try:
        verdict = compare(args.a, args.b, out_root=args.out_root, run_id=args.id, **options_from(args))
    except InputError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    if args.json:
        print((Path(verdict["report"]).parent / "verdict.json").read_text(), end="")
    else:
        print_summary(verdict)
    return 1 if verdict["pass_"] is False else 0


if __name__ == "__main__":
    sys.exit(main())
