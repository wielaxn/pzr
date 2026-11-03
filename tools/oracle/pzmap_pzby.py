#!/usr/bin/env python3
"""Reference reader for spec/data/map-extras.md rules B1 to B6 (basement and access stamp files). Written for this project; not the engine's reader.
Reader and survey for the PZBY stamp files (media/binmap, media/basement_access).

Own code, stdlib only. Usage: pzby_reader.py <media dir> [--verbose]
"""
import collections
import os
import re
import struct
import sys

CHUNK_SIDE = 8
SQUARES_PER_CHUNK_LEVEL = CHUNK_SIDE * CHUNK_SIDE
RUN_MARKER = -1


class FormatError(Exception):
    pass


class Cursor:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def int32(self):
        if self.pos + 4 > len(self.data):
            raise FormatError("unexpected end of file at %d" % self.pos)
        (value,) = struct.unpack_from("<i", self.data, self.pos)
        self.pos += 4
        return value

    def line(self):
        end = self.data.find(b"\n", self.pos)
        if end < 0:
            raise FormatError("unterminated text line at %d" % self.pos)
        raw = self.data[self.pos:end]
        self.pos = end + 1
        if raw.endswith(b"\r"):
            raw = raw[:-1]
        return raw.decode("utf-8")


def read_room(cur):
    room = {"name": cur.line(), "level": cur.int32(), "rects": [], "objects": []}
    for _ in range(cur.int32()):
        room["rects"].append(tuple(cur.int32() for _ in range(4)))
    for _ in range(cur.int32()):
        room["objects"].append(tuple(cur.int32() for _ in range(3)))
    return room


def read_header(cur):
    if cur.data[:4] != b"PZBY":
        raise FormatError("bad magic %r" % cur.data[:4])
    cur.pos = 4
    header = {"version": cur.int32()}
    header["tiles"] = [cur.line().strip() for _ in range(cur.int32())]
    header["width_chunks"] = cur.int32()
    header["height_chunks"] = cur.int32()
    header["levels"] = cur.int32()
    header["rooms"] = [read_room(cur) for _ in range(cur.int32())]
    header["buildings"] = []
    for _ in range(cur.int32()):
        header["buildings"].append([cur.int32() for _ in range(cur.int32())])
    header["table_at"] = cur.pos
    return header


TOKENS = collections.Counter()


def read_square_plane(cur, levels, square_reader, side=CHUNK_SIDE, tag=""):
    """Run-length plane: z outermost, then x, then y fastest."""
    plane = {}
    skip = 0
    for z in range(levels):
        for x in range(side):
            for y in range(side):
                if skip > 0:
                    skip -= 1
                    continue
                count = cur.int32()
                if count == RUN_MARKER:
                    skip = cur.int32()
                    TOKENS[(tag, "run", "0" if skip == 0 else "1" if skip == 1 else ">1")] += 1
                    if skip > 0:
                        skip -= 1
                        continue
                elif count <= 1:
                    TOKENS[(tag, "count", count)] += 1
                if count > 1:
                    plane[(x, y, z)] = square_reader(cur, count)
    return plane


def read_attribute(cur, count):
    return (count, cur.int32())


def read_tiles(cur, count):
    return [cur.int32() for _ in range(count - 1)]


def read_tiles_with_room(cur, count):
    cur.int32()
    return [cur.int32() for _ in range(count - 1)]


LEGACY_CHUNK_SIDE = 10


def read_chunk(cur, levels, legacy=False):
    if legacy:
        tiles = read_square_plane(cur, levels, read_tiles_with_room, LEGACY_CHUNK_SIDE, "legacy")
        return {}, tiles
    attributes = read_square_plane(cur, levels, read_attribute, CHUNK_SIDE, "attr")
    tiles = read_square_plane(cur, levels, read_tiles, CHUNK_SIDE, "tiles")
    return attributes, tiles


def building_bounds(header, building):
    rects = [r for i in building for r in header["rooms"][i]["rects"]]
    x1 = min(r[0] for r in rects)
    y1 = min(r[1] for r in rects)
    x2 = max(r[0] + r[2] for r in rects)
    y2 = max(r[1] + r[3] for r in rects)
    return x1, y1, x2 - x1, y2 - y1


def parse_file(path):
    snapshot = TOKENS.copy()
    try:
        return parse_file_as(path, False)
    except FormatError:
        TOKENS.clear()
        TOKENS.update(snapshot)
        return parse_file_as(path, True)


def parse_file_as(path, legacy):
    data = open(path, "rb").read()
    cur = Cursor(data)
    header = read_header(cur)
    n_chunks = header["width_chunks"] * header["height_chunks"]
    entries = []
    for i in range(n_chunks):
        lo, hi = struct.unpack_from("<iI", data, header["table_at"] + 8 * i)
        entries.append((lo, hi))
    cur.pos = header["table_at"] + 8 * n_chunks
    chunks = []
    for lo, hi in entries:
        if hi != 0:
            raise FormatError("chunk table high word %d" % hi)
        if lo != cur.pos:
            raise FormatError("chunk at %d, expected %d" % (lo, cur.pos))
        chunks.append(read_chunk(cur, header["levels"], legacy))
    header["legacy"] = legacy
    trailing = len(data) - cur.pos
    return header, chunks, len(data), trailing


def lua_entries(lua_path):
    active, commented = {}, {}
    pat = re.compile(r"^\s*(--)?\s*([A-Za-z0-9_]+)\s*=\s*\{\s*width\s*=\s*(-?\d+),\s*height\s*=\s*(-?\d+),"
                     r"\s*stairx\s*=\s*(-?\d+),\s*stairy\s*=\s*(-?\d+),\s*stairDir\s*=\s*\"(\w*)\"")
    section = None
    for line in open(lua_path, encoding="utf-8"):
        m = re.match(r"^local (\w+) = \{", line)
        if m:
            section = m.group(1)
            continue
        m = pat.match(line)
        if m:
            target = commented if m.group(1) else active
            target[m.group(2)] = (section,) + tuple(int(v) for v in m.group(3, 4, 5, 6)) + (m.group(7),)
    return active, commented


def survey(media, folder, verbose):
    totals = collections.Counter()
    tiles_used = set()
    tiles_per_square = collections.Counter()
    attr_values = collections.Counter()
    attr_counts = collections.Counter()
    levels_hist = collections.Counter()
    versions = collections.Counter()
    buildings_hist = collections.Counter()
    room_level_hist = collections.Counter()
    results = {}
    errors = []
    legacy_names = []
    TOKENS.clear()
    directory = os.path.join(media, folder)
    for name in sorted(os.listdir(directory)):
        if not name.endswith(".pzby"):
            continue
        path = os.path.join(directory, name)
        try:
            header, chunks, size, trailing = parse_file(path)
        except FormatError as exc:
            errors.append((name, str(exc)))
            continue
        stem = name[:-5]
        results[stem] = header
        totals["files"] += 1
        totals["legacy_files"] += header["legacy"]
        if header["legacy"]:
            legacy_names.append(stem)
        totals["bytes"] += size
        totals["trailing_bytes"] += trailing
        if trailing:
            errors.append((name, "%d trailing bytes" % trailing))
        versions[header["version"]] += 1
        levels_hist[header["levels"]] += 1
        buildings_hist[len(header["buildings"])] += 1
        totals["chunks"] += header["width_chunks"] * header["height_chunks"]
        totals["squares_footprint"] += header["width_chunks"] * header["height_chunks"] * SQUARES_PER_CHUNK_LEVEL
        totals["tile_names"] += len(header["tiles"])
        totals["rooms"] += len(header["rooms"])
        totals["emptyoutside_rooms"] += sum(r["name"].lower() == "emptyoutside" for r in header["rooms"])
        totals["room_rects"] += sum(len(r["rects"]) for r in header["rooms"])
        totals["meta_objects"] += sum(len(r["objects"]) for r in header["rooms"])
        for r in header["rooms"]:
            room_level_hist[r["level"]] += 1
        used_here = set()
        for attributes, tiles in chunks:
            for (_x, _y, _z), (count, value) in attributes.items():
                attr_counts[count] += 1
                attr_values[value] += 1
            for key, ids in tiles.items():
                totals["nonempty_squares"] += 1
                totals["tile_refs"] += len(ids)
                tiles_per_square[len(ids)] += 1
                for i in ids:
                    if not 0 <= i < len(header["tiles"]):
                        errors.append((name, "tile index %d out of range" % i))
                    else:
                        used_here.add(header["tiles"][i])
        totals["tile_names_unreferenced"] += len(set(header["tiles"]) - used_here)
        tiles_used |= used_here
        if verbose:
            b = [building_bounds(header, bl) for bl in header["buildings"]]
            print("  %-50s v%d %dx%d chunks L%d tiles=%d rooms=%d bld=%s" % (
                stem, header["version"], header["width_chunks"], header["height_chunks"],
                header["levels"], len(header["tiles"]), len(header["rooms"]), b))
    print("== %s ==" % folder)
    for key in ("files", "legacy_files", "bytes", "trailing_bytes", "chunks", "squares_footprint", "nonempty_squares",
                "tile_refs", "tile_names", "tile_names_unreferenced", "rooms", "emptyoutside_rooms",
                "room_rects", "meta_objects"):
        print("  %-24s %d" % (key, totals[key]))
    print("  distinct tiles used      %d" % len(tiles_used))
    print("  versions                 %s" % dict(versions))
    print("  levels per file          %s" % dict(sorted(levels_hist.items())))
    print("  buildings per file       %s" % dict(sorted(buildings_hist.items())))
    print("  room levels              %s" % dict(sorted(room_level_hist.items())))
    print("  tiles per nonempty sq    %s" % dict(sorted(tiles_per_square.items())))
    print("  attribute counts         %s" % dict(sorted(attr_counts.items())))
    print("  attribute values         %s" % dict(sorted(attr_values.items())))
    print("  legacy (10-square chunks, room word per square, no attribute plane): %s" % legacy_names)
    print("  plane tokens             %s" % dict(sorted(TOKENS.items(), key=str)))
    print("  errors                   %d %s" % (len(errors), errors[:5]))
    return results


def main():
    media = sys.argv[1]
    verbose = "--verbose" in sys.argv
    binmap = survey(media, "binmap", verbose)
    access = survey(media, "basement_access", verbose)
    lua_path = os.path.join(media, "maps", "Muldraugh, KY", "basements.lua")
    active, commented = lua_entries(lua_path)
    print("== basements.lua ==")
    by_section = collections.Counter(v[0] for v in active.values())
    print("  active entries by table  %s" % dict(by_section))
    print("  commented-out entries    %d" % len(commented))
    for section, files in (("procedural_basements", binmap), ("procedural_basement_access", access)):
        names = {k for k, v in active.items() if v[0] == section}
        missing = sorted(names - set(files))
        print("  %s: %d active, %d without a file %s" % (section, len(names), len(missing), missing[:5]))
        size_mismatch = []
        multi_building = []
        for n in sorted(names & set(files)):
            h = files[n]
            if len(h["buildings"]) != 1:
                multi_building.append((n, len(h["buildings"])))
                continue
            bx, by, bw, bh = building_bounds(h, h["buildings"][0])
            lw, lh = active[n][1], active[n][2]
            if (bw, bh) != (lw, lh):
                size_mismatch.append((n, (lw, lh), (bx, by, bw, bh)))
        print("    not exactly one building: %d %s" % (len(multi_building), multi_building[:5]))
        print("    lua w/h != building bounds w/h: %d %s" % (len(size_mismatch), size_mismatch[:4]))
        deltas = collections.Counter((m[1][0] - m[2][2], m[1][1] - m[2][3]) for m in size_mismatch)
        origins = collections.Counter((m[2][0], m[2][1]) for m in size_mismatch)
        print("    (lua - bounds) deltas: %s; bounds origins: %s" % (dict(deltas), dict(origins)))
        outside = [n for n in names & set(files) if not (0 <= active[n][3] < files[n]["width_chunks"] * 8 and
                   0 <= active[n][4] < files[n]["height_chunks"] * 8)]
        print("    stair x/y outside file footprint: %s" % outside)
        stair_dirs = collections.Counter(active[n][5] for n in names)
        print("    stairDir values: %s" % dict(stair_dirs))
    unlisted = sorted(set(binmap) - set(active) - set(commented))
    print("  binmap files not in lua at all: %d %s" % (len(unlisted), unlisted[:8]))
    in_comment_only = sorted(set(binmap) & set(commented))
    print("  binmap files listed only commented-out: %d" % len(in_comment_only))
    unlisted_a = sorted(set(access) - set(active) - set(commented))
    print("  access files not in lua: %d %s" % (len(unlisted_a), unlisted_a[:8]))


if __name__ == "__main__":
    main()
