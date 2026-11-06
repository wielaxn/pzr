#!/usr/bin/env python3
"""Decode every vehicle blob in vehicles.db of the given worlds, re-encode, compare. Prints counts.
  python3 tools/save/roundtrip_db.py WORLD [...]"""
import collections, sqlite3, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import vehicle, worlddir  # noqa: E402


def main():
    ok = bad = fail = 0
    errs = collections.Counter()
    for w in sys.argv[1:]:
        ctx = worlddir.make_ctx(w)
        c = sqlite3.connect(f"file:{Path(w) / 'vehicles.db'}?mode=ro", uri=True)
        for vid, blob in c.execute("select id, data from vehicles"):
            blob = bytes(blob)
            try:
                t = vehicle.decode(blob, ctx)
                out = vehicle.encode(t, ctx)
            except Exception as e:
                fail += 1
                errs[f"{type(e).__name__}: {str(e)[:80]}"] += 1
                continue
            if out == blob:
                ok += 1
            else:
                bad += 1
    print(f"vehicle blobs: {ok + bad + fail}; identical: {ok}; differ: {bad}; not decoded: {fail}")
    for k, v in errs.most_common(8):
        print("  ", v, k)


if __name__ == "__main__":
    main()
