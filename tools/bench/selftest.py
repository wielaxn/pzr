#!/usr/bin/env python3
"""Checks of the benchmark tools' arithmetic (no server needed): python3 tools/bench/selftest.py"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import benchlib as bl  # noqa: E402
import bench  # noqa: E402
import compare  # noqa: E402


def fake_run(scenario, condition, work, cpu, rss_mb=300.0, sha="a"):
    return {"schema": bl.SCHEMA, "scenario": scenario, "scenario_sha256": sha, "condition": condition, "valid": True,
            "clean": True, "implementation": {"name": "x"},
            "ticks": {"per_second": 10.0, "interval_ms": [100.0] * len(work), "work_ms": work},
            "process": {"cpu_ms_per_tick": cpu, "rss_kb_peak": rss_mb * 1024},
            "environment": {"host": "h", "cpu_model": "m", "logical_cpus": 8, "pinned_cpus": "0-3"}}


class Stats(unittest.TestCase):
    def test_percentiles(self):
        self.assertEqual(bl.percentile([1, 2, 3, 4], 50), 2.5)
        self.assertEqual(bl.percentile(list(range(101)), 99), 99.0)
        self.assertEqual(bl.percentile([7], 99.9), 7.0)
        self.assertIsNone(bl.percentile([], 50))

    def test_cpu_lists(self):
        self.assertEqual(bl.parse_cpus("8-11,24-27"), [8, 9, 10, 11, 24, 25, 26, 27])
        self.assertEqual(bl.format_cpus([8, 9, 10, 24]), "8-10,24")

    def test_across_runs(self):
        s = bl.across_runs([3, 1, 2, 5, 4])
        self.assertEqual((s["n"], s["median"], s["min"], s["max"]), (5, 3.0, 1.0, 5.0))


class Ticks(unittest.TestCase):
    def test_window_and_gaps(self):
        rows = [{"kind": "ticks", "first": 1, "t": [1000, 1100, 1200], "units": 3, "checksum": 1.0},
                {"kind": "ticks", "first": 5, "t": [1400, 1500], "units": 5, "checksum": 2.0}]
        ts, missing = bench.tick_series(rows, 1050, 1500)
        self.assertEqual((ts, missing), ([1100, 1200, 1400, 1500], 1))
        rate, checksum = bench.workload_rate(rows, 0, 2000)
        self.assertAlmostEqual(rate, 2 / 3)
        self.assertEqual(checksum, 2.0)

    def test_window_cost(self):
        start = {"t": 10.0, "threads_cpu": {7: ("java", 1.0)}}
        samples = [{"_snap": {"t": 11.0, "threads_cpu": {7: ("java", 1.01)}}}]
        ticks = [10100 + 100 * i for i in range(10)]
        self.assertEqual(bench.per_window_cost(samples, start, 7, ticks), [1.0])


class Gate(unittest.TestCase):
    def runs(self, work, cpu, n=5, **kw):
        return [fake_run("s", "quiet", [work] * 100, cpu, **kw) for _ in range(n)]

    def test_faster_passes(self):
        res = compare.compare_pair("s", "quiet", self.runs(4.0, 5.0), self.runs(2.0, 3.0))
        self.assertEqual(res["status"], "PASS")

    def test_slower_fails(self):
        res = compare.compare_pair("s", "quiet", self.runs(4.0, 5.0), self.runs(4.0, 6.0))
        self.assertEqual(res["status"], "FAIL")
        self.assertEqual([r["metric"] for r in res["rows"] if r["verdict"] == "slower"], ["cpu_ms_per_tick"])

    def test_noise_band(self):
        res = compare.compare_pair("s", "quiet", self.runs(4.0, 5.0), self.runs(4.3, 5.4))
        self.assertEqual(res["status"], "PASS")

    def test_warnings(self):
        res = compare.compare_pair("s", "quiet", self.runs(4.0, 5.0, n=2), self.runs(4.0, 5.0, sha="b"))
        self.assertEqual(res["status"], "PASS (with warnings)")
        self.assertTrue(any("fewer than" in w for w in res["warnings"]))
        self.assertTrue(any("scenario file differs" in w for w in res["warnings"]))

    def test_conditions_are_never_mixed(self):
        runs = [fake_run("s", "quiet", [1.0], 1.0), fake_run("s", "loaded", [1.0], 1.0)]
        self.assertEqual(sorted(bl.group_results(runs)), [("s", "loaded"), ("s", "quiet")])


if __name__ == "__main__":
    unittest.main()
