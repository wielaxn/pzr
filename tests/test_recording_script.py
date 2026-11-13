"""Tests of the recorded-run tools (tools/parity/player_motion/recording_script.py, owner_report.py) on made-up logs: the key and button lines, the wheel steps from the
zoom ramps, the pointer track's aim direction, the headless form, the stock-aim form. Run: python3 -m unittest tests/test_recording_script.py"""
import json
import math
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "parity" / "player_motion"))
import recording_script as rs  # noqa: E402
import scripts as sc          # noqa: E402

WINDOW = (1280, 720)


def row(n, keys="", aim=False, facing=0.0, zoom=1.0, pan=(0, 0), ms=None):
    return {"kind": "update", "n": n, "keys": keys, "sneak": False, "aim": aim, "facing": facing, "pos": [100.0, 200.0, 0], "ms": ms if ms is not None else n * 17,
            "cam": {"centre": [100.0, 200.0], "pan": list(pan), "zoom": zoom}}


def header():
    return {"kind": "header", "window": list(WINDOW)}


def write(path, rows):
    path.write_text("".join(json.dumps(r) + "\n" for r in [header(), *rows, {"kind": "end"}]))


class RecordingScriptTests(unittest.TestCase):
    def test_keys_are_lines_on_change_and_the_update_is_the_row_number_minus_one(self):
        rows = [row(1), row(2, "A"), row(3, "AR"), row(4, "AR"), row(5)]
        header_, updates = header(), rows
        points, _, _ = rs.pointer_track(header_, updates)
        lines = rs.stock_script("t", header_, updates, points, 120, sc.START, sc.FACING_START, "")
        keys = [(l["u"], l["keys"]) for l in lines[1:] if "keys" in l]
        self.assertEqual(keys, [(0, ""), (1, "A"), (2, "AR"), (4, ""), (5, "")])

    def test_the_aim_button_goes_down_the_gate_before_the_flag_and_up_before_its_end(self):
        rows = [row(n, aim=20 <= n < 40, facing=0.785) for n in range(1, 60)]
        points, _, _ = rs.pointer_track(header(), rows)
        lines = rs.stock_script("t", header(), rows, points, 120, sc.START, sc.FACING_START, "")
        buttons = [(l["u"], l["button"]) for l in lines[1:] if "button" in l]
        self.assertIn((19 - rs.PRESS_LEAD, "right"), buttons)
        self.assertIn((39 - rs.RELEASE_LEAD, "none"), buttons)

    def test_a_zoom_ramp_is_a_wheel_event_at_its_start_and_a_ramp_that_turns_back_aims_past_its_turning_point(self):
        zooms = [1.0] * 5 + [1.0 - 0.0238 * k for k in range(1, 22)] + [0.5] * 5
        rows = [row(i + 1, zoom=max(z, 0.5)) for i, z in enumerate(zooms)]
        self.assertEqual(rs.wheel_events(rows), [(rows[5]["n"] - 1, -2)])
        up = [0.5 + 0.025 * k for k in range(40)]
        turn = up[-1]
        back = [turn - 0.022 * k for k in range(1, 20)]
        rows = [row(i + 1, zoom=z) for i, z in enumerate([0.5] * 3 + up + back + [back[-1]] * 4)]
        events = rs.wheel_events(rows)
        self.assertEqual(events[0][1], 4)       # 0.5 up to the level beyond 1.475: 1.5, 1.75 ... the ramp reached 1.475 and turned: aimed at 1.5
        self.assertLess(events[1][1], 0)

    def test_the_pointer_track_gives_the_log_s_aim_direction_from_the_chest(self):
        for facing in (0.785, -2.356, 0.2, 2.0, -1.0):
            rows = [row(n, aim=True, facing=facing) for n in range(1, 8)]
            points, _, window = rs.pointer_track(header(), rows)
            chest = rs.chest_on_window(rows[3], window)
            self.assertLess(rs.angle_between(rs.direction_of(points[3], chest), facing), 1e-6)

    def test_a_pointer_in_the_dead_zone_is_put_on_its_edge_and_a_pan_target_moves_it_out(self):
        rows = [row(n, aim=True, facing=0.785) for n in range(1, 8)]
        points, _, window = rs.pointer_track(header(), rows)
        self.assertAlmostEqual(rs.pan_target_length(points[3], window), 0.0)
        far = [row(n, aim=True, facing=0.785, pan=(0, 12 + 40 * n), ms=n * 17) for n in range(1, 30)]
        points, _, window = rs.pointer_track(header(), far)
        self.assertGreater(rs.pan_target_length(points[0], window), 0.0)

    def test_the_headless_form_has_no_zoom_lines_and_an_aim_direction_per_update(self):
        rows = [row(n, aim=n >= 3, facing=0.5 + 0.01 * n) for n in range(1, 12)]
        points, _, _ = rs.pointer_track(header(), rows)
        stock = rs.stock_script("t", header(), rows, points, 120, sc.START, sc.FACING_START, "")
        headless = rs.headless_script(stock, header(), rows, points)
        self.assertFalse(any("zoomscroll" in l or "screen" in l for l in headless[1:]))
        self.assertTrue(headless[0]["headless"])
        mouse = [l for l in headless[1:] if "mouse" in l and l["u"] >= 0]
        self.assertEqual(len(mouse), 9)
        east, south = math.cos(0.5 + 0.01 * 5), math.sin(0.5 + 0.01 * 5)
        dx, dy = [l for l in mouse if l["u"] == 4][0]["mouse"]
        self.assertAlmostEqual(math.atan2((dy / 16 - dx / 32) / 2, (dy / 16 + dx / 32) / 2), math.atan2(south, east), places=3)

    def test_the_stock_aim_form_takes_the_stock_s_flag_and_direction(self):
        with tempfile.TemporaryDirectory() as folder:
            stock_rows = [{"kind": "header"}] + [{"kind": "update", "su": u, "facing": 1.0 + 0.1 * u, "anim": {"debug_vars": {"aim": "true" if 2 <= u < 6 else "false"}}} for u in range(10)]
            path = Path(folder) / "stock.jsonl"
            path.write_text("".join(json.dumps(r) + "\n" for r in stock_rows))
            base = [{"kind": "scenario", "name": "t", "settle": 120, "zoomed": True}, {"u": 0, "keys": ""}, {"u": 3, "keys": "A"}]
            lines = rs.headless_from_stock(base, path)
            buttons = [(l["u"], l["button"]) for l in lines[1:] if "button" in l and l["u"] >= 0]
            self.assertEqual(buttons, [(2, "right"), (6, "none")])
            self.assertEqual(len([l for l in lines[1:] if "mouse" in l and l["u"] >= 0]), 4)


if __name__ == "__main__":
    unittest.main()
