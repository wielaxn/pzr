"""Tests for tools/spec_names.py (finds names of the original's code in docs, specs and comments).

Run: python3 -m unittest tests/test_spec_names.py
A small repository is built in a temporary folder; the real docs, specs and Lua surface list are not read.
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

import spec_names  # noqa: E402

SURFACE = "\n".join([
    "pz-lua-api surface v1",
    "class\tzombie.iso.IsoGridSquare\ttable\t__index\tIsoGridSquare\tgetX,getY,getObjects",
    "function\tgetPlayer\tjava",
    "event\tOnTick",
]) + "\n"

ALLOW = "\n".join([
    "# comment",
    "java.lang.* public JDK names seen in error texts",
    "LuaJIT public tool name",
    "Zz* invented fixture names",
]) + "\n"

LUA_API_SPEC = """# Lua API

`IsoGridSquare.getX` and `getPlayer()` are named here.
"""

PLAIN_SPEC = """# A behaviour

## Rules
R1. The square is found by `IsoGridSquare.getX`. Weight is read from `PickUpWeight`.
R2. `IsoGridSquare.render` draws it, `getFooBar()` decides and `IsoCell.java` holds it.
R3. The text `java.lang.RuntimeException` and `ZzFixture` and LuaJIT are allowed.
R4. A bare `SomethingOdd` is unknown.

```rust
let x = ShouldBeSkipped::new();
```

```
IsoHiddenInPlainFence
```

## Lua-visible API
`IsoGridSquare.getObjects` is fine here.
"""

RUST_SOURCE = '''
pub struct WorldView;
/// Doc comment naming `IsoGridSquare.render` and WorldView.
fn f() {
    let s = "IsoInsideString";
    // line comment with getBarBaz()
    /* block /* nested */ IsoBlockComment */
}
'''


def build_repo(root):
    files = {
        ".local/lua-api/surface.txt": SURFACE,
        "tools/spec_names_allow.txt": ALLOW,
        "spec/data/keys.tsv": "PickUpWeight\t1\n",
        "spec/lua-api/surface.md": LUA_API_SPEC,
        "spec/behaviour.md": PLAIN_SPEC,
        "docs/references/other/skip.md": "`IsoSkipped.render` is another project's doc.\n",
        "crates/demo/src/lib.rs": RUST_SOURCE,
    }
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


class RepoCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        build_repo(self.root)
        self.vocab = spec_names.Vocabulary.load(self.root)
        self.findings = spec_names.scan(self.root, self.vocab)

    def tearDown(self):
        self._tmp.cleanup()

    def tokens(self, kind, path=None):
        return {f.token for f in self.findings if f.kind == kind and (path is None or f.path == path)}


class RustLexerTests(unittest.TestCase):
    def test_comments_and_code_identifiers_are_split(self):
        comments, idents = spec_names.rust_comments_and_identifiers(RUST_SOURCE)
        text = " ".join(c for _, c in comments)
        self.assertIn("IsoGridSquare.render", text)
        self.assertIn("getBarBaz()", text)
        self.assertIn("IsoBlockComment", text)
        self.assertIn("WorldView", idents)
        self.assertNotIn("IsoInsideString", idents)
        self.assertNotIn("IsoGridSquare", idents)

    def test_line_numbers_follow_the_source(self):
        comments, _ = spec_names.rust_comments_and_identifiers("fn a() {}\n// first\n\n// second\n")
        self.assertEqual([n for n, _ in comments], [2, 4])


class ClassificationTests(RepoCase):
    def test_lua_visible_names_are_class_a(self):
        self.assertIn("IsoGridSquare.getX", self.tokens("A"))
        self.assertIn("getPlayer", self.tokens("A"))

    def test_internal_members_and_files_are_class_b(self):
        b = self.tokens("B", "spec/behaviour.md")
        self.assertIn("IsoGridSquare.render", b)
        self.assertIn("getFooBar", b)
        self.assertIn("IsoCell.java", b)

    def test_unknown_code_shaped_word_is_class_c(self):
        self.assertIn("SomethingOdd", self.tokens("C", "spec/behaviour.md"))

    def test_data_keys_allow_file_and_own_names_are_not_reported(self):
        seen = self.tokens("A") | self.tokens("B") | self.tokens("C")
        for quiet in ("PickUpWeight", "java.lang.RuntimeException", "ZzFixture", "LuaJIT", "WorldView"):
            self.assertNotIn(quiet, seen)

    def test_rust_and_other_project_docs_are_skipped_but_plain_fences_are_read(self):
        seen = {f.token for f in self.findings}
        self.assertNotIn("ShouldBeSkipped::new", seen)
        self.assertNotIn("ShouldBeSkipped", seen)
        self.assertFalse([f for f in self.findings if f.path.startswith("docs/references/")])
        self.assertIn("IsoHiddenInPlainFence", self.tokens("B"))

    def test_only_comments_of_rust_files_are_scanned(self):
        b = self.tokens("B", "crates/demo/src/lib.rs")
        self.assertIn("IsoGridSquare.render", b)
        self.assertIn("getBarBaz", b)
        self.assertNotIn("IsoInsideString", b)


class OwnFileTests(unittest.TestCase):
    def test_a_path_that_ends_like_one_of_our_files_is_not_a_game_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build_repo(root)
            ours = root / "crates/demo/src/versions/b1/zombie/iso/IsoFoo.rs"
            ours.parent.mkdir(parents=True)
            ours.write_text("pub struct Foo;\n", encoding="utf-8")
            (root / "spec/paths.md").write_text(
                "The file `zombie/iso/IsoFoo.rs` is ours; `zombie/iso/IsoBar.rs` is not.\n", encoding="utf-8")
            vocab = spec_names.Vocabulary.load(root)
            names = {f.token for f in spec_names.scan(root, vocab) if f.path == "spec/paths.md"}
            self.assertNotIn("zombie/iso/IsoFoo.rs", names)
            self.assertIn("zombie/iso/IsoBar.rs", names)


class PlacementTests(RepoCase):
    def outside(self, path):
        return {f.token for f in self.findings if f.kind == "A" and f.path == path and f.outside}

    def test_lua_api_spec_is_an_allowed_place(self):
        self.assertEqual(self.outside("spec/lua-api/surface.md"), set())

    def test_other_specs_are_flagged_unless_under_a_lua_visible_heading(self):
        outside = self.outside("spec/behaviour.md")
        self.assertIn("IsoGridSquare.getX", outside)
        self.assertNotIn("IsoGridSquare.getObjects", outside)


class CheckModeTests(RepoCase):
    def run_main(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = spec_names.main(list(argv), root=self.root)
        return code, out.getvalue()

    def test_check_fails_on_class_b_in_spec(self):
        code, out = self.run_main("--check")
        self.assertEqual(code, 1)
        self.assertIn("spec/behaviour.md", out)

    def test_check_passes_when_every_name_is_allowed(self):
        (self.root / "spec" / "behaviour.md").write_text("# Plain\n\nThe square is dark.\n")
        code, _ = self.run_main("--check")
        self.assertEqual(code, 0)

    def test_check_ignores_class_b_in_crate_comments(self):
        (self.root / "spec" / "behaviour.md").write_text("# Plain\n")
        code, _ = self.run_main("--check")
        self.assertEqual(code, 0)

    def test_report_is_written_with_counts(self):
        code, _ = self.run_main()
        self.assertEqual(code, 0)
        report = (self.root / spec_names.REPORT).read_text()
        self.assertIn("| spec/behaviour.md |", report)


class AllowFileTests(unittest.TestCase):
    def test_globs_and_exact_names(self):
        allow = spec_names.Allow([("java.lang.*", "r"), ("Exact", "r")])
        self.assertTrue(allow.allows("java.lang.Foo"))
        self.assertTrue(allow.allows("Exact"))
        self.assertFalse(allow.allows("Exactly"))

    def test_unused_entries_are_listed(self):
        allow = spec_names.Allow([("Used", "r"), ("Unused", "r"), ("Glob*", "r"), ("Other*", "r")])
        allow.allows("Used")
        allow.allows("GlobThing")
        self.assertEqual(allow.unused(), ["Other*", "Unused"])


class ExtraVocabularyTests(unittest.TestCase):
    def test_the_committed_list_of_extra_names_is_part_of_our_vocabulary(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "tools").mkdir()
            (root / "tools" / "spec_names_extra_vocab.txt").write_text("# a comment\nExtraName\n\n  SecondName  \n")
            self.assertEqual(spec_names.load_extra_vocab(root), {"ExtraName", "SecondName"})
            self.assertTrue({"ExtraName", "SecondName"} <= spec_names.load_own_vocab(root))

    def test_a_missing_list_gives_no_names_and_no_error(self):
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(spec_names.load_extra_vocab(Path(folder)), set())


if __name__ == "__main__":
    unittest.main()
