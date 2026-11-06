#!/usr/bin/env python3
"""Population census tables (spec writer research). Reads census runs of tests/oracle/zombies/zrun.py and prints, per run and pooled,
chunks, stored intensity, zombies, and zombies per chunk by stored intensity.   python3 pop_table.py GLOB [GLOB ...]"""
import collections, glob, json, math, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "zombies"


def load(run_dir):
    chunks, zs = {}, []
    for line in (run_dir / "lines.jsonl").read_text().splitlines():
        r = json.loads(line)
        if r.get("set") not in (None, "census0"):
            continue
        if r.get("t") == "chunk":
            chunks[(r["cx"], r["cy"])] = r["int"]
        elif r.get("t") == "z":
            zs.append(r)
    return chunks, zs


def per_run(run_dir):
    chunks, zs = load(run_dir)
    cnt = collections.Counter((int(z["x"] // 8), int(z["y"] // 8)) for z in zs if z["z"] == 0)
    return chunks, zs, cnt


def main(patterns):
    pooled = collections.defaultdict(lambda: [0, 0])  # intensity -> [chunks, zombies]
    tot_z = tot_c = 0
    for pat in patterns:
        for d in sorted(GOLD.glob(pat)):
            if not (d / "lines.jsonl").exists():
                continue
            chunks, zs, cnt = per_run(d)
            if not chunks:
                continue
            s = sum(chunks.values())
            nz = sum(1 for v in chunks.values() if v > 0)
            print(f"{d.name[:42]:42s} chunks {len(chunks):4d} nonzero {nz:4d} intensity_sum {s:5d} zombies {len(zs):4d} (indoors {sum(1 for z in zs if z['room'])}, "
                  f"in zero-intensity chunks {sum(c for k, c in cnt.items() if chunks.get(k, 0) == 0)})")
            for k, v in chunks.items():
                pooled[v][0] += 1
                pooled[v][1] += cnt.get(k, 0)
            tot_z += len(zs)
            tot_c += len(chunks)
    print(f"pooled: chunks {tot_c} zombies {tot_z}")
    for v in sorted(pooled):
        c, z = pooled[v]
        print(f"  intensity {v:3d}: chunks {c:5d} zombies {z:5d} per chunk {z / c:.3f}")


if __name__ == "__main__":
    main(sys.argv[1:] or ["def_*"])
