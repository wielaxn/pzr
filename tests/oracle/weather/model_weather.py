"""Model of the weather rules of spec/time/weather.md (WP1 to WP12): the day's fog roll, the strength of a front, the stage list of a weather period.
Written from the spec's rules; a checker is check_weather.py. The random generator is the one the JDK documents (java.util.Random: a 48-bit linear
congruential generator), the numbers are 32-bit floats where the game's are."""
import datetime
import math
import sys
from pathlib import Path

import numpy as np
from zoneinfo import ZoneInfo

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "sim"))
import model_climate as MC  # noqa: E402

F32 = np.float32
MASK48 = (1 << 48) - 1


class JavaRandom:
    """java.util.Random as the JDK documents it (seeding, next(bits), nextInt(bound), nextFloat)."""

    def __init__(self, seed):
        self.seed = (seed ^ 0x5DEECE66D) & MASK48

    def next_bits(self, bits):
        self.seed = (self.seed * 0x5DEECE66D + 0xB) & MASK48
        value = self.seed >> (48 - bits)
        if value >= 1 << (bits - 1) and bits == 32:
            value -= 1 << 32
        return value

    def next_int(self, bound):
        if bound & -bound == bound:
            return (bound * self.next_bits(31)) >> 31
        while True:
            bits = self.next_bits(31)
            value = bits % bound
            if bits - value + (bound - 1) < (1 << 31):
                return value

    def next_float(self):
        return F32(self.next_bits(24)) / F32(1 << 24)


def day_seed(year, month0, day1, offset_x, offset_y):
    """The per-day seed the game builds from the date and two noise offsets (month 0 to 11, day 1 to 31)."""
    a, b = int(offset_x), int(offset_y)
    y = year - 1990
    return y * 100000 + month0 * day1 * 1234 + y * month0 * 10000 + (b - a) * day1


def fog_of_day(year, month0, day1, offsets, season_mean, dawn, air_sample):
    """(fog today, fog strength before the quality rescale, fog duration in hours); offsets are (A, B, C, D) as the world holds them.
    `air_sample` is the air-mass noise at (world age at the poll + 12 - 48) / P, `season_mean` the day's mean temperature."""
    rnd = JavaRandom(day_seed(year, month0, day1, offsets[2], offsets[3]))
    r = F32(rnd.next_int(1000))
    if not r < F32(200):
        return False, 0.0, 0.0
    duration = F32(4)
    if r < F32(25):
        strength = F32(1)
        duration += F32(2)
    else:
        strength = rnd.next_float()
    mean = F32(season_mean) + F32(air_sample) * F32(8)
    randy = rnd.next_float()
    if mean < 0:
        duration = duration + F32(5) * strength
        duration += F32(8) * randy
    elif mean < 10:
        duration = duration + F32(2.5) * strength
        duration += F32(5) * randy
    elif mean < 20:
        duration = duration + F32(1.5) * strength
        duration += F32(2.5) * randy
    else:
        duration = duration + F32(1) * strength
        duration += F32(1) * randy
    if duration > F32(24) - F32(dawn):
        duration = F32(24) - F32(dawn) - F32(1)
    return True, float(strength), float(duration)


def front_strength(front_type, offset_a, period, age, now_hour, now_minute, year, month0, day1, zone=None):
    """Strength (0 to 1) of the front that ends when the air mass changes sign: the four midday air-mass samples of the days D-3 to D that have the
    old sign, at the climate tick of world age `age` on date D at now_hour:now_minute. `zone` (a zoneinfo name) reproduces the stock's use of the
    host's local time, whose daylight-saving change shortens or lengthens the day by an hour; None is plain 24-hour days."""
    today = datetime.date(year, month0 + 1, day1)
    tz = ZoneInfo(zone) if zone else None
    now_local = datetime.datetime(year, month0 + 1, day1, now_hour, now_minute, tzinfo=tz)
    cache = [-1.0, -1.0]
    max_noise = F32(0)
    strength = F32(0)
    for back in range(3, -1, -1):
        d = today - datetime.timedelta(days=back)
        if tz is None:
            minutes = (d - today).days * 1440 - (now_hour * 60 + now_minute)
        else:
            midnight = datetime.datetime(d.year, d.month, d.day, 0, 0, tzinfo=tz)
            minutes = (midnight.astimezone(datetime.timezone.utc) - now_local.astimezone(datetime.timezone.utc)).total_seconds() / 60.0
        poll_age = age + minutes / 60.0
        airmass = F32(MC.noise(offset_a, (math.floor(poll_age) + 12.0) / period))
        kind = -1 if airmass < 0 else 1
        if kind != front_type:
            continue
        if (front_type == 1 and airmass <= 0) or (front_type == -1 and airmass >= 0):
            strength = F32(0)
            continue
        a = F32(abs(airmass))
        if a > max_noise:
            max_noise = a
        value = F32(0)
        for i in (1, 0):
            if F32(cache[i]) > value:
                value = F32(cache[i])
            if i < 1:
                cache[i + 1] = cache[i]
        cache[0] = a
        if a > value:
            value = a
        strength = value * F32(0.75) + max_noise * F32(0.25)
    return float(strength)


RAIN_TIME_MULTIPLIER_OPTION = {1: 0.5, 2: 0.75, 3: 1.0, 4: 1.25, 5: 1.5}
SEASON_TABLE = {   # season id: (storm chance, tropical chance, base rain-time multiplier)
    1: (75.0, 10.0, 1.25), 2: (60.0, 55.0, 1.0), 3: (75.0, 80.0, 1.15), 4: (100.0, 25.0, 1.35), 5: (10.0, 0.0, 1.0)}


def blizzard_chance(season_id, mean):
    if season_id != 5 or not mean < 5.5:
        return 0.0
    chance = max(0.0, min(85.0, (5.5 - float(mean)) * 3.0)) + 25.0
    if mean < 2.5:
        chance += 55.0
    elif mean < 0.0:
        chance += 75.0
    return min(chance, 95.0)


def make_period(front_type, strength, angle, start_age, year, month0, day1, offsets, season_id, mean, rain_option=3):
    """The stage list [(stage id, duration, start)] of a weather period and its cloud colour name, from the front and the day."""
    rnd = JavaRandom(day_seed(year, month0, day1, offsets[0], offsets[1]))
    s = F32(strength)
    nf = rnd.next_float
    ni = rnd.next_int

    def rf(lo, hi):
        lo, hi = F32(lo), F32(hi)
        return lo if lo == hi else lo + nf() * (hi - lo)

    def rf1(hi):
        return nf() * F32(hi)

    def stage(kind, duration):
        fog = 0.0
        if kind in (3, 11):
            if ni(100) < 33:
                fog = float(F32(0.1) + rf(0, 0.4))
        elif kind == 7:
            fog = float(F32(0.55) + rf(0, 0.2))
        elif kind == 8:
            fog = float(F32(0.6) + rf(0, 0.4))
        return [kind, max(float(F32(duration)), 1.0), fog]

    storm, tropical, mult = SEASON_TABLE[season_id]
    blizz = blizzard_chance(season_id, F32(mean))
    mult = F32(mult)
    rnd_colour = rf(0, 100)
    colour = None
    if season_id == 1:
        colour = "greenish" if rnd_colour < 75 else "blueish"
    elif season_id == 2:
        colour = "greenish" if rnd_colour < 25 else "reddish"
    elif season_id == 3:
        colour = "reddish"
    elif season_id == 4:
        colour = "reddish" if rnd_colour < 50 else ("purplish" if rnd_colour < 75 else "blueish")
    elif season_id == 5:
        colour = "purplish" if rnd_colour < 45 else "blueish"
    mult = mult * F32(RAIN_TIME_MULTIPLIER_OPTION[rain_option])
    stages = []
    if front_type == 1:
        is_b = is_t = is_s = False
        if s > F32(0.75):
            if tropical > 0 and rf(0, 100) < F32(tropical):
                is_t = True
            elif blizz > 0 and rf(0, 100) < F32(blizz):
                is_b = True
        if not is_b and not is_t and s > F32(0.5) and storm > 0 and rf(0, 100) < F32(storm):
            is_s = True
        max_duration = rf(24, 48) * s
        dur = F32(0)
        if is_t:
            stages.append(stage(8, F32(8) + rf(0, F32(16) * s)))
            colour = "tropical"
            if rf(0, 100) < F32(60) * s:
                stages.append(stage(3, F32(5) + rf(0, F32(5) * s)))
            if rf(0, 100) < F32(30) * s:
                stages.append(stage(3, F32(5) + rf(0, F32(5) * s)))
        elif is_b:
            stages.append(stage(7, F32(24) + rf(0, F32(24) * s)))
            colour = "blizzard"
        elif is_s:
            stages.append(stage(3, F32(5) + rf(0, F32(5) * s)))
            for chance, base, span in ((70, 4, 4), (50, 4, 4), (25, 4, 3), (12.5, 4, 2)):
                if rf(0, 100) < F32(chance) * s:
                    stages.append(stage(3, F32(base) + rf(0, F32(span) * s)))
        for st in stages:
            dur = F32(float(dur) + st[1])
        while dur < max_duration:
            pick = ni(10)
            if pick == 0:
                st = stage(5, F32(1) + rf(0, F32(3) * s))
            elif pick in (1, 2, 3):
                st = stage(1, F32(2) + rf(0, F32(4) * s))
            else:
                st = stage(2, F32(2) + rf(0, F32(4) * s))
            dur = F32(float(dur) + st[1])
            stages.append(st)
    else:
        if colour == "reddish":
            colour = "blueish" if rf(0, 100) < 50 else "purplish"
        max_duration = rf(12, 24) * s
        dur = F32(0)
        while dur < max_duration:
            pick = ni(10)
            if pick == 0:
                st = stage(1, F32(2) + rf(0, F32(3) * s))
            elif pick in (1, 2, 3, 4):
                st = stage(6, F32(2) + rf(0, F32(3) * s))
            else:
                st = stage(5, F32(2) + rf(0, F32(3) * s))
            dur = F32(float(dur) + st[1])
            stages.append(st)
    for i in range(len(stages), 1, -1):          # the JDK's shuffle
        j = ni(i)
        stages[i - 1], stages[j] = stages[j], stages[i - 1]
    chance = rf(30, 60)
    out = [stage(0, F32(1) + rf(0, F32(2) * s))]
    for i, st in enumerate(stages):
        out.append(st)
        if i < len(stages) - 1 and rf(0, 100) < chance:
            out.append(stage(4, F32(1) + rf(0, F32(2) * s)))
            out.append(stage(9, F32(1) + rf(0, F32(3) * s)))
            chance = rf(30, 60)
    if out[-1][0] != 9:
        out.append(stage(4, F32(2) + rf(0, F32(3) * s)))
    for st in out:
        st[1] = st[1] * float(mult)
    t = start_age
    result = []
    for kind, duration, fog in out:
        result.append((kind, duration, t, fog))
        t += duration
    return result, colour


def time_lerp_clerp(cur, lo, hi):
    """The cosine hump over [lo, hi] hours (rises over the first half, falls over the second; 0 outside) of the fog roll."""
    return MC.time_lerp_hours(cur, lo, hi)


def fog_intensity(hour, dawn, strength, duration, quality=0):
    """Natural fog channel at `hour` on a fog day: 0 before dawn - 2 and after dawn + duration, else a cosine ramp scaled by the day's strength."""
    fog_val = (0.2 + 0.8 * strength) if quality != 2 else (0.5 + 0.5 * strength)
    if not (fog_val > 0 and dawn - 2.0 < hour < dawn + duration):
        return 0.0
    lerp = time_lerp_clerp(hour, dawn - 2.0, dawn + duration)
    lerp = max(0.0, min(1.0, lerp * (duration / 3.0)))
    return float(MC.clerp(lerp, 0.0, fog_val))


STAGE_SHAPE = {      # stage id: (target strength as a share of the front strength, mid value, end value); values: "target", "next", None
    0: (0.0, None, "next"), 1: (0.5, "target", "next"), 2: (1.0, "target", "target"), 3: (1.0, "target", "target"), 4: (0.25, "target", None),
    5: (0.5, "target", "next"), 6: (0.25, "target", "next"), 7: (None, "target", "target"), 8: (None, "target", "target"), 9: (0.0, "target", "next"),
    11: (1.0, "target", "target")}


def stage_target(kind, front_strength):
    share = STAGE_SHAPE[kind][0]
    return 1.0 if share is None else share * front_strength


def strength_curve(stages, front_strength, age):
    """The period's current strength at world age `age`: a cosine blend through the stage's entry, middle and end values; None outside the period."""
    entry = 0.0
    for i, (kind, duration, start, _fog) in enumerate(stages):
        nxt = stage_target(stages[i + 1][0], front_strength) if i + 1 < len(stages) else 0.0
        target = stage_target(kind, front_strength)
        _share, mid, end = STAGE_SHAPE[kind]
        pick = {"target": target, "next": nxt, None: 0.0}
        end_value = pick[end]
        if start <= age < start + duration:
            t = (age - start) / duration
            if mid is None:
                return float(MC.clerp(t, entry, end_value))
            parab = 2 * t if t < 0.5 else 2 - 2 * t
            return float(MC.clerp(parab, entry, pick[mid]) if t < 0.5 else MC.clerp(parab, end_value, pick[mid]))
        entry = end_value
    return None
