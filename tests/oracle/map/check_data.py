#!/usr/bin/env python3
"""Checks spec/ui/map-data.md (D1 to D8) and spec/ui/map-api.md (API3) against the `inventory` rows of a map oracle run and the install's files.

  python3 tests/oracle/map/check_data.py .local/golden/maps/<run-id>/mod_output.jsonl
"""
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import mapdata as md  # noqa: E402

FOLDER = md.MAP_FOLDER
OPTIONS_ON = {"BlurUnvisited", "ClampBaseZoomToPoint5", "PlaceNames", "UnvisitedGrid", "Features", "HighlightStreet", "LargeStreetLabel", "ShowStreetNames", "ImagePyramid",
              "Isometric", "LineString", "Symbols", "RemoteSymbols", "WorldBounds"}
EXPECTED_OPTION_COUNT = 49


def rows_of(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def main(argv):
    rows = rows_of(argv[1])
    inv = {r["what"]: r for r in rows if r.get("kind") == "inventory"}
    failed = 0

    def report(name, ok, detail):
        nonlocal failed
        failed += 0 if ok else 1
        print(f"{'ok  ' if ok else 'FAIL'} {name}: {detail}")

    m = inv["map"]
    report("D1 data files", m["data"] == ["media/maps/Muldraugh, KY/worldmap-forest.xml", "media/maps/Muldraugh, KY/worldmap.xml"], str(m["data"]))
    report("D1 image pyramids", m["images"] == 2, f"{m['images']}")
    report("D4 bounds in cells (the world's meta grid of this build)", m["cells"] == [-250, -250, 250, 250], str(m["cells"]))
    report("D4 bounds in squares", m["squares"] == [-64000, -64000, 64255, 64255], str(m["squares"]))
    report("D5 street data", m["streetData"] == 1, f"{m['streetData']}")
    report("Z2/Z3 base and max zoom of the stock pane", abs(m["baseZoom"] - 12.0) < 1e-6, f"base {m['baseZoom']} max {m['maxZoom']}")
    opts = inv["options"]["rows"]
    names = [o["name"] for o in opts]
    report("API3 option count", len(opts) == EXPECTED_OPTION_COUNT, f"{len(opts)}")
    wrong = [o["name"] for o in opts if o["type"] == "boolean" and (o["default"] == "true") != (o["name"] in OPTIONS_ON)]
    report("API3 defaults", not wrong, f"{len(wrong)} differ {wrong[:5]}")
    layers = inv["layers"]["rows"]
    ids = [L["id"] for L in layers]
    report("D8 layer order (polygon and pyramid layers)", ids.index("forest") + 1 == ids.index("pyramid-forest") and ids.index("water") == ids.index("pyramid-forest") + 1, str(ids))
    report("D8 layer count", len(layers) > 0, f"{len(layers)} layers: " + ", ".join(f"{L['id']}({L['type'][0]}{L['minZoom']})" for L in layers))
    syms = inv["symbols"]["rows"]
    lua = (FOLDER / "worldmap-annotations.lua").read_text()
    calls = len(re.findall(r"^\s*[^-\s][^\n]*add(?:Untranslated|Translated)Text\(|^\s*local symbol = .*add(?:Untranslated|Translated)Text\(|^\s*symbol = [^\n]*add(?:Untranslated|Translated)Text\(", lua, re.M))
    report("D6 default annotations", len(syms) == calls and all(not s["user"] for s in syms), f"{len(syms)} read back, {calls} calls in the file; layers {dict(collections.Counter(s.get('layer') for s in syms))}")
    streets = len(re.findall(r"<street ", (FOLDER / "streets.xml").read_text()))
    report("D5 street count", streets == 1098, f"{streets} in the file")
    header, feats = md.load("worldmap")
    report("D2 feature count", header["slots"] == 4914 and len(feats) == 18189, f"{len(feats)} features")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
