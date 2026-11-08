"""Tests for tools/check_tags.py (the `pzr:` tags and the registries behind them).

Run: python3 -m unittest tests/test_check_tags.py
A small repository is built in a temporary folder; the real registries and sources are not read.
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

import check_tags  # noqa: E402

FIXES = """# Fixes

| Id | Area | What the original does | Status | Switch | Spec rule | Test |
|---|---|---|---|---|---|---|
| Q001 | appearance | A thing | kept |  | x | y |
| Q002 | render | A look defect | implemented as a run-time switch | `fix-look` | x | y |
| Q003 | spawn | A draw quirk | introduced | `quirk-draw` | x | y |
| Q004 | mods | Gone | dropped |  | x | y |
"""

DEVIATIONS_HEADER = """# Deviations

| Id | Kind | Area | What differs | Why | Proof | Switch | Status | Code tag | Where |
|---|---|---|---|---|---|---|---|---|---|
"""

ROW_OPT = "| D001 | opt | nav | Cheap hash | speed | nav_paths | none | active | {tag} | `crates/nav/src/lib.rs` |\n"
ROW_DEV = "| D002 | dev | client | One press per frame | simple | tests | none | active | {tag} | `crates/client` |\n"
ROW_PLANNED = "| D003 | ext | engine | Rust mods | idea | none | none | planned | none | `docs/x.md` |\n"

SOURCE_OK = """fn cache() {
    // pzr:opt D001 chunk cache uses a cheap integer hash; answers unchanged (nav_paths)
    // pzr:fix Q002 final pass no longer blurs by a sixth of a pixel
    // pzr:quirk Q003 faithful.sim.spawn the last point of a list is never drawn
    /* pzr:dev D002 two zoom presses in one frame count as one */
    let text = "pzr: loading the world";
}
"""


class Repo:
    def __init__(self, deviations_rows=ROW_OPT.format(tag="tagged") + ROW_DEV.format(tag="tagged") + ROW_PLANNED,
                 source=SOURCE_OK, fixes=FIXES):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        self.write("docs/parity/fixes.md", fixes)
        self.write("docs/parity/deviations.md", DEVIATIONS_HEADER + deviations_rows)
        self.write("crates/nav/src/lib.rs", source)
        self.write("crates/client/src/lib.rs", "// nothing here\n")

    def write(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def run(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = check_tags.main(list(args), root=self.root)
        return code, out.getvalue()


class CheckTagsTest(unittest.TestCase):
    def check(self, **kwargs):
        repo = Repo(**kwargs)
        self.addCleanup(repo.dir.cleanup)
        return repo.run()

    def test_a_clean_repository_passes_and_is_summarised(self):
        code, out = self.check()
        self.assertEqual(code, 0, out)
        self.assertIn("fix 1  quirk 1  opt 1  dev 1  ext 0", out)
        self.assertIn("0 problem(s)", out)

    def test_a_string_with_pzr_is_not_a_tag(self):
        repo = Repo(source='const T: &str = "pzr:opt D001 inside a string, not a comment";\n',
                    deviations_rows=ROW_OPT.format(tag="untagged") + ROW_DEV.format(tag="untagged"))
        self.addCleanup(repo.dir.cleanup)
        code, out = repo.run()
        self.assertEqual(code, 0, out)
        self.assertIn("opt 0", out)

    def test_unknown_kind_and_wrong_id_prefix(self):
        source = "// pzr:speed D001 something faster than before\n// pzr:opt Q002 cache uses a cheap hash (nav_paths)\n"
        code, out = self.check(source=source, deviations_rows=ROW_OPT.format(tag="untagged"))
        self.assertEqual(code, 1)
        self.assertIn("not a known tag kind", out)
        self.assertIn("pzr:opt needs an id starting with D###", out)

    def test_a_tag_needs_a_registry_row(self):
        code, out = self.check(source="// pzr:dev D099 an unregistered difference in plain words\n")
        self.assertEqual(code, 1)
        self.assertIn("D099 is in no registry", out)

    def test_an_opt_tag_ends_with_its_proof(self):
        code, out = self.check(source="// pzr:opt D001 chunk cache uses a cheap integer hash\n",
                               deviations_rows=ROW_OPT.format(tag="tagged"))
        self.assertEqual(code, 1)
        self.assertIn("ends with its proof in brackets", out)

    def test_a_quirk_names_its_namespace(self):
        code, out = self.check(source="// pzr:quirk Q003 the last point of a list is never drawn\n",
                               deviations_rows="")
        self.assertEqual(code, 1)
        self.assertIn("names its switch namespace", out)

    def test_a_tag_that_says_too_little(self):
        code, out = self.check(source="// pzr:fix Q002 fixed\n", deviations_rows="")
        self.assertEqual(code, 1)
        self.assertIn("at least 4 words", out)

    def test_kind_must_match_the_row(self):
        code, out = self.check(source="// pzr:dev D001 chunk cache uses a cheap integer hash now\n",
                               deviations_rows=ROW_OPT.format(tag="tagged"))
        self.assertEqual(code, 1)
        self.assertIn("the row's kind is `opt`", out)

    def test_fix_and_quirk_must_match_the_status_in_fixes(self):
        source = ("// pzr:quirk Q002 faithful.render the look defect is copied on purpose\n"
                  "// pzr:fix Q003 the drawn last point is fixed in the core\n"
                  "// pzr:fix Q001 a kept quirk needs no tag at all here\n"
                  "// pzr:fix Q004 a dropped row cannot be tagged any more\n")
        code, out = self.check(source=source, deviations_rows="")
        self.assertEqual(code, 1)
        self.assertIn("Q002, but its status `implemented` is not an introduced quirk", out)
        self.assertIn("Q003, but the row is an introduced quirk", out)
        self.assertIn("Q001 is `kept` in fixes.md", out)
        self.assertIn("Q004 is `dropped` in fixes.md", out)

    def test_tagged_row_without_tag_and_untagged_row_with_tag(self):
        code, out = self.check(source="// nothing tagged here\n",
                               deviations_rows=ROW_OPT.format(tag="tagged"))
        self.assertEqual(code, 1)
        self.assertIn("D001 is marked tagged but no pzr: tag names it", out)
        code, out = self.check(source="// pzr:opt D001 chunk cache uses a cheap integer hash (nav_paths)\n",
                               deviations_rows=ROW_OPT.format(tag="untagged"))
        self.assertEqual(code, 1)
        self.assertIn("set its code tag to partial or tagged", out)

    def test_closed_row_with_a_tag(self):
        row = ROW_OPT.format(tag="tagged").replace("active", "closed").replace("tagged", "none")
        code, out = self.check(source="// pzr:opt D001 chunk cache uses a cheap integer hash (nav_paths)\n",
                               deviations_rows=row)
        self.assertEqual(code, 1)
        self.assertIn("D001 is closed; take the tag out", out)

    def test_row_values_and_paths(self):
        bad = ("| D001 | speedup | nav | x | y | z | none | active | tagged | `crates/missing/file.rs` |\n"
               "| D002 | dev | nav | x | y | z | none | planned | untagged | `-` |\n")
        code, out = self.check(source="// nothing here\n", deviations_rows=bad)
        self.assertEqual(code, 1)
        self.assertIn("kind is one of opt, dev, ext, not `speedup`", out)
        self.assertIn("the path crates/missing/file.rs does not exist", out)
        self.assertIn("a planned row has code tag `none`", out)

    def test_duplicate_row_ids(self):
        code, out = self.check(source="// nothing\n",
                               deviations_rows=ROW_OPT.format(tag="untagged") * 2)
        self.assertEqual(code, 1)
        self.assertIn("D001 appears twice", out)

    def test_a_class_b_name_in_a_tag_fails(self):
        source = "// pzr:dev D002 the press is read through getFooBar() once per frame\n"
        code, out = self.check(source=source, deviations_rows=ROW_DEV.format(tag="tagged"))
        self.assertEqual(code, 1)
        self.assertIn("class B name `getFooBar`", out)

    def test_other_comment_styles(self):
        repo = Repo(source="x", deviations_rows=ROW_OPT.format(tag="tagged") + ROW_DEV.format(tag="tagged"))
        self.addCleanup(repo.dir.cleanup)
        repo.write("crates/nav/src/final.wgsl", "// pzr:opt D001 the sample is read once per pixel (render_scene)\n")
        repo.write("crates/client/src/glue.lua", "-- pzr:dev D002 one press per frame counts once\n")
        repo.write("tools/helper.py", "# pzr:ext D003 a tool option that the original lacks\n")
        code, out = repo.run("--list")
        self.assertIn("crates/nav/src/final.wgsl:1: opt D001", out)
        self.assertIn("crates/client/src/glue.lua:1: dev D002", out)
        self.assertIn("tools/helper.py:1: ext D003", out)

    def test_luajit_patch_marks_are_counted_not_checked(self):
        repo = Repo()
        self.addCleanup(repo.dir.cleanup)
        repo.write("crates/libs/lua/luajit-patches/0001-x.patch", "+/* pzr: ordered tables; patch 0001 */\n+/* pzr: second; patch 0001 */\n")
        code, out = repo.run()
        self.assertEqual(code, 0, out)
        self.assertIn("LuaJIT patch family: 2", out)

    def test_todo_lists_untagged_rows_and_fix_rows(self):
        repo = Repo(source="x", deviations_rows=ROW_OPT.format(tag="untagged"))
        self.addCleanup(repo.dir.cleanup)
        code, out = repo.run("--todo")
        self.assertEqual(code, 0)
        self.assertIn("D001 pzr:opt", out)
        self.assertIn("Q002 (render)", out)
        self.assertIn("Q003 (spawn)", out)
        self.assertNotIn("Q001", out)


if __name__ == "__main__":
    unittest.main()
