"""Reference for the zombie intensity noise mask (spec/data/map-extras.md, Z13 to Z18): the generator of Java's
`java.util.Random` (public documentation: the class's linear congruential algorithm), the seeded point hash, the
two-layer cell noise of `media/lua/server/Zombies/VoronoiNoise.lua`, and the mask applied to the stored intensity.
Used by tests/oracle/maps/check_z3.py. Python 3.11+, standard library only. Our own code.
"""
import math

MASK48 = (1 << 48) - 1
MULT = 0x5DEECE66D
ADD = 0xB
MASK64 = (1 << 64) - 1


def to_i32(v):
    v &= 0xFFFFFFFF
    return v - (1 << 32) if v & 0x80000000 else v


def to_i64(v):
    v &= MASK64
    return v - (1 << 64) if v & (1 << 63) else v


def string_hash(text):
    """Seed text -> signed 32-bit number: 31 * h + c over the UTF-16 code units (documented for java.lang.String)."""
    h = 0
    units = text.encode("utf-16-le")
    for i in range(0, len(units), 2):
        h = (31 * h + (units[i] | units[i + 1] << 8)) & 0xFFFFFFFF
    return to_i32(h)


class JavaRandom:
    def __init__(self, seed=0):
        self.set_seed(seed)

    def set_seed(self, seed):
        self.seed = (seed ^ MULT) & MASK48

    def next(self, bits):
        self.seed = (self.seed * MULT + ADD) & MASK48
        return to_i32(self.seed >> (48 - bits))

    def next_int(self, bound):
        if bound & -bound == bound:
            return (bound * self.next(31)) >> 31
        while True:
            bits = self.next(31)
            val = bits % bound
            if to_i32(bits - val + (bound - 1)) >= 0:
                return val

    def next_double(self):
        return ((self.next(26) << 27) + self.next(27)) * (1.0 / (1 << 53))


X_PRIME, Y_PRIME = 1619, 31337


def point_hash(seed, x, y):
    """The 32-bit number that seeds the points of the square (x, y) of a layer with the given seed."""
    h = to_i64(seed ^ to_i64(X_PRIME * x))
    h ^= to_i64(Y_PRIME * y)
    h = to_i64(h * h * h * 60493)
    return to_i32((h >> 13) ^ h)


LAYERS = [dict(points=1, scale=12.0, cutoff=0.15), dict(points=1, scale=55.0, cutoff=0.08)]


class Layer:
    """One noise layer: the points of each unit square are drawn once and kept."""

    def __init__(self, seed, points, scale, cutoff):
        self.seed, self.points, self.scale, self.cutoff = seed, points, scale, cutoff
        self.rng = JavaRandom()
        self.sectors = {}

    def sector_points(self, sx, sy):
        found = self.sectors.get((sx, sy))
        if found is None:
            self.rng.set_seed(point_hash(self.seed, sx, sy))
            found = []
            for _ in range(self.points):
                px = self.rng.next_double() + sx
                py = self.rng.next_double() + sy
                found.append((px, py))
            self.sectors[(sx, sy)] = found
        return found

    def value(self, x, y):
        """Second-closest minus closest squared distance from (x, y) to the points of the 3 by 3 squares."""
        ix, iy = math.floor(x), math.floor(y)
        dists = []
        for sx in range(ix - 1, ix + 2):
            for sy in range(iy - 1, iy + 2):
                for px, py in self.sector_points(sx, sy):
                    dists.append((x - px) * (x - px) + (y - py) * (y - py))
        dists.sort()
        return dists[1] - dists[0]

    def cuts(self, chunk_x, chunk_y):
        """True when the chunk (world chunk numbers) is cut by this layer."""
        return self.value(chunk_x / self.scale, chunk_y / self.scale) < self.cutoff


def layers_for(seed_text, table=LAYERS):
    base = string_hash(seed_text)
    return [Layer(base + i, **entry) for i, entry in enumerate(table)]


def cell_mask(layers, cell_x, cell_y):
    """1024 values (index chunk x + 32 chunk y inside the cell): 1 when the stored intensity stays, 0 when it is cut."""
    out = [1] * 1024
    for layer in layers:
        for cy in range(32):
            for cx in range(32):
                if layer.cuts(cx + cell_x * 32, cy + cell_y * 32):
                    out[cx + cy * 32] = 0
    return out
