#!/usr/bin/env python3
"""Decode every chunk file of the given world folders, re-encode, compare bytes. Prints counts and the first failures.
  python3 tools/save/roundtrip_chunks.py WORLD [WORLD ...] [--show N]"""
import argparse, collections, sys, traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chunkfile, worlddir  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("worlds", nargs="+")
    ap.add_argument("--show", type=int, default=8)
    a = ap.parse_args()
    ok = bad = dec_fail = 0
    errs = collections.Counter()
    first = []
    for w in a.worlds:
        ctx = worlddir.make_ctx(w)
        for p in worlddir.chunk_files(w):
            data = p.read_bytes()
            try:
                tree = chunkfile.decode(data, ctx)
            except Exception as e:
                dec_fail += 1
                errs[f"{type(e).__name__}: {str(e)[:90]}"] += 1
                if len(first) < a.show:
                    first.append((str(p), repr(e)))
                continue
            try:
                out = chunkfile.encode(tree, ctx)
            except Exception as e:
                bad += 1
                errs["ENC " + str(e)[:90]] += 1
                continue
            if out == data:
                ok += 1
            else:
                bad += 1
                if len(first) < a.show:
                    n = next((i for i in range(min(len(out), len(data))) if out[i] != data[i]), min(len(out), len(data)))
                    first.append((str(p), f"re-encode differs at byte {n} (len {len(data)} vs {len(out)})"))
    print(f"chunk files: {ok + bad + dec_fail}; identical after re-encode: {ok}; differ: {bad}; not decoded: {dec_fail}")
    for k, v in errs.most_common(12):
        print(f"  {v:5d}  {k}")
    for f in first:
        print("  ", f)


if __name__ == "__main__":
    main()
