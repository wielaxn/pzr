"""The sharpness, roof-edge speck and patch checks of the render_scene harness (see README, "Sharpness and ties").

All three compare a region or a count of our picture with the stock picture of the same scene, and take their limits from
scenario.toml, so that a change to the final pass or to the depth ties cannot make our pictures blurrier, sharper or speckled
unnoticed:

  [sharpness.<scene>]   same-content regions (siding, brick, roof, grass, pavement) with limits on the ratio ours / stock of
                        the Laplacian energy, the mean gradient and the highest spectral band (tools/sharpness.py). A region
                        that touches a square where the stock shows vegetation we do not draw is an error: sharpness is only
                        compared where both pictures show the same thing.
  [limits.<scene>]      min_sharp_ratio / max_sharp_ratio: the frame-wide ratio of the Laplacian energy over the pixels that are
                        not black in the stock and not near vegetation we lack, where the two pictures also show the same
                        colours (zoom 1 shots only); min_all_pixel_sharp_ratio: the same ratio over every pixel but the
                        stock's black ones, which the missing plants, bushes and trees of a frame lower (erosion raises it).
                        max_roof_edge_specks: light single pixels of ours with no stock speck
                        beside them (specks.py) inside the `roof_edge_bands` of the shot.
  [patches.<scene>]     name = {rect, max_wrong_px, tolerance?}: pixels of a rectangle that differ from the stock by more than
                        `tolerance` levels (PATCH_TOLERANCE when not given), for one small place that went wrong once (a chair leg beside a table leg).
"""
import json
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))
sys.path.insert(0, str(HERE))
import sharpness  # noqa: E402
import seams  # noqa: E402
import specks  # noqa: E402

BLACK_LUMA = 2.0
BLACK_GROW_PX = 3
PATCH_TOLERANCE = 40
HIGH_BAND = -1
BAND_AXES = ("band_x", "band_y")


def stock_paths(golden_root, golden_for, scene, shot):
    run = golden_for.get(scene)
    return (Path(golden_root) / run / f"{shot}.png", Path(golden_root) / run / f"{shot}.json") if run else (None, None)


def vegetation_mask(sidecar_path, engine, shot, shape):
    """The stock-vegetation mask (tools/sharpness.py) of a shot, or None when a side lacks the square listing."""
    squares_path = Path(engine) / f"{shot}.squares.json"
    sidecar = json.loads(Path(sidecar_path).read_text())
    if not squares_path.exists() or not (sidecar.get("visibility") or {}).get("squares"):
        return None
    return sharpness.content_differs_mask(sidecar, json.loads(squares_path.read_text())["squares"], shape)


def within(value, limits):
    return value is not None and limits[0] <= value <= limits[1]


def region_failures(scene, spec, golden_root, engine, golden_for):
    """(report lines, failures) of one [sharpness.<scene>] table."""
    shot = spec.get("shot", scene)
    stock_png, sidecar = stock_paths(golden_root, golden_for, scene, shot)
    if stock_png is None or not stock_png.exists():
        return [], [(f"sharpness/{shot}", "no golden picture for the scene")]
    regions = {name: tuple(box) for name, box in spec["regions"].items()}
    ours_png = Path(engine) / f"{shot}.png"
    result = sharpness.compare_regions(stock_png, ours_png, regions)
    shape = np.asarray(Image.open(ours_png)).shape[:2]
    mask = vegetation_mask(sidecar, engine, shot, shape)
    lines, failures = [], []
    for name, row in result.items():
        x, y, w, h = regions[name]
        if mask is not None and mask[y:y + h, x:x + w].any():
            failures.append((f"sharpness/{shot}/{name}", "the region touches vegetation the stock shows and we do not"))
        ratios = row["ratio"]
        high = [ratios[axis][HIGH_BAND] for axis in BAND_AXES]
        values = {"laplacian_var": ratios["laplacian_var"], "gradient_mean": ratios["gradient_mean"],
                  "band_high": max(high, key=lambda v: abs(v - 1)) if all(v is not None for v in high) else None}
        lines.append(f"sharpness {shot}/{name}: laplacian {values['laplacian_var']:.3f} gradient {values['gradient_mean']:.3f} "
                     f"high band {values['band_high']:.3f}")
        for key, limits in spec["limits"].items():
            if not within(values[key], limits):
                failures.append((f"sharpness/{shot}/{name}", f"{key} ratio {values[key]:.3f} outside {limits}"))
    return lines, failures


def frame_sharpness(scene, shot, limits, golden_root, engine, golden_for):
    """The frame-wide Laplacian ratio of one shot over same-content pixels away from vegetation, or None when not measurable."""
    return frame_sharpness_pair(scene, shot, golden_root, engine, golden_for)[0]


def frame_sharpness_pair(scene, shot, golden_root, engine, golden_for):
    """(same-content ratio, all-pixel ratio) of the frame-wide Laplacian energy ours / stock, or (None, None).

    The all-pixel ratio leaves out only the stock's black squares, so a plant, bush or tree the stock draws and we do not
    lowers it: it is the number that erosion (render.erosion.*) must raise towards 1."""
    stock_png, sidecar = stock_paths(golden_root, golden_for, scene, shot)
    if stock_png is None or not stock_png.exists():
        return None, None
    meta = json.loads(Path(sidecar).read_text())
    if abs(meta.get("zoom", 1) - 1) > 1e-6:
        return None, None
    stock, ours = seams.luma_of(stock_png), seams.luma_of(Path(engine) / f"{shot}.png")
    mask = vegetation_mask(sidecar, engine, shot, stock.shape)
    if mask is None:
        return None, None
    black = sharpness.grown(stock < BLACK_LUMA, BLACK_GROW_PX)
    same = sharpness.frame_ratios(stock, ours, black | mask)["outside_mask_same_content"]["laplacian_var"]
    everything = sharpness.frame_ratios(stock, ours, black)["outside_mask"]["laplacian_var"]
    return same, everything


def frame_failures(shot, scene, limits, golden_root, engine, golden_for):
    """(same-content ratio, all-pixel ratio, failures) of one shot's frame-wide sharpness limits."""
    keys = ("min_sharp_ratio", "max_sharp_ratio", "min_all_pixel_sharp_ratio")
    if not any(key in limits for key in keys):
        return None, None, []
    ratio, everything = frame_sharpness_pair(scene, shot, golden_root, engine, golden_for)
    if ratio is None:
        return None, None, []
    bad = []
    if ratio < limits.get("min_sharp_ratio", 0) or ratio > limits.get("max_sharp_ratio", 1e9):
        bad.append((f"sharpness/{shot}", f"frame Laplacian ratio {ratio:.3f} outside "
                    f"[{limits.get('min_sharp_ratio')}, {limits.get('max_sharp_ratio')}]"))
    if everything < limits.get("min_all_pixel_sharp_ratio", 0):
        bad.append((f"sharpness/{shot}", f"all-pixel Laplacian ratio {everything:.3f} below "
                    f"{limits['min_all_pixel_sharp_ratio']} (missing vegetation or ground detail)"))
    return ratio, everything, bad


def speck_failures(shot, scene, limits, golden_root, engine, golden_for):
    if "max_roof_edge_specks" not in limits:
        return None, []
    stock_png, _ = stock_paths(golden_root, golden_for, scene, shot)
    found = specks.extra_specks(seams.luma_of(Path(engine) / f"{shot}.png"), seams.luma_of(stock_png),
                                [tuple(b) for b in limits["roof_edge_bands"]])
    bad = []
    if len(found) > limits["max_roof_edge_specks"]:
        bad.append((f"specks/{shot}", f"{len(found)} roof edge specks (limit {limits['max_roof_edge_specks']}): {found[:8]}"))
    return len(found), bad


def patch_failures(scene, patches, golden_root, engine, golden_for):
    stock_png, _ = stock_paths(golden_root, golden_for, scene, scene)
    stock = np.asarray(Image.open(stock_png).convert("RGB")).astype(int)
    ours = np.asarray(Image.open(Path(engine) / f"{scene}.png").convert("RGB")).astype(int)
    lines, failures = [], []
    for name, spec in patches.items():
        x, y, w, h = spec["rect"]
        tolerance = spec.get("tolerance", PATCH_TOLERANCE)
        wrong = int((np.abs(stock[y:y + h, x:x + w] - ours[y:y + h, x:x + w]).max(axis=2) > tolerance).sum())
        lines.append(f"patch {scene}/{name}: {wrong} pixels off by more than {tolerance} (limit {spec['max_wrong_px']})")
        if wrong > spec["max_wrong_px"]:
            failures.append((f"patch/{scene}/{name}", f"{wrong} wrong pixels (limit {spec['max_wrong_px']})"))
    return lines, failures


def run(table, golden_root, engine, shots_by_scene, report_only=False):
    """(report lines, failures) of every sharpness, speck and patch check of the scenario table."""
    golden_for = table["compare"].get("golden_for", {})
    lines, failures = [], []
    for scene, spec in (table.get("sharpness") or {}).items():
        got, bad = region_failures(scene, spec, golden_root, engine, golden_for)
        lines += got
        failures += bad
    for scene, limits in (table.get("limits") or {}).items():
        for shot in shots_by_scene.get(scene, []):
            ratio, everything, bad = frame_failures(shot, scene, limits, golden_root, engine, golden_for)
            if ratio is not None:
                lines.append(f"sharpness {shot}: frame laplacian ratio {ratio:.3f} (same content, away from vegetation); "
                             f"all pixels but the stock's black {everything:.3f}")
            failures += bad
            count, bad = speck_failures(shot, scene, limits, golden_root, engine, golden_for)
            if count is not None:
                lines.append(f"specks {shot}: {count} roof edge specks beyond the stock's")
            failures += bad
    for scene, patches in (table.get("patches") or {}).items():
        got, bad = patch_failures(scene, patches, golden_root, engine, golden_for)
        lines += got
        failures += bad
    return lines, ([] if report_only else failures)


# Objects of the erosion families (spec/render/erosion.md, spec/data/erosion.md): what the map files place as stand-ins and what erosion
# makes of them. An object of another family (doors, loot, a wooden structure the stock has and the map lacks, ...) is not erosion and
# is left out of the survey comparison; an empty name is a plant in winter, which is an object that draws nothing.
EROSION_NAME = re.compile(
    r"^(e_newgrass_1_\d+|blends_grassoverlays_01_\d+|vegetation_groundcover_01_\d+|vegetation_foliage_01_\d+|"
    r"vegetation_trees_01_\d+|d_plants_1_\d+|f_bushes_1_\d+|jumbo_tree_01_\d+|e_[a-z]+(JUMBO|JUMBOXL|JUMBOXXL)?_1_\d+|)$")
PLANT_PICTURE = re.compile(r"^d_plants_1_\d+$")


def erosion_objects(names):
    """The erosion-family objects of a square's object list, in list order."""
    return [name for name in names if EROSION_NAME.match(name)]


def with_plants_unnumbered(names):
    return [PLANT_PICTURE.sub("d_plants_1", name) for name in names]


def survey_differences(stock_squares, our_squares):
    """(squares compared, squares whose erosion objects differ, of those the squares that differ only in the picture number of a
    plant). `stock_squares` is the sidecar's `visibility.squares`, `our_squares` the rows of `<shot>.squares.json`."""
    ours = {(x, y): [o.split("+")[0] for o in text.split("|")] if text else [] for x, y, z, text in our_squares if z == 0}
    compared = differ = plant_only = 0
    for x, y, z, _flags, _r, _g, _b, listing in stock_squares:
        if z != 0 or (x, y) not in ours:
            continue
        compared += 1
        stock = erosion_objects([o.split(":")[0] for o in listing.split("|")] if listing else [])
        mine = erosion_objects(ours[(x, y)])
        if stock == mine:
            continue
        differ += 1
        plant_only += with_plants_unnumbered(stock) == with_plants_unnumbered(mine)
    return compared, differ, plant_only


def erosion_survey_failures(table, golden_root, engine):
    """(report lines, failures) of the `[erosion_survey.<name>]` tables: the erosion objects of every square of the stock's survey
    (render.erosion.*) against our world's, exactly, apart from the plant pictures of spring and autumn that follow the load order
    of the run (quirk Q065, `max_plant_picture_squares`). `engine_folder` is a folder next to the main engine folder, or the main
    one when it is empty."""
    lines, failures = [], []
    for name, spec in (table.get("erosion_survey") or {}).items():
        folder = Path(engine).parent / spec["engine_folder"] if spec.get("engine_folder") else Path(engine)
        for scene in spec["scenes"]:
            stock = json.loads((Path(golden_root) / spec["golden"] / f"{scene}.json").read_text())["visibility"]["squares"]
            squares_path = folder / f"{scene}.squares.json"
            if not squares_path.exists():
                failures.append((f"erosion/{name}/{scene}", f"no {squares_path}"))
                continue
            compared, differ, plant_only = survey_differences(stock, json.loads(squares_path.read_text())["squares"])
            lines.append(f"erosion {name}/{scene}: {compared} squares, {differ} differ in an erosion object ({plant_only} only in a plant picture)")
            if differ - plant_only > 0 or plant_only > spec.get("max_plant_picture_squares", 0):
                failures.append((f"erosion/{name}/{scene}", f"{differ - plant_only} squares differ in an erosion object, {plant_only} in a "
                                 f"plant picture (limit {spec.get('max_plant_picture_squares', 0)})"))
    return lines, failures


ORACLE_RENDER_TESTS = Path(__file__).resolve().parents[3] / "tests" / "oracle" / "render"


def cutaway_failures(table, golden_root, engine):
    """(lines, failures) of the `[cutaway.<name>]` tables (spec/render/cutaway.md C1 to C7): the cut flags of our renderer, with its own
    sight model, against the flags the stock holds, over the scenes of a golden run, as counts: `min_equal` flags equal and at most
    `max_extra` flags ours has that the stock does not. `engine_folder` is a folder next to the main engine folder."""
    lines, failures = [], []
    sys.path.insert(0, str(ORACLE_RENDER_TESTS))
    import check_cutaway  # noqa: E402
    for name, spec in (table.get("cutaway") or {}).items():
        folder = Path(engine).parent / spec["engine_folder"]
        scenes = spec["scenes"]
        try:
            measured, predicted, equal, extra = check_cutaway.compare_ours(spec["golden"], scenes, folder)
        except (OSError, KeyError) as error:
            failures.append((f"cutaway/{name}", f"cannot compare: {error}"))
            continue
        lines.append(f"cutaway {name}: {equal} of {measured} stock flags reproduced, {extra} flags the stock does not have")
        if equal < spec["min_equal"] or extra > spec["max_extra"]:
            failures.append((f"cutaway/{name}", f"{equal} of {measured} equal (limit at least {spec['min_equal']}), {extra} extra (limit {spec['max_extra']})"))
    return lines, failures


def stack_offset_failures(table, golden_root, engine):
    """(lines, failures) of the `[stack_offsets.<name>]` tables (objects.md P2): the height offset of every object of our squares against the
    stock's own value; every nonzero stock offset must be reproduced and no object may differ."""
    lines, failures = [], []
    sys.path.insert(0, str(ORACLE_RENDER_TESTS))
    import check_stack_offsets  # noqa: E402
    for name, spec in (table.get("stack_offsets") or {}).items():
        compared, nonzero, reproduced, wrong = check_stack_offsets.count_ours(Path(golden_root) / spec["golden"], spec["scenes"], Path(engine))
        lines.append(f"stack offsets {name}: {reproduced} of {nonzero} nonzero stock offsets reproduced, {wrong} of {compared} objects differ")
        if reproduced < spec["min_reproduced"] or wrong > spec.get("max_wrong", 0):
            failures.append((f"stack_offsets/{name}", f"{reproduced} of {nonzero} reproduced (limit {spec['min_reproduced']}), {wrong} differ"))
    return lines, failures
