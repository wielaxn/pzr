#!/usr/bin/env python3
"""Check experiment E55: the Nav zones the stock server holds for the streets of tests/oracle/maps/make_xml_inherit_mod.py
equal the streets that tools/oracle/pzxml_inherit.py (the spec's X1 to X6) resolves. Usage: check_xml_inherit.py RUN_DIR."""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzxml_inherit as xi

MOD = ROOT / ".local" / "scratch" / "map_mods" / "zzpzrxml" / "42" / "media" / "maps" / "PzrTestMap"


def main():
    resolved = xi.parse(MOD / "streets.xml")
    want = []
    for street in resolved.findall("street"):
        pts = [(float(p.get("x")), float(p.get("y"))) for p in street.findall("points/point")]
        want.append((street.get("name"), int(street.get("width", "5")), pts))
    got = []
    for raw in open(Path(sys.argv[1]) / "snapshots.jsonl"):
        d = json.loads(raw)
        if d.get("kind") == "out":
            name, x, y, w, h = d["text"].split("|")
            got.append((name, int(x), int(y), int(w), int(h)))
    print("resolved streets:")
    for w in want:
        print("  ", w)
    print("Nav zones:")
    for g in got:
        print("  ", g)
    # Nav zones have no name; the near edge of an east-west street is its line minus half its width (map-extras N2).
    # Zones of other folders that lie in the box come after ours and are left out.
    ok = len(got) >= len(want)
    for (name, width, pts), (gname, gx, gy, gw, gh) in zip(want, got):
        x1, y1 = pts[0]
        x2, y2 = pts[-1]
        ok = ok and gh == width and gx == int(x1) and gw == int(x2 - x1) and gy == int(y1) - width // 2
    print("zones equal the resolved streets:", ok)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
