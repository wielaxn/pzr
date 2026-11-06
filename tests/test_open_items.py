"""Tests for tools/open_items.py (the index of open questions and backlog rows).

Run: python3 -m unittest tests/test_open_items.py
Fixture files are built in a temporary folder; the real QUESTIONS.md is not read.
"""
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

import open_items  # noqa: E402

QUESTIONS_TEXT = """# Questions

Format:

```
- [<ledger id or area>] <question>   (asked by: implementer session date)
```

## Open

- ANSWERED BY SOURCE ONLY 2026-11-05 in spec/render/objects.md T2a (chunk order); needs the oracle scene named below.
- [render.objects.door.001 / R-doormodel] Why are west doors brighter? Needs the model path of the door.
  Needs a scene with the lighting off.   (noted by: interior spec writer 2026-11-04)
- [sim.vehicles.fuel.001] (spec writer, 2026-11-05; needs the stock server) How fast does a car use fuel? Measured on a probe.
- [sim.combat.melee.001] (implementer, 2026-11-05) Which hits count? A second client must watch the swing.
- [lua.api.listfile.001] (spec writer, 2026-11-05) Needs the owner's decision on where the list lives. Other words follow.
- [sim.clock.nights.001] ANSWERED 2026-11-05 by spec/sim/calendar-climate.md K4.
- [save.mapfiles.001] (spec writer, 2026-11-05) PARTLY ANSWERED by the save spec. The rest is not measured.
- [data.misc.formats.001] A long text that goes on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on and on. Second sentence.
- not an entry id at all but an entry

## Answered (2026-11-03, spec writer; pointers only)

- Q-display: item-derived-properties N1.
- [data.items.recipelists.001] Pointer text only.

## Owner decisions (2026-11-04)

- Boot shim decided: embedded as Rust text.
"""

BACKLOG_TEXT = (
    "id\tarea\tbehaviour\ttier\tstatus\tspec\tharness\torigin\tnotes\n"
    "sim.items.eat.001\titems\tEating changes hunger.\texact\tunspecified\t\tfood_eat\tclean\tbacklog HB-07\n"
    "sim.zombies.speed.001\tzombies\tSpeed per option.\texact\tspecified\tspec/x.md\tz\tclean\tmeasured\n"
    "sim.done.001\tdone\tAll done.\texact\tverified\tspec/x.md\tz\tclean\t\n"
)


def build(tmp):
    backlog = Path(tmp) / "backlog.tsv"
    backlog.write_text(BACKLOG_TEXT)
    return open_items.build_index(QUESTIONS_TEXT, backlog)


class ParseTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.index = build(tmp.name)
        self.items = {i["id"]: i for i in self.index["items"]}

    def test_answered_entries_are_counted_and_not_listed(self):
        self.assertNotIn("sim.clock.nights.001", self.items)
        self.assertIn("sim.clock.nights.001", self.index["answered"])
        self.assertIn("data.items.recipelists.001", self.index["answered"])
        self.assertEqual(self.index["unlabelled_answered"], 1)
        self.assertEqual(self.index["decision_records"], 1)

    def test_partly_and_source_only_answers_stay_open(self):
        self.assertIn("save.mapfiles.001", self.items)
        self.assertIn("unlabelled.1", self.items)
        self.assertTrue(any("no [id]" in u["why"] for u in self.index["unreadable"]))

    def test_code_fence_example_is_not_an_entry(self):
        self.assertFalse(any("ledger id" in u["line"] for u in self.index["unreadable"]))

    def test_unreadable_entry_without_an_id_is_reported(self):
        self.assertTrue(any("not an entry id" in u["line"] for u in self.index["unreadable"]))

    def test_fields_and_continuation_lines(self):
        door = self.items["render.objects.door.001"]
        self.assertEqual(door["area"], "render.objects")
        self.assertEqual(door["date"], "2026-11-04")
        self.assertEqual(door["who"], "interior spec writer")
        self.assertIn("lighting off", door["text"])
        fuel = self.items["sim.vehicles.fuel.001"]
        self.assertEqual((fuel["who"], fuel["date"], fuel["needs_clause"]), ("spec writer", "2026-11-05", "the stock server"))

    def test_needs_and_class(self):
        self.assertEqual(self.items["render.objects.door.001"]["need"], "client")
        self.assertEqual(self.items["sim.vehicles.fuel.001"]["need"], "server")
        self.assertEqual(self.items["sim.combat.melee.001"]["need"], "multiplayer")
        self.assertEqual(self.items["lua.api.listfile.001"]["need"], "owner")
        self.assertEqual(self.items["sim.vehicles.fuel.001"]["class"], "gameplay")
        self.assertEqual(self.items["lua.api.listfile.001"]["class"], "other")

    def test_summary_is_first_sentence_cut_to_limit(self):
        self.assertEqual(self.items["sim.vehicles.fuel.001"]["summary"], "How fast does a car use fuel?")
        long_one = self.items["data.misc.formats.001"]["summary"]
        self.assertEqual(len(long_one), open_items.SUMMARY_LIMIT)
        self.assertTrue(long_one.endswith("..."))

    def test_backlog_rows_not_verified_become_items(self):
        self.assertEqual(self.items["sim.items.eat.001"]["source"], "backlog")
        self.assertEqual(self.items["sim.items.eat.001"]["need"], "server")
        self.assertIn("sim.zombies.speed.001", self.items)
        self.assertNotIn("sim.done.001", self.items)


class ReportTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        (self.tmp / "q.md").write_text(QUESTIONS_TEXT)
        (self.tmp / "backlog.tsv").write_text(BACKLOG_TEXT)
        self.args = ["--questions", str(self.tmp / "q.md"), "--backlog", str(self.tmp / "backlog.tsv")]

    def run_main(self, *extra):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(open_items.main(self.args + list(extra)), 0)
        return out.getvalue()

    def test_markdown_sections(self):
        text = self.run_main()
        for heading in ("## Totals", "## Area by need", "## sim.vehicles (", "## Owner decisions", "## Parser notes"):
            self.assertIn(heading, text)
        owner_part = text.split("## Owner decisions")[1].split("## Parser notes")[0]
        self.assertIn("lua.api.listfile.001", owner_part)
        self.assertNotIn("sim.vehicles.fuel.001", owner_part)

    def test_filters_and_json(self):
        data = json.loads(self.run_main("--json", "--area", "sim.vehicles"))
        self.assertEqual([i["id"] for i in data["items"]], ["sim.vehicles.fuel.001"])
        data = json.loads(self.run_main("--json", "--need", "multiplayer"))
        self.assertEqual([i["id"] for i in data["items"]], ["sim.combat.melee.001"])

    def test_filtered_run_does_not_write_the_report_file(self):
        before = open_items.REPORT.exists()
        self.run_main("--area", "sim")
        self.assertEqual(open_items.REPORT.exists(), before)


if __name__ == "__main__":
    unittest.main()
