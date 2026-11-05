#!/usr/bin/env python3
"""Cut-away wall selection (spec/render/cutaway.md C1 to C9): predict which squares have their north or west wall cut for the player and
compare with the flags the stock client holds (sidecar `visibility.cuts`, scene key `vis`).

    python3 tests/oracle/render/check_cutaway.py RUN [SCENE ...] [--show] [--rule-set interior|all]

The model below is the reference version of the rules in the spec (it is a spec-writer check, not engine code). Inputs per scene: the square
listing (`visibility.squares`: flags, objects), `visibility.cuts` (room id, building origin and size, measured cut flags), the player's square,
place in the square and facing (the scene file), the tile properties of the install (newest `tiles_dump` golden).
Prints, per scene, the number of squares with a measured flag, the number predicted, the exact matches and every difference (with --show).
"""
import argparse
import glob
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"

CHUNK = 8
NORTH_OFFSETS = [(-1, -1), (-2, -2), (-3, -3), (0, -1), (-1, -2), (-2, -3)]
WEST_OFFSETS = [(-1, -1), (-2, -2), (-3, -3), (-1, 0), (-2, -1), (-3, -2)]
SEE_RANGE = 1.5
FENCE_RANGE_PLAYER = 6
FENCE_RANGE_OTHER = 3
FACING = {"N": (0, -1), "NE": (1, -1), "E": (1, 0), "SE": (1, 1), "S": (0, 1), "SW": (-1, 1), "W": (-1, 0), "NW": (-1, -1)}


def tile_props():
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "tiles_dump" / "*" / "snapshots.jsonl")))
    out = {}
    for line in Path(runs[-1]).read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = dict(d["props"])
    return out


_POSTS = {}


def is_corner_post(name):
    """The south-east corner post (`WallSE`): a `walls_*` sprite without wall properties whose picture is 196 pixels high and 6 or 7 pixels wide."""
    if name not in _POSTS:
        from common import Sprites
        global _SPRITES
        try:
            _SPRITES
        except NameError:
            _SPRITES = Sprites()
        t = _SPRITES.get(name)
        _POSTS[name] = t is not None and t[0].shape[0] == 196 and t[0].shape[1] <= 8
    return _POSTS[name]


class Square:
    def __init__(self, x, y, z, flags, objects, props):
        self.x, self.y, self.z, self.flags = x, y, z, flags
        self.names = [o.split(":")[0] for o in objects.split("|")] if objects else []
        self.room = -1
        self.cut = 0
        self.building = None
        self.has = set()
        for n in self.names:
            p = props.get(n, {})
            for k in p:
                self.has.add(k)
            if "WallN" in p or "WallNTrans" in p or "DoorWallN" in p or "DoorWallNTrans" in p or "WallNW" in p or "WallNWTrans" in p:
                self.has.add("cutN")
            if "WallW" in p or "WallWTrans" in p or "DoorWallW" in p or "DoorWallWTrans" in p or "WallNW" in p or "WallNWTrans" in p:
                self.has.add("cutW")
        self.object_count = len(self.names)
        for n in self.names:
            p = props.get(n, {})
            if n.startswith("walls_") and not any(k.startswith(("Wall", "DoorWall", "Window")) for k in p) and is_corner_post(n):
                self.has.add("WallSE")

    @property
    def can_see(self):
        return bool(self.flags & 2)

    @property
    def could_see(self):
        return bool(self.flags & 4)

    def wall_like(self, north):
        cut = "cutN" if north else "cutW"
        pieces = ("WallN", "WallNW", "DoorWallN", "WindowN") if north else ("WallW", "WallNW", "DoorWallW", "WindowW")
        window = "WindowN" if north else "WindowW"
        return ((cut in self.has or window in self.has) and any(p in self.has for p in pieces))


class World:
    def __init__(self, sidecar, props):
        vis = sidecar["visibility"]
        self.sq = {}
        for x, y, z, flags, r, g, b, objects in vis["squares"]:
            head = objects.split("#")[0] if "#" in objects else objects
            names = "|".join(o.split("#")[0] for o in objects.split("|")) if objects else ""
            self.sq[(x, y, z)] = Square(x, y, z, flags, names, props)
        fields = vis.get("cut_fields") or ["x", "y", "z", "cutflag", "room_id", "building_x", "building_y", "cutprops"]
        for row in vis["cuts"]:
            d = dict(zip(fields, row))
            s = self.sq.get((d["x"], d["y"], d["z"]))
            if s is None:
                continue
            s.cut = int(d["cutflag"])
            s.room = d["room_id"]
            s.room_f = d["room_id"]   # a text "x,y,w,h,level,name" of the room (newer runs) or the 64 bit id as a number (older runs, neighbours may collide)
            if d["building_x"] != -1:
                s.building = (d["building_x"], d["building_y"], d.get("building_w", 0), d.get("building_h", 0))
        self.fields = fields

    def room_of(self, x, y, z):
        s = self.sq.get((x, y, z))
        return -1 if s is None else (s.room_f if hasattr(s, "room_f") else -1)

    def chunk_runs(self, z, north):
        """Maximal runs of wall-like squares of one chunk row (north walls) or column (west walls): (x1, y1, x2, y2), end exclusive."""
        runs = []
        coords = [(x, y) for (x, y, zz) in self.sq if zz == z]
        by_line = {}
        for x, y in coords:
            s = self.sq[(x, y, z)]
            if s.wall_like(north):
                key = (y, x // CHUNK) if north else (x, y // CHUNK)
                by_line.setdefault(key, []).append(x if north else y)
        for (line, _), vals in by_line.items():
            vals.sort()
            start = prev = vals[0]
            for v in vals[1:] + [None]:
                if v is not None and v == prev + 1:
                    prev = v
                    continue
                runs.append((start, line, prev + 1, line) if north else (line, start, line, prev + 1))
                if v is not None:
                    start = prev = v
        return runs

    def occluded_rooms(self, run, z, north):
        x1, y1, x2, y2 = run
        rooms = set()
        offs = NORTH_OFFSETS if north else WEST_OFFSETS
        squares = [(x, y1) for x in range(x1, x2)] if north else [(x1, y) for y in range(y1, y2)]
        for x, y in squares:
            for dx, dy in offs:
                r = self.room_of(x + dx, y + dy, z)
                if r != -1:
                    rooms.add(r)
        return rooms


def player_rooms(world, scene, z):
    px, py = scene["x"] + scene.get("ox", 0.5), scene["y"] + scene.get("oy", 0.5)
    fx, fy = FACING[scene.get("facing", "S")]
    own = (scene["x"], scene["y"], z)
    rooms = set()
    if world.room_of(scene["x"], scene["y"], z) == -1:
        return rooms   # the block is only searched when the player's own square has a room (C1)
    for x in range(int(px - SEE_RANGE), int(px + SEE_RANGE) + 1):
        for y in range(int(py - SEE_RANGE), int(py + SEE_RANGE) + 1):
            s = world.sq.get((x, y, z))
            if s is None:
                continue
            r = world.room_of(x, y, z)
            if r == -1 or not (s.can_see or (x, y, z) == own) or r in rooms:
                continue
            dot = fx * (x + 0.5 - px) + fy * (y + 0.5 - py)
            if (x, y, z) == own or dot > 0:
                rooms.add(r)
    return rooms


def predict_interior(world, scene, z=0):
    """Squares flagged (north, west) when the player stands in a room (C1 to C4)."""
    rooms = player_rooms(world, scene, z)
    flags = {}
    px, py = scene["x"], scene["y"]
    for north in (True, False):
        for run in world.chunk_runs(z, north):
            occ = world.occluded_rooms(run, z, north)
            if not (occ & rooms):
                continue
            x1, y1, x2, y2 = run
            squares = [(x, y1) for x in range(x1, x2)] if north else [(x1, y) for y in range(y1, y2)]
            for x, y in squares:
                s = world.sq.get((x, y, z))
                if s is None or s.object_count == 0:
                    continue
                offs = NORTH_OFFSETS if north else WEST_OFFSETS
                hit = False
                for dx, dy in offs:
                    t = world.sq.get((x + dx, y + dy, z))
                    if t is not None and t.object_count and t.could_see and world.room_of(x + dx, y + dy, z) in rooms:
                        hit = True
                        break
                # a room of the list that the wall does not occlude is skipped; the first occluded room decides (spec C3)
                if hit:
                    flags[(x, y, z)] = flags.get((x, y, z), 0) | (1 if north else 2)
                    if "WallSE" in s.has:
                        flags[(x, y, z)] |= 3   # a corner post is cut for both directions
    return rooms, flags


def points_of_interest(world, scene, z):
    """The player's square first, then the squares of a band to the south-east of the player that could be seen and are outside any building
    or in the player's building (C5)."""
    px, py = scene["x"] + scene.get("ox", 0.5), scene["y"] + scene.get("oy", 0.5)
    own = world.sq.get((scene["x"], scene["y"], z))
    own_building = own.building if own is not None else None
    pois = [(scene["x"], scene["y"])]
    start_x, start_y = math.floor(px - 4.0), math.floor(py - 4.0)
    for y in range(start_y, start_y + 10):
        for x in range(start_x, start_x + 10):
            if not (x >= math.floor(px) or y >= math.floor(py)) or (x == math.floor(px) and y == math.floor(py)):
                continue
            dx, dy = x - px, y - py
            if not (dy < dx + 4.5 and dy > dx - 4.5):
                continue
            s = world.sq.get((x, y, z))
            if s is not None and s.could_see and (s.building is None or s.building == own_building):
                pois.append((x, y))
    return pois


def is_exterior(world, run, z, north):
    """A wall run is a fence-like wall when neither its squares nor the squares beyond them (north of a north wall, west of a west wall) belong to a building."""
    x1, y1, x2, y2 = run
    squares = [(x, y1) for x in range(x1, x2)] if north else [(x1, y) for y in range(y1, y2)]
    for x, y in squares:
        s = world.sq.get((x, y, z))
        adj = world.sq.get((x, y - 1, z) if north else (x - 1, y, z))
        if s is None or s.building is not None or (adj is not None and adj.building is not None):
            return False
    return True


def fence_flags(world, scene, z):
    flags = {}
    pois = points_of_interest(world, scene, z)
    for north in (True, False):
        for run in world.chunk_runs(z, north):
            x1, y1, x2, y2 = run
            if not is_exterior(world, run, z, north):
                continue
            cut = False
            for i, (px, py) in enumerate(pois):
                s = world.sq.get((px, py, z))
                if s is None or not s.can_see:
                    continue
                rng = FENCE_RANGE_PLAYER if i == 0 else FENCE_RANGE_OTHER
                if north and py < y1 and py >= y1 - rng:
                    cut = True
                if not north and px < x1 and px >= x1 - rng:
                    cut = True
            if cut:
                squares = [(x, y1) for x in range(x1, x2)] if north else [(x1, y) for y in range(y1, y2)]
                for x, y in squares:
                    if (x, y, z) in world.sq:
                        flags[(x, y, z)] = flags.get((x, y, z), 0) | (1 if north else 2)
    return flags


def building_at(world, x, y, z):
    s = world.sq.get((x, y, z))
    return None if s is None else s.building


def projected_buildings(world, x, y, z, top=2):
    """Buildings that have a square on the screen line above (x, y, z): level z + j at (x + 3 j, y + 3 j), or any level below those squares (C6)."""
    found = set()
    for j in range(0, top - z + 1):
        xx, yy, zz = x + 3 * j, y + 3 * j, z + j
        s = world.sq.get((xx, yy, zz))
        if s is None:
            continue
        b = s.building
        if b is not None:
            found.add(b)
        for dz in range(zz - 1, -1, -1):
            if b is not None:
                break
            t = world.sq.get((xx, yy, dz))
            if t is not None and t.building is not None:
                found.add(t.building)
                b = t.building
    return found


def occluders(world, x, y, z, side):
    """Buildings that may hide the square (x, y, z) for a viewer in its left or right half."""
    allb = set()
    for k in range(4):
        allb |= projected_buildings(world, x + k, y + k, z)
    if side == "left":
        part = [(0, 1), (1, 2), (2, 3)]
    else:
        part = [(1, 0), (2, 1), (3, 2)]
    for dx, dy in part:
        allb |= projected_buildings(world, x + dx, y + dy, z)
    return allb


def in_front_of(world, x, y, z, side):
    found = occluders(world, x, y, z, side)
    other = "right" if side == "left" else "left"
    for (dx, dy, sd) in ((2, 2, side), (1, 1, side)) + (((3, 2, other), (2, 1, other)) if side == "right" else ((2, 3, other), (1, 2, other))):
        if (x + dx, y + dy, z + 1) in world.sq:
            found |= occluders(world, x + dx, y + dy, z + 1, sd)
        else:
            found |= occluders(world, x + dx + 3, y + dy + 3, z + 2, sd) if (x + dx + 3, y + dy + 3, z + 2) in world.sq else set()
    return found


def collapsed_buildings(world, scene, z):
    result = set()
    for (px, py) in points_of_interest(world, scene, z):
        b = in_front_of(world, px, py, z, "left")
        if not b:
            b = in_front_of(world, px, py, z, "right")
        result |= b
    return result


def building_walls_flags(world, scene, z, collapsed):
    """The player is outside every room: all walls of a collapsed building, inside its bounding box grown by one square, are cut (C7)."""
    flags = {}
    for north in (True, False):
        for run in world.chunk_runs(z, north):
            x1, y1, x2, y2 = run
            squares = [(x, y1) for x in range(x1, x2)] if north else [(x1, y) for y in range(y1, y2)]
            for (bx, by, bw, bh) in collapsed:
                if north and not (by <= y1 <= by + bh):
                    continue
                if not north and not (bx <= x1 <= bx + bw):
                    continue
                part = False
                for x, y in squares:
                    for t in (world.sq.get((x, y, z)), world.sq.get((x, y - 1, z) if north else (x - 1, y, z))):
                        if t is not None and t.building == (bx, by, bw, bh):
                            part = True
                if not part:
                    continue
                for x, y in squares:
                    if bx - 1 <= x < bx - 1 + bw + 2 and by - 1 <= y < by - 1 + bh + 2 and world.sq.get((x, y, z)) is not None and world.sq[(x, y, z)].object_count:
                        flags[(x, y, z)] = flags.get((x, y, z), 0) | (1 if north else 2)
                        if "WallSE" in world.sq[(x, y, z)].has:
                            flags[(x, y, z)] |= 3
    return flags


def predict(world, scene, z=0):
    rooms, flags = predict_interior(world, scene, z)
    for k, v in fence_flags(world, scene, z).items():
        flags[k] = flags.get(k, 0) | v
    collapsed = set()
    if not rooms:
        collapsed = collapsed_buildings(world, scene, z)
        for k, v in building_walls_flags(world, scene, z, collapsed).items():
            flags[k] = flags.get(k, 0) | v
    return rooms, flags, collapsed


def chunk_on_screen(cx, cy, z, cam, margin_below=0):
    """True when the 8 by 8 chunk (chunk coordinates cx, cy) on level z has a square whose picture (128 by 256 pixels at its north corner, the
    tile top 192 pixels above the floor) overlaps the window (C0b: only chunks on screen are worked out)."""
    x0, y0 = cx * CHUNK, cy * CHUNK
    xs = [64 * ((x0 + dx) - (y0 + dy)) - cam["offX"] for dx in (0, CHUNK) for dy in (0, CHUNK)]
    ys = [32 * ((x0 + dx) + (y0 + dy)) - 192 * z - cam["offY"] for dx in (0, CHUNK) for dy in (0, CHUNK)]
    left, right = min(xs) - 32, max(xs) + 32
    top, bottom = min(ys) - 320, max(ys) + 64
    return right > 0 and left < cam["screenW"] and bottom > 0 and top < cam["screenH"] * 1 + margin_below


def on_screen_only(flags, cam):
    return {k: v for k, v in flags.items() if chunk_on_screen(k[0] // CHUNK, k[1] // CHUNK, k[2], cam)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run")
    ap.add_argument("scenes", nargs="*")
    ap.add_argument("--show", action="store_true")
    args = ap.parse_args()
    props = tile_props()
    rdir = GOLDEN / args.run
    names = args.scenes or sorted(p.stem for p in rdir.glob("r_cut*.json") if p.stem != "meta")
    tot = [0, 0, 0, 0]
    for name in names:
        side = json.loads((rdir / f"{name}.json").read_text())
        scene = dict(side["scene"])
        scene.setdefault("ox", 0.5)
        scene.setdefault("oy", 0.5)
        world = World(side, props)
        rooms, pred, collapsed = predict(world, scene)
        pred = on_screen_only(pred, side['projection']['camera'])
        meas = {(s.x, s.y, s.z): s.cut for s in world.sq.values() if s.cut}
        same = sum(1 for k, v in meas.items() if pred.get(k) == v)
        extra = {k: v for k, v in pred.items() if meas.get(k) != v}
        missing = {k: v for k, v in meas.items() if pred.get(k) != v}
        print(f"{name:<16} measured {len(meas):>3} predicted {len(pred):>3} equal {same:>3} not in stock {len(extra):>3} not in ours {len(missing):>3}  player rooms {len(rooms)} collapsed {sorted(collapsed)}")
        tot[0] += len(meas); tot[1] += len(pred); tot[2] += same
        if args.show:
            for k in sorted(missing):
                print("   stock", k, meas[k], "predicted", pred.get(k, 0))
            for k in sorted(extra):
                print("   ours ", k, pred[k], "stock", meas.get(k, 0))
    print(f"total measured {tot[0]} predicted {tot[1]} equal {tot[2]}")


if __name__ == "__main__":
    main()
