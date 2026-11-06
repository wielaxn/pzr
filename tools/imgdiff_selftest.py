"""Self-tests for tools/imgdiff.py (`python3 tools/imgdiff.py --self-test`). Synthetic images only; no game needed.

Expected numbers are worked out by hand from the metric definitions in the imgdiff docstring, not read from the tool.
"""
import contextlib
import io
import json
import tempfile
import tomllib
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

import imgdiff

SIZE = (128, 96)  # width, height
GREY_RMSE_PERCENT = 100.0 * 10 / 255  # two flat greys 10 apart on every channel


def flat(value, size=SIZE):
    return np.full((size[1], size[0], 3), value, dtype=np.uint8)


def textured(seed=1, size=SIZE):
    return np.random.default_rng(seed).integers(0, 256, (size[1], size[0], 3), dtype=np.uint8)


def sidecar(points):
    return {"projection": {"camera": {"zoom": 1, "offX": 5}, "points": [
        [label, x, y, 0, 0, 0, px * 1.0, py * 1.0, float(px), float(py)] for label, x, y, px, py in points]}}


class ImgdiffTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def save(self, name, pixels, side=None):
        path = self.dir / name
        Image.fromarray(pixels, "RGB").save(path)
        if side is not None:
            path.with_suffix(".json").write_text(json.dumps(side))
        return path

    def run_compare(self, a, b, **options):
        return imgdiff.compare(a, b, out_root=self.dir / "out", run_id="t", use_sidecars=options.pop("use_sidecars", False),
                               **options)

    def test_identical_images_score_zero_error_and_perfect_structure(self):
        a = self.save("a.png", textured())
        verdict = self.run_compare(a, a, thresholds={"max_rmse_percent": 0, "min_ssim": 1.0, "max_changed_percent": 0})
        self.assertEqual(verdict["metrics"]["rmse_percent"], 0)
        self.assertAlmostEqual(verdict["metrics"]["ssim"], 1.0, places=9)
        self.assertTrue(verdict["pass_"])

    def test_flat_grey_offset_gives_the_hand_computed_rmse(self):
        a, b = self.save("a.png", flat(100)), self.save("b.png", flat(110))
        verdict = self.run_compare(a, b, pixel_tol=9)
        self.assertAlmostEqual(verdict["metrics"]["rmse_percent"], GREY_RMSE_PERCENT, places=9)
        self.assertEqual(verdict["metrics"]["changed_percent"], 100.0)
        self.assertEqual(self.run_compare(a, b, pixel_tol=10)["metrics"]["changed_percent"], 0.0)

    def test_brightness_shift_keeps_structure_but_noise_replacement_destroys_it(self):
        base = textured().astype(np.int16)
        a = self.save("a.png", base.astype(np.uint8))
        shifted = self.save("b.png", np.clip(base + 20, 0, 255).astype(np.uint8))
        other = self.save("c.png", textured(seed=2))
        self.assertGreater(self.run_compare(a, shifted)["metrics"]["ssim"], 0.8)
        self.assertLess(self.run_compare(a, other)["metrics"]["ssim"], 0.2)

    def test_a_local_change_shows_in_its_region_only_and_trips_the_region_limit(self):
        base = flat(50)
        changed = base.copy()
        changed[0:24, 0:32] = 250  # exactly the top-left cell of a 4x4 grid on 128x96
        a, b = self.save("a.png", base), self.save("b.png", changed)
        verdict = self.run_compare(a, b, thresholds={"max_rmse_percent": 25, "max_region_rmse_percent": 10})
        regions = verdict["regions"]
        self.assertAlmostEqual(regions["r0c0"]["rmse_percent"], 100.0 * 200 / 255, places=9)
        self.assertTrue(all(r["rmse_percent"] == 0 for name, r in regions.items() if name != "r0c0"))
        self.assertAlmostEqual(verdict["metrics"]["rmse_percent"], 100.0 * 200 / 255 / 4, places=9)  # 1/16 of the area
        failed = {c["name"] for c in verdict["checks"] if not c["pass"]}
        self.assertEqual(failed, {"worst_region_rmse_percent"})

    def test_ignored_rectangle_counts_in_no_score_and_the_unmasked_rmse_is_kept(self):
        base = textured()
        boxed = base.copy()
        boxed[60:96, 88:128] = (204, 0, 0)  # a 40 by 36 box in the bottom-right corner
        a, b = self.save("a.png", boxed), self.save("b.png", base)
        plain = self.run_compare(a, b)
        self.assertGreater(plain["metrics"]["rmse_percent"], 10)
        masked = self.run_compare(a, b, ignore_rects=[(88, 60, 40, 36)])
        metrics = masked["metrics"]
        self.assertEqual((metrics["rmse_percent"], metrics["changed_percent"]), (0.0, 0.0))
        self.assertAlmostEqual(metrics["ssim"], 1.0, places=9)
        self.assertAlmostEqual(metrics["rmse_percent_unmasked"], plain["metrics"]["rmse_percent"], places=9)
        self.assertEqual((metrics["ignored_pixels"], metrics["pixels"]), (40 * 36, 128 * 96 - 40 * 36))
        self.assertEqual(masked["regions"]["r3c3"]["rmse_percent"], 0.0)
        self.assertEqual(masked["ignored_rects"], [[88, 60, 40, 36]])
        outside = boxed.copy()
        outside[0:10, 0:10] = 0  # a difference outside the rectangle still counts
        c = self.save("c.png", outside)
        self.assertGreater(self.run_compare(c, b, ignore_rects=[(88, 60, 40, 36)])["metrics"]["rmse_percent"], 5)

    def test_named_region_and_bad_inputs(self):
        a, b = self.save("a.png", flat(0)), self.save("b.png", flat(255))
        verdict = self.run_compare(a, b, regions={"corner": (0, 0, 10, 10)})
        self.assertEqual(verdict["regions"]["corner"]["pixels"], 100)
        with self.assertRaises(imgdiff.InputError):
            self.run_compare(a, b, regions={"off": (500, 500, 10, 10)})
        with self.assertRaises(imgdiff.InputError):
            imgdiff.parse_grid("0x4")
        with self.assertRaises(imgdiff.InputError):
            imgdiff.load_rgb(self.dir / "missing.png")

    def test_different_sizes_fail_without_crashing(self):
        a, b = self.save("a.png", flat(0)), self.save("b.png", flat(0, (64, 48)))
        verdict = self.run_compare(a, b)
        self.assertIs(verdict["pass_"], False)
        self.assertTrue((self.dir / "out" / "t" / "report.html").is_file())

    def test_sidecar_positions_report_exact_differences_and_unmatched_points(self):
        side_a = sidecar([("tree", 1, 1, 100, 50), ("grid:0,0", 2, 2, 200, 60), ("lonely", 3, 3, 5, 5)])
        side_b = sidecar([("tree", 1, 1, 103, 46), ("grid:0,0", 2, 2, 200, 60)])
        a, b = self.save("a.png", flat(9), side_a), self.save("b.png", flat(9), side_b)
        verdict = self.run_compare(a, b, use_sidecars=True, thresholds={"max_position_delta_px": 0})
        positions = verdict["positions"]
        tree = next(p for p in positions["points"] if p["label"] == "tree")
        self.assertEqual((tree["dx"], tree["dy"], tree["distance"]), (3.0, -4.0, 5.0))
        self.assertEqual((positions["matched"], positions["nonzero"]), (2, 1))
        self.assertEqual(positions["only_in_a"], ["lonely (3,3,0)"])
        self.assertIs(verdict["pass_"], False)
        loose = self.run_compare(a, b, use_sidecars=True, thresholds={"max_position_delta_px": 5})
        self.assertEqual({c["name"] for c in loose["checks"] if not c["pass"]}, {"unmatched_points"})

    def test_identical_sidecars_pass_exact_position_limit(self):
        side = sidecar([("p", 1, 1, 10, 20)])
        a, b = self.save("a.png", flat(9), side), self.save("b.png", flat(9), side)
        verdict = self.run_compare(a, b, use_sidecars=True, thresholds={"max_position_delta_px": 0})
        self.assertIs(verdict["pass_"], True)

    def test_position_limit_without_sidecars_fails_rather_than_passes(self):
        a = self.save("a.png", flat(9))
        verdict = self.run_compare(a, a, thresholds={"max_position_delta_px": 0})
        self.assertIs(verdict["pass_"], False)

    def test_report_is_self_contained_and_verdict_json_is_valid(self):
        a, b = self.save("a.png", textured(1)), self.save("b.png", textured(2))
        verdict = self.run_compare(a, b, thresholds={"max_rmse_percent": 1})
        folder = Path(verdict["report"]).parent
        page = (folder / "report.html").read_text()
        self.assertIn("data:image/png;base64,", page)
        self.assertNotIn("http://", page.replace("http://www.w3.org", ""))
        self.assertNotIn("https://", page)
        data = json.loads((folder / "verdict.json").read_text())
        self.assertIs(data["pass"], False)
        self.assertEqual({p.name for p in folder.glob("*.png")}, {"a.png", "b.png", "overlay.png", "heatmap.png"})

    def test_command_line_exit_codes_and_scenario_file(self):
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.check_command_line()

    def check_command_line(self):
        a, b = self.save("a.png", flat(100)), self.save("b.png", flat(110))
        common = [str(a), str(b), "--out-root", str(self.dir / "out"), "--no-sidecar"]
        self.assertEqual(imgdiff.main(common + ["--id", "x1"]), 0)  # no limits: report only
        self.assertEqual(imgdiff.main(common + ["--id", "x2", "--max-rmse", "3"]), 1)
        self.assertEqual(imgdiff.main(common + ["--id", "x3", "--max-rmse", "4"]), 0)
        scenario = self.dir / "s.toml"
        scenario.write_text('[imgdiff]\nmax_rmse_percent = 3.0\ngrid = "2x2"\n[imgdiff.regions]\nhalf = [0, 0, 64, 96]\n')
        self.assertEqual(tomllib.loads(scenario.read_text())["imgdiff"]["grid"], "2x2")
        self.assertEqual(imgdiff.main(common + ["--id", "x4", "--scenario", str(scenario)]), 1)
        self.assertEqual(imgdiff.main(common + ["--id", "x5", "--scenario", str(scenario), "--max-rmse", "5"]), 0)
        verdict = json.loads((self.dir / "out" / "x5" / "verdict.json").read_text())
        self.assertEqual(sorted(verdict["regions"]), ["half", "r0c0", "r0c1", "r1c0", "r1c1"])
        self.assertEqual(imgdiff.main([str(a), str(self.dir / "nope.png"), "--out-root", str(self.dir / "out")]), 2)
        self.assertEqual(imgdiff.main([str(a)]), 2)


def run():
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(ImgdiffTests)
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    return 0 if result.wasSuccessful() else 1
