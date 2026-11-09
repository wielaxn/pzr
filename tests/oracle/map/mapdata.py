#!/usr/bin/env python3
"""Reads the stock world map vector files (binary form) of a map folder as polygons in world squares and rasterises them by style class.

Written for this project (spec/map/map-data.md rules D1 to D6). Used by the map checkers to pick probe points whose expected colour is known.
The binary form is described in spec/data/map-extras.md V2: little-endian, cells of 256 squares, points relative to the cell corner.
"""
import collections
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzmap_worldmap as w  # noqa: E402

MAP_FOLDER = ROOT / ".local" / "oracle-install" / "media" / "maps" / "Muldraugh, KY"
CELL = 256


def load(stem="worldmap", folder=MAP_FOLDER):
    """[(geometry type, [ring of (x, y) in world squares], properties)] for every feature of the file, with the cell of each."""
    header, cells = w.read_binary(str(folder / f"{stem}.xml.bin"))
    out = []
    for cx, cy, features in cells:
        for gtype, rings, props in features:
            world = [[(cx * CELL + x, cy * CELL + y) for x, y in ring] for ring in rings]
            out.append((gtype, world, props, (cx, cy)))
    return header, out


def classify(props):
    """The stock style layer a polygon feature falls in (first matching key of the default layer list), or None."""
    if props.get("natural") == "forest":
        return "forest"
    if props.get("water") == "river":
        return "water"
    h = props.get("highway")
    if h in ("trail", "tertiary", "secondary", "primary"):
        return "road-" + h
    if "railway" in props:
        return "railway"
    b = props.get("building")
    if b:
        return "building-" + b if b != "yes" else "building"
    return None


def bbox(ring):
    xs = [p[0] for p in ring]
    ys = [p[1] for p in ring]
    return min(xs), min(ys), max(xs), max(ys)


class Index:
    """The polygon features bucketed by style class with their bounding boxes, for fast window rasterising."""

    def __init__(self, feats):
        import numpy as np
        self.by_class = collections.defaultdict(list)
        for g, rings, props, cell in feats:
            if g != "Polygon" or not rings:
                continue
            name = classify(props)
            if name:
                self.by_class[name].append((bbox(rings[0]), rings, props))
        self.boxes = {n: np.array([b for b, r, p in lst]) for n, lst in self.by_class.items()}


def raster(index, x0, y0, x1, y1, order):
    """A grid of the topmost class number (1 + position in `order`; 0 is none) per square of the window, polygons filled with their holes."""
    import numpy as np
    from PIL import Image, ImageDraw
    img = Image.new("L", (x1 - x0, y1 - y0), 0)
    names = list(order)
    for idx, name in enumerate(names, start=1):
        if name not in index.by_class:
            continue
        bx = index.boxes[name]
        hit = np.nonzero((bx[:, 2] >= x0) & (bx[:, 0] < x1) & (bx[:, 3] >= y0) & (bx[:, 1] < y1))[0]
        if len(hit) == 0:
            continue
        layer = Image.new("L", img.size, 0)
        dr = ImageDraw.Draw(layer)
        for k in hit:
            _, rings, _ = index.by_class[name][k]
            dr.polygon([(x - x0, y - y0) for x, y in rings[0]], fill=255)
            for hole in rings[1:]:
                dr.polygon([(x - x0, y - y0) for x, y in hole], fill=0)
        img.paste(Image.eval(layer, lambda v, i=idx: i if v else 0), mask=layer)
    return img, names


STYLE_ORDER = ["forest", "water", "road-trail", "road-tertiary", "road-secondary", "road-primary", "railway", "building",
               "building-Residential", "building-CommunityServices", "building-Hospitality", "building-Industrial", "building-Medical",
               "building-RestaurantsAndEntertainment", "building-RetailAndCommercial"]


def load_all(folder=MAP_FOLDER):
    """Main and forest files together (the forest file first, as the stock Lua adds them)."""
    feats = []
    for stem in ("worldmap-forest", "worldmap"):
        feats += load(stem, folder)[1]
    return feats


def best_probe(index, name, tries=40, radii=(40, 30, 20, 14, 10, 7, 5, 3, 2, 1)):
    """A point deep inside one polygon of the class where nothing of a higher class lies within the same radius: (radius, x, y)."""
    import numpy as np
    from PIL import Image, ImageFilter
    lst = sorted(index.by_class.get(name, []), key=lambda t: -((t[0][2] - t[0][0]) * (t[0][3] - t[0][1])))
    best = None
    for (bx0, by0, bx1, by1), rings, props in lst[:tries]:
        pad = 4
        x0, y0, x1, y1 = bx0 - pad, by0 - pad, bx1 + pad, by1 + pad
        if x1 - x0 > 1200 or y1 - y0 > 1200:
            continue
        img, names = raster(index, x0, y0, x1, y1, STYLE_ORDER)
        m = np.array(img) == (names.index(name) + 1)
        for r in radii:
            if best is not None and r <= best[0]:
                break
            e = np.array(Image.fromarray((m * 255).astype("uint8")).filter(ImageFilter.MinFilter(2 * r + 1))) > 0
            if e.any():
                ys, xs = np.nonzero(e)
                k = len(xs) // 2
                best = (r, x0 + int(xs[k]), y0 + int(ys[k]))
                break
    return best
