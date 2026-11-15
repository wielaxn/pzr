"""Model of the global light colour of spec/time/weather.md (WP-L): the climate manager's exterior colour from the season colour table (read from the shipped
ClimateMain script of the install at run time, not copied), the hour, the season progress, the cloud tint, the fog and the night. Checked against probe w1 rows."""
import re
from pathlib import Path

import numpy as np

F32 = np.float32
ROOT = Path(__file__).resolve().parents[3]
LUA = ROOT / ".local" / "oracle-install" / "media" / "lua" / "server" / "Climate" / "ClimateMain.lua"
NAMES = {"WARM": 0, "NORMAL": 1, "CLOUDY": 2, "SUMMER": 0, "FALL": 1, "WINTER": 2, "SPRING": 3}


def load_table(path=LUA):
    """{segment: {(temperature kind, season): (r, g, b, a)}} for the exterior colours, segment 'Dawn', 'Day', 'Dusk'; plus night, fog and cloud colours."""
    text = Path(path).read_text()
    table = {"Dawn": {}, "Day": {}, "Dusk": {}}
    for m in re.finditer(r"setSeasonColor(Dawn|Day|Dusk)\((\w+),(\w+),([\d.]+),([\d.]+),([\d.]+),([\d.]+),(true|false)\)", text):
        seg, temp, season, r, g, b, a, ext = m.groups()
        if ext == "true":
            table[seg][(NAMES[temp], NAMES[season])] = tuple(F32(float(v)) for v in (r, g, b, a))
    other = {}
    for m in re.finditer(r"c = _clim:(get\w+)\(\);\s*c:setExterior\(([\d.]+),([\d.]+),([\d.]+),([\d.]+)\);", text):
        other[m.group(1)] = tuple(F32(float(v)) for v in m.groups()[1:])
    return table, other


def interp(a, b, t):
    t = F32(t)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def season_span(season_id, progress):
    """(season from, season to, blend) of the colour tables for the manager's season id (1 spring, 2 summer, 3 summer2, 4 autumn, 5 winter) and its progress."""
    p = F32(progress)
    if season_id == 2:
        return 3, 0, F32(0.5) + p * F32(0.5)
    if season_id == 3:
        return 0, 1, p * F32(0.5)
    if season_id == 4:
        return (0, 1, F32(0.5) + p) if p < 0.5 else (1, 2, p - F32(0.5))
    if season_id == 5:
        return (1, 2, F32(0.5) + p) if p < 0.5 else (2, 3, p - F32(0.5))
    if season_id == 1:
        return (2, 3, F32(0.5) + p) if p < 0.5 else (3, 0, p - F32(0.5))
    return 0, 0, F32(0)


def segment_colour(table, segment, cloudy_t, season_from, season_to, blend, ignore_normal):
    cols = table[segment]
    temp = {}
    for kind in (0, 1, 2):
        if ignore_normal and kind == 1:
            continue
        temp[kind] = interp(cols[(kind, season_from)], cols[(kind, season_to)], blend)
    if not ignore_normal:
        if cloudy_t < 0.5:
            return interp(temp[0], temp[1], F32(cloudy_t) * F32(2))
        return interp(temp[2], temp[1], F32(1) - (F32(cloudy_t) - F32(0.5)) * F32(2))
    return interp(temp[0], temp[2], cloudy_t)


def exterior_colour(table, other, hour, dawn, dusk, noon, season_id, season_progress, air_mass_temperature, wind, night_strength, moon_float, fog,
                    fog_colour_name="getColFogLegacy"):
    """(r, g, b, a) of the global light, exterior, for a natural hour: the order of the manager's own steps."""
    f = F32
    cloudy = f(1) - min(f(1), max(f(0), (f(air_mass_temperature) + f(0.8)) * f(0.625)))
    cloudy = cloudy * f(0.8)
    cloudy = min(f(1), max(f(0), cloudy + f(wind)))
    s_from, s_to, blend = season_span(season_id, season_progress)
    dawn_c = segment_colour(table, "Dawn", cloudy, s_from, s_to, blend, True)
    day_c = segment_colour(table, "Day", cloudy, s_from, s_to, blend, True)
    dusk_c = segment_colour(table, "Dusk", cloudy, s_from, s_to, blend, False)
    time, dawn, dusk, noon = f(hour), f(dawn), f(dusk), f(noon)
    if time < dawn or time > dusk:
        total = f(24) - dusk + dawn
        t = (time - dusk) / total if time > dusk else (f(24) - dusk + time) / total
        col = interp(dusk_c, dawn_c, t)
    elif time < noon + f(2):
        col = interp(dawn_c, day_c, (time - dawn) / (noon + f(2) - dawn))
    else:
        col = interp(day_c, dusk_c, (time - (noon + f(2))) / (dusk - (noon + f(2))))
    if fog > 0:
        col = interp(col, other[fog_colour_name], fog)
    night_c = interp(other["getColNightNoMoon"], other["getColNightMoon"], moon_float)
    return interp(col, night_c, night_strength)
