#!/usr/bin/env python3
"""Check experiment E50 (zombie intensity noise mask): for each noise-on run of tests/oracle/maps/z3_intensity_probe.lua
the stored intensity of every chunk must equal the raw stored intensity (golden map_dump, noise off) times the mask of
tools/oracle/pzmap_noise.py for the run's seed. Usage: check_z3.py RAW_RUN_DIR SEED:RUN_DIR [SEED:RUN_DIR ...]
Our own code."""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmap_noise as noise


def cells(run):
    out = {}
    for raw in open(Path(run) / "snapshots.jsonl"):
        line = json.loads(raw)
        if line.get("kind") == "cell":
            out[(line["x"], line["y"])] = bytes.fromhex(line["intensity"])
        elif line.get("kind") == "out":
            inner = json.loads(line["text"])
            if inner.get("kind") == "cell":
                out[(inner["x"], inner["y"])] = bytes.fromhex(inner["intensity"])
    return out


def main():
    raw = cells(sys.argv[1])
    print(f"raw cells {len(raw)}, informative values {sum(1 for c in raw.values() for v in c if v)}")
    bad_total = 0
    for spec in sys.argv[2:]:
        seed, run = spec.split(":", 1)
        got = cells(run)
        layers = noise.layers_for(seed)
        diff = informative = cut = 0
        first = None
        for key, values in sorted(got.items()):
            mask = noise.cell_mask(layers, *key)
            base = raw.get(key)
            if base is None:
                diff += 1024
                continue
            for i in range(1024):
                want = base[i] * mask[i]
                informative += base[i] > 0
                cut += base[i] > 0 and mask[i] == 0
                if values[i] != want:
                    diff += 1
                    first = first or (key, i, base[i], mask[i], values[i])
        print(f"seed {seed!r}: cells {len(got)}, informative {informative}, cut by the mask {cut}, differences {diff}"
              + (f", first {first}" if first else ""))
        bad_total += diff
    return 1 if bad_total else 0


if __name__ == "__main__":
    sys.exit(main())
