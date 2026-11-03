#!/usr/bin/env python3
"""Reference reader for spec/data/map-extras.md rules V1 to V5 (world map vector files). Written for this project; not the engine's reader.
Read a map folder's world-map vector data (binary and XML forms) and compare them.

Binary form: little-endian, magic "IGMB", version 2, cells of 256 squares.
XML form (as shipped): legacy cells of 300 squares, cell-relative integer points.

The comparison works in world squares: every binary feature is translated to world
coordinates and matched against the XML features translated the same way.
"""
import collections
import struct
import sys
import xml.etree.ElementTree as ET

BIN_MAGIC = b"IGMB"
BIN_CELL_SQUARES = 256
NO_CELL = -1


class Reader:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def take(self, n):
        if self.pos + n > len(self.data):
            raise EOFError("truncated at %d" % self.pos)
        chunk = self.data[self.pos:self.pos + n]
        self.pos += n
        return chunk

    def u8(self):
        return self.take(1)[0]

    def i16(self):
        return struct.unpack("<h", self.take(2))[0]

    def i32(self):
        return struct.unpack("<i", self.take(4))[0]


def read_binary(path):
    r = Reader(open(path, "rb").read())
    if r.take(4) != BIN_MAGIC:
        raise ValueError("bad magic")
    version = r.i32()
    cell_squares = r.i32()
    width = r.i32()
    height = r.i32()
    strings = []
    for _ in range(r.i32()):
        length = r.i16()
        strings.append(r.take(length).decode("utf-8") if length > 0 else "")
    cells = []
    slots = 0
    for _ in range(width * height):
        slots += 1
        cx = r.i32()
        if cx == NO_CELL:
            continue
        cy = r.i32()
        features = []
        for _ in range(r.i32()):
            gtype = strings[r.i16()]
            rings = []
            for _ in range(r.u8()):
                n = r.i16()
                pts = struct.unpack("<%dh" % (2 * n), r.take(4 * n))
                rings.append(tuple(zip(pts[0::2], pts[1::2])))
            props = {}
            for _ in range(r.u8()):
                k = strings[r.i16()]
                props[k] = strings[r.i16()]
            features.append((gtype, rings, props))
        cells.append((cx, cy, features))
    header = dict(version=version, cell_squares=cell_squares, width=width, height=height,
                  strings=len(strings), slots=slots, trailing_bytes=len(r.data) - r.pos)
    return header, cells


def read_xml(path):
    cells = []
    root_attrs = None
    for event, elem in ET.iterparse(path, events=("start", "end")):
        if event == "start" and root_attrs is None:
            root_attrs = (elem.tag, dict(elem.attrib))
        if event != "end" or elem.tag != "cell":
            continue
        features = []
        for f in elem.findall("feature"):
            geoms = f.findall("geometry")
            g = geoms[0]
            rings = [tuple((int(p.get("x")), int(p.get("y"))) for p in c.findall("point"))
                     for c in g.findall("coordinates")]
            props = {p.get("name"): p.get("value") for p in f.findall("properties/property")}
            features.append((g.get("type"), rings, props))
        cells.append((int(elem.get("x")), int(elem.get("y")), features))
        elem.clear()
    return root_attrs, cells


def infer_xml_cell_squares(cells):
    biggest = max(max(abs(v) for ring in f[1] for p in ring for v in p)
                  for _, _, fs in cells for f in fs if any(f[1]))
    return 300 if biggest > BIN_CELL_SQUARES else BIN_CELL_SQUARES


def world_key(cx, cy, cell_squares, feature):
    gtype, rings, props = feature
    ox, oy = cx * cell_squares, cy * cell_squares
    world_rings = tuple(tuple((x + ox, y + oy) for x, y in ring) for ring in rings)
    return (gtype, world_rings, tuple(sorted(props.items())))


def cells_overlapped(key):
    pts = [p for ring in key[1] for p in ring]
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    s = BIN_CELL_SQUARES
    return (max(xs) // s - min(xs) // s + 1) * (max(ys) // s - min(ys) // s + 1)


def summarise(name, cells):
    feats = [f for _, _, fs in cells for f in fs]
    rings = sum(len(f[1]) for f in feats)
    points = sum(len(r) for f in feats for r in f[1])
    keys = collections.Counter(k for f in feats for k in f[2])
    types = collections.Counter(f[0] for f in feats)
    pairs = collections.Counter((k, v) for f in feats for k, v in f[2].items())
    print("%s: cells=%d features=%d rings=%d points=%d" % (name, len(cells), len(feats), rings, points))
    print("  geometry types:", dict(types))
    print("  property keys (%d):" % len(keys), dict(keys))
    print("  distinct key=value pairs:", len(pairs))
    print("  max rings/feature=%d max points/ring=%d max props/feature=%d" % (
        max(len(f[1]) for f in feats), max(len(r) for f in feats for r in f[1]),
        max(len(f[2]) for f in feats)))
    xs = [c[0] for c in cells]
    ys = [c[1] for c in cells]
    print("  cell range x %d..%d y %d..%d" % (min(xs), max(xs), min(ys), max(ys)))
    return feats


def compare(bin_path, xml_path):
    header, bcells = read_binary(bin_path)
    print("binary header:", header)
    root, xcells = read_xml(xml_path)
    print("xml root:", root)
    summarise("binary", bcells)
    summarise("xml", xcells)
    xml_squares = infer_xml_cell_squares(xcells)
    print("xml cell size inferred: %d squares" % xml_squares)

    bin_world = collections.Counter(world_key(cx, cy, header["cell_squares"], f)
                                    for cx, cy, fs in bcells for f in fs)
    xml_world = collections.Counter(world_key(cx, cy, xml_squares, f)
                                    for cx, cy, fs in xcells for f in fs)
    bin_cells_ok = all(fs for _, _, fs in bcells)
    expected = collections.Counter()
    for key, n in xml_world.items():
        expected[key] += n * cells_overlapped(key)
    only_bin = bin_world - expected
    only_xml = expected - bin_world
    print("distinct world features: binary=%d xml=%d" % (len(bin_world), len(xml_world)))
    print("binary feature copies expected from xml bbox/256 rule=%d actual=%d" % (
        sum(expected.values()), sum(bin_world.values())))
    print("mismatches: only-in-binary=%d only-in-xml=%d; every binary cell non-empty=%s" % (
        sum(only_bin.values()), sum(only_xml.values()), bin_cells_ok))
    # every binary copy of a feature sits in a cell its bounding box overlaps
    misplaced = 0
    for cx, cy, fs in bcells:
        for f in fs:
            pts = [p for r in f[1] for p in r]
            if not (min(p[0] for p in pts) // 256 <= 0 <= max(p[0] for p in pts) // 256 and
                    min(p[1] for p in pts) // 256 <= 0 <= max(p[1] for p in pts) // 256):
                misplaced += 1
    print("binary features whose bbox misses their own cell:", misplaced)
    agree = not only_bin and not only_xml
    print("AGREE" if agree else "DISAGREE")
    return agree


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else \
        "/home/user/Desktop/horse/pzr/.local/oracle-install/media/maps/Muldraugh, KY"
    stem = sys.argv[2] if len(sys.argv) > 2 else "worldmap"
    ok = compare("%s/%s.xml.bin" % (folder, stem), "%s/%s.xml" % (folder, stem))
    sys.exit(0 if ok else 1)
