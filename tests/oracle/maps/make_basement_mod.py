#!/usr/bin/env python3
"""Experiment E52 (spec map-extras B6, B7): extra basement spawn locations that a scratch mod registers after the
stock ones, covering what the stock locations do not: locations of size 1 (table form and zone form), named choices,
unknown names, a wrong stair direction, overlap in x, y and in levels (single and multi-level stamps), and access stamps
that touch one, no or two buildings. Writes the mod (media/lua/server/PzrBasementTest.lua, which also lists chunks to
sample) and test_locations.json for tools/oracle/pzmap_basements.py. Our own code, stdlib only.

  python3 tests/oracle/maps/make_basement_mod.py [OUT_DIR]      (default .local/scratch/map_mods)
"""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap
import pzmap_basements as pb
import pzmap_basement_world as bw
import pzmap_dump

MOD_ID = "zzpzrbase"
MAP_ID = "Muldraugh, KY"
SMALL_N, SMALL_W = "lot_basement_house_07", "lot_basement_house_07_east"      # 4 by 4, one level; stairs (0,0) N and (0,3) W
BIG_FLAT = "basement_parking1"                                                # 50 by 50, 4 levels, stairs (-1,-1), direction ""
TALL = "lot_basement_house_easteregg_spiffo"                                  # 13 by 13, 6 levels, north stairs (0,1)
ACCESS_ONE = "ba_exterior_1"                                                  # room (0,0,4,1) on level 0, stairs (1,0)


def free_field(grid, size, start, step=37):
    """A square (x, y) near start with no building within size + 12 squares and whose cell exists."""
    x, y = start
    while True:
        box = (x - 12, y - 12, size + 24, size + 24)
        if (x // 256, y // 256) in grid.cells and not any(
                r.intersects(*box) for b in grid.base_buildings for r in b.rooms + b.empty):
            return x, y
        x += step


def building_index(grid, bin_size=32):
    index = {}
    for b in grid.base_buildings:
        for bx in range(b.x // bin_size, (b.x2 - 1) // bin_size + 1):
            for by in range(b.y // bin_size, (b.y2 - 1) // bin_size + 1):
                index.setdefault((bx, by), []).append(b)
    return index


def touched_by(index, stamp_room, ox, oy, bin_size=32):
    """The existing buildings (lowest level 0 or more) with a room on the stamp room's level touching it."""
    found = []
    for bx in range((ox - 2) // bin_size, (ox + 12) // bin_size + 1):
        for by in range((oy - 2) // bin_size, (oy + 12) // bin_size + 1):
            for o in index.get((bx, by), []):
                if o in found or o.min_level < 0:
                    continue
                if any(q.level == stamp_room["level"] and any(
                        q.intersects(ox + a - 1, oy + c - 1, w + 2, h + 2) for a, c, w, h in stamp_room["rects"])
                       for q in o.rooms):
                    found.append(o)
    return found


def has_close_neighbour(index, b, gap=5, bin_size=32):
    for bx in range((b.x - gap) // bin_size, (b.x2 + gap) // bin_size + 1):
        for by in range((b.y - gap) // bin_size, (b.y2 + gap) // bin_size + 1):
            for o in index.get((bx, by), []):
                if o is not b and o.min_level >= 0 and o.x < b.x2 + gap and o.x2 > b.x - gap and o.y < b.y2 + gap and o.y2 > b.y - gap:
                    return True
    return False


def touching_origin(grid, stamp, count):
    """An origin for the access stamp whose room touches exactly `count` existing buildings."""
    room = stamp.header["rooms"][0]
    index = building_index(grid)
    for b in grid.base_buildings:
        if b.min_level != 0 or b.x2 - b.x < 3 or (b.x // 256, b.y // 256) not in grid.cells:
            continue
        if count >= 2 and not has_close_neighbour(index, b):
            continue
        for ox in range(b.x - 6, b.x2 + 6):
            for oy in range(b.y - 6, b.y2 + 6):
                if len(touched_by(index, room, ox, oy)) == count:
                    return ox, oy
    return None


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".local" / "scratch" / "map_mods"
    base = sorted((ROOT / ".local" / "golden" / "map_dump").glob("2*"))[-1]
    lines = [json.loads(l) for l in open(base / "snapshots.jsonl")]
    grid = bw.MetaGrid([d for d in lines if d["kind"] in ("cell", "building", "room")])
    media = pzmap.install_media()
    basements, access = pb.load_stamps(media)
    a_one = next(a for a in access if a.name == ACCESS_ONE)

    tests = []   # dicts: form (table or zone), x, y, z, w, h, sx, sy, north, access, choices, note

    def table(note, x, y, z, direction, choices, acc=None):
        tests.append(dict(form="table", note=note, x=x, y=y, z=z, w=1, h=1, sx=0, sy=0, north=direction == "N",
                          access=acc, choices=choices, stairDir=direction))

    def zone(note, x, y, z, w, h, sx, sy, direction, acc=None):
        tests.append(dict(form="zone", note=note, x=x, y=y, z=z, w=w, h=h, sx=sx, sy=sy, north=direction == "N",
                          access=acc, choices=None, stairDir=direction))

    fx, fy = free_field(grid, 60, (11000, 9000))
    table("table N small", fx, fy, 0, "N", [SMALL_N])
    table("table W small stair offset", fx + 10, fy, 0, "W", [SMALL_W])
    table("unknown name", fx + 20, fy, 0, "N", ["no_such_basement"])
    table("wrong direction", fx + 30, fy, 0, "N", [SMALL_W])
    table("same box, same level: refused", fx + 1, fy + 1, 0, "N", [SMALL_N])          # overlaps the first
    table("same box, level below: placed", fx + 1, fy + 1, -1, "N", [SMALL_N])
    table("no z given is level 0", fx, fy + 10, None, "N", [SMALL_N])
    table("blank direction, big flat", fx + 10, fy + 20, 0, "", [BIG_FLAT])
    tx, ty = free_field(grid, 30, (fx + 400, fy))
    table("tall", tx, ty, 0, "N", [TALL])
    table("inside the tall one's levels: refused", tx + 1, ty + 1, -4, "N", [SMALL_N])
    table("at the tall one's top level: refused", tx + 1, ty + 1, -1, "N", [SMALL_N])
    table("above the tall one: placed", tx + 1, ty + 1, 1, "N", [SMALL_N])
    table("one level above the tall one's range", tx + 1, ty + 1, 2, "N", [SMALL_N])
    zx, zy = free_field(grid, 40, (tx + 300, ty))
    zone("zone 6 by 6, stairs (2,3), north", zx, zy, 0, 6, 6, 2, 3, "N")
    zone("zone 1 by 1 with a stair offset (offset not used for the origin)", zx + 20, zy, 0, 1, 1, 3, 1, "N")
    zone("zone 1 by 9 with a stair offset", zx + 30, zy, 0, 1, 9, 3, 1, "N")
    # access stamps: touching one, none, two buildings. The basement goes where the access stamp's stair is.
    for count, note in ((1, "access touches one building"), (0, "access touches no building"), (2, "access touches two buildings")):
        if count == 0:
            ox, oy = free_field(grid, 20, (zx + 100, zy + 60 * len(tests)))
        else:
            found = touching_origin(grid, a_one, count)
            if found is None:
                print("no origin for", note)
                continue
            ox, oy = found
        # the stair square of the access stamp is origin + (1, 0); the basement's stair is the same square
        table(note, ox + a_one.stairx, oy + a_one.stairy, 0, "N", [SMALL_N], ACCESS_ONE)

    out_mod = out / MOD_ID
    lua_dir = out_mod / "42" / "media" / "lua" / "server"
    lua_dir.mkdir(parents=True, exist_ok=True)
    for sub in ("common/media/AnimSets", "common/media/actiongroups", "42/media/AnimSets", "42/media/actiongroups"):
        (out_mod / sub).mkdir(parents=True, exist_ok=True)
    (out_mod / "42" / "mod.info").write_text(f"name=PZR E52 basement test\nid={MOD_ID}\ndescription=pzr experiment E52\n")

    def lua_text(v):
        return json.dumps(v)

    table_rows, zone_rows, chunks = [], [], set()
    for t in tests:
        if t["form"] == "table":
            parts = [f"x={t['x']}", f"y={t['y']}", f"stairDir={lua_text(t['stairDir'])}"]
            if t["z"] is not None:
                parts.append(f"z={t['z']}")
            if t["choices"]:
                parts.append("choices={" + ",".join(lua_text(c) for c in t["choices"]) + "}")
            if t["access"]:
                parts.append(f"access={lua_text(t['access'])}")
            table_rows.append("{" + ", ".join(parts) + "}")
        else:
            props = f"{{StairX={t['sx']}, StairY={t['sy']}, StairDirection={lua_text(t['stairDir'])}"
            if t["access"]:
                props += f", Access={lua_text(t['access'])}"
            props += "}"
            zone_rows.append(f"    api:registerBasementSpawnLocation({lua_text(MAP_ID)}, 'e52', 'Basement', {t['x']}, {t['y']}, {t['z']}, {t['w']}, {t['h']}, {props})")
        for dx in range(-16, 24, 8):
            for dy in range(-16, 24, 8):
                chunks.add(((t["x"] + dx) // 8, (t["y"] + dy) // 8))
    lua = ["-- Experiment E52 (generated by tests/oracle/maps/make_basement_mod.py): basement spawn locations after the stock ones.",
           "PzrBasementTestChunks = {" + ",".join(f"{{{wx},{wy}}}" for wx, wy in sorted(chunks)) + "}",
           "Events.OnLoadMapZones.Add(function()",
           "    local api = Basements.getAPIv1()",
           f"    api:addSpawnLocations({lua_text(MAP_ID)}, {{{', '.join(table_rows)}}})"] + zone_rows + ["end)"]
    (lua_dir / "PzrBasementTest.lua").write_text("\n".join(lua) + "\n")
    (out / f"{MOD_ID}_locations.json").write_text(json.dumps(tests, indent=1))
    print(f"wrote {len(tests)} test locations ({sum(t['form'] == 'table' for t in tests)} table form) to {out_mod}")


if __name__ == "__main__":
    main()
