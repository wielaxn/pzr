#!/usr/bin/env python3
"""Tile overlay choice (spec/render/overlays.md, rules V1 to V5), checked against the attached sprites the stock client lists.

    python3 tests/oracle/render/check_tile_overlays.py RUN [SCENE...] [--ours DIR]

With `--ours DIR` (output of `vanilla_offscreen`, `<scene>.squares.json`) the attached sprites of our own squares replace the prediction: for each object
whose sprite is in a table, the table sprites among our attached list are compared with the stock's.

The shipped overlay tables (media/lua/server/Items/*Overlays.lua; own regex reader, class A data) map an object's sprite to
entries (`name`, `chance`, `usage`, `tiles`). The choice for a square is a pure function of its coordinates: a generator seeded
with the square (splitmix64 into xoroshiro128+) draws the entry among those matching, then whether the entry fires (draw below
`chance`), then the tile. For every object of a scene (sidecar field visibility.squares[].objects, written with `objinfo`) whose
sprite is in a table the prediction is compared with the attached sprites the stock lists (`at=`). Prints agreement per table.
Needs a run recorded with the scene key objinfo (r_int_*).
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LUA = ROOT / ".local" / "oracle-install" / "media" / "lua" / "server" / "Items"
GOLDEN = ROOT / ".local" / "golden" / "screens"
M64 = (1 << 64) - 1
ENTRY = re.compile(r'\{\s*name\s*=\s*"([^"]*)"\s*,\s*chance\s*=\s*(\d+)\s*,\s*usage\s*=\s*"([^"]*)"\s*,\s*tiles\s*=\s*\{([^}]*)\}\s*\}')
LINE = re.compile(r'overlayMap\["([^"]+)"\]\s*=\s*\{(.*)\}\s*$')


def load_tables():
    tables = {}
    for path in sorted(LUA.glob("*Overlays*.lua")):
        for line in path.read_text(errors="replace").splitlines():
            m = LINE.match(line.strip())
            if not m:
                continue
            entries = []
            for e in ENTRY.finditer(m.group(2)):
                tiles = [t.strip().strip('"') for t in e.group(4).split(",") if t.strip()]
                entries.append(dict(room=e.group(1), chance=int(e.group(2)), usage=e.group(3), tiles=["" if t.lower() == "none" else t for t in tiles]))
            tables[m.group(1)] = entries
    return tables


class Rng:
    """The location generator: splitmix64 seeds xoroshiro128+."""

    def seed(self, x, y, z):
        self.state = ((z << 16) | (y << 32) | x) & M64
        self.s0, self.s1 = self.split(), self.split()

    def split(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & M64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & M64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & M64
        return z ^ (z >> 31)

    def next32(self):
        s0, s1 = self.s0, self.s1
        result = (s0 + s1) & M64
        s1 ^= s0
        self.s0 = (((s0 << 55) | (s0 >> 9)) & M64) ^ s1 ^ ((s1 << 14) & M64)
        self.s1 = ((s1 << 36) | (s1 >> 28)) & M64
        return result & 0xFFFFFFFF

    def below(self, n):
        return ((self.next32() >> 1) * n) >> 31


def usage_ok(usage, z):
    z_only, z_gt = None, None
    for part in [p for p in usage.split(";") if p]:
        if part.startswith("z="):
            z_only = int(part[2:])
        elif part.startswith("z>"):
            z_gt = int(part[2:])
    return (z_only is None or z == z_only) and (z_gt is None or z > z_gt)


def table_props():
    """Names of sprites with IsTable or IsTableTop (the newest local tiles_dump golden)."""
    runs = sorted((ROOT / ".local" / "golden" / "tiles_dump").glob("*/snapshots.jsonl"))
    names = set()
    for line in runs[-1].read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite" and any(k in ("IsTable", "IsTableTop") for k, _ in d["props"]):
            names.add(d["name"])
    return names


def predict(entries, x, y, z, rng, covered=False):
    """The overlay sprite name the tables give a square for an object (None for no overlay); rooms other than `other` fall back to it."""
    match = [e for e in entries if e["room"].lower() == "other" and usage_ok(e["usage"], z)]
    if not match:
        return None
    rng.seed(x, y, z)
    entry = match[rng.below(len(match))]
    if "tabletop" in entry["usage"] and covered:      # something stands on this table: no overlay
        return None
    rng.seed(abs(x), abs(y), abs(z))
    if rng.below(entry["chance"]) == 0 and entry["tiles"]:
        return entry["tiles"][rng.below(len(entry["tiles"]))] or None
    return None


def main():
    args = sys.argv[1:]
    ours = None
    if "--ours" in args:
        i = args.index("--ours")
        ours = Path(args[i + 1])
        args = args[:i] + args[i + 2:]
    run = GOLDEN / args[0]
    scenes = args[1:] or sorted(p.stem for p in run.glob("r_int_*.json"))
    tables, rng, tops = load_tables(), Rng(), table_props()
    stats = {}
    shown = 0
    for scene in scenes:
        side = json.loads((run / f"{scene}.json").read_text())
        mine = {}
        if ours:
            for x, y, z, text in json.loads((ours / f"{scene}.squares.json").read_text())["squares"]:
                mine[(x, y, z)] = [o.split("+") for o in text.split("|")] if text else []
        for x, y, z, _, _, _, _, objs in side["visibility"]["squares"]:
            if ours and (x, y, z) not in mine:
                continue
            names = [o.partition("#")[0].split(":")[0] for o in objs.split("|")]
            for index, o in enumerate(objs.split("|")):
                head, _, extra = o.partition("#")
                name = head.split(":")[0]
                if name not in tables:
                    continue
                kv = dict(p.split("=", 1) for p in extra.split(";") if "=" in p)
                attached = kv.get("at", "").split(",") if kv.get("at") else []
                want = predict(tables[name], x, y, z, rng, any(n in tops for n in names[index + 1:]))
                firsts = {t for e in tables[name] for t in e["tiles"] if t}
                got = [a for a in attached if a in firsts]
                if ours:
                    ours_objects = [o for o in mine[(x, y, z)] if o and o[0] not in ("WorldInventoryItem",)]
                    if len(ours_objects) != len([n for n in names if n != "WorldInventoryItem"]) or index >= len(ours_objects):
                        continue
                    want = got and got[0]
                    got = [a for a in ours_objects[index][1:] if a in firsts]
                    want = want or None
                ok = (want is None and not got) or (want is not None and want in got)
                s = stats.setdefault(name.rsplit("_", 1)[0], [0, 0])
                s[0] += ok
                s[1] += 1
                if not ok and shown < 12:
                    shown += 1
                    print(f"  mismatch {scene} {x},{y},{z} {name}: predicted {want}, stock lists {got}")
    tot = [sum(v[0] for v in stats.values()), sum(v[1] for v in stats.values())]
    for k, v in sorted(stats.items()):
        print(f"{k:<44}{v[0]:>4} of {v[1]:<4}")
    print(f"all: {tot[0]} of {tot[1]}")


if __name__ == "__main__":
    main()
