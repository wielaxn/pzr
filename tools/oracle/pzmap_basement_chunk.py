#!/usr/bin/env python3
"""Reference for spec/data/map-extras.md rule B8 (stamping the tiles of a placed basement or access stamp into a chunk
that is created for the first time). The chunk is first built from the map files with the object rules of
tools/oracle/pzmap_dump.py, then every placement that overlaps it writes its tiles. Own code, stdlib only.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap
import pzmap_dump as dump
import pzmap_basement_world as bw
import pzmap_pzby as pzby

SIDE = 8
KEEP_FLOORS, KEEP_WALLS, KEEP_OTHER = 1, 2, 4
STAIR_TYPES = {"stairsTN", "stairsMN", "stairsBN", "stairsTW", "stairsMW", "stairsBW"}


class StampFiles:
    """The tile data of stamp files, read once."""

    def __init__(self, media):
        self.media = media
        self.cache = {}

    def get(self, name):
        if name not in self.cache:
            folder = "basement_access" if name.startswith("ba_") else "binmap"
            self.cache[name] = pzby.parse_file(str(Path(self.media) / folder / f"{name}.pzby"))[:2]
        return self.cache[name]


def chunk_overlaps(wx, wy, placement):
    x, y, z, w, h, name = placement
    return x + w + 1 > wx * SIDE and x < wx * SIDE + SIDE and y + h + 1 > wy * SIDE and y < wy * SIDE + SIDE


def is_floor(o):
    return o.sprite is not None and o.sprite.has("solidfloor")


def is_wall(o):
    s = o.sprite
    return s is not None and (s.has("WallW") or s.has("WallN") or s.has("WallNW") or s.has("WallSE"))


def drop_unkept(square, mask):
    if mask == 0:
        square.objects = []
        return
    kept = []
    for o in square.objects:
        floor, wall = is_floor(o), is_wall(o)
        other = not floor and not wall
        if (mask & KEEP_FLOORS and floor) or (mask & KEEP_WALLS and wall) or (mask & KEEP_OTHER and other):
            kept.append(o)
    square.objects = kept


def has_stairs_or_slope(square):
    for o in square.objects:
        if o.sprite is None:
            continue
        if o.sprite.type in STAIR_TYPES or o.sprite.prop("SlopedSurfaceDirection") not in (None, ""):
            return True
    return False


def stamp_into(squares, sprites, wx, wy, placement, files, created):
    """squares: dict (x, y, z) -> pzmap_dump.Square for the chunk, changed in place; created: set of new squares."""
    px, py, pz, w, h, name = placement
    header, chunks = files.get(name)
    cx, cy = wx * SIDE, wy * SIDE
    levels, width = header["levels"], header["width_chunks"]
    bx1, by1 = max(cx, px) - px, max(cy, py) - py
    bx2 = min(cx + SIDE, px + header["width_chunks"] * SIDE) - 1 - px
    by2 = min(cy + SIDE, py + header["height_chunks"] * SIDE) - 1 - py
    for ly in range(by1 // SIDE, by2 // SIDE + 1):
        for lx in range(bx1 // SIDE, bx2 // SIDE + 1):
            attributes, tiles = chunks[ly * width + lx]
            tx, ty = px + lx * SIDE, py + ly * SIDE
            for x in range(max(cx, tx), min(cx + SIDE, tx + SIDE)):
                for y in range(max(cy, ty), min(cy + SIDE, ty + SIDE)):
                    for z in range(pz, pz + levels):
                        ids = tiles.get((x - tx, y - ty, z - pz))
                        if not ids:
                            continue
                        key = (x - cx, y - cy, z)
                        square = squares.get(key)
                        if square is None:
                            square = dump.Square(sprites)
                            squares[key] = square
                            created.add(key)
                        mask = attributes.get((x - tx, y - ty, z - pz), (0, 0))[1]
                        drop_unkept(square, mask)
                        for tile_id in ids:
                            square.place(header["tiles"][tile_id])
                        square.fix_stackable()
                    above = squares.get((x - cx, y - cy, pz + levels))
                    below = squares.get((x - cx, y - cy, pz + levels - 1))
                    if above is not None and below is not None and has_stairs_or_slope(below):
                        for i, o in enumerate(above.objects):
                            if is_floor(o):
                                del above.objects[i]
                                break


def baseline(world, sprites, wx, wy):
    tiles = world.squares_of_chunk(wx, wy)
    squares, exists = {}, set()
    for (x, y, z) in sorted(tiles, key=lambda k: (k[2], k[0], k[1])):
        sq = dump.Square(sprites)
        for name in tiles[(x, y, z)]:
            sq.place(name)
        sq.fix_stackable()
        squares[(x, y, z)] = sq
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if 0 <= x + dx < SIDE and 0 <= y + dy < SIDE:
                    exists.add((x + dx, y + dy, z))
    return squares, exists


def chunk_lines(grid, world, sprites, files, placements, wx, wy, why, room_at):
    squares, exists = baseline(world, sprites, wx, wy)
    created = set()
    for placement in placements:
        if chunk_overlaps(wx, wy, placement):
            stamp_into(squares, sprites, wx, wy, placement, files, created)
    exists |= created
    zs = [k[2] for k in exists] + [0]
    empty = sum(1 for k in exists if k not in squares or not squares[k].objects)
    lines = [{"kind": "chunk", "wx": wx, "wy": wy, "why": why, "loaded": True, "min_level": min(zs),
              "max_level": max(zs), "empty_squares": empty}]
    for (x, y, z), sq in sorted(squares.items(), key=lambda kv: (kv[0][2], kv[0][1], kv[0][0])):
        if not sq.objects:
            continue
        ax, ay = wx * SIDE + x, wy * SIDE + y
        room = room_at(ax, ay, z)
        lines.append({"kind": "square", "x": ax, "y": ay, "z": z, "room": str(room.id) if room else "-1",
                      "objects": [o.json() for o in sq.objects]})
    return lines
