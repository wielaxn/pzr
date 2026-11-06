"""Tests for tools/parity/sim_report.py (the compare logic of the sim_items and sim_body harnesses).

Run: python3 -m unittest tests/test_sim_report.py
No cargo, golden run or game is needed: reports and case files are built in a temporary folder.
"""
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "parity"))

import sim_report  # noqa: E402


class CompareTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        (root / "tests/sim/cases/items").mkdir(parents=True)
        (root / "tests/sim/cases/items/a.jsonl").write_text('# c\n{"id":"1"}\n\n{"id":"2"}\n')
        self.patch(sim_report, "ROOT", root)
        self.patch(sim_report, "CASES", root / "tests/sim/cases")
        self.patch(sim_report, "GOLDEN_SIM", root / ".local/golden/sim")
        self.patch(sim_report, "pinned_build", lambda: ("1", "jar"))
        self.root = root
        self.harness = sim_report.Harness("h", (sim_report.Group("a", "items/a", "items_a", "area"),), 2, False)

    def patch(self, module, name, value):
        old = getattr(module, name)
        setattr(module, name, value)
        self.addCleanup(setattr, module, name, old)

    def golden(self, valid=True):
        run = self.root / ".local/golden/sim/items_a/20261105T000000Z-aa"
        run.mkdir(parents=True)
        (run / "meta.json").write_text(json.dumps({"valid": valid, "build_id": "1", "jar_sha256": "jar"}))
        (run / "out.jsonl").write_text("")

    def report(self, **record):
        path = sim_report.report_path(self.harness)
        path.parent.mkdir(parents=True, exist_ok=True)
        group = {"group": "a", "total": 2, "agree": 2, "skipped": None, "differences": [], **record}
        path.write_text(json.dumps({"skipped": None, "groups": [group]}))

    def run_check(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = sim_report.check(self.harness)
        return code, out.getvalue()

    def test_all_cases_agreeing_pass_and_the_counts_are_printed(self):
        self.golden()
        self.report()
        code, out = self.run_check()
        self.assertEqual(code, sim_report.OK)
        self.assertIn("result: 2 of 2 cases agree (spec counts 2); area 2/2", out)

    def test_missing_or_invalid_golden_runs_block_instead_of_passing(self):
        self.report()
        self.assertEqual(self.run_check()[0], sim_report.BLOCKED)
        self.golden(valid=False)
        self.assertEqual(self.run_check()[0], sim_report.BLOCKED)

    def test_a_group_the_test_skipped_blocks(self):
        self.golden()
        self.report(skipped="no golden run", total=0, agree=0)
        self.assertEqual(self.run_check()[0], sim_report.BLOCKED)

    def test_a_difference_fails_and_is_shown(self):
        self.golden()
        self.report(agree=1, differences=["a.1: read 0 differs"])
        code, out = self.run_check()
        self.assertEqual(code, sim_report.FAILED)
        self.assertIn("a DIFFERS a.1: read 0 differs", out)

    def test_a_count_that_differs_from_the_case_file_fails(self):
        self.golden()
        self.report(total=1, agree=1)
        self.assertEqual(self.run_check()[0], sim_report.FAILED)

    def test_a_missing_report_fails(self):
        self.golden()
        self.assertEqual(self.run_check()[0], sim_report.FAILED)


if __name__ == "__main__":
    unittest.main()
