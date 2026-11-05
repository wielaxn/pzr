#!/usr/bin/env python3
"""Checks the reference model (noise_model.py) against server erosion dumps: noise per square, soil per chunk, draw table.

    python3 tests/oracle/erosion/check_noise.py DUMP_NAME [DUMP_NAME ...]
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402

ROOT = nm.ROOT


def main(names):
    seeds, layers, soil_table, magic = nm.load_tables()
    noises = nm.build(seeds, layers)
    sq_total = sq_int = sq_float = 0
    ch_total = ch_soil = ch_float = 0
    mg_total = mg_ok = 0
    worst = 0.0
    bad = []
    for name in names:
        for line in open(ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] != "chunk" or "moisture" not in d or not d.get("init"):
                continue
            soil, moi, mnr = nm.chunk_soil(noises, soil_table, d["wx"], d["wy"])
            ch_total += 1
            ch_soil += int(soil == d["soil"])
            ch_float += int(np.float32(moi) == np.float32(d["moisture"]) and np.float32(mnr) == np.float32(d["minerals"]))
            for s in d["sq"]:
                x, y, n_int, n_val, _soil, magic_num = s[:6]
                v, vi = nm.square_noise(noises, x, y)
                sq_total += 1
                sq_int += int(vi == n_int)
                sq_float += int(np.float32(v) == np.float32(n_val))
                worst = max(worst, abs(float(v) - n_val))
                if vi != n_int and len(bad) < 5:
                    bad.append((x, y, n_int, vi, n_val, float(v)))
                t = magic[(abs(x) % 90) + (abs(y) % 90) * 90]
                mg_total += 1
                mg_ok += int(abs(t / 100.0 - magic_num) < 0.011)
    print(f"squares {sq_total}: noise whole number equal {sq_int}, float equal {sq_float}, worst difference {worst:.3g}")
    print(f"chunks {ch_total}: soil class equal {ch_soil}, moisture and minerals floats equal {ch_float}")
    print(f"draw table: squares whose magic number equals table entry / 100 (within one step) {mg_ok} of {mg_total}")
    print("first mismatches:", bad)


if __name__ == "__main__":
    main(sys.argv[1:])
