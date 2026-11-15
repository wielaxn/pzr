"""Model of the snow cover of the ground (weather-draw WD10): which squares carry a full snow tile for a snow target 0 to 100, from the layered noise of the
winter ground. Written from the spec's rules; the checker is analyze_wx.py snow."""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "sim"))
from simplex_perm import PERM  # noqa: E402  (the 256-value permutation of the noise: the same table)

LAYERS = [(16, 0.5, 3.0), (32, 2.0, 5.0), (64, 5.0, 8.0)]      # seed, frequency, weight of the three layers


def _layer_table(seed):
    p = [0] * 512
    seed = int(math.floor(seed - math.floor(seed / 256.0) * 256.0))
    for i in range(256):
        ii = (seed + i) % 256
        p[ii] = PERM[i]
        p[256 + ii] = p[ii]
    return p


TABLES = [_layer_table(s) for s, _, _ in LAYERS]


def _fade(t):
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0)


def _lerp(t, a, b):
    return a + t * (b - a)


def _noise(x, y, p):
    xi = int(math.floor(x - math.floor(x / 255.0) * 255.0))
    yi = int(math.floor(y - math.floor(y / 255.0) * 255.0))
    fx = _fade(x - math.floor(x))
    fy = _fade(y - math.floor(y))
    aa, ab = p[xi] + yi, p[xi] + yi + 1
    ba, bb = p[xi + 1] + yi, p[xi + 1] + yi + 1
    return _lerp(fy, _lerp(fx, PERM[p[aa]], PERM[p[ba]]), _lerp(fx, PERM[p[ab]], PERM[p[bb]]))


def layered(x, y):
    total, weight = 0.0, 0.0
    for (_, freq, amp), p in zip(LAYERS, TABLES):
        weight += amp
        total += _noise(x * freq, y * freq, p) * amp
    return total / weight / 255.0


def square_has_snow(x, y, target):
    """True when the square (world x, y) is a full snow square at the snow target (0 to 100)."""
    return layered((x % 256) / 10.0, (y % 256) / 10.0) <= target / 100.0
