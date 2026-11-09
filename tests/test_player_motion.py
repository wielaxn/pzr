"""Tests of the player-motion harness tools (tools/parity/player_motion): the script format, the stock log conversion, the metrics and the
tolerance rule, on made-up logs. Run: python3 -m unittest tests/test_player_motion.py"""
import json
import math
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import compare            # noqa: E402
import logs               # noqa: E402
import scripts as sc      # noqa: E402
import stock_log          # noqa: E402
from metrics import player_move   # noqa: E402

SQRT_HALF = math.sqrt(0.5)


def synthetic_run(speeds, start=(100.0, 200.0)):
    """Records of a player that moves along D (east, north) at the given speed (squares a second) in each update."""
    x, y, out = start[0], start[1], []
    for su, speed in enumerate(speeds):
        x += speed / 60 * SQRT_HALF
        y -= speed / 60 * SQRT_HALF
        out.append({"su": su, "x": x, "y": y, "facing": 0.0, "body": 0.0, "speed": speed, "gait": "walk", "node": "defaultWalk", "nodes": ["defaultWalk"],
                    "turn_nodes": [], "tracks": {"Bob_Walk": 1.0}, "root": [0.0, speed / 60], "state": "movement", "keys": ""})
    return out


class ScriptTests(unittest.TestCase):
    def test_the_reversal_script_flips_the_keys_every_period(self):
        lines = sc.catalog()["reversal_run_da"]
        self.assertEqual(sc.keys_at(lines, 0), "RD")
        self.assertEqual(sc.keys_at(lines, 69), "RD")
        self.assertEqual(sc.keys_at(lines, 70), "RA")
        self.assertEqual(sc.keys_at(lines, 280), "")
        self.assertEqual(lines[0]["updates"], 340)

    def test_an_event_cannot_go_to_the_stock_replay(self):
        lines = sc.catalog()["reversal_run_da"] + [{"u": 5, "event": "spawn", "kind": "zombie"}]
        with self.assertRaises(SystemExit) as why:
            sc.lua_table([lines])
        self.assertIn("spawn", str(why.exception))

    def test_every_group_is_not_empty(self):
        for group in sc.GROUPS:
            self.assertTrue(sc.select(group), group)


class StockLogTests(unittest.TestCase):
    DEBUG = "IsoPlayer2\nGameState: X\nLayer: 0\nState: player/movement\n  Node: Idle\n  Node: defaultWalk\n  AnimTrack:\n    Anim: Bob_Idle Weight: 0.25\n" \
            "    Anim: Bob_Walk Weight: 0.75\nSubLayer: 0\nState: player/turning\n  AnimTrack:\nVariables:\nWeapon: null\n  isrunning : true\n  ismoving : true\n"

    def test_the_animator_text_gives_layers_and_variables(self):
        layers, variables = stock_log.parse_debug(self.DEBUG)
        self.assertEqual(layers[0]["nodes"], ["Idle", "defaultWalk"])
        self.assertEqual(layers[0]["tracks"], [["Bob_Idle", 0.25], ["Bob_Walk", 0.75]])
        self.assertEqual(layers[1]["state"], "player/turning")
        self.assertEqual(stock_log.gait_of_variables(variables), "run")

    def test_a_stock_line_has_the_shared_fields_of_our_log(self):
        row = {"n": 5, "su": 0, "ms": 1, "x": 1.0, "y": 2.0, "z": 0, "fx": 0.0, "fy": 1.0, "aa": 90.0, "dbg": self.DEBUG, "tr": [], "fl": {}}
        line = stock_log.update_line(row, {"x": 1.0, "y": 1.0}, "RD")
        self.assertAlmostEqual(line["body"], math.pi / 2)
        self.assertAlmostEqual(line["facing"], math.pi / 2)
        self.assertAlmostEqual(line["speed"], 60.0)
        self.assertEqual((line["gait"], line["keys"], line["pos"]), ("run", "RD", [1.0, 2.0, 0]))


class MetricTests(unittest.TestCase):
    def reversal(self, flip_ramp):
        """D at 4 squares a second for 70 updates, then a linear ramp through zero to A at 4, `flip_ramp` updates long."""
        up = [4.0] * 70
        ramp = [4.0 - 8.0 * (i + 1) / flip_ramp for i in range(flip_ramp)]
        down = [-4.0] * 70
        return up + ramp + down

    def test_reversal_time_is_the_ramp_between_plus_and_minus_ninety_percent(self):
        script = sc.catalog()["reversal_run_da"]
        script = [script[0], {"u": 0, "keys": "RD"}, {"u": 70, "keys": "RA"}, {"u": 140, "keys": ""}]
        measured = player_move.reversal_metrics(synthetic_run(self.reversal(20)), script)
        self.assertAlmostEqual(measured["steady_speed"], 4.0, places=1)
        self.assertAlmostEqual(measured["reversal_time"], 20 * 0.9 + 1, delta=2.5)
        self.assertLess(measured["reversal_min_speed"], 0.5)

    def test_identical_runs_have_no_error(self):
        a = synthetic_run([2.0] * 50)
        errors = player_move.pair_metrics(a, [dict(r) for r in a])
        self.assertEqual(errors["pos_err_max"], 0.0)
        self.assertEqual(errors["track_err_max"], 0.0)

    def test_a_shifted_start_is_an_offset_not_a_position_error(self):
        a, b = synthetic_run([2.0] * 50), synthetic_run([2.0] * 50, start=(100.0, 200.3))
        measured = player_move.pair_metrics(a, b)
        self.assertAlmostEqual(measured["start_offset"], 0.3, places=6)
        self.assertAlmostEqual(measured["pos_err_max"], 0.0, places=6)

    def test_a_slower_run_has_its_position_error(self):
        a, b = synthetic_run([2.0] * 60), synthetic_run([1.0] * 60)
        self.assertAlmostEqual(player_move.pair_metrics(a, b)["pos_err_max"], 1.0 / 60 * 60 * 1.0 * 1.0, delta=0.02)

    def test_the_stop_distance_is_measured_from_the_release(self):
        script = [{"kind": "scenario"}, {"u": 0, "keys": "D"}, {"u": 20, "keys": ""}]
        speeds = [2.0] * 20 + [1.0, 0.5, 0.2, 0.0, 0.0]
        measured = player_move.stop_metrics(synthetic_run(speeds), script)
        self.assertEqual(measured["stop_updates"], 3.0)


class ToleranceTests(unittest.TestCase):
    def test_the_tolerance_is_the_larger_of_the_floor_and_twice_the_noise(self):
        self.assertEqual(max(player_move.FLOORS["reversal_time"], compare.NOISE_FACTOR * 0.0), 1.0)
        self.assertEqual(max(player_move.FLOORS["reversal_time"], compare.NOISE_FACTOR * 3.0), 6.0)

    def test_the_spread_is_zero_for_a_single_run(self):
        self.assertEqual(compare.spread([5.0]), 0.0)
        self.assertEqual(compare.spread([1.0, 4.0, None]), 3.0)


class LoadTests(unittest.TestCase):
    def test_our_numbering_starts_at_the_run_and_the_settle_is_skipped(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "ours.jsonl"
            lines = [{"kind": "header", "format": "pzr-position-log/1"}]
            for n in range(1, 8):
                lines.append({"kind": "update", "n": n, "pos": [float(n), 0.0, 0], "facing": 0.0, "body": 0.0, "keys": "", "anim": {}})
            path.write_text("".join(json.dumps(line) + "\n" for line in lines))
            _, records = logs.load(path, settle=3)
            self.assertEqual([r["su"] for r in records], [0, 1, 2, 3])
            self.assertAlmostEqual(records[0]["speed"], 60.0)


if __name__ == "__main__":
    unittest.main()
