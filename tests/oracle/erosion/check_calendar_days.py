#!/usr/bin/env python3
"""Checks the season day and season length, counted as calendar days from the game dates, against calendar dumps of one host zone.

    python3 tests/oracle/erosion/check_calendar_days.py DUMP_NAME [DUMP_NAME ...]

The dump runs (dump_calendar.py) give, per run of equal (season, length), the first date, the season day of that date, the length and the
number of dates. The model counts calendar days between the first game date of the season and the date. Compares the first day and
the length of every run, and (for clean runs) every date of the run. Research tool (spec writer).
"""
import datetime
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402


def main(names):
    noise = nm.season_noise()
    for name in names:
        header = None
        total = ok_day = ok_len = runs = 0
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] == "header":
                header = d
                continue
            if d["kind"] != "year":
                continue
            year = d["year"]
            for s, m, day, first, length, n, clean in d["runs"]:
                runs += 1
                for i in range(n):
                    date = datetime.date(year, m + 1, day) + datetime.timedelta(days=i)
                    sid, start, nxt = nm.season_of(noise, date, header["tempMin"], header["tempMax"])
                    total += 1
                    ok_day += int((date - start).days == first + i)
                    ok_len += int((nxt - start).days == length)
        print(f"{name}: dates {total}, season day equal {ok_day}, season length equal {ok_len} (runs {runs})")


if __name__ == "__main__":
    main(sys.argv[1:])
