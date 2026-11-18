"""Tests for the headline score of tools/ledger_counts.py.

Run: python3 -m unittest tests/test_ledger_score.py
Groups are built by hand from row counts; the real ledger is not read.
"""
import sys
import unittest
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

import ledger_counts  # noqa: E402

WEIGHTS = {"alpha": 30, "beta": 10, "silent": 0}
ROWS = 100


def group(built, spec_verified=0):
    """A group of ROWS rows: `built` of them verified, the rest unspecified."""
    return Counter({"verified": built, "spec-verified": spec_verified, "specified": ROWS - built - spec_verified})


def all_groups(built):
    return {name: group(built) for name in WEIGHTS}


def score(grouped):
    return ledger_counts.score(grouped, WEIGHTS)


class ScoreFormula(unittest.TestCase):
    def test_all_built_gives_100(self):
        self.assertAlmostEqual(score(all_groups(ROWS)), 100.0)

    def test_none_built_gives_0(self):
        self.assertAlmostEqual(score(all_groups(0)), 0.0)

    def test_group_at_saturation_gives_its_full_weight(self):
        built = round(ROWS * ledger_counts.SATURATION)
        grouped = {"alpha": group(built), "beta": group(0), "silent": group(0)}
        self.assertAlmostEqual(score(grouped), 100 * 30 / 40)

    def test_group_below_saturation_counts_in_proportion(self):
        built = round(ROWS * ledger_counts.SATURATION / 2)
        grouped = {"alpha": group(built), "beta": group(0), "silent": group(0)}
        self.assertAlmostEqual(score(grouped), 100 * 30 * 0.5 / 40)

    def test_zero_weight_group_changes_nothing(self):
        base = {"alpha": group(40), "beta": group(10), "silent": group(0)}
        changed = dict(base, silent=group(ROWS))
        self.assertAlmostEqual(score(base), score(changed))

    def test_spec_verified_rows_are_not_built(self):
        grouped = {"alpha": group(0, spec_verified=ROWS), "beta": group(0), "silent": group(0)}
        self.assertAlmostEqual(score(grouped), 0.0)

    def test_partial_and_implemented_rows_are_built(self):
        found = Counter({"implemented": 40, "partial": 40, "specified": 20})
        self.assertAlmostEqual(ledger_counts.group_fill(found), 1.0)

    def test_empty_group_counts_nothing(self):
        self.assertEqual(ledger_counts.group_fill(Counter()), 0.0)

    def test_all_zero_weights_give_0(self):
        self.assertEqual(ledger_counts.score(all_groups(ROWS), {"alpha": 0}), 0.0)


class OwnerWeights(unittest.TestCase):
    def test_weights_cover_exactly_the_readme_groups(self):
        self.assertEqual(set(ledger_counts.GROUP_WEIGHTS), {name for name, _ in ledger_counts.GROUPS})

    def test_owner_weights(self):
        self.assertEqual(sum(ledger_counts.GROUP_WEIGHTS.values()), 100)
        self.assertEqual(ledger_counts.GROUP_WEIGHTS["Audio"], 0)

    def test_saturation_is_80_per_cent(self):
        self.assertEqual(ledger_counts.SATURATION, 0.8)


if __name__ == "__main__":
    unittest.main()
