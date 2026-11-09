#!/usr/bin/env python3
"""Chooses probe points for the map pixel checks: for each stock style class a point deep inside one polygon of the class.

  python3 tests/oracle/map/probes.py > probes.json        (about 90 s: rasterises the largest polygons of each class)
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mapdata as md  # noqa: E402

if __name__ == "__main__":
    feats = md.load_all()
    index = md.Index(feats)
    out = {}
    for name in md.STYLE_ORDER:
        best = md.best_probe(index, name, tries=25)
        out[name] = {"radius": best[0], "x": best[1], "y": best[2]}
    json.dump(out, sys.stdout, indent=1)
    print()
