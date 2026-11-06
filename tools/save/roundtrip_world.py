#!/usr/bin/env python3
"""Whole-world round-trip: for each world folder, decode and re-encode every file kind that has a codec, list the others.
  python3 tools/save/roundtrip_world.py WORLD [...] [--json OUT]"""
import argparse, collections, json, os, sqlite3, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chunkfile, worlddict, worlddir, worldfiles, vehicle, character  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("worlds", nargs="+")
    ap.add_argument("--json")
    a = ap.parse_args()
    stats = collections.defaultdict(lambda: [0, 0, 0])      # kind -> [files, identical, failed]
    bytes_opaque = collections.Counter()
    failures = []

    def rec(kind, ok, why=""):
        st = stats[kind]
        st[0] += 1
        if ok:
            st[1] += 1
        else:
            st[2] += 1
            if len(failures) < 10:
                failures.append((kind, why))

    for w in a.worlds:
        wp = Path(w)
        ctx = worlddir.make_ctx(w) if (wp / "WorldDictionaryReadable.lua").exists() else None
        for p in worlddir.chunk_files(w):
            data = p.read_bytes()
            try:
                rec("map/X/Y.bin", chunkfile.encode(chunkfile.decode(data, ctx), ctx) == data)
            except Exception as e:
                rec("map/X/Y.bin", False, f"{p.name}: {e}")
        if (wp / "WorldDictionary.bin").exists():
            data = (wp / "WorldDictionary.bin").read_bytes()
            try:
                rec("WorldDictionary.bin", worlddict.encode(worlddict.decode(data)) == data)
            except Exception as e:
                rec("WorldDictionary.bin", False, str(e))
        for p in sorted(wp.glob("*.bin")):
            if worldfiles.codec_for(p.name):
                data = p.read_bytes()
                try:
                    rec(p.name if not p.name.startswith("gos_") else "gos_*.bin",
                        worldfiles.encode(p.name, worldfiles.decode(p.name, data)) == data)
                except Exception as e:
                    rec(p.name, False, str(e))
        if (wp / "vehicles.db").exists() and ctx:
            c = sqlite3.connect(f"file:{wp / 'vehicles.db'}?mode=ro", uri=True)
            for (blob,) in c.execute("select data from vehicles"):
                blob = bytes(blob)
                try:
                    rec("vehicles.db row", vehicle.encode(vehicle.decode(blob, ctx), ctx) == blob)
                except Exception as e:
                    rec("vehicles.db row", False, str(e))
        if (wp / "players.db").exists() and ctx:
            c = sqlite3.connect(f"file:{wp / 'players.db'}?mode=ro", uri=True)
            for (blob,) in c.execute("select data from networkPlayers"):
                blob = bytes(blob)
                try:
                    d = character.decode_player(blob, ctx)
                    rec("players.db row (head only)", character.encode_player(d, ctx) == blob)
                    bytes_opaque["players.db row tail"] += len(d["tail"])
                except Exception as e:
                    rec("players.db row (head only)", False, str(e))
    print(f"{'kind':32s} {'files':>6s} {'identical':>10s} {'failed':>7s}")
    for k, (n, ok, bad) in sorted(stats.items()):
        print(f"{k:32s} {n:6d} {ok:10d} {bad:7d}")
    if bytes_opaque:
        print("opaque bytes inside decoded records:", dict(bytes_opaque))
    for f in failures:
        print("  failure:", f)
    if a.json:
        Path(a.json).write_text(json.dumps({k: v for k, v in stats.items()}, indent=1))


if __name__ == "__main__":
    main()
