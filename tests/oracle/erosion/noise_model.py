"""Reference model of the erosion numbers that depend only on position, for checking against oracle dumps.

Not engine code: a spec-writer check that the position-fixed numbers (the layered value noise of a square, the soil class of
a chunk, the 90 by 90 draw table) can be reproduced without the original. The permutation is the public 256 number table of
Ken Perlin's reference implementation of improved noise (public domain); the seeds and layer settings are read from
`.local/golden/erosion/tables.jsonl` (an oracle dump), never typed here. 32-bit float arithmetic is emulated with numpy
because the oracle's values are 32-bit floats and a floor of a product can fall either side of an integer.
"""
import json
import math
from pathlib import Path

import numpy as np

F32 = np.float32
ROOT = Path(__file__).resolve().parents[3]
TABLES = ROOT / ".local" / "golden" / "erosion" / "tables.jsonl"

# Ken Perlin's reference permutation (public domain, "Improved Noise", 2002).
PERLIN = [151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69, 142, 8, 99, 37, 240, 21, 10, 23,
          190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174,
          20, 125, 136, 171, 168, 68, 175, 74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230,
          220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76, 132, 187, 208, 89, 18, 169,
          200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173, 186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147,
          118, 126, 255, 82, 85, 212, 207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44,
          154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104,
          218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162, 241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214,
          31, 181, 199, 106, 157, 184, 84, 204, 176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72,
          243, 141, 128, 195, 78, 66, 215, 61, 156, 180]


def load_tables(path=TABLES):
    """seeds, layer settings (freq, amp per noise and layer), the soil table and the draw table, from the oracle dump."""
    seeds, layers, soil, magic = {}, {}, [], []
    for line in open(path):
        d = json.loads(line)
        if d["kind"] == "seeds":
            seeds = {k: v for k, v in d.items() if k != "kind"}
        elif d["kind"] == "layer":
            layers.setdefault(d["noise"], []).append((d["freq"], d["amp"], d["p"]))
        elif d["kind"] == "soiltab":
            soil.append(d["v"])
        elif d["kind"] == "magic":
            magic.extend(d["v"])
    return seeds, layers, soil, magic


def layer_table(seed):
    """The 512 entry lookup of a layer: the permutation rotated by the seed (mod 256), repeated twice."""
    seed = seed % 256
    p = [0] * 512
    for i in range(256):
        ii = (seed + i) % 256
        p[ii] = PERLIN[i]
        p[256 + ii] = p[ii]
    return p


def fade(t):
    t = F32(t)
    return F32(t * t * t * F32(t * F32(F32(t * F32(6.0)) - F32(15.0)) + F32(10.0)))


def lerp(t, a, b):
    return F32(F32(a) + F32(t) * F32(F32(b) - F32(a)))


def lattice_noise(ox, oy, p):
    ox, oy = F32(ox), F32(oy)
    x = int(math.floor(float(ox) - math.floor(float(ox) / 255.0) * 255.0))
    y = int(math.floor(float(oy) - math.floor(float(oy) / 255.0) * 255.0))
    fx = fade(F32(ox - F32(math.floor(float(ox)))))
    fy = fade(F32(oy - F32(math.floor(float(oy)))))
    aa, ab = p[x] + y, p[x] + y + 1
    ba, bb = p[x + 1] + y, p[x + 1] + y + 1
    return lerp(fy, lerp(fx, PERLIN[p[aa]], PERLIN[p[ba]]), lerp(fx, PERLIN[p[ab]], PERLIN[p[bb]]))


class Layered:
    def __init__(self, layers):
        """layers: list of (seed, freq, amp)."""
        self.layers = [(layer_table(s), F32(f), F32(a)) for s, f, a in layers]

    def at(self, x, y):
        fn, total = F32(0.0), F32(0.0)
        for p, freq, amp in self.layers:
            total = F32(total + amp)
            fn = F32(fn + F32(lattice_noise(F32(F32(x) * freq), F32(F32(y) * freq), p) * amp))
        return F32(F32(fn / total) / F32(255.0))


def build(seeds, layers):
    """The four noises by the seeds the oracle reports and the freq and amp it reports for each layer."""
    out = {}
    for noise, key in (("noiseMain", "seedMain"), ("noiseMoisture", "seedMoisture"), ("noiseMinerals", "seedMinerals"), ("noiseKudzu", "seedKudzu")):
        out[noise] = Layered([(seeds[f"{key}{i}"], layers[noise][i][0], layers[noise][i][1]) for i in range(3)])
    return out


def square_noise(noises, x, y):
    """The noise of a square: float and the whole number 0 to 100 used by the rules."""
    v = noises["noiseMain"].at(F32(F32(x) / F32(10.0)), F32(F32(y) / F32(10.0)))
    return v, int(math.floor(float(F32(v * F32(100.0)))))


def chunk_soil(noises, soil_table, wx, wy):
    """The soil class of a chunk (0 to 11): two noises at the chunk number over 5, bins of a tenth, looked up in the table."""
    nx, ny = F32(F32(wx) / F32(5.0)), F32(F32(wy) / F32(5.0))
    moisture, minerals = noises["noiseMoisture"].at(nx, ny), noises["noiseMinerals"].at(nx, ny)
    moi = int(math.floor(float(F32(moisture * F32(10.0))))) if moisture < 1 else 9
    mnr = int(math.floor(float(F32(minerals * F32(10.0))))) if minerals < 1 else 9
    return soil_table[moi][mnr] - 1, moisture, minerals


# ---- season calendar -------------------------------------------------------------------------------------------------
import datetime  # noqa: E402

SEASON_SEEDS = (64, 128, 255)          # the oracle reports them (tables.jsonl, kind season_seeds)
SEASON_LAYERS = ((8.0, 2.0), (6.0, 4.0), (4.0, 6.0))   # freq, amp per layer (tables.jsonl, kind season_layer)
WINTER, SPRING, SUMMER, AUTUMN = 5, 1, 2, 4


def season_noise():
    return Layered([(s, f, a) for s, (f, a) in zip(SEASON_SEEDS, SEASON_LAYERS)])


def year_boundaries(noise, year, temp_min, temp_max):
    """Dates of one year: winter start and end (around 22 December) and summer start and end (around 22 June)."""
    winter_mod = 0.05 * -temp_min if temp_min < 0 else 0.02 * -temp_min
    summer_mod = 0.05 * temp_max if temp_max < 0 else 0.02 * temp_max

    def days(mod, a, b):
        left = math.floor(float(F32(F32(40.0) + F32(F32(40.0) * F32(mod)) + F32(F32(20.0) * noise.at(a, b)))))
        return left

    w_s = days(winter_mod, F32(64 + year), F32(64.0))
    w_e = days(winter_mod, F32(64.0), F32(64 + year))
    s_s = days(summer_mod, F32(128 + year), F32(128.0))
    s_e = days(summer_mod, F32(128.0), F32(128 + year))
    dec22, jun22 = datetime.date(year, 12, 22), datetime.date(year, 6, 22)
    one = datetime.timedelta
    return {"winter_start": dec22 - one(days=w_s), "winter_end": dec22 + one(days=w_e),
            "summer_start": jun22 - one(days=s_s), "summer_end": jun22 + one(days=s_e)}


def season_of(noise, day, temp_min, temp_max):
    """(season id, first day of that season, first day of the next one) for a calendar date."""
    prev, cur = year_boundaries(noise, day.year - 1, temp_min, temp_max), year_boundaries(noise, day.year, temp_min, temp_max)
    if day < prev["winter_end"]:
        return WINTER, prev["winter_start"], prev["winter_end"]
    if day < cur["summer_start"]:
        return SPRING, prev["winter_end"], cur["summer_start"]
    if day < cur["summer_end"]:
        return SUMMER, cur["summer_start"], cur["summer_end"]
    if day < cur["winter_start"]:
        return AUTUMN, cur["summer_end"], cur["winter_start"]
    return WINTER, cur["winter_start"], cur["winter_end"]
