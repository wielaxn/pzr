#!/usr/bin/env python3
"""Check experiment E21 (two map folders, spec/data/map-files.md D1, R1, R4, R7, W1 to W5, Z2, P6) against the
rules: the reference reader (tools/oracle/pzmap.py, pzmap_dump.py) predicts every line the probe
tests/oracle/maps/e21_probe.lua wrote, from the test map (make_map_mod.py) and the stock map.

    python3 tests/oracle/maps/check_e21.py [RUN_DIR]       (default: newest explore run with e21 lines)

Exit status 0 when every predicted line equals the oracle's.
"""
import collections
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap  # noqa: E402
import pzmap_dump  # noqa: E402

TEST_MAP = ROOT / ".local" / "scratch" / "map_mods" / "zzpzrmap" / "42" / "media" / "maps" / "PzrTestMap"
CELLS = [(4, 28), (5, 28), (4, 29), (5, 29), (3, 28), (80, 10)]
CHUNKS = [(4 * 32 + 25, 28 * 32 + 12), (4 * 32 + 1, 28 * 32 + 1), (4 * 32 + 26, 28 * 32 + 12), (80 * 32, 10 * 32)]
ROOM_AT = [(1224, 7268, 0), (1224, 7268, 1), (1228, 7268, 0), (1034, 7178, 0), (20482, 2562, 0)]


def oracle_lines(run):
    out = []
    for raw in open(Path(run) / "snapshots.jsonl"):
        x = json.loads(raw)
        if x.get("kind") == "out" and x["text"].startswith("{"):
            line = json.loads(x["text"])
            line.pop("scenario", None)
            line.pop("sample", None)
            out.append(line)
    return out


def newest_run():
    base = ROOT / ".local" / "golden" / "explore"
    for d in sorted([p for p in base.glob("2*")] + [p for p in (base / "discarded").glob("2*")], reverse=True,
                    key=lambda p: p.name):
        if 'e21' in (d / "snapshots.jsonl").read_text():
            return d
    raise SystemExit("no explore run with E21 lines")


def touches(b):
    cx, cy = b["x"] // 256, b["y"] // 256
    return (3 <= cx <= 5 and 28 <= cy <= 29) or (cx, cy) == (80, 10)


def predicted():
    media = pzmap.install_media()
    folders = [pzmap.MapFolder(TEST_MAP), pzmap.MapFolder(media / "maps" / "Muldraugh, KY")]
    world = pzmap.World(folders)
    sprites = pzmap_dump.Sprites(pzmap_dump.latest_golden("tiles_dump"))
    lines = [{"kind": "meta", "lot_directories": [f.name for f in folders], "buildings": len(world.buildings)}]
    for c in CELLS:
        if any(c in f.cell_set for f in folders):
            lines.append(pzmap_dump.cell_line(world, *c))
        else:
            lines.append({"kind": "nocell", "x": c[0], "y": c[1]})
    for b in world.buildings:
        if touches(b):
            lines += pzmap_dump.building_lines(world, b)
    for wx, wy in CHUNKS:
        lines += pzmap_dump.chunk_lines(world, sprites, wx, wy, "E21")
    for x, y, z in ROOM_AT:
        r = world.room_at(x, y, z)
        lines.append({"kind": "roomat", "x": x, "y": y, "z": z, "room": str(r["id"]) if r else "-1"})
    return lines


def canon(lines):
    """Lines without the list position of buildings, as a multiset (the building list order is not specified)."""
    return collections.Counter(json.dumps({k: v for k, v in x.items() if k != "order"}, sort_keys=True)
                               for x in lines)


def main():
    run = Path(sys.argv[1]) if len(sys.argv) > 1 else newest_run()
    got, want = canon(oracle_lines(run)), canon(predicted())
    missing, extra = want - got, got - want
    print(f"E21 run {run.name}: oracle lines {sum(got.values())}, predicted {sum(want.values())}")
    for name, diff in (("predicted but not in the oracle", missing), ("in the oracle but not predicted", extra)):
        for text, n in list(diff.items())[:8]:
            print(f"  {name} (x{n}): {text[:600]}")
    kinds = collections.Counter(json.loads(t)["kind"] for t in got.elements())
    print("  kinds:", dict(kinds))
    ok = not missing and not extra
    print("PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
