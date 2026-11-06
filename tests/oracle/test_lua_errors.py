"""Self-tests of the Lua error guard of the screenshot oracle (tools/oracle/lua_errors.py, check in tools/oracle/screens.py).

Run: python3 -m unittest tests/oracle/test_lua_errors.py
No game is needed. The log samples are built here; the Lua lint reads the sources of our client mods.
"""
import re
import subprocess
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "oracle"))

import lua_errors as L  # noqa: E402

MOD_DIR = REPO / "tools" / "oracle_mod" / "client_mods"
# Calls that do not exist in this build (measured 2026-11-04, client.log of cut-g5a/g5b/tex-g1): each one raised a logged error per call.
KNOWN_BAD_CALLS = {
    r":setLx\(|:setLy\(|:setLz\(": "no setLx/setLy/setLz on the player (the last-position setters are setLastX, setLlx)",
    r":Is\(": "the sprite property container answers has(flag), not Is(flag)",
    r"getTextureId\(\)": "the texture page object is not a Lua-visible class, indexing it raises an error",
}


class CountErrors(unittest.TestCase):
    def test_self_test_of_the_module(self):
        L.self_test()

    def test_a_mod_error_is_counted_once_per_error(self):
        one = L._STACK
        self.assertEqual(L.count_errors(one)["errors"], 1)
        self.assertEqual(L.count_errors(one * 7)["errors"], 7)

    def test_stock_errors_are_not_ours(self):
        self.assertEqual(L.count_errors(L._STOCK)["errors"], 0)

    def test_server_log_counts_too(self):
        per, total = L.count_in_logs({"client": "", "server": L._STACK})
        self.assertEqual((per["client"]["errors"], per["server"]["errors"], total), (0, 1, 1))

    def test_describe_names_the_site(self):
        per, _ = L.count_in_logs({"client": L._STACK})
        self.assertIn("teleport(PzrScreens.lua:249)", L.describe(per))


class ErrorBox(unittest.TestCase):
    def test_box_found_and_clean_corner_not(self):
        self.assertTrue(L.box_in_pixels(L._box_pixels(0.6), L.BOX_WIDTH, L.BOX_HEIGHT))
        self.assertFalse(L.box_in_pixels(L._box_pixels(0.0), L.BOX_WIDTH, L.BOX_HEIGHT))

    def test_a_red_object_without_the_edge_is_not_the_box(self):
        self.assertFalse(L.box_in_pixels(L._box_pixels(0.6, left_edge=False), L.BOX_WIDTH, L.BOX_HEIGHT))

    def test_png_route_through_imagemagick(self):
        import shutil
        import tempfile
        if not (shutil.which("convert") and shutil.which("identify")):
            self.skipTest("ImageMagick not installed")
        with tempfile.TemporaryDirectory() as tmp:
            red, clean = Path(tmp) / "red.png", Path(tmp) / "clean.png"
            subprocess.run(["convert", "-size", "320x200", "xc:rgb(60,80,20)", "-fill", "rgb(204,0,0)", "-draw",
                            "rectangle 220,164 319,199", str(red)], check=True)
            subprocess.run(["convert", "-size", "320x200", "xc:rgb(60,80,20)", str(clean)], check=True)
            self.assertTrue(L.error_box_in_png(red))
            self.assertFalse(L.error_box_in_png(clean))


class ModSources(unittest.TestCase):
    def test_no_known_bad_call_in_our_client_mods(self):
        for path in sorted(MOD_DIR.glob("pzr_screens/**/*.lua")):
            code = "\n".join(line.split("--", 1)[0] for line in path.read_text().splitlines())
            for pattern, why in KNOWN_BAD_CALLS.items():
                self.assertIsNone(re.search(pattern, code), f"{path.name}: {why}")


if __name__ == "__main__":
    unittest.main()
