#!/usr/bin/env python3
"""Simulates the weather generator of spec/time/weather.md (WP1 to WP9) over many random worlds, to get the distributions the oracle cannot give in few worlds:
which fronts come, how strong they are, which stages, how long, how much of the time it rains. The dates' season values come from the stock's own rows
(the season table does not depend on the world: 0 differences in 101,568 repeated day samples), the generator is the model that equals the stock's
705 periods; the hourly precipitation uses the stage curve and the noise of WP6. Output: a JSON file of per-world summaries.
  python3 tests/oracle/weather/sim_weather.py --worlds 200 --out .local/weather_sim.json [--rain 3]"""
import argparse
import json
import math
import random
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_weather as C  # noqa: E402
import model_climate as MC  # noqa: E402
import model_weather as W  # noqa: E402


def season_table(run_ids):
    table = {}
    for rid in run_ids:
        for r in C.load(rid):
            if r.get("tag") == "h":
                table[(r["y"], r["mo"], r["d"])] = (r["season"], r["mean"], r["dawn"])
    return table


def date_of_age(start_date, start_age, age):
    """Calendar date (year, month0, day0) of world age `age`; days begin at world age 17 (midnight) + 24 n."""
    import datetime
    midnight0 = start_age - 9.0                       # the world starts at 09:00
    days = math.floor((age - midnight0) / 24.0)
    d = datetime.date(*start_date) + datetime.timedelta(days=days)
    hour = (age - midnight0) - 24.0 * days
    return (d.year, d.month - 1, d.day - 1), hour


def simulate(offsets, table, rain_option=3, days=1100, start_date=(1993, 7, 9), start_age=2.0057):
    A, B, Cc, D = offsets
    P = MC.AIR_NOISE_PERIOD[rain_option]
    front, busy_until = 0, -1.0
    periods = []
    hours = []                                         # (precipitation, is storm, is snow-capable) per hour while a period runs
    age = start_age
    running = None
    for k in range(1, days * 24):
        age = start_age + k
        date, hour = date_of_age(start_date, start_age, age)
        if date not in table:
            break
        air = MC.noise(A, age / P)
        air_type = -1 if air < 0 else 1
        if front != air_type:
            if age >= busy_until:
                h, m = int(hour), 0
                strength = W.front_strength(front, A, P, age, h, m, date[0], date[1], date[2] + 1) if front else 0.0
                if strength >= 0.1:
                    season_id, mean, dawn = table[date]
                    stages, colour = W.make_period(front, strength, 0.0, age, date[0], date[1], date[2] + 1, offsets, season_id, mean, rain_option)
                    duration = sum(s[1] for s in stages)
                    busy_until = age + duration
                    periods.append({"age": age, "date": date, "front": front, "strength": strength, "season": season_id, "duration": duration,
                                    "stages": [(s[0], s[1]) for s in stages]})
                    running = (stages, strength, age + duration)
            front = air_type
        if running is not None:
            stages, strength, end = running
            if age >= end:
                running = None
            else:
                cur = W.strength_curve(stages, strength, age)
                if cur is not None:
                    n = 0.3 * strength + MC.noise(age, 24000.0) * (1 - 0.3 * strength)
                    n = (n + 1) / 2
                    stage_id = next((s[0] for s in stages if s[2] <= age < s[2] + s[1]), 0)
                    thr = 0.35 - 0.2 * strength
                    if stage_id in (2, 3, 7, 8):
                        pushup = strength * 0.5
                        n = pushup + n * (1 - pushup)
                    precip = (n - thr) / (1 - thr) * cur if n > thr else 0.0
                    hours.append((precip, stage_id))
    total_hours = (k + 1)
    return {"offsets": offsets, "days": total_hours / 24.0, "periods": periods, "precip_hours": sum(1 for p, _ in hours if p > 0), "period_hours": len(hours),
            "precip_sum": sum(p for p, _ in hours), "peak": max([p for p, _ in hours] + [0.0]), "storm_hours": sum(1 for _, s in hours if s == 3)}


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--worlds", type=int, default=100)
    ap.add_argument("--rain", type=int, default=3)
    ap.add_argument("--days", type=int, default=1100)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--out", default=".local/weather_sim.json")
    ap.add_argument("--tables", nargs="*", default=["w1_year_r3a", "w1_year_r3b", "w1_year_r3c", "w1_year_r3d", "w1_year_r3e", "w1_year_r3f"])
    a = ap.parse_args()
    table = season_table(a.tables)
    rnd = random.Random(a.seed)
    out = []
    for w in range(a.worlds):
        offsets = (rnd.randrange(0, 8000), rnd.randrange(8000, 16000), rnd.randrange(-8000, 0), rnd.randrange(-16000, -8000))
        out.append(simulate(offsets, table, a.rain, a.days))
        if w % 10 == 9:
            print(w + 1, file=sys.stderr)
    Path(a.out).write_text(json.dumps(out))
