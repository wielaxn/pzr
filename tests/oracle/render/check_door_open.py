#!/usr/bin/env python3
"""Which map doors the stock has open when the world starts (spec/render/objects.md, rules D4 to D8; question R-dooropen).

    python3 tests/oracle/render/check_door_open.py [RUN ...]            counts per door class and per building
    python3 tests/oracle/render/check_door_open.py --doors [RUN ...]    also one line per door
    python3 tests/oracle/render/check_door_open.py --states RUN         the stock's door states of one run as a tsv (x y z placed_sprite listed_sprite open)

A door of a golden run is read from the object listing of its sidecar (`visibility.squares[].objects`, sprites `fixtures_doors_0N_M`); the placed
sprite is read from the map files of the oracle install (`tools/oracle/pzmap.py`), and "open" means the listed sprite carries the flag `open` in the newest
tiles_dump golden. Within one run every scene lists the same state for a door (checked: 214 door-run pairs, 0 differences), so a run is one draw.
Doors that the scene script puts on the map itself (no placed door on that square) are left out. Default runs: every golden run with listings.

A door is classed (the order matters):
  spawn      the door lies in a building that holds a spawn point of media/maps/<folder>/spawnpoints.lua
  invalid    its building has no room named bedroom, bathroom and kitchen or livingroom (an office, a garage, a shed)
  exterior   one side is outdoors (no room and no roof above) and the other side is in the building
  double     a pair door or garage door (sprite flag `DoubleDoor` or `GarageDoor`; none in the scenes)
  eligible   everything else
and the expected result (objects.md D4 to D7): spawn, invalid, exterior: always closed; eligible: open with probability about 0.66, drawn once
per building when it first streams in, and 16 percent of the building-runs leave all their doors closed.
"""
import argparse
import collections
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap  # noqa: E402

GOLDEN = ROOT / ".local" / "golden"
DOOR = re.compile(r"(fixtures_doors_0\d_\d+):([\d.]+):([\d.]+)")
PLACED = re.compile(r"fixtures_doors_0\d_\d+$")
FOLDER = "Muldraugh, KY"


class Map:
    def __init__(self):
        media = pzmap.install_media()
        self.world = pzmap.World([pzmap.MapFolder(media / "maps" / FOLDER)])
        self.chunks = {}
        self.flags = {}
        runs = sorted(glob.glob(str(GOLDEN / "tiles_dump" / "*" / "snapshots.jsonl")))
        for line in open(runs[-1]):
            d = json.loads(line)
            if d.get("kind") == "sprite":
                self.flags[d["name"]] = (set(d["flags"]), {k for k, _ in d["props"]})
        self.spawn_buildings = self.read_spawn_buildings(media / "maps" / FOLDER / "spawnpoints.lua")

    def tiles(self, x, y, z):
        key = (x // 8, y // 8)
        if key not in self.chunks:
            self.chunks[key] = self.world.squares_of_chunk(*key)
        return self.chunks[key].get((x % 8, y % 8, z), [])

    def flag(self, tile, name):
        return name in self.flags.get(tile, (set(), set()))[0]

    def prop(self, tile, name):
        return name in self.flags.get(tile, (set(), set()))[1]

    def read_spawn_buildings(self, path):
        text = path.read_text()
        out = set()
        for px, py in re.findall(r"posX\s*=\s*(\d+),\s*posY\s*=\s*(\d+)", text):
            room = self.world.room_at(int(px), int(py), 0)
            if room and room["building"]:
                out.add(room["building"])
        return out

    def has_roof(self, x, y, z):
        return any(t.startswith(("floors_", "roofs_")) or self.flag(t, "solidfloor") for t in self.tiles(x, y, z + 1))

    def building_rooms(self, building):
        for b in self.world.buildings:
            if b["id"] == building:
                return {self.world.rooms[r]["name"] for r in b["rooms"]}
        return set()


def read_runs(run_ids):
    """{(x, y, z): {run: listed sprite}} over every scene of every run; asserts one state per door and run."""
    out = collections.defaultdict(dict)
    for run in run_ids:
        for f in sorted(glob.glob(str(GOLDEN / "screens" / run / "*.json"))):
            if f.endswith("meta.json"):
                continue
            d = json.loads(Path(f).read_text())
            vis = d.get("visibility") if isinstance(d, dict) else None
            if not vis or "squares" not in vis:
                continue
            for x, y, z, _, _, _, _, objs in vis["squares"]:
                for o in str(objs).split("|"):
                    m = DOOR.match(o)
                    if m:
                        prev = out[(x, y, z)].setdefault(run, m.group(1))
                        if prev != m.group(1):
                            print(f"warning: {run} lists two states for the door at {x},{y},{z}", file=sys.stderr)
    return out


def classify(mp, x, y, z, placed):
    north = mp.flag(placed, "doorN")
    ox, oy = (x, y - 1) if north else (x - 1, y)
    here, there = mp.world.room_at(x, y, z), mp.world.room_at(ox, oy, z)
    side = here or there
    building = side["building"] if side else None
    names = mp.building_rooms(building) if building else set()
    valid = "bedroom" in names and "bathroom" in names and ("kitchen" in names or "livingroom" in names)
    outdoors_here = here is None and not mp.has_roof(x, y, z)
    outdoors_there = there is None and not mp.has_roof(ox, oy, z)
    exterior = (outdoors_here and there is not None) or (here is not None and outdoors_there)
    if building in mp.spawn_buildings:
        kind = "spawn"
    elif not valid:
        kind = "invalid"
    elif exterior:
        kind = "exterior"
    elif mp.prop(placed, "DoubleDoor") or mp.prop(placed, "GarageDoor"):
        kind = "double"
    else:
        kind = "eligible"
    return kind, building, here["name"] if here else None, there["name"] if there else None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("runs", nargs="*")
    ap.add_argument("--doors", action="store_true")
    ap.add_argument("--states", metavar="RUN")
    args = ap.parse_args()
    run_ids = args.runs or [p.name for p in sorted((GOLDEN / "screens").iterdir())
                            if p.is_dir() and p.name != "discarded" and list(p.glob("*.json"))]
    if args.states:
        run_ids = [args.states]
    mp = Map()
    states = read_runs(run_ids)
    doors = []
    for (x, y, z), per_run in sorted(states.items()):
        placed = [t for t in mp.tiles(x, y, z) if PLACED.match(t)]
        if len(placed) != 1:
            continue
        kind, building, a, b = classify(mp, x, y, z, placed[0])
        doors.append(dict(x=x, y=y, z=z, placed=placed[0], kind=kind, building=building, rooms=(a, b),
                          runs={r: mp.flag(s, "open") for r, s in per_run.items()}, listed={r: s for r, s in per_run.items()}))
    if args.states:
        for d in doors:
            print("\t".join(map(str, [d["x"], d["y"], d["z"], d["placed"], d["listed"][args.states], int(d["runs"][args.states])])))
        return 0
    by_kind = collections.Counter()
    open_by_kind = collections.Counter()
    open_sprite = collections.Counter()
    for d in doors:
        for r, is_open in d["runs"].items():
            by_kind[d["kind"]] += 1
            open_by_kind[d["kind"]] += is_open
            if is_open:
                open_sprite[(d["placed"], d["listed"][r])] += 1
    print(f"doors with a placed door tile: {len(doors)} in {len(run_ids)} runs")
    print(f"{'class':<10}{'doors':>6}{'door-runs':>11}{'open':>6}")
    for kind in ("spawn", "invalid", "exterior", "double", "eligible"):
        print(f"{kind:<10}{sum(d['kind'] == kind for d in doors):>6}{by_kind[kind]:>11}{open_by_kind[kind]:>6}")
    print("open sprites (placed -> listed): " + ", ".join(f"{a[16:]}->{b[16:]} {n}" for (a, b), n in sorted(open_sprite.items())))
    # eligible doors of one building and one run: one draw per building
    buildings = collections.defaultdict(list)
    for d in doors:
        if d["kind"] == "eligible":
            buildings[d["building"]].append(d)
    building_runs = none = opened = total = 0
    sizes = collections.Counter()
    for b, ds in buildings.items():
        common = set.intersection(*[set(d["runs"]) for d in ds])
        for r in sorted(common):
            v = [d["runs"][r] for d in ds]
            building_runs += 1
            if not any(v):
                none += 1
                continue
            opened += sum(v)
            total += len(v)
            sizes[(len(v), sum(v))] += 1
        print(f"  building {b}: {len(ds)} eligible doors, {len(common)} runs seen whole")
    print(f"building-runs with every eligible door seen: {building_runs}; all closed: {none} ({none / max(building_runs, 1):.2f})")
    print(f"in the others: {opened} of {total} doors open = {opened / max(total, 1):.3f} (0.66 expected)")
    print("(doors, open) -> building-runs: " + ", ".join(f"{k}:{v}" for k, v in sorted(sizes.items())))
    if args.doors:
        for d in doors:
            n = len(d["runs"])
            print(f"  {d['x']},{d['y']},{d['z']} {d['placed'][9:]:<14}{d['kind']:<9}{str(d['rooms'][0]):>14} | {str(d['rooms'][1]):<14}{sum(d['runs'].values())}/{n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
