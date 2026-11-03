#!/usr/bin/env python3
"""Reference reader for spec/data/map-extras.md rules Z1 to Z12 (objects.lua, regions.lua, roomtones.lua). Written for this project; not the engine's reader.
Read a map folder's objects.lua (and regions.lua / roomtones.lua) with a small
Lua-table-literal parser, count zones by type and geometry, and check fields.

Usage: zones_reader.py <map folder> [file ...]
Standard library only.
"""
import collections
import os
import re
import sys

TOKEN = re.compile(r"""
    (?P<ws>\s+)
  | (?P<comment>--\[\[.*?\]\]|--[^\n]*)
  | (?P<str>"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')
  | (?P<num>-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?)
  | (?P<name>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<punct>[{}=,;\[\]])
""", re.S | re.X)


def tokenize(text):
    pos = 0
    out = []
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m:
            raise SyntaxError(f"bad char at {pos}: {text[pos:pos+20]!r}")
        kind = m.lastgroup
        val = m.group(kind)
        pos = m.end()
        if kind in ("ws", "comment"):
            continue
        out.append((kind, val))
    return out


class Parser:
    def __init__(self, tokens):
        self.t = tokens
        self.i = 0

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else (None, None)

    def take(self, val=None):
        tok = self.t[self.i]
        if val is not None and tok[1] != val:
            raise SyntaxError(f"expected {val!r} got {tok!r} at token {self.i}")
        self.i += 1
        return tok

    def value(self):
        kind, val = self.peek()
        if val == "{":
            return self.table()
        self.i += 1
        if kind == "str":
            return bytes(val[1:-1], "utf-8").decode("unicode_escape")
        if kind == "num":
            return float(val) if any(c in val for c in ".eE") else int(val)
        if kind == "name":
            return {"true": True, "false": False, "nil": None}.get(val, ("ident", val))
        raise SyntaxError(f"unexpected {val!r}")

    def table(self):
        self.take("{")
        arr, rec = [], {}
        while self.peek()[1] != "}":
            k0, v0 = self.peek()
            if k0 == "name" and self.peek(1)[1] == "=":
                self.i += 2
                rec[v0] = self.value()
            elif v0 == "[":
                self.i += 1
                key = self.value()
                self.take("]")
                self.take("=")
                rec[key] = self.value()
            else:
                arr.append(self.value())
            if self.peek()[1] in (",", ";"):
                self.i += 1
        self.take("}")
        if rec and arr:
            rec["__array"] = arr
            return rec
        return rec if rec else arr

    def chunk(self):
        """Top level: a sequence of `name = value` assignments."""
        out = {}
        while self.i < len(self.t):
            _, name = self.take()
            self.take("=")
            out[name] = self.value()
        return out


def load(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return Parser(tokenize(f.read())).chunk()


# Types the shipped load script ignores (their zones come from the biome maps instead).
ROOMTONE_FILE = False
GRID = None  # (minX, minY, maxX, maxY) in 256-cells, from lotheader names
IGNORED = {"Vegitation", "DeepForest", "Forest", "TownZone", "Farm", "FarmLand", "TrailerPark", "Nav"}
RECT_FIELDS = {"name", "type", "x", "y", "z", "width", "height"}
GEOM_FIELDS = {"name", "type", "z", "geometry", "points"}
OPTIONAL = {"properties", "lineWidth"}


def route(z):
    """Which registration path the shipped load script sends a zone down."""
    t = z.get("type")
    if t in IGNORED:
        return "ignored"
    if t == "Animal":
        return "animal"
    if t == "Basement":
        return "basement-spawn"
    if t == "Mannequin":
        return "mannequin"
    if t == "RoomTone":
        return "roomtone" if ROOMTONE_FILE else "ignored(roomtone in objects.lua)"
    if t == "SpawnOrigin":
        return "spawn-origin"
    if t == "WaterFlow":
        return "water-flow"
    if t == "WaterZone":
        return "water-zone"
    if t in ("Region", "BuildingName"):
        return "plain"
    if "geometry" in z:
        if t in ("Vehicle", "ParkingStall"):
            return "vehicle(geometry)"
        if t == "WorldGen":
            return "worldgen(geometry)"
        return "plain(geometry)"
    if t == "WorldGen":
        return "worldgen"
    if t in ("Vehicle", "ParkingStall"):
        return "vehicle"
    return "plain"


def suspicious(z):
    """Mirror of the load-time sanity test on a rectangle (plain zones only)."""
    if GRID is None or "x" not in z:
        return False
    mnx, mny, mxx, mxy = GRID
    x, y, w, h, lvl = z["x"], z["y"], z["width"], z["height"], z["z"]
    return not (x >= mnx * 256 - 100 and y >= mny * 256 - 100
                and x + w <= (mxx + 1) * 256 + 100 and y + h <= (mxy + 1) * 256 + 100
                and -32 <= lvl <= 31 and w <= 1202 and h <= 1202)


def check(z, problems, idx):
    t = z.get("type")
    keys = set(z)
    geom = "geometry" in z
    need = GEOM_FIELDS if geom else RECT_FIELDS
    missing = need - keys
    extra = keys - need - OPTIONAL
    if missing:
        problems[f"missing {sorted(missing)} ({'geom' if geom else 'rect'})"] += 1
    if extra:
        problems[f"extra keys {sorted(extra)}"] += 1
    for k in ("x", "y", "z", "width", "height"):
        if k in z and not isinstance(z[k], int):
            problems[f"non-int {k}"] += 1
    if geom:
        pts = z.get("points", [])
        if len(pts) % 2:
            problems["odd point count"] += 1
        if not all(isinstance(p, int) for p in pts):
            problems["non-int point"] += 1
        if z["geometry"] == "polyline" and "lineWidth" not in z:
            problems[f"polyline without lineWidth ({t})"] += 1
        if z["geometry"] != "polyline" and "lineWidth" in z:
            problems["lineWidth on non-polyline"] += 1
    else:
        if z.get("width", 1) <= 0 or z.get("height", 1) <= 0:
            problems[f"non-positive size ({t})"] += 1
        if z.get("width", 0) > 1202 or z.get("height", 0) > 1202:
            problems["size over 1202 (rejected as suspicious)"] += 1
    if route(z) == "plain" and suspicious(z):
        problems[f"plain zone rejected as suspicious ({t})"] += 1
    if not isinstance(z.get("lineWidth", 0), int):
        problems["non-int lineWidth"] += 1
    if geom and z["points"][:2] == z["points"][-2:]:
        problems[f"closed ring (first==last point) {z['geometry']}"] += 1
    if not (-32 <= z.get("z", 0) <= 31):
        problems["z outside -32..31 (rejected as suspicious)"] += 1


def report(path):
    data = load(path)
    print(f"== {path}")
    print("top-level names:", {k: type(v).__name__ for k, v in data.items()})
    zones = next(v for v in data.values() if isinstance(v, list))
    print("zones:", len(zones))
    by_type = collections.Counter()
    by_geom = collections.Counter()
    by_route = collections.Counter()
    props = collections.defaultdict(collections.Counter)
    prop_vals = collections.defaultdict(collections.Counter)
    names = collections.defaultdict(collections.Counter)
    zlev = collections.Counter()
    problems = collections.Counter()
    line_widths = collections.Counter()
    npoints = collections.Counter()
    dup = collections.Counter()
    for i, z in enumerate(zones):
        t = z.get("type")
        g = z.get("geometry", "rect")
        by_type[t] += 1
        by_geom[(t, g)] += 1
        by_route[route(z)] += 1
        zlev[z.get("z")] += 1
        names[t][z.get("name")] += 1
        check(z, problems, i)
        if "lineWidth" in z:
            line_widths[z["lineWidth"]] += 1
        if "points" in z:
            npoints[len(z["points"]) // 2] += 1
        for k, v in (z.get("properties") or {}).items():
            props[t][k] += 1
            if not isinstance(v, (int, float)) or k in ("WaterDirection", "Rocks"):
                prop_vals[(t, k)][str(v)[:40]] += 1
        if g == "rect" and t in ("Vehicle", "ParkingStall"):
            dup[(z["x"], z["y"], z["width"], z["height"])] += 1
    print("\nby type and geometry:")
    for (t, g), n in sorted(by_geom.items(), key=lambda kv: (-by_type[kv[0][0]], kv[0])):
        print(f"  {t!r:16} {g:9} {n}")
    print("\nby load route:", dict(by_route.most_common()))
    print("z levels:", dict(sorted(zlev.items(), key=lambda kv: kv[0])))
    print("polyline lineWidth:", dict(line_widths.most_common()))
    if npoints:
        print("points per geometry: min", min(npoints), "max", max(npoints))
    print("\nproperty keys by type:")
    for t, c in props.items():
        print(f"  {t}: {dict(c)}")
    print("\nnon-numeric property values (top 12 each):")
    for (t, k), c in prop_vals.items():
        print(f"  {t}.{k}: {len(c)} distinct; {dict(c.most_common(12))}")
    print("\nnames by type (top 15):")
    for t, c in names.items():
        print(f"  {t}: {len(c)} distinct; {dict(c.most_common(15))}")
    print("\nfield problems:", dict(problems) or "none")
    dups = sum(n - 1 for n in dup.values() if n > 1)
    print("duplicate rectangular vehicle zones (same x,y,w,h; later ones dropped):", dups)
    return zones


def main():
    global ROOMTONE_FILE, GRID
    folder = sys.argv[1]
    cells = [tuple(map(int, m.groups())) for f in os.listdir(folder)
             for m in [re.fullmatch(r"(-?\d+)_(-?\d+)\.lotheader", f)] if m]
    if cells:
        GRID = (min(c[0] for c in cells), min(c[1] for c in cells),
                max(c[0] for c in cells), max(c[1] for c in cells))
        print("lotheader cells:", len(cells), "grid (minX,minY,maxX,maxY):", GRID)
    files = sys.argv[2:] or ["objects.lua", "regions.lua", "roomtones.lua"]
    for f in files:
        p = os.path.join(folder, f)
        if os.path.exists(p):
            ROOMTONE_FILE = f == "roomtones.lua"
            report(p)
            print()


if __name__ == "__main__":
    main()
