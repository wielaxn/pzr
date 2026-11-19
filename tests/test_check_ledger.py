"""Tests for tools/check_ledger.py (the `ledger:` tags in the code against spec/ledger/*.tsv).

Run: python3 -m unittest tests/test_check_ledger.py
A small repository is built in a temporary folder; the real ledger and sources are not read.
"""
import argparse
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

import check_ledger  # noqa: E402

HEADER = "id\tarea\tbehaviour\ttier\tstatus\tspec\tharness\torigin\tnotes\n"
ROWS = [
    ("sim.a.one.001", "alpha", "verified", "", ""),
    ("sim.a.two.001", "alpha", "implemented", "tool_run (check.py)", ""),
    ("sim.a.three.001", "alpha", "specified", "", ""),
    ("sim.a.four.001", "alpha", "spec-verified", "", ""),
    ("sim.b.one.001", "beta", "verified", "", "run with python3 tools/parity.py run other_run --fresh"),
    ("sim.b.two.001", "beta", "implemented", "prefix_name", ""),
    ("sim.b.three.001", "beta", "partial", "", ""),
    ("sim.b.four.001", "beta", "open", "", ""),
]
SOURCE = """// ledger: sim.a.one.001
fn first() {}

/// ledger: sim.a.two.001, sim.b.three.001 the second rule
fn second() {}

    // ledger: sim.a.three.001 sim.a.four.001
fn third() {}

// ledger: sim.b.four.001; sim.nothing.here.001
fn fourth() {}
"""


def make_repo(root, source=SOURCE):
    (root / "spec" / "ledger").mkdir(parents=True)
    lines = [HEADER] + ["\t".join([row_id, area, "text", "exact", status, "x.md", harness, "clean", notes]) + "\n"
                        for row_id, area, status, harness, notes in ROWS]
    (root / "spec" / "ledger" / "alpha.tsv").write_text("".join(lines))
    for folder in ("tool_run", "prefix_name_lua", "other_run"):
        (root / "tools" / "parity" / folder).mkdir(parents=True)
    (root / "crates" / "demo" / "src").mkdir(parents=True)
    (root / "crates" / "demo" / "src" / "lib.rs").write_text(source)
    return root


def args(**kwargs):
    base = dict(list=None, changed=False, tags=False)
    base.update(kwargs)
    return argparse.Namespace(**base)


def run_tool(root, **kwargs):
    lines = []
    code = check_ledger.run(root, args(**kwargs), out=lines.append)
    return code, "\n".join(lines)


class TagReading(unittest.TestCase):
    def ids(self, text):
        return [tag.id for tag in check_ledger.tags_in_text("x.rs", text)]

    def test_one_id_after_a_comment_marker(self):
        self.assertEqual(self.ids("// ledger: a.b.c\n"), ["a.b.c"])

    def test_several_ids_by_comma_or_space(self):
        self.assertEqual(self.ids("/// ledger: a.b.c, d.e.f g.h.i\n"), ["a.b.c", "d.e.f", "g.h.i"])

    def test_prose_after_the_ids_ends_the_list(self):
        self.assertEqual(self.ids("// ledger: a.b.c the rule of d.e.f\n"), ["a.b.c"])

    def test_a_semicolon_ends_an_id(self):
        self.assertEqual(self.ids("// ledger: a.b.c; d.e.f\n"), ["a.b.c", "d.e.f"])

    def test_a_python_and_a_block_comment_count(self):
        self.assertEqual(self.ids("# ledger: a.b.c\n/* ledger: d.e.f */\n"), ["a.b.c", "d.e.f"])

    def test_prose_that_says_ledger_is_no_tag(self):
        self.assertEqual(self.ids("// the ledger: the rows\nlet ledger: Ledger = x.y;\n"), [])

    def test_a_string_without_a_comment_marker_is_no_tag(self):
        self.assertEqual(self.ids('let text = "ledger: a.b.c";\n'), [])

    def test_the_line_number_is_kept(self):
        tags = list(check_ledger.tags_in_text("x.rs", "fn a() {}\n// ledger: a.b.c\n"))
        self.assertEqual((tags[0].path, tags[0].line), ("x.rs", 2))


class Checks(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = make_repo(Path(self.dir.name))

    def tearDown(self):
        self.dir.cleanup()

    def test_an_unknown_id_fails_with_its_place(self):
        code, text = run_tool(self.root)
        self.assertEqual(code, 1)
        self.assertIn("crates/demo/src/lib.rs:10: the tag names `sim.nothing.here.001`", text)

    def test_no_unknown_id_passes(self):
        (self.root / "crates" / "demo" / "src" / "lib.rs").write_text("// ledger: sim.a.one.001\n")
        code, text = run_tool(self.root)
        self.assertEqual(code, 0)
        self.assertIn("0 problems", text)

    def test_rows_below_implemented_warn_and_spec_verified_says_why(self):
        _, text = run_tool(self.root)
        self.assertIn("`sim.a.three.001` is `specified`", text)
        self.assertIn("`sim.b.four.001` is `open`", text)
        self.assertIn("`sim.a.four.001` is `spec-verified` (spec-verified has no engine code by definition)", text)

    def test_implemented_verified_and_partial_rows_do_not_warn(self):
        _, text = run_tool(self.root)
        for row_id in ("sim.a.one.001", "sim.a.two.001", "sim.b.three.001"):
            self.assertNotIn(f"`{row_id}` is", text)

    def test_warnings_do_not_fail_a_clean_tree(self):
        (self.root / "crates" / "demo" / "src" / "lib.rs").write_text("// ledger: sim.a.three.001\n")
        code, text = run_tool(self.root)
        self.assertEqual(code, 0)
        self.assertIn("WARN", text)

    def test_unbacked_rows_have_no_tag_and_no_parity_folder(self):
        rows = check_ledger.read_ledger(self.root)
        tags = check_ledger.read_tags(self.root)
        unbacked = {row.id for row in check_ledger.unbacked_rows(tags, rows, check_ledger.parity_folders(self.root))}
        self.assertEqual(unbacked, set())

    def test_a_harness_cell_or_a_notes_command_backs_a_row(self):
        (self.root / "crates" / "demo" / "src" / "lib.rs").write_text("fn nothing() {}\n")
        rows = check_ledger.read_ledger(self.root)
        folders = check_ledger.parity_folders(self.root)
        unbacked = {row.id for row in check_ledger.unbacked_rows([], rows, folders)}
        self.assertEqual(unbacked, {"sim.a.one.001"})

    def test_the_area_table_counts_by_area_and_list_shows_the_rows(self):
        (self.root / "crates" / "demo" / "src" / "lib.rs").write_text("fn nothing() {}\n")
        _, text = run_tool(self.root)
        self.assertIn("alpha", text)
        _, listing = run_tool(self.root, list="alpha")
        self.assertIn("sim.a.one.001", listing)
        self.assertIn("1 rows", listing)
        _, other = run_tool(self.root, list="beta")
        self.assertIn("0 rows", other)

    def test_the_tool_does_not_read_its_own_files(self):
        own = self.root / "tools" / "check_ledger.py"
        own.write_text("# ledger: sim.nothing.here.001\n")
        (self.root / "crates" / "demo" / "src" / "lib.rs").write_text("// ledger: sim.a.one.001\n")
        code, _ = run_tool(self.root)
        self.assertEqual(code, 0)

    def test_tags_lists_every_tag_with_its_status(self):
        _, text = run_tool(self.root, tags=True)
        self.assertIn("crates/demo/src/lib.rs:1 sim.a.one.001 verified", text)
        self.assertIn("sim.nothing.here.001 UNKNOWN ID", text)


class ChangedFiles(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = make_repo(Path(self.dir.name), source="// ledger: sim.a.one.001\nfn first() {}\n")
        self.git("init", "-q")
        self.git("add", "-A")
        self.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "start")

    def tearDown(self):
        self.dir.cleanup()

    def git(self, *command):
        subprocess.run(["git", *command], cwd=self.root, check=True, capture_output=True)

    def test_a_clean_tree_names_no_rows(self):
        code, text = run_tool(self.root, changed=True)
        self.assertEqual(code, 0)
        self.assertIn("rows named by the changed files: 0", text)

    def test_a_changed_file_names_the_rows_of_its_tags_with_their_status(self):
        lib = self.root / "crates" / "demo" / "src" / "lib.rs"
        lib.write_text(lib.read_text() + "// ledger: sim.a.three.001\n")
        code, text = run_tool(self.root, changed=True)
        self.assertEqual(code, 0)
        self.assertIn("sim.a.one.001  [verified]  crates/demo/src/lib.rs", text)
        self.assertIn("sim.a.three.001  [specified]", text)

    def test_a_new_untracked_file_counts(self):
        new = self.root / "crates" / "demo" / "tests"
        new.mkdir()
        (new / "fresh.rs").write_text("// ledger: sim.b.three.001\n")
        _, text = run_tool(self.root, changed=True)
        self.assertIn("sim.b.three.001  [partial]  crates/demo/tests/fresh.rs", text)

    def test_an_unknown_id_in_a_changed_file_fails(self):
        lib = self.root / "crates" / "demo" / "src" / "lib.rs"
        lib.write_text("// ledger: sim.typo.001\n")
        code, text = run_tool(self.root, changed=True)
        self.assertEqual(code, 1)
        self.assertIn("UNKNOWN ID", text)

    def test_a_file_outside_the_scanned_roots_is_ignored(self):
        (self.root / "notes.rs").write_text("// ledger: sim.b.three.001\n")
        _, text = run_tool(self.root, changed=True)
        self.assertIn("rows named by the changed files: 0", text)


if __name__ == "__main__":
    unittest.main()
