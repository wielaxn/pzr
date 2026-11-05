#!/usr/bin/env python3
"""What erosion changes on a freshly started world (spec/render/erosion.md), from a golden screen run and a map-only dump.

    python3 tests/oracle/render/check_erosion.py RUN_ID SCENE [WORLD_REGION_DIR] [--against RUN_ID2]

RUN_ID/SCENE is a client survey (scene r_ero_*: every square within 28 tiles with its objects, `visibility.squares`). The map-only
listing is a `tools/oracle/run.py --scenario world_region` dump of the same box on level 0 (what the map files place, no erosion;
default: the newest dump under .local/golden/world_region/). Prints, for the squares both cover:
  - the objects the client has and the map does not, and the other way round, by sprite family (the erosion families are
    blends_grassoverlays -> e_newgrass, vegetation_groundcover -> d_plants, vegetation_foliage -> f_bushes, tree stage sprites);
  - the grass mapping check: each map overlay sprite number i in 0..21, 22..45 and 48..69 against the plain rule of erosion.md G2;
  - the share of grass squares showing the next season's sprite (G3).
With --against: the squares that differ between two client runs, by family (seed, month, erosion clock dependence).
"""
import collections
import glob
import json
import re
import sys

from common import GOLDEN, ROOT

GRASS_COLUMNS_DEFINED = 6      # of 8 columns of a grass sheet block, the first six exist (erosion.md G2)


def family(name):
    return re.sub(r"_\d+$", "", name)


def client_squares(run, scene):
    d = json.loads((GOLDEN / run / f"{scene}.json").read_text())
    out = {}
    for s in d["visibility"]["squares"]:
        if s[3] & 1:
            out[(s[0], s[1])] = [o.split(":")[0] for o in s[7].split("|")] if s[7] else []
    return out, d["projection"]["camera"].get("erosion")


def map_squares(path):
    out = {}
    for line in open(path):
        d = json.loads(line)
        if d.get("kind") == "square" and d["z"] == 0:
            out[(d["x"], d["y"])] = [o["s"] for o in d["objects"]]
    return out


def plain_grass_rule(i):
    """erosion.md G2: the sprite a map overlay number becomes when erosion has not yet re-dressed it, or None."""
    if 0 <= i <= 21:
        base = 24 + i
    elif 22 <= i <= 45:
        base = 48 + i - 22
    elif 48 <= i <= 69:
        base = 72 + i - 48
    else:
        return None
    block, offset = divmod(base, 24)
    if offset % 8 >= GRASS_COLUMNS_DEFINED:
        return None
    if offset < 8:
        return base                       # grown grass keeps its picture
    return block * 24 + 16 + offset % 8   # younger grass becomes the youngest picture of the same blades


def compare_with_map(client, mapped):
    only_client, only_map = collections.Counter(), collections.Counter()
    mapping = collections.defaultdict(collections.Counter)
    grass_total = grass_plain = grass_next = grass_kept = 0
    for k, mine in client.items():
        if k not in mapped:
            continue
        theirs = mapped[k]
        a, b = collections.Counter(theirs), collections.Counter(mine)
        for n in b - a:
            only_client[family(n)] += 1
        for n in a - b:
            only_map[family(n)] += 1
        if len(theirs) != len(mine):
            continue
        for x, y in zip(theirs, mine):
            m = re.match(r"blends_grassoverlays_01_(\d+)$", x)
            if m:
                want = plain_grass_rule(int(m.group(1)))
                if want is None:
                    grass_kept += int(y == x)
                    continue
                grass_total += 1
                got = re.match(r"e_newgrass_1_(\d+)$", y)
                if got and int(got.group(1)) == want:
                    grass_plain += 1
                elif got and int(got.group(1)) == want + 24:
                    grass_next += 1
            elif x != y:
                mapping[(family(x), family(y))][(x, y)] += 1
    return only_client, only_map, mapping, (grass_total, grass_plain, grass_next, grass_kept)


def main(argv):
    against = None
    if "--against" in argv:
        i = argv.index("--against")
        against = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    run, scene = argv[0], argv[1]
    client, clock = client_squares(run, scene)
    print(f"{run} {scene}: {len(client)} squares, erosion clock {clock}")
    if against:
        other, clock2 = client_squares(against, scene)
        diff = collections.Counter()
        for k, mine in client.items():
            theirs = other.get(k)
            if theirs is None or theirs == mine:
                continue
            for x, y in zip(mine, theirs):
                if x != y:
                    diff[(family(x), family(y))] += 1
            if len(mine) != len(theirs):
                diff[("number of objects", len(mine), len(theirs))] += 1
        print(f"squares that differ from {against} ({clock2}): {sum(1 for k in client if k in other and other[k] != client[k])}")
        for k, v in diff.most_common(14):
            print(f"  {v:5d} {k}")
        return 0
    dumps = [a for a in argv[2:3]] or sorted(glob.glob(str(GOLDEN.parent / "world_region" / "*" / "snapshots.jsonl")))
    path = dumps[-1] if not dumps[-1].endswith("/") and dumps[-1].endswith(".jsonl") else dumps[-1].rstrip("/") + "/snapshots.jsonl"
    mapped = map_squares(path)
    only_client, only_map, mapping, grass = compare_with_map(client, mapped)
    print(f"map listing {path}: {len(mapped)} squares")
    print("objects the client has and the map has not (by family):", only_client.most_common(10))
    print("objects the map has and the client has not:", only_map.most_common(10))
    total, plain, nxt, kept = grass
    print(f"grass overlays with a defined erosion picture: {total}; as the plain rule {plain} ({plain / max(total, 1):.1%}); "
          f"next season's picture {nxt} ({nxt / max(total, 1):.1%}); overlays without one kept as they are: {kept}")
    for (a, b), c in sorted(mapping.items(), key=lambda kv: -sum(kv[1].values()))[:8]:
        print(f"  {a} -> {b}: {sum(c.values())} squares, {len(c)} distinct pairs")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
