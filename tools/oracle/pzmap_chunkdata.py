#!/usr/bin/env python3
"""Reference reader for spec/data/map-files.md rules K1, K2 (the collision summary files). Written for this project; not the engine's reader.
Parse every chunkdata_X_Y.bin in a map folder and print histograms.

Layout: u16 big-endian version, then 32x32 chunk records in row order
(chunk y outer, chunk x inner). Each record is one type byte; type 2 is
followed by 64 per-square bytes (square x + 8*y). Other types are uniform.
Standard library only.
"""
import collections
import os
import re
import sys

CHUNKS_PER_CELL = 32
SQUARES_PER_CHUNK = 64
UNIFORM_TYPES = {0: "empty", 1: "solid", 3: "water", 4: "room", 5: "outside-legacy-map (all squares 32)"}
UNIFORM_BITS = {0: 0, 1: 1, 3: 8, 4: 16, 5: 32}
BIT_NAMES = [(1, "solid"), (2, "wallN"), (4, "wallW"), (8, "water"), (16, "room")]


def parse(data):
    version = int.from_bytes(data[0:2], "big")
    pos = 2
    types = []
    squares = []
    for _ in range(CHUNKS_PER_CELL * CHUNKS_PER_CELL):
        kind = data[pos]
        pos += 1
        types.append(kind)
        if kind == 2:
            squares.append(data[pos:pos + SQUARES_PER_CHUNK])
            pos += SQUARES_PER_CHUNK
        elif kind not in UNIFORM_TYPES:
            raise ValueError(f"unknown chunk type {kind} at {pos - 1}")
    return version, types, squares, len(data) - pos


def main():
    folder = sys.argv[1]
    names = sorted(f for f in os.listdir(folder) if re.fullmatch(r"chunkdata_-?\d+_-?\d+\.bin", f))
    versions = collections.Counter()
    types = collections.Counter()
    square_bytes = collections.Counter()
    square_bits = collections.Counter()
    sizes = collections.Counter()
    trailing = collections.Counter()
    regular_with_uniform_content = 0
    cells_all_empty = 0
    for name in names:
        with open(os.path.join(folder, name), "rb") as f:
            data = f.read()
        sizes[len(data)] += 1
        version, chunk_types, squares, rest = parse(data)
        versions[version] += 1
        trailing[rest] += 1
        types.update(chunk_types)
        if all(t == 0 for t in chunk_types):
            cells_all_empty += 1
        for sq in squares:
            if len(set(sq)) == 1 and sq[0] in (0, 1, 8, 16):
                regular_with_uniform_content += 1
            for b in sq:
                square_bytes[b] += 1
                for bit, label in BIT_NAMES:
                    if b & bit:
                        square_bits[label] += 1
                if b & ~0x1F:
                    square_bits["bit 32 (outside legacy map)"] += 1
    total_chunks = sum(types.values())
    print("files:", len(names))
    print("versions:", dict(versions))
    print("trailing bytes after last record:", dict(trailing))
    print("file sizes (top 8):", sizes.most_common(8), "min", min(sizes), "max", max(sizes))
    print("cells with every chunk empty:", cells_all_empty)
    print("chunk types:", {f"{t} ({UNIFORM_TYPES.get(t, 'regular')})": n for t, n in sorted(types.items())},
          "total", total_chunks)
    uniform_squares = sum(n * SQUARES_PER_CHUNK for t, n in types.items() if t != 2)
    print("squares in uniform chunks:", uniform_squares, "squares in regular chunks:", types[2] * SQUARES_PER_CHUNK)
    print("regular chunks whose 64 bytes are all one uniform value:", regular_with_uniform_content)
    print("per-square byte values in regular chunks:", dict(sorted(square_bytes.items())))
    print("per-square bit counts in regular chunks:", dict(square_bits))
    all_bits = collections.Counter(square_bytes)
    for t, n in types.items():
        if t != 2:
            all_bits[UNIFORM_BITS[t]] += n * SQUARES_PER_CHUNK
    print("per-square byte values over the whole map:", dict(sorted(all_bits.items())))


if __name__ == "__main__":
    main()
