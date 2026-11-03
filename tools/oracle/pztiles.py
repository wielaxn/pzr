#!/usr/bin/env python3
"""Reference reader for the tile definition files (`media/tile_definitions/*.tiles` and their `.tiles.txt` twins),
written from spec/data/tile-definitions.md. It exists so oracle tools can read the install's tile definitions; it
is NOT the engine's parser and does not replace the spec. Python 3.11+, standard library only.

    python3 tools/oracle/pztiles.py [DIR]      counts per file and a binary/text agreement check
"""
import struct
import sys
from pathlib import Path

MAGIC = b"tdef"


class TileDefError(ValueError):
    pass


def read_binary(path):
    """Return (version, tilesets). A tileset is a dict: name, image, width, height, number, tiles (list of lists
    of (key, value) pairs, both as stored, untrimmed). Strings are bytes up to a line feed, read as Latin-1."""
    data = Path(path).read_bytes()
    pos = 0

    def read_int():
        nonlocal pos
        if pos + 4 > len(data):
            raise TileDefError("end of file inside a number")
        value = struct.unpack_from("<i", data, pos)[0]
        pos += 4
        return value

    def read_text():
        nonlocal pos
        end = data.find(b"\n", pos)
        if end < 0:
            end = len(data)
        raw = data[pos:end]
        if b"\r" in raw:
            raise TileDefError("carriage return in a string")
        pos = end + 1
        return raw.decode("latin-1")

    if data[:4] != MAGIC:
        raise TileDefError("not a tile definition file")
    pos = 4
    version = read_int()
    count = read_int()
    tilesets = []
    for _ in range(count):
        name = read_text()
        image = read_text()
        width, height, number, n_tiles = read_int(), read_int(), read_int(), read_int()
        tiles = []
        for _ in range(n_tiles):
            n_props = read_int()
            tiles.append([(read_text(), read_text()) for _ in range(n_props)])
        tilesets.append({"name": name, "image": image, "width": width, "height": height, "number": number,
                         "tiles": tiles})
    return version, tilesets


def read_text_twin(path):
    """The `.tiles.txt` form: tilesets with file, size, id and tile blocks keyed by xy. Lines starting with // are
    comments. Returns a list of dicts: file, size, id, tiles {(x, y): [(key, value)]}."""
    sets, current, tile, xy = [], None, None, None
    for line in Path(path).read_text(encoding="latin-1").splitlines():
        text = line.strip()
        if not text or text.startswith("//") or text == "{":
            continue
        if text == "tileset":
            current = {"tiles": {}}
            sets.append(current)
        elif text == "tile":
            tile = []
        elif text == "}":
            if tile is not None:
                current["tiles"][xy] = tile
                tile = None
        elif "=" in text and current is not None:
            key, value = (part.strip() for part in text.split("=", 1))
            if tile is None:
                current[key] = value
            elif key == "xy":
                xy = tuple(int(v) for v in value.split(","))
            else:
                tile.append((key, value))
    return sets


def agree(binary_sets, text_sets):
    """Number of tilesets whose text twin differs from the binary file (names, numbers, sizes, tile properties)."""
    differences = 0
    if len(binary_sets) != len(text_sets):
        return abs(len(binary_sets) - len(text_sets))
    for b, t in zip(binary_sets, text_sets):
        if b["name"].strip() != t.get("file") or str(b["number"]) != t.get("id") \
                or f"{b['width']},{b['height']}" != t.get("size"):
            differences += 1
            continue
        for index, props in enumerate(b["tiles"]):
            xy = (index % b["width"], index // b["width"])
            if [(k.strip(), v.strip()) for k, v in props] != t["tiles"].get(xy, []):
                differences += 1
                break
    return differences


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else None
    if folder is None:
        import tomllib
        root = Path(__file__).resolve().parents[2]
        cfg = tomllib.loads((root / ".local" / "config.toml").read_text())
        folder = Path(cfg["install"]["oracle"]) / "media" / "tile_definitions"
    for path in sorted(folder.glob("*.tiles")):
        version, sets = read_binary(path)
        tiles = sum(len(s["tiles"]) for s in sets)
        pairs = sum(len(t) for s in sets for t in s["tiles"])
        twin = path.with_name(path.name + ".txt")
        diff = agree(sets, read_text_twin(twin)) if twin.exists() else "no twin"
        print(f"{path.name}: version {version}, {len(sets)} tilesets, {tiles} tiles, {pairs} pairs, "
              f"text twin differences {diff}")


if __name__ == "__main__":
    main()
