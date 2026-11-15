"""Tests of the vision-smoothing harness (tools/parity/vision_smooth): the reading of the probe's rows and the lag measures, on a made-up stock run whose flags
follow a turning look with a known age and refresh cadence. Run: python3 -m unittest tests/test_vision_smooth.py"""
import json
import math
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "vision_smooth"))
import analyse  # noqa: E402
import series   # noqa: E402

X0, Y0, X1, Y1 = 90, 90, 112, 112
PLACE = (101.5, 101.5)
CONE = 74.4


def look_at(u):
    """Facing east until update 40, then a turn of 3 degrees an update to south."""
    return 0.0 if u < 40 else min(90.0, 3.0 * (u - 40))


def make_run(directory, name="turn90_aim_r0", updates=340, lag=6, cadence=4):
    """Flags refreshed every `cadence` updates from the look `lag` updates before the refresh; everything else of a quiet field."""
    rows = [{"kind": "vsh", "scn": name, "box": [X0, Y0, X1, Y1, 0], "n0": 0}]
    w, h = X1 - X0 + 1, Y1 - Y0 + 1
    held = None
    for u in range(updates):
        if u % cadence == 0 or held is None:
            deg = look_at(max(u - lag, 0))
            held = ""
            for yy in range(h):
                for xx in range(w):
                    dx, dy = xx + X0 + 0.5 - PLACE[0], yy + Y0 + 0.5 - PLACE[1]
                    ang = abs((math.degrees(math.atan2(dy, dx)) - deg + 180) % 360 - 180)
                    inside = ang <= CONE
                    held += ("3" if inside else "0") + "uu" + "ff"      # flags 3 = can-see and could-see; multiplier and target 1; light 255
        rows.append({"kind": "vs", "scn": name, "su": u, "n": u, "x": PLACE[0], "y": PLACE[1], "lx": math.cos(math.radians(look_at(u))),
                     "ly": math.sin(math.radians(look_at(u))), "tf": 0.5, "ox": 0.0, "oy": 0.0, "box": held})
    rows.append({"kind": "vse", "scn": name, "hitches": 0})
    path = Path(directory) / f"{name}.jsonl"
    path.write_text("\n".join(json.dumps(r) for r in rows) + "\n")
    return path


# The rows of our client's flag log (`--flag-log`, crates/apps/client/src/logic/flag_log_line.rs), a box of 3 by 2 squares: the header line and one update line as the
# writer makes them, so that the reader and the writer agree on the shape. The squares: can-see+could-see+seen, could-see only, seen only, nothing, can-see+could-see
# unseen (a state the vision rules do not make at a renewal, kept for the decoding), seen and could-see.
CLIENT_FLAG_LOG = [
    {"kind": "vsh", "scn": "t", "box": [10, 20, 12, 21, 0], "settle": 5, "updates": 3, "start": [11.5, 20.5, 0], "n0": 5, "n": 6, "frames": False, "zoom": 1},
    {"kind": "vs", "scn": "t", "n": 6, "su": 0, "ms": 17, "x": 11.5, "y": 20.5, "z": 0, "lx": 1.0, "ly": 0.0, "aim": False, "ox": 0, "oy": 0, "tx": 0, "ty": 0,
     "rx": 0, "ry": 0, "zoom": 1, "tf": 0.5, "box": "7uuff" + "2aa00" + "4uuff" + "0aa00" + "3aa00" + "6uuff"},
    {"kind": "vse", "scn": "t", "n": 6, "hitches": 0},
]


class VisionSmoothTests(unittest.TestCase):
    def test_the_flag_log_of_our_client_is_read_like_the_stock_probe(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "t.jsonl"
            path.write_text("\n".join(json.dumps(r) for r in CLIENT_FLAG_LOG) + "\n")
            run = series.load(path)
            self.assertEqual((run.updates, run.h, run.w), (1, 2, 3))
            self.assertEqual(run.can[0].tolist(), [[True, False, False], [False, True, False]])
            self.assertEqual(run.could[0].tolist(), [[True, True, False], [False, True, True]])
            self.assertEqual(run.seen[0].tolist(), [[True, False, True], [False, False, True]])
            self.assertEqual(run.dm[0].tolist(), [[1.0, 0.0, 1.0], [0.0, 0.0, 1.0]])
            self.assertEqual(run.lum[0].tolist(), [[255, 0, 255], [0, 0, 255]])
            self.assertEqual((run.x0, run.y0), (10, 20))


    def test_flags_decode(self):
        with tempfile.TemporaryDirectory() as d:
            run = series.load(make_run(d))
            self.assertEqual(run.can.shape, (340, Y1 - Y0 + 1, X1 - X0 + 1))
            self.assertTrue(run.can[0].any() and not run.can[0].all())
            self.assertAlmostEqual(float(run.dm[0, 0, 0]), 1.0, places=1)

    def test_lag_and_staircase_are_recovered(self):
        with tempfile.TemporaryDirectory() as d:
            run = series.load(make_run(d, lag=6, cadence=4))
            r = analyse.report_turn_or_walk(run)
            self.assertEqual(r["trigger"]["look"], 41)
            self.assertGreaterEqual(r["lag"]["best"], 6)
            self.assertLessEqual(r["lag"]["best"], 9)
            self.assertEqual(max(r["gap_hist"], key=r["gap_hist"].get), 4)       # the commonest gap between block changes is the cadence

    def test_instant_flags_have_lag_zero(self):
        with tempfile.TemporaryDirectory() as d:
            run = series.load(make_run(d, lag=0, cadence=1))
            r = analyse.report_turn_or_walk(run)
            self.assertEqual(r["lag"]["best"], 0)
            self.assertEqual(max(r["gap_hist"], key=r["gap_hist"].get), 1)
            self.assertLessEqual(abs(float(np.median(r["entry_delays"]))), 1.0)

    def test_entry_delay_follows_the_lag(self):
        with tempfile.TemporaryDirectory() as d:
            run = series.load(make_run(d, lag=8, cadence=4))
            r = analyse.report_turn_or_walk(run)
            self.assertGreaterEqual(float(np.median(r["entry_delays"])), 8.0)
            self.assertLessEqual(float(np.median(r["entry_delays"])), 12.0)


class FadeTests(unittest.TestCase):
    def test_runs_of_a_fade_are_found_with_their_step(self):
        up = {u: (min(1.0, 0.056 * (u - 10)) if u >= 10 else 1.0, 1.0, "Window") for u in range(0, 40)}
        up[10] = (0.056, 1.0, "Window")
        down = {u: (1.0 - 0.016 * max(0, u - 5), 0.05, "IsoObject") for u in range(0, 70)}
        runs = analyse.fade_runs({(1, 1, 0, "a"): up, (2, 2, 0, "b"): down})
        by_class = {r["class"]: r for r in runs if r["len"] >= 3}
        self.assertAlmostEqual(by_class["Window"]["step_median"], 0.056, places=3)
        self.assertEqual(by_class["Window"]["dir"], 1)
        self.assertAlmostEqual(by_class["IsoObject"]["step_median"], 0.016, places=3)
        self.assertEqual(by_class["IsoObject"]["dir"], -1)


if __name__ == "__main__":
    unittest.main()
