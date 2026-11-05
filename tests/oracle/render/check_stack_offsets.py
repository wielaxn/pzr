#!/usr/bin/env python3
"""Render height offsets of stacked objects (spec/render/objects.md, rule P2), against the offsets the stock client reports.

    python3 tests/oracle/render/check_stack_offsets.py RUN [SCENE...]

Needs a run recorded with the scene key objinfo (r_int_*): each object lists `sf` (the Surface its sprite holds on the client, the
tile definition's value or the tileGeometry.txt override) and `ry` (the render height offset the game gives it). The prediction walks
each square's objects in order: an object that is a table (IsTable, not a counter top) or a table top (IsTableTop) gets
  offset = (offset of the table before it + that table's Surface) - own Surface      when a table came before it
  offset = - own Surface                                                              otherwise
where own Surface is the object's Surface only when it has IsSurfaceOffset (else 0); an object with IsTable becomes the table for
those after it. The tile properties come from the newest local tiles_dump golden. Prints agreement over all objects.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"


def props():
    runs = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("*/snapshots.jsonl"))
    out = {}
    for line in runs[-1].read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = {k for k, _ in d["props"]}
    return out


def main():
    run = GOLDEN / sys.argv[1]
    scenes = sys.argv[2:] or sorted(p.stem for p in run.glob("r_int_*.json") if "items" not in p.stem)
    pr = props()
    agree = total = nonzero = 0
    bad = []
    for scene in scenes:
        side = json.loads((run / f"{scene}.json").read_text())
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            table = None            # (offset, surface) of the last table on the square
            for o in objs.split("|"):
                head, _, extra = o.partition("#")
                name = head.split(":")[0]
                if name == "WorldInventoryItem" or name not in pr:
                    continue
                kv = dict(p.split("=", 1) for p in extra.split(";") if "=" in p)
                surface = int(float(kv.get("sf", 0)))
                p = pr[name]
                got = float(kv.get("ry", 0))
                want = 0.0
                stackable = ("IsTable" in p and "CounterTop" not in p and "Countertop" not in p) or "IsTableTop" in p
                if stackable:
                    own = surface if "IsSurfaceOffset" in p else 0
                    want = (table[0] + table[1] - own) if table else -own
                if "IsTable" in p:
                    table = (want if stackable else 0.0, surface)
                total += 1
                agree += got == want
                nonzero += got != 0
                if got != want and len(bad) < 10:
                    bad.append((scene, x, y, name, got, want))
    print(f"{agree} of {total} objects have the predicted offset ({nonzero} of them nonzero in the stock)")
    for b in bad:
        print("  differs:", b)


if __name__ == "__main__":
    main()
