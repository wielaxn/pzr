#!/usr/bin/env python3
"""Reference reader for the tile companion files (spec/data/tile-definitions.md, "Companion files"): seams.txt,
seating.txt, spriteModels.txt, tileGeometry.txt, tileDepthTextureAssignments.txt. Own code, stdlib only.
Used by tests/oracle/tiles/check_companion.py and make_companion_probe.py.
"""
import re
from pathlib import Path

MIN_VERSION = {"seams": 1, "seating": 1, "spriteModel": 1, "tileGeometry": 1, "tileDepthTextureAssignments": 1}
MAX_VERSION = {"seams": 1, "seating": 3, "spriteModel": 1, "tileGeometry": 2, "tileDepthTextureAssignments": 1}


def strip_comments(text):
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


class Block:
    def __init__(self, kind):
        self.kind = kind
        self.values = []        # (key, value) in order; value is "" when the entry has no '='
        self.children = []

    def get(self, key):
        for k, v in self.values:
            if k == key:
                return v
        return None


def parse_body(text, pos, block):
    buf = []
    while pos < len(text):
        c = text[pos]
        pos += 1
        if c == "{":
            child = Block("".join(buf).strip().split()[0] if "".join(buf).strip() else "")
            pos = parse_body(text, pos, child)
            block.children.append(child)
            buf = []
        elif c == "}":
            add_entry(block, "".join(buf))
            return pos
        elif c == ",":
            add_entry(block, "".join(buf))
            buf = []
        else:
            buf.append(c)
    add_entry(block, "".join(buf))
    return pos


def add_entry(block, text):
    text = text.strip()
    if not text:
        return
    key, eq, value = text.partition("=")
    block.values.append((key.strip(), value.strip()))


def parse_file(path):
    text = strip_comments(Path(path).read_text(encoding="utf-8", errors="replace"))
    root = Block("")
    parse_body(text, 0, root)
    return root.children[0]


def version_of(top):
    v = top.get("VERSION")
    try:
        return int(v.strip())
    except (TypeError, ValueError):
        return -1


def tiles_sorted(tileset):
    """Tiles are kept ordered by column + 8 row, a new one inserted before the first later one."""
    return sorted(tileset, key=lambda t: t[0] + t[1] * 8)


def xy(text, version_split_x=True):
    parts = text.strip().split("x") if version_split_x else text.strip().split()
    return int(parts[0]), int(parts[1])


def read_seams(path):
    top = parse_file(path)
    out = {}
    for ts in top.children:
        if ts.kind != "tileset":
            continue
        name = ts.get("name")
        for t in ts.children:
            if t.kind != "tile":
                continue
            col, row = xy(t.get("xy"))
            rec = {"E": None, "S": None, "BE": None, "BS": None, "props": None}
            for c in t.children:
                names = [k for k, _ in c.values if k] or None
                if c.kind == "east": rec["E"] = names
                elif c.kind == "south": rec["S"] = names
                elif c.kind == "belowEast": rec["BE"] = names
                elif c.kind == "belowSouth": rec["BS"] = names
                elif c.kind == "properties":
                    rec["props"] = {k: v for k, v in c.values if k} or None
            if any(rec.values()):               # a tile with no joins and no properties is dropped
                out[(name, col, row)] = rec
    return out


def read_seating(path):
    top = parse_file(path)
    version = version_of(top)
    out = {}
    for ts in top.children:
        if ts.kind != "tileset":
            continue
        name = ts.get("name")
        for t in ts.children:
            if t.kind != "tile":
                continue
            col, row = xy(t.get("xy"), version < 3)
            if version == 1:
                col, row = col - 1, row - 1
            positions, props = [], {}
            for c in t.children:
                if c.kind == "position":
                    pid = (c.get("id") or "").strip()
                    if pid:
                        tr = c.get("translate")
                        parts = tr.split("x") if version < 3 else tr.split()
                        scale = (lambda s: float(s)) if version < 3 else (lambda s: int(s) / 10000.0)
                        positions.append((pid, tuple(scale(p) for p in parts[:3])))
                elif c.kind == "properties":
                    props.update({k: v for k, v in c.values if k})
            out[(name, col, row)] = {"positions": positions, "props": props}
    return out


def read_geometry(path):
    top = parse_file(path)
    version = version_of(top)
    out = {}
    for ts in top.children:
        if ts.kind != "tileset":
            continue
        name = ts.get("name")
        for t in ts.children:
            if t.kind != "tile":
                continue
            col, row = xy(t.get("xy"))
            shapes, props = [], None
            for c in t.children:
                if c.kind == "box":
                    shapes.append(("box", c))
                elif c.kind == "cylinder":
                    shapes.append(("cylinder", c))
                elif c.kind == "polygon":
                    shapes.append(("polygon", c))
                elif c.kind == "properties":
                    props = {k: v for k, v in c.values if k} or None
            out[(name, col, row)] = {"shapes": shapes, "props": props, "version": version}
    return out


def read_sprite_models(path):
    top = parse_file(path)
    out = {}
    for ts in top.children:
        if ts.kind != "tileset":
            continue
        name = ts.get("name")
        for t in ts.children:
            if t.kind == "tile":
                col, row = xy(t.get("xy"), False)
                out[(name, col, row)] = dict(t.values)
    return out


def read_depth_assignments(path):
    top = parse_file(path)
    return {k: v for k, v in top.values if k and k != "VERSION"}
