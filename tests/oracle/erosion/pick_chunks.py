#!/usr/bin/env python3
"""Picks chunks of wanted soil classes from the reference noise model and writes batch files for dump_chunks.py.

    python3 tests/oracle/erosion/pick_chunks.py OUTPREFIX SEED CLASS=COUNT [CLASS=COUNT ...]

Draws random chunks of the stock map's cells (the cells that have a lotheader) and keeps those whose modelled soil class is
wanted, until each class has its count, then writes OUTPREFIX_NN.txt with at most 100 chunks per file (one `wx wy` per line).
Research tool (spec writer); the model is `noise_model.py`.
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402


def main(argv):
    prefix, seed = argv[0], int(argv[1])
    want = {int(a.split("=")[0]): int(a.split("=")[1]) for a in argv[2:]}
    seeds, layers, soil_table, _ = nm.load_tables()
    noises = nm.build(seeds, layers)
    folder = nm.ROOT / ".local/oracle-install/media/maps/Muldraugh, KY"
    cells = [tuple(int(v) for v in p.stem.split("_")) for p in folder.glob("*.lotheader")]
    rng = random.Random(seed)
    got = {c: [] for c in want}
    seen = set()
    while any(len(got[c]) < want[c] for c in want):
        cx, cy = rng.choice(cells)
        wx, wy = cx * 32 + rng.randrange(32), cy * 32 + rng.randrange(32)
        if (wx, wy) in seen:
            continue
        seen.add((wx, wy))
        soil, _, _ = nm.chunk_soil(noises, soil_table, wx, wy)
        if soil in want and len(got[soil]) < want[soil]:
            got[soil].append((wx, wy))
    allc = [c for k in sorted(got) for c in got[k]]
    rng.shuffle(allc)
    for i in range(0, len(allc), 100):
        Path(f"{prefix}_{i // 100:02d}.txt").write_text("".join(f"{a} {b}\n" for a, b in allc[i:i + 100]))
    print({k: len(v) for k, v in got.items()}, len(allc), "chunks in", (len(allc) + 99) // 100, "files; cells:", len(cells))


if __name__ == "__main__":
    main(sys.argv[1:])
