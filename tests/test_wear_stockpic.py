"""Tests of the worn-change stock picture harness (tools/parity/wear_stockpic, the scene keys `dress`, `worn`, `wear` and `takeoff` of tools/oracle/screens.py): the scene file lines the
client mod reads, the generated scenes, and the compare's measures on made-up pictures. Run: python3 -m unittest tests/test_wear_stockpic.py"""
import json
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT / "tools" / "parity" / "wear_stockpic"))
import screens  # noqa: E402
import compare  # noqa: E402


def scene_with_phases(phases, **extra):
    scene = {"name": "t", "x": 1, "y": 2, "z": 0, "zoom": 0.5, "hour": 12.0, "ui": False, "weather": "clear", "player": "visible", "settle_frames": 10,
             "facing": "SE", "objects": [], "probes": [], "phases": phases}
    scene.update(extra)
    return scene


class SceneFileLines(unittest.TestCase):
    def test_a_description_and_a_starting_worn_list_become_opt_lines(self):
        text = screens.scenes_file([scene_with_phases([], dress={"female": "0", "hair": "Short"}, worn=["Base.Shirt_Denim", "Base.Trousers_Denim#0.5:0.5:0.5"])], "run", False)
        lines = text.splitlines()
        self.assertIn("opt|dress|female|0", lines)
        self.assertIn("opt|dress|hair|Short", lines)
        self.assertEqual([l for l in lines if l.startswith("opt|worn|")], ["opt|worn|Base.Shirt_Denim", "opt|worn|Base.Trousers_Denim#0.5:0.5:0.5"])

    def test_a_phase_wears_and_takes_off_in_order_take_off_first(self):
        phase = {"name": "swap", "player": "visible", "takeoff": ["Base.Shirt_Denim"], "wear": ["Base.Shirt_Lumberjack"]}
        lines = screens.scenes_file([scene_with_phases([phase])], "run", False).splitlines()
        acts = [l for l in lines if l.startswith("pact|")]
        self.assertEqual(acts, ["pact|takeoff|0|0|0|Base.Shirt_Denim", "pact|wear|0|0|0|Base.Shirt_Lumberjack"])


class GeneratedScenes(unittest.TestCase):
    def scenes(self):
        return [json.loads(p.read_text()) for p in sorted((ROOT / "tools" / "oracle" / "screen_scenes").glob("r_wear_*.json"))]

    def test_every_scene_starts_with_a_phase_without_the_body_and_labels_every_state(self):
        for scene in self.scenes():
            self.assertEqual(scene["phases"][0]["player"], "hidden", scene["description"])
            for phase in scene["phases"][1:]:
                self.assertIn("state", phase)

    def test_every_change_repeats_three_times_in_the_jacket_scene(self):
        scene = json.loads((ROOT / "tools" / "oracle" / "screen_scenes" / "r_wear_jacket.json").read_text())
        wears = [p for p in scene["phases"] if p.get("wear")]
        offs = [p for p in scene["phases"] if p.get("takeoff")]
        self.assertEqual((len(wears), len(offs)), (3, 3))

    def test_a_take_off_names_the_type_without_the_tint(self):
        scene = json.loads((ROOT / "tools" / "oracle" / "screen_scenes" / "r_wear_trousers.json").read_text())
        off = [p for p in scene["phases"] if p.get("takeoff")][0]["takeoff"][0]
        self.assertNotIn("#", off)


class Measures(unittest.TestCase):
    def test_the_self_test_of_the_compare_passes(self):
        self.assertEqual(compare.self_test(), 0)

    def test_a_garment_is_the_pixels_that_change_and_is_taken_from_the_picture_that_shows_it(self):
        before = np.full((compare.BODY_BOX[3], compare.BODY_BOX[2], 3), 100, dtype=np.int16)
        after = before.copy()
        left, top = compare.BODY_BOX[0], compare.BODY_BOX[1]
        after[top + 10:top + 20, left + 10:left + 20] = (200, 0, 0)
        mask, picture = compare.garment_of(before, after, "wear")
        self.assertEqual(int(mask.sum()), 100)
        self.assertEqual(tuple(picture[15, 15]), (200, 0, 0))
        mask, picture = compare.garment_of(before, after, "takeoff")
        self.assertEqual(tuple(picture[15, 15]), (100, 100, 100))


if __name__ == "__main__":
    unittest.main()
