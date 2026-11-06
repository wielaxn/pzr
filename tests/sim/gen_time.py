#!/usr/bin/env python3
"""Writes tests/sim/cases/time/*.jsonl for spec/sim/calendar-climate.md part 1 (the calendar and the night count).
Run: python3 tests/sim/gen_time.py. Deterministic; the output is committed."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

ROOT = Path(__file__).resolve().parent / "cases" / "time"
STEP = 0.0125                      # hours a case wants one clock update to advance (m = STEP * 120 * minutes per day)
DIM = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def leap(y):
    return y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)


def dim(y, m):
    return DIM[m] + (1 if m == 1 and leap(y) else 0)


def case(cid, rule, setup, steps, tier="exact", **extra):
    c = {"format": FMT, "id": cid, "area": "time", "rule": rule, "tier": tier, "setup": setup, "steps": steps}
    c.update(extra)
    return c


def write(name, cases):
    ROOT.mkdir(parents=True, exist_ok=True)
    (ROOT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def update(count=1):
    return {"op": "repeat", "n": count, "steps": [call("gt", "update", [False])]}


def read_date():
    return [call("gt", f, read=True) for f in ("getYear", "getMonth", "getDay", "getDayPlusOne", "getHour", "getNightsSurvived")]


def read_calendar():
    return [call("gt", "getCalender", as_="cal")] + [call("cal", "get", [f], read=True) for f in (1, 2, 5, 6, 7)]


def mult_for(mpd):
    return round(STEP * 120 * mpd, 6)


def setup_for(y, m, d, nights, hour, mpd=60):
    return {"date": {"year": y, "month": m, "day": d}, "time": {"nights": nights, "hour": hour}, "minutes_per_day": mpd, "multiplier": mult_for(mpd)}


def midnight_cases():
    """Rule K3: the date moves at midnight, not at 07:00, and the last day of every month rolls to the first of the next."""
    out = []
    for y in range(1992, 2002):
        for m in range(12):
            d = dim(y, m) - 1
            out.append(case(f"time.midnight.lastday.{y}.{m:02d}", "K3", setup_for(y, m, d, 3, 24 - 3.5 * STEP),
                            [update(3)] + read_date() + [update(1)] + read_date()))
    for y, m in ((1900, 1), (2096, 1), (2100, 1), (2200, 1), (2400, 1), (2099, 11), (1900, 11)):
        out.append(case(f"time.midnight.lastday.{y}.{m:02d}", "K3", setup_for(y, m, dim(y, m) - 1, 3, 24 - 3.5 * STEP),
                        [update(3)] + read_date() + [update(1)] + read_date()))
    for y in (1993, 1996):
        for m in range(12):
            for d in (0, 13, dim(y, m) - 2):
                out.append(case(f"time.midnight.mid.{y}.{m:02d}.{d:02d}", "K3", setup_for(y, m, d, 7, 24 - 3.5 * STEP),
                                [update(3)] + read_date() + [update(1)] + read_date()))
    for m in range(12):
        for over in sorted({dim(1993, m), 30}):      # a day index at or past the end of the month (a start date can hold one): still rolls at midnight
            if over < 31:
                out.append(case(f"time.midnight.over.1993.{m:02d}.{over:02d}", "K3", setup_for(1993, m, over, 3, 24 - 3.5 * STEP),
                                [update(3)] + read_date() + [update(1)] + read_date()))
    return out


def night_cases():
    """Rule K4: the night count goes up when an update takes the time of day from at most 07:00 to above it."""
    out = []
    for nights in (0, 5, 99):
        out.append(case(f"time.nights.cross7.n{nights}", "K4", setup_for(1993, 6, 8, nights, 7 - 3.5 * STEP),
                        [update(3)] + read_date() + [update(1)] + read_date()))
        out.append(case(f"time.nights.midnight.n{nights}", "K4", setup_for(1993, 6, 8, nights, 24 - 3.5 * STEP),
                        [update(4)] + read_date()))
    for hour in (7.0, 7.5, 6.99, 0.0, 12.0):
        out.append(case(f"time.nights.from.{n(hour)}", "K4", setup_for(1993, 6, 8, 4, hour),
                        read_date() + [update(1)] + read_date()))
    for mpd in (15, 90, 1440):
        out.append(case(f"time.nights.cross7.mpd{mpd}", "K4", setup_for(1993, 6, 8, 2, 7 - 3.5 * STEP, mpd),
                        [update(3)] + read_date() + [update(1)] + read_date()))
    return out


def age_cases():
    """Rule K5: world age in hours from the night count and the time of day."""
    out = []
    for nights in (0, 1, 10, 365, 1000):
        for hour in (0.0, 3.5, 6.99, 7.0, 7.01, 12.0, 23.99):
            out.append(case(f"time.age.n{nights}.h{n(hour)}", "K5", {"time": {"nights": nights, "hour": hour}},
                            [call("gt", "getWorldAgeHours", read=True), call("gt", "getTimeOfDay", read=True), call("gt", "getHour", read=True)]))
    return out


def start_cases():
    """Rule K1: the start options, applied as a new world applies them."""
    def start(cid, options, extra_reads=()):
        steps = [call("sandbox", "applySettings"), call("gt", "init")] + read_date() + [call("gt", "getTimeOfDay", read=True),
                 call("gt", "getWorldAgeHours", read=True), call("gt", "getMinutesPerDay", read=True)]
        return case(cid, "K1", {"sandbox": options}, steps)
    out = []
    for t in range(1, 10):
        out.append(start(f"time.start.time.{t}", {"StartTime": t}))
    for y in (1, 2, 3, 4, 5, 8, 10, 20, 31, 32, 33, 50, 64, 100):
        out.append(start(f"time.start.year.{y}", {"StartYear": y}))
    for m in range(1, 13):
        for d in (1, 15, 28, 29, 30, 31):
            out.append(start(f"time.start.date.{m:02d}.{d:02d}", {"StartMonth": m, "StartDay": d}))
    for v in range(1, 28):
        out.append(start(f"time.start.daylength.{v}", {"DayLength": v}))
    return out


def start_then_run_cases():
    """The start date plus a run of days: the date after N midnights from each start month (rule K3 with K1)."""
    out = []
    for m in (1, 2, 12):
        for d in (28, 29, 30, 31):
            for t in (2, 7):
                steps = [call("sandbox", "applySettings"), call("gt", "init")] + read_date() + [update(int(round(36 / STEP)))] + read_date()
                out.append(case(f"time.start.run36h.{m:02d}.{d:02d}.t{t}", "K1", {"sandbox": {"StartMonth": m, "StartDay": d, "StartTime": t, "DayLength": 3},
                                "multiplier": mult_for(60)}, steps))
    return out


def dow_cases():
    """Rule K6: the calendar object's date fields (the day index is its day of the month)."""
    out = []
    for y, m, d in [(1993, 6, 8), (1993, 6, 9), (1993, 0, 0), (1993, 0, 30), (1993, 1, 27), (1993, 1, 28), (1993, 1, 30), (1993, 11, 30), (1996, 1, 28),
                    (1996, 1, 29), (1996, 2, 0), (2000, 1, 28), (2000, 2, 30), (1999, 11, 30), (2001, 0, 0), (1993, 3, 29), (1993, 3, 30), (2092, 11, 30), (2100, 1, 27), (2100, 2, 0)]:
        out.append(case(f"time.calendar.{y}.{m:02d}.{d:02d}", "K6", {"date": {"year": y, "month": m, "day": d}}, read_date() + read_calendar()))
    return out


def step_cases():
    """Rule K2: one update advances the time of day by m / (120 * minutes per day) hours."""
    out = []
    for mpd in (15, 30, 60, 90, 120, 360, 1440):
        for m in (0.5, 3.0, 4.5, 12.0, 300.0):
            steps = [call("gt", "getTimeOfDay", read=True), update(10), call("gt", "getTimeOfDay", read=True)]
            out.append(case(f"time.step.mpd{mpd}.m{n(m)}", "K2", {"minutes_per_day": mpd, "multiplier": m, "time": {"nights": 1, "hour": 9.0}}, steps, tol=2e-5))
    return out


def long_cases():
    """Rule K3 over years: one update is a quarter day, 1,461 updates a year; the date and night count after each year of the run."""
    out = []
    for start in ((1993, 6, 8, 9.0), (1995, 11, 30, 23.0), (1996, 1, 28, 3.0)):
        y, m, d, h = start
        mpd = 90
        quarter = 6.0
        mult = quarter * 120 * mpd
        steps = read_date()
        for year in range(5):
            steps += [update(1460 + (1 if year % 4 == 3 else 0))] + read_date()
        out.append(case(f"time.long.q.{y}.{m:02d}.{d:02d}.h{n(h)}", "K3", {"date": {"year": y, "month": m, "day": d}, "time": {"nights": 0, "hour": h},
                                                                          "minutes_per_day": mpd, "multiplier": mult}, steps))
    steps = read_date()
    for k in range(12):
        steps += [update(240)] + read_date()
    out.append(case("time.long.hourly.100days", "K3", {"time": {"nights": 0, "hour": 9.0}, "minutes_per_day": 90, "multiplier": 1.0 * 120 * 90}, steps))
    return out


def main():
    total = 0
    for name, cases in (("midnight", midnight_cases()), ("nights", night_cases()), ("age", age_cases()), ("start", start_cases() + start_then_run_cases()),
                        ("calendar", dow_cases()), ("step", step_cases()), ("long", long_cases())):
        k = write(name, cases)
        print(name, k)
        total += k
    print("total", total)


if __name__ == "__main__":
    main()
