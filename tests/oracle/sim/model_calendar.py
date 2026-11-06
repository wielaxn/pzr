"""Model of the calendar rules K1 to K6 of spec/sim/calendar-climate.md: the world clock's date, time of day and night count.
Written from the spec's rules only (not from the game's code)."""
import datetime
from simcheck import f32

DIM = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
FIRST_YEAR = 1993
START_HOURS = {1: 7.0, 2: 9.0, 3: 12.0, 4: 14.0, 5: 17.0, 6: 21.0, 7: 0.0, 8: 2.0, 9: 5.0}
DAY_LENGTH_MINUTES = {1: 15, 2: 30, 3: 60, 4: 90}
HOUR_OF_NIGHT_COUNT = 7.0
DEFAULT_START = {"year": 1993, "month": 6, "day": 8, "hour": 9.0}      # the stock default: 9 July 1993, 09:00 (options 1, 7, 9, 2)


def is_leap(year):
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)


def days_in_month(year, month):
    return DIM[month] + (1 if month == 1 and is_leap(year) else 0)


def day_length_minutes(option):
    return DAY_LENGTH_MINUTES.get(option, (option - 3) * 60)


class Calendar:
    """The clock's calendar object: the day index is used as the day of the month (lenient, so index 30 of February is 2 March)."""
    def __init__(self, clock): self.c = clock
    def get(self, field):
        c = self.c
        d = datetime.date(c.year, c.month + 1, 1) + datetime.timedelta(days=c.day - 1)
        if field == 1: return d.year
        if field == 2: return d.month - 1
        if field == 5: return d.day
        if field == 6: return d.timetuple().tm_yday
        if field == 7: return (d.weekday() + 1) % 7 + 1        # Sunday is 1
        raise ValueError(field)


class Clock:
    def __init__(self, setup, actual_m):
        self.year, self.month, self.day = DEFAULT_START["year"], DEFAULT_START["month"], DEFAULT_START["day"]
        d = setup.get("date")
        if d: self.year, self.month, self.day = d["year"], d["month"], d["day"]
        t = setup.get("time", {})
        self.nights, self.tod = t.get("nights", 0), f32(t.get("hour", 9.0))
        self.mpd = float(setup.get("minutes_per_day", 90))
        self.m = f32(actual_m if actual_m is not None else setup.get("multiplier", 4.5))
        self.options = {"StartYear": 1, "StartMonth": 7, "StartDay": 9, "StartTime": 2, "DayLength": 4}
        self.options.update(setup.get("sandbox", {}))
        self.applied = None

    # --- the state the steps read
    def getYear(self): return self.year
    def getMonth(self): return self.month
    def getDay(self): return self.day
    def getDayPlusOne(self): return self.day + 1
    def getNightsSurvived(self): return self.nights
    def getTimeOfDay(self): return self.tod
    def getMinutesPerDay(self): return f32(self.mpd)
    def getHour(self): return int(f32(self.tod * f32(3600.0))) // 3600
    def getCalender(self): return Calendar(self)
    def getWorldAgeHours(self):
        hours = f32(self.nights * f32(24.0))
        return f32(hours + (self.tod - 7.0 if self.tod >= 7.0 else self.tod + 17.0))
    def update(self, sleeping=False):
        before = self.tod
        step = f32(f32(f32(f32(f32(1.0) / f32(self.mpd)) / f32(60.0)) * self.m) / f32(2.0))
        self.tod = f32(self.tod + step)
        if before <= HOUR_OF_NIGHT_COUNT < self.tod:
            self.nights += 1
        if self.tod >= 24.0:
            self.tod = f32(self.tod - 24.0)
            self.day += 1
            if self.day >= days_in_month(self.year, self.month):
                self.day = 0
                self.month += 1
                if self.month >= 12:
                    self.month = 0
                    self.year += 1
    # --- the start options (the sandbox group), applied the way a new world applies them
    def applySettings(self):
        o = self.options
        self.applied = {"year": FIRST_YEAR + o["StartYear"] - 1, "month": o["StartMonth"] - 1, "day": o["StartDay"] - 1, "hour": START_HOURS[o["StartTime"]]}
        self.mpd = float(day_length_minutes(o["DayLength"]))
    def init(self):
        a = self.applied
        self.year, self.month, self.day, self.tod = a["year"], a["month"], a["day"], f32(a["hour"])


def run_model(case, result=None):
    clock = Clock(case.get("setup", {}), (result or {}).get("m"))
    named = {"gt": clock, "sandbox": clock}
    reads = []

    def arg(a):
        return named[a["ref"]] if isinstance(a, dict) and "ref" in a else a

    def run(steps):
        for s in steps:
            if s["op"] == "repeat":
                for _ in range(s["n"]):
                    run(s["steps"])
                continue
            res = getattr(named[s["on"]], s["fn"])(*[arg(a) for a in s.get("args", [])])
            if s.get("as"): named[s["as"]] = res
            if s.get("read"): reads.append(res)
    run(case["steps"])
    return reads
