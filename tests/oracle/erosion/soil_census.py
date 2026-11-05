#!/usr/bin/env python3
"""Soil class census of the stock map from the reference noise model (no oracle run): one chunk in sixteen of every cell.

    python3 tests/oracle/erosion/soil_census.py [STEP]      (STEP = chunk spacing, default 4)
Writes `.local/golden/erosion/soil_census.json`: chunks per soil class and per (moisture bin, minerals bin).
"""
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402


def cells():
    folder = nm.ROOT / ".local/oracle-install/media/maps/Muldraugh, KY"
    for p in folder.glob("*.lotheader"):
        x, y = p.stem.split("_")
        yield int(x), int(y)


def main(step):
    seeds, layers, soil_table, _ = nm.load_tables()
    noises = nm.build(seeds, layers)
    by_soil, by_bin = collections.Counter(), collections.Counter()
    for cx, cy in cells():
        for ly in range(0, 32, step):
            for lx in range(0, 32, step):
                soil, moi, mnr = nm.chunk_soil(noises, soil_table, cx * 32 + lx, cy * 32 + ly)
                by_soil[soil] += 1
                by_bin[f"{min(int(float(moi) * 10), 9)},{min(int(float(mnr) * 10), 9)}"] += 1
    out = {"step": step, "by_soil": dict(sorted(by_soil.items())), "by_bin": dict(by_bin)}
    (nm.ROOT / ".local/golden/erosion/soil_census.json").write_text(json.dumps(out))
    print(out["by_soil"], sum(by_soil.values()), "chunks sampled")


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 4)
