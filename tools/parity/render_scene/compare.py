#!/usr/bin/env python3
"""Picture comparison of our offscreen render with the stock screenshots (harness render_scene), through tools/imgdiff.py.

    python3 tools/parity/render_scene/compare.py [--golden-root DIR] [--engine DIR] [--report-only] [--json OUT]
    python3 tools/parity/render_scene/compare.py --self-test

For every shot of the golden runs listed in scenario.toml ([compare] runs) whose scene has no zombie and a hidden player
(characters are not drawn yet) and was not re-recorded since, `imgdiff.compare` scores our PNG against the stock PNG
(RMSE, SSIM, changed share, grid regions, sidecar positions) and writes its report under
`.local/reports/imgdiff/render_scene/`. `[compare.golden_for]` names the golden run that is the reference of a scene (the fresh-state runs for object state, the older runs for the scenes with little black); other runs' shots of that scene are not compared. Each scene has limits in scenario.toml `[limits.<scene>]`; a shot passes when it is
within them and its sidecar positions equal the stock's (0 px). `--report-only` prints the measurements and applies no
limits (the way the limits were first measured). Exit status 0 only when every selected shot passes. Python 3.11+,
Pillow and numpy (imgdiff's own needs).

Three more checks (extra_checks.py: sharpness of same-content regions and frames, roof edge specks, small patches) answer
for the sharpness of our picture against the stock's and for the depth ties of draw-order.md O4b.

Three seam checks sit beside the global scores, because RMSE and SSIM do not see a one pixel wide structure
(`seams.py`, `[limits.<scene>]` keys `max_stray_score`, `max_partly_covered_px`, `max_lamp_glow_under_roof_px`, and `min_lamp_glow_px` for the lamp that must still show):
the stray-line score against the stock picture (thin-line pixels, a 1 to 2 pixel wide difference on ground where the pictures
agree, that the stock's own edges and lines do not explain; per million pixels), and two checks our renderer makes on its own frame
and writes to `meta.json` (pixels no sprite covers completely, found by drawing over two backgrounds; pixels of a lit lamp's glow
that show where a roof covers the picture). The older thin-line score (`seam_score`, per 10,000, limit key `max_seam_score`) is
still computed and printed beside the new one; it grows when more of the picture agrees, so no scene gates on it any more.

Golden runs that carry the red ERROR box of the oracle screenshot mod bug (`[compare] error_box_runs`) are compared with the
box's corner left out of every score (`imgdiff.compare(ignore_rects=...)`, and the seam scores), only for a shot where the box is
really there (tools/oracle/lua_errors.py `box_in_pixels`); the masked and unmasked RMSE are printed once per such scene.
"""
import argparse
import collections
import json
import sys
import tomllib
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import imgdiff  # noqa: E402
import extra_checks  # noqa: E402
import furniture_strays  # noqa: E402
import lua_errors  # noqa: E402
import seams  # noqa: E402

GOLDEN_ROOT = ROOT / ".local" / "golden" / "screens"
ENGINE_DIR = engine_out(ROOT) / "render_scene"
REPORT_ROOT = ROOT / ".local" / "reports" / "imgdiff" / "render_scene"
STALE_KEYS = ("name", "x", "y", "z")
POSITION_LIMIT_PX = 0
SEAM_LIMIT_KEYS = ("max_seam_score", "max_stray_score", "max_stray_score_by_shot", "max_partly_covered_px", "max_lamp_glow_under_roof_px", "min_lamp_glow_px",
                   "min_sharp_ratio", "max_sharp_ratio", "max_roof_edge_specks", "roof_edge_bands")


def load_sidecars(folder):
    found = {}
    for path in sorted(Path(folder).glob("*.json")):
        if path.name != "meta.json" and not path.name.endswith(".squares.json"):
            found[path.stem] = json.loads(path.read_text())
    return found


GOLDEN_DEFAULT_SEED = "pzr"  # the seed of every golden run that does not record one (tools/oracle/screens.py --seed default)


def golden_seed_of(run_folder):
    """The seed text a golden run used: `args.seed` of its meta.json, else the oracle's default, `pzr`."""
    meta = Path(run_folder) / "meta.json"
    if not meta.exists():
        return GOLDEN_DEFAULT_SEED
    return (json.loads(meta.read_text()).get("args") or {}).get("seed") or GOLDEN_DEFAULT_SEED


def seed_mismatch(golden_seed, ours):
    """None when our sidecar was made for the golden run's seed, else the sentence that says why the comparison is wrong.

    Basement placement (the stairs of house_a and the other access stamps) depends on the seed, so a picture of another seed
    scores as a pixel miss that is no miss of the renderer."""
    our_seed = (ours or {}).get("seed")
    if our_seed == golden_seed:
        return None
    return f"wrong comparison: our seed is {our_seed!r}, the golden run's is {golden_seed!r}"


def load_seam_stats(folder):
    """The engine's own seam checks per shot, from the run's meta.json (empty when it has none)."""
    meta = Path(folder) / "meta.json"
    if not meta.exists():
        return {}
    return {s["shot"]: s for s in json.loads(meta.read_text()).get("shots", []) if "shot" in s}


def stray_limit_for(limits, shot):
    """The stray-line limit of one shot: its own entry in `max_stray_score_by_shot` (scenes of many shots at different zooms), else
    the scene's `max_stray_score`, else None."""
    return (limits.get("max_stray_score_by_shot") or {}).get(shot, limits.get("max_stray_score"))


def seam_failures(limits, row):
    """The seam limits of a scene that this shot breaks, as text."""
    limits = {**limits, "max_stray_score": stray_limit_for(limits, row["shot"])}
    checks = (("stray_score", "max_stray_score"), ("seam_score", "max_seam_score"), ("partly_covered_px", "max_partly_covered_px"),
              ("lamp_glow_under_roof_px", "max_lamp_glow_under_roof_px"))
    too_big = [f"{key} {row[key]:.4g} (limit {limits[limit]})" for key, limit in checks
               if limits.get(limit) is not None and row.get(key) is not None and row[key] > limits[limit]]
    shown = row.get("lamp_glow_px")
    if "min_lamp_glow_px" in limits and shown is not None and shown < limits["min_lamp_glow_px"]:
        too_big.append(f"lamp_glow_px {shown} (at least {limits['min_lamp_glow_px']}: the lit lamp beside the door must still show)")
    return too_big


def error_box_rects(golden_png, run_id, box_runs):
    """[(x, y, w, h)] of the red ERROR box in the golden shot's corner when the run is one of `box_runs` and the box is really
    there (border colour check), else []. A clean re-capture of a listed run is not masked."""
    if run_id not in (box_runs or ()):
        return []
    with Image.open(golden_png) as image:
        rgb = image.convert("RGB")
    width, height = rgb.size
    corner = rgb.crop((width - lua_errors.BOX_WIDTH, height - lua_errors.BOX_HEIGHT, width, height))
    if not lua_errors.box_in_pixels(corner.tobytes(), lua_errors.BOX_WIDTH, lua_errors.BOX_HEIGHT):
        return []
    return [(width - lua_errors.BOX_WIDTH, height - lua_errors.BOX_HEIGHT, lua_errors.BOX_WIDTH, lua_errors.BOX_HEIGHT)]


def with_box_replaced(stock_luma, our_luma, rects):
    """The stock luma with the ignored rectangles copied from ours, so that they hold no difference for the seam scores."""
    if not rects:
        return stock_luma
    patched = stock_luma.copy()
    for x, y, w, h in rects:
        patched[y:y + h, x:x + w] = our_luma[y:y + h, x:x + w]
    return patched


def scene_of(shot):
    return shot.split("__", 1)[0]


def why_not_compared(gold, ours):
    """None when the shot is compared, else the reason it is not."""
    if ours is None:
        return "no render from our side"
    g, o = gold.get("scene") or {}, ours.get("scene") or {}
    if any(g.get(k) != o.get(k) for k in STALE_KEYS):
        return "stale golden (scene file changed since the run)"
    if gold.get("zombies_in_world"):
        return "zombies in the scene"
    if g.get("player") == "visible":
        return "player drawn"
    return None


def limits_for(table, scene):
    return dict(table.get(scene) or {})


def run(golden_root, engine, runs, limits, report_only, golden_for=None, skip=None, only_scenes=None, box_runs=None):
    """Scores every shot of the golden runs. `skip` maps a scene to the reason its picture is not compared; `only_scenes`
    keeps just those scenes (a variant run holds more scenes than it compares)."""
    engine_shots = load_sidecars(engine)
    seam_stats = load_seam_stats(engine)
    rows, skipped, failures = [], collections.Counter(), []
    for run_id in runs:
        for shot, gold in load_sidecars(Path(golden_root) / run_id).items():
            if only_scenes is not None and scene_of(shot) not in only_scenes:
                continue
            reason = why_not_compared(gold, engine_shots.get(shot))
            reference = (golden_for or {}).get(scene_of(shot)) in (None, run_id)
            wrong = None if reason or not reference else seed_mismatch(
                golden_seed_of(Path(golden_root) / run_id), engine_shots.get(shot))
            if wrong:
                failures.append((f"{run_id}/{shot}", wrong))
                continue
            if reason is None and (skip or {}).get(scene_of(shot)):
                reason = skip[scene_of(shot)]
            preferred = (golden_for or {}).get(scene_of(shot))
            if reason is None and preferred and preferred != run_id:
                reason = "another golden run is the reference for this scene"
            if reason:
                skipped[reason] += 1
                if reason == "no render from our side":
                    failures.append((f"{run_id}/{shot}", reason))
                continue
            scene = scene_of(shot)
            thresholds = {} if report_only else limits_for(limits, scene)
            if not report_only and not thresholds:
                failures.append((f"{run_id}/{shot}", f"no [limits.{scene}] in scenario.toml"))
                continue
            if thresholds:
                thresholds["max_position_delta_px"] = POSITION_LIMIT_PX
            image_thresholds = {k: v for k, v in thresholds.items() if k not in SEAM_LIMIT_KEYS}
            golden_png, our_png = Path(golden_root) / run_id / f"{shot}.png", Path(engine) / f"{shot}.png"
            box = error_box_rects(golden_png, run_id, box_runs)
            verdict = imgdiff.compare(golden_png, our_png, out_root=REPORT_ROOT, run_id=f"{run_id}_{shot}",
                                      thresholds=image_thresholds, ignore_rects=box)
            if verdict.get("pass_") is False:
                bad = [f"{c['name']} {c['value']:.4g} (limit {c['limit']})" for c in verdict["checks"] if not c["pass"]]
                failures.append((f"{run_id}/{shot}", "; ".join(bad)))
            metrics = verdict["metrics"] or {}
            engine_seams = seam_stats.get(shot) or {}
            ours_luma = seams.luma_of(our_png)
            stock_luma = with_box_replaced(seams.luma_of(golden_png), ours_luma, box)
            row = {"run": run_id, "shot": shot, "scene": scene, "rmse": metrics.get("rmse_percent"),
                   "rmse_unmasked": metrics.get("rmse_percent_unmasked"),
                   "ssim": metrics.get("ssim"), "changed": metrics.get("changed_percent"),
                   "positions_max_px": ((verdict.get("positions") or {}).get("max_distance_px")),
                   "seam_score": seams.seam_score(ours_luma, stock_luma),
                   "stray_score": seams.stray_score(ours_luma, stock_luma),
                   "partly_covered_px": engine_seams.get("partly_covered_pixels"),
                   "lamp_glow_under_roof_px": engine_seams.get("lamp_glow_under_upper_level_pixels"),
                   "lamp_glow_px": engine_seams.get("lamp_glow_pixels"),
                   "report": verdict.get("report")}
            bad_seams = [] if report_only else seam_failures(thresholds, row)
            if bad_seams:
                failures.append((f"{run_id}/{shot}", "; ".join(bad_seams)))
            rows.append(row)
    return rows, skipped, failures


def run_variants(table, args):
    """The worlds that start on another date or clock (`[compare.variants.<name>]`): the same scenes, rendered into a folder
    next to the main one by an extra probe, against the golden run of that start. A variant's limits are
    `[limits.<scene>_<name>]`."""
    rows, failures = [], []
    engine_root = Path(args.engine).parent
    for name, spec in (table["compare"].get("variants") or {}).items():
        scenes = spec["scenes"]
        limits = {scene: table.get("limits", {}).get(f"{scene}_{name}", {}) for scene in scenes}
        got, _skipped, bad = run(args.golden_root, engine_root / spec["engine"], [spec["golden"]], limits,
                                 args.report_only, {scene: spec["golden"] for scene in scenes}, None, set(scenes),
                                 table["compare"].get("error_box_runs"))
        for row in got:
            row["variant"] = name
        rows += got
        failures += [(f"{name}:{label}", why) for label, why in bad]
    return rows, failures


def summarize(rows):
    by_scene = collections.OrderedDict()
    for r in rows:
        by_scene.setdefault((r["run"], r["scene"] + (f"@{r['variant']}" if r.get("variant") else "")), []).append(r)
    lines = []
    for (run_id, scene), group in by_scene.items():
        rmse, ssim = [g["rmse"] for g in group], [g["ssim"] for g in group]
        seam, stray = [g["seam_score"] for g in group], [g["stray_score"] for g in group]
        lines.append(f"{run_id}/{scene:18s} {len(group):3d} shots  rmse {min(rmse):5.2f}..{max(rmse):5.2f} %  "
                     f"ssim {min(ssim):.3f}..{max(ssim):.3f}  stray {min(stray):5.1f}..{max(stray):5.1f}  "
                     f"(old thin-line {min(seam):5.1f}..{max(seam):5.1f})")
        masked = [g for g in group if g.get("rmse_unmasked") is not None]
        if masked:
            lines.append(f"    ERROR box left out of the score in {len(masked)} shot(s): rmse unmasked "
                         f"{min(g['rmse_unmasked'] for g in masked):.2f}..{max(g['rmse_unmasked'] for g in masked):.2f} % "
                         f"-> masked {min(g['rmse'] for g in masked):.2f}..{max(g['rmse'] for g in masked):.2f} %")
    return lines


def self_test():
    gold = {"scene": {"name": "s", "x": 1, "y": 2, "z": 0, "player": "hidden"}, "zombies_in_world": 0}
    ours = {"scene": {"name": "s", "x": 1, "y": 2, "z": 0}}
    assert why_not_compared(gold, ours) is None
    assert why_not_compared(gold, None) == "no render from our side"
    assert "stale" in why_not_compared(gold, {"scene": {"name": "s", "x": 9, "y": 2, "z": 0}})
    assert why_not_compared({**gold, "zombies_in_world": 1}, ours) == "zombies in the scene"
    assert why_not_compared({"scene": {**gold["scene"], "player": "visible"}}, ours) == "player drawn"
    assert scene_of("r_cam__base") == "r_cam" and scene_of("r_doorway") == "r_doorway"
    assert seed_mismatch("pzr", {"seed": "pzr"}) is None
    assert "wrong comparison" in seed_mismatch("pzr", {"seed": "other"}), "another seed is a wrong comparison"
    assert "wrong comparison" in seed_mismatch("other", {"seed": "pzr"})
    assert "wrong comparison" in seed_mismatch("pzr", {}), "a sidecar that does not say its seed cannot be scored"
    assert "wrong comparison" in seed_mismatch("pzr", None)
    assert not error_box_rects(Path("/nonexistent.png"), "fresh-cam", ["int-g3"]), "an unlisted run is not looked at"
    with_box_replaced_test()
    error_box_rects_test()
    assert seams.self_test() == 0
    print("self-test ok")
    return 0


def error_box_rects_test():
    import tempfile
    with tempfile.TemporaryDirectory() as folder:
        clean, boxed = Path(folder) / "clean.png", Path(folder) / "boxed.png"
        Image.new("RGB", (240, 120), (30, 90, 30)).save(clean)
        picture = Image.new("RGB", (240, 120), (30, 90, 30))
        picture.paste(Image.new("RGB", (lua_errors.BOX_WIDTH, lua_errors.BOX_HEIGHT), lua_errors.BOX_RGB),
                      (240 - lua_errors.BOX_WIDTH, 120 - lua_errors.BOX_HEIGHT))
        picture.save(boxed)
        corner = [(140, 84, 100, 36)]
        assert error_box_rects(boxed, "int-g3", ["int-g3"]) == corner, "a listed run with the box is masked"
        assert error_box_rects(clean, "int-g3", ["int-g3"]) == [], "a clean re-capture of a listed run is not masked"
        assert error_box_rects(boxed, "fresh-cam", ["int-g3"]) == [], "a run that is not listed is not masked"
        assert error_box_rects(boxed, "int-g3", None) == []


def with_box_replaced_test():
    import numpy as np
    stock, ours = np.zeros((6, 8), dtype=np.float32), np.full((6, 8), 7.0, dtype=np.float32)
    patched = with_box_replaced(stock, ours, [(4, 2, 4, 4)])
    assert patched[2:, 4:].min() == 7.0 and patched[:2].max() == 0.0 and patched[:, :4].max() == 0.0
    assert with_box_replaced(stock, ours, []) is stock


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--golden-root", default=str(GOLDEN_ROOT))
    parser.add_argument("--engine", default=str(ENGINE_DIR))
    parser.add_argument("--report-only", action="store_true", help="measure, apply no limits")
    parser.add_argument("--json", help="write the rows as JSON")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    table = tomllib.loads((HERE / "scenario.toml").read_text())
    rows, skipped, failures = run(args.golden_root, args.engine, table["compare"]["runs"], table.get("limits", {}),
                                  args.report_only, table["compare"].get("golden_for"), table["compare"].get("skip"),
                                  box_runs=table["compare"].get("error_box_runs"))
    variant_rows, variant_failures = run_variants(table, args)
    rows += variant_rows
    failures += variant_failures
    print("\n".join(summarize(rows)))
    shots_by_scene = collections.defaultdict(list)
    for row in rows:
        if not row.get("variant"):
            shots_by_scene[row["scene"]].append(row["shot"])
    extra_lines, extra_failures = extra_checks.run(table, args.golden_root, args.engine, shots_by_scene, args.report_only)
    survey_lines, survey_failures = extra_checks.erosion_survey_failures(table, args.golden_root, args.engine)
    extra_lines += survey_lines
    extra_failures += [] if args.report_only else survey_failures
    for checks in (extra_checks.cutaway_failures, extra_checks.stack_offset_failures, furniture_strays.check):
        lines, failed = checks(table, args.golden_root, args.engine)
        extra_lines += lines
        extra_failures += [] if args.report_only else failed
    print("\n".join(extra_lines))
    failures += extra_failures
    print(f"{len(rows)} shots compared; not compared: {dict(skipped)}; reports in {REPORT_ROOT}")
    for label, why in failures[:20]:
        print(f"FAIL {label}: {why}")
    if args.json:
        Path(args.json).write_text(json.dumps({"rows": rows, "skipped": dict(skipped)}, indent=1) + "\n")
    return 1 if failures or not rows else 0


if __name__ == "__main__":
    sys.exit(main())
