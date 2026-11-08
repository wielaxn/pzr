"""Tests for the frozen record crates/PORTED.md (the map from the old tests and files to the places they went at the cutover of 2026-11-07).

Run: python3 -m unittest tests/test_ported_record.py
The record is static: these tests only keep it well formed and complete.
"""
import re
import unittest
from pathlib import Path

RECORD = Path(__file__).resolve().parent.parent / "crates" / "PORTED.md"
TABLE_ROW = re.compile(r"^\| .+ \| .+ \| (.+) \|$")


class TestFrozenRecord(unittest.TestCase):
    def setUp(self):
        self.lines = RECORD.read_text().splitlines()

    def test_the_second_paragraph_says_the_record_is_frozen(self):
        self.assertIn("frozen record of the cutover of 2026-11-07", self.lines[2])

    def test_every_old_test_and_file_has_a_place(self):
        results = [m.group(1) for m in map(TABLE_ROW.match, self.lines) if m]
        self.assertGreater(len(results), 1000)
        missing = [r for r in results if r.strip() == "MISSING"]
        self.assertEqual(missing, [], "a row of crates/PORTED.md has no place and no dropped reason")

    def test_the_summary_counts_no_missing_test_or_file(self):
        total = next(line for line in self.lines if line.startswith("| **all** |"))
        cells = [c.strip().strip("*") for c in total.strip("|").split("|")[1:]]
        self.assertEqual((cells[3], cells[7]), ("0", "0"))


if __name__ == "__main__":
    unittest.main()
