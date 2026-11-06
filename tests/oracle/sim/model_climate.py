"""Model of the climate rules C1 to C5 of spec/sim/calendar-climate.md: the natural climate channels as functions of the world age, the day's season
values and the world's four noise offsets. Written from the spec's rules."""
import math
from simplex_perm import PERM

F2 = 0.5 * (math.sqrt(3.0) - 1.0)
G2 = (3.0 - math.sqrt(3.0)) / 6.0
GRAD3 = [(1, 1), (-1, 1), (1, -1), (-1, -1), (1, 0), (-1, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (0, 1), (0, -1)]       # x and y parts of the 12 gradients
PERM512 = PERM + PERM
AIR_NOISE_PERIOD = {1: 300.0, 2: 240.0, 3: 166.0, 4: 145.0, 5: 120.0}         # sandbox Rain option -> hours per unit of noise


def noise(xin, yin):
    s = (xin + yin) * F2
    i, j = math.floor(xin + s), math.floor(yin + s)
    t = (i + j) * G2
    x0, y0 = xin - (i - t), yin - (j - t)
    i1, j1 = (1, 0) if x0 > y0 else (0, 1)
    x1, y1 = x0 - i1 + G2, y0 - j1 + G2
    x2, y2 = x0 - 1.0 + 2.0 * G2, y0 - 1.0 + 2.0 * G2
    ii, jj = i & 255, j & 255
    gi = [PERM512[ii + PERM512[jj]] % 12, PERM512[ii + i1 + PERM512[jj + j1]] % 12, PERM512[ii + 1 + PERM512[jj + 1]] % 12]
    total = 0.0
    for (x, y), g in zip(((x0, y0), (x1, y1), (x2, y2)), gi):
        t = 0.5 - x * x - y * y
        if t >= 0.0:
            t *= t
            total += t * t * (GRAD3[g][0] * x + GRAD3[g][1] * y)
    return 70.0 * total


def clerp(t, a, b):
    t2 = (1.0 - math.cos(t * math.pi)) / 2.0
    return a * (1.0 - t2) + b * t2


def clamp01(v): return max(0.0, min(1.0, v))


def time_lerp_hours(cur, lo, hi):
    """A rise from 0 to 1 over the first half of the span from lo to hi hours and a fall back over the second half (cosine shaped), 0 outside; the span may wrap midnight."""
    cur, lo, hi = (max(0.0, min(1.0, x / 24.0)) for x in (cur, lo, hi))
    if lo <= hi:
        if cur < lo or cur > hi: return 0.0
        c, length = cur - lo, hi - lo
    else:
        if cur < lo and cur > hi: return 0.0
        offset = 1.0 - lo
        c = cur - lo if cur >= lo else cur + offset
        length = hi + offset
    mid = length * 0.5
    return clerp(c / mid, 0.0, 1.0) if c < mid else clerp((c - mid) / mid, 1.0, 0.0)
