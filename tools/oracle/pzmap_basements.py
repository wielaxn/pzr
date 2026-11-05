#!/usr/bin/env python3
"""Reference for spec/data/map-extras.md rules B4 to B9 (basement placement, the saved placement file, building
creation). Own code, stdlib only; not the engine's reader.

  python3 tools/oracle/pzmap_basements.py check SAVES_DIR...   compare the predicted placement of every saved world
                                                              (map_worldgen.bin seed + map_basements.bin) with the file
  python3 tools/oracle/pzmap_basements.py show FILE            print one placement file

The seeded draw uses the generator of Java's `java.util.Random` (see pzmap_noise.py).
"""
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pzmap
import pzmap_noise as noise
import pzmap_pzby as pzby
import pzmap_zones as zones

MAGIC = b"BSMT"
LOCATION_REACH = 1


# ------------------------------------------------------------------------------------------------ saved file

class Reader:
    def __init__(self, data):
        self.data, self.pos = data, 0

    def take(self, fmt):
        size = struct.calcsize(fmt)
        (value,) = struct.unpack_from(">" + fmt, self.data, self.pos)
        self.pos += size
        return value

    def utf(self):
        n = self.take("H")
        text = self.data[self.pos:self.pos + n].decode("utf-8")
        self.pos += n
        return text


def read_placement_file(path):
    """(placements, buildings): placement = (x, y, z, w, h, name); building = list of rooms (name, level, rects)."""
    r = Reader(Path(path).read_bytes())
    if r.data[:4] != MAGIC:
        raise ValueError("not a placement file")
    r.pos = 4
    r.take("i"), r.take("i")
    placements = [(r.take("i"), r.take("i"), r.take("i"), r.take("h"), r.take("h"), r.utf()) for _ in range(r.take("i"))]
    buildings = []
    for _ in range(r.take("i")):
        rooms = []
        for _ in range(r.take("h")):
            name, level = r.utf(), r.take("b")
            rects = [tuple(r.take("h") for _ in range(4)) for _ in range(r.take("h"))]
            rooms.append((name, level, rects))
        buildings.append(rooms)
    if r.pos != len(r.data):
        raise ValueError(f"{len(r.data) - r.pos} trailing bytes")
    return placements, buildings


def read_world_seed(path):
    """The seed text of a save's map_worldgen.bin."""
    data = Path(path).read_bytes()
    if data[:4] != b"WGEN":
        raise ValueError("not a worldgen file")
    (n,) = struct.unpack_from(">H", data, 8)
    return data[10:10 + n].decode("utf-8")


# ------------------------------------------------------------------------------------------------ definitions

class Stamp:
    """A basement or access stamp: its definition line and the facts of its file the placement needs."""

    def __init__(self, name, width, height, stairx, stairy, direction, header):
        self.name, self.width, self.height = name, width, height
        self.stairx, self.stairy, self.north = stairx, stairy, direction == "N"
        self.header = header
        self.levels = header["levels"]
        rooms = [r for r in header["rooms"] if r["name"].lower() != "emptyoutside"]
        self.rooms = [r for r in header["rooms"]]
        buildings = header["buildings"]
        self.building_count = len(buildings)
        if buildings:
            self.building_rooms = [header["rooms"][i] for i in buildings[0]]
            kept = [r for r in self.building_rooms if r["name"].lower() != "emptyoutside"]
            rects = [q for r in self.building_rooms for q in r["rects"]]
            self.bx = min(q[0] for q in rects)
            self.by = min(q[1] for q in rects)
            self.bw = max(q[0] + q[2] for q in rects) - self.bx
            self.bh = max(q[1] + q[3] for q in rects) - self.by
            self.max_level = max([r["level"] for r in kept] + [-100])
            self.min_level = min([r["level"] for r in kept] + [100])


def load_stamps(media):
    active, _ = pzby.lua_entries(str(media / "maps" / "Muldraugh, KY" / "basements.lua"))
    basements, access = [], []
    for name, entry in active.items():           # dict keeps the file's order
        section, w, h, sx, sy, direction = entry
        folder = "binmap" if section == "procedural_basements" else "basement_access"
        path = media / folder / f"{name}.pzby"
        try:
            header, _, _, _ = pzby.parse_file(str(path))
        except (OSError, pzby.FormatError):
            continue
        (basements if section == "procedural_basements" else access).append(Stamp(name, w, h, sx, sy, direction, header))
    basements = [b for b in basements if b.building_count == 1]
    return basements, access


def basement_locations(media):
    """The Basement zones of objects.lua in file order: x, y, z, width, height, stair x and y, direction, access name."""
    entries = zones.load(str(media / "maps" / "Muldraugh, KY" / "objects.lua"))["objects"]
    out = []
    for e in entries:
        if e.get("type") != "Basement":
            continue
        p = e.get("properties") or {}
        out.append(dict(x=int(e["x"]), y=int(e["y"]), z=int(e["z"]), w=int(e["width"]), h=int(e["height"]),
                        sx=int(p["StairX"]) if isinstance(p.get("StairX"), (int, float)) else 0,
                        sy=int(p["StairY"]) if isinstance(p.get("StairY"), (int, float)) else 0,
                        north=(p["StairDirection"] == "N") if isinstance(p.get("StairDirection"), str) else True,
                        access=p.get("Access") if isinstance(p.get("Access"), str) else None))
    return out


# ------------------------------------------------------------------------------------------------ placement

def boxes_overlap(a, b):
    """Two placed basements overlap when their boxes overlap and their level ranges overlap (rules B6)."""
    (ax, ay, az, aw, ah, al), (bx, by, bz, bw, bh, bl) = a, b
    if not (bz <= az + al and bz + bl >= az):
        return False
    return bx < ax + aw and bx + bw > ax and by < ay + ah and by + bh > ay


def predict_placements(seed_text, basements, access, locations):
    """Rules B6. A location is a dict: x, y, z, w, h, sx, sy (stair offset), north, access (name or None) and, for
    the table form, choices (a list of definition names)."""
    rng = noise.JavaRandom(noise.string_hash(seed_text))
    by_name = {a.name: a for a in access}
    known = {d.name: d for d in basements}
    placed, out = [], []
    for loc in locations:
        top_x, top_y = loc["x"] + loc["sx"], loc["y"] + loc["sy"]
        pool = basements if not loc.get("choices") else [known[n] for n in loc["choices"] if n in known]
        choices = []
        for d in pool:
            if d.north != loc["north"]:
                continue
            bx, by, bz = top_x - d.stairx, top_y - d.stairy, loc["z"] - d.levels
            if loc["w"] > 1 and loc["h"] > 1:
                if not (bx >= loc["x"] and bx + d.bw <= loc["x"] + loc["w"] and by >= loc["y"]
                        and by + d.bh <= loc["y"] + loc["h"]):
                    continue
            box = (bx, by, bz, d.bw, d.bh, d.max_level)
            if any(boxes_overlap(box, other) for other in placed):
                continue
            choices.append(d)
        if not choices:
            continue
        d = choices[rng.next_int(len(choices))]
        if loc["w"] > 1 and loc["h"] > 1:
            px, py = top_x - d.stairx, top_y - d.stairy
        else:
            px, py = loc["x"] - d.stairx, loc["y"] - d.stairy
        pz = loc["z"] - d.levels
        placed.append((px, py, pz, d.bw, d.bh, d.max_level))
        out.append((px, py, pz, d.bw, d.bh, d.name))
        a = by_name.get(loc["access"]) if loc.get("access") else None
        if a is not None:
            out.append((px + d.stairx - a.stairx, py + d.stairy - a.stairy, loc["z"], a.width, a.height, a.name))
    return out


def check(saves):
    media = pzmap.install_media()
    basements, access = load_stamps(media)
    locations = basement_locations(media)
    print(f"{len(basements)} basement stamps, {len(access)} access stamps, {len(locations)} locations")
    same = total = 0
    for save in saves:
        save = Path(save)
        bin_path, seed_path = save / "map_basements.bin", save / "map_worldgen.bin"
        if not (bin_path.exists() and seed_path.exists()):
            continue
        seed = read_world_seed(seed_path)
        placements, _ = read_placement_file(bin_path)
        want = predict_placements(seed, basements, access, locations)
        total += 1
        ok = placements == want
        same += ok
        if not ok:
            first = next((i for i, (a, b) in enumerate(zip(placements, want)) if a != b), min(len(placements), len(want)))
            print(f"DIFF {save} seed {seed!r}: saved {len(placements)}, predicted {len(want)}, first difference at {first}: "
                  f"saved {placements[first:first + 1]} predicted {want[first:first + 1]}")
    print(f"{same} of {total} saved placement files equal the prediction")
    return 0 if same == total else 1


if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "check":
        sys.exit(check(sys.argv[2:]))
    if len(sys.argv) == 3 and sys.argv[1] == "show":
        p, b = read_placement_file(sys.argv[2])
        print(len(p), "placements,", len(b), "buildings")
        for x in p[:10]:
            print(x)
        sys.exit(0)
    print(__doc__)
