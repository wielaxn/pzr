#!/usr/bin/env python3
"""Checks the season boundary model (noise_model.py) against oracle calendar dumps (dump_calendar.py).

    python3 tests/oracle/erosion/check_calendar.py DUMP_NAME [DUMP_NAME ...]

For every date of every year in the dumps: the season id and, for dates whose run is `clean`, the first date of each run.
The day counts inside a season depend on the host time zone (see spec/render/erosion-research.md), so only the season id
and the date of each change are compared.
"""
import datetime
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import noise_model as nm  # noqa: E402


def main(names):
    noise = nm.season_noise()
    total = ok = starts = starts_ok = 0
    for name in names:
        header = None
        for line in open(nm.ROOT / ".local/golden/erosion" / f"{name}.jsonl"):
            d = json.loads(line)
            if d["kind"] == "header":
                header = d
                continue
            if d["kind"] != "year":
                continue
            year = d["year"]
            for s, m, day, first, length, n, clean in d["runs"]:
                start = datetime.date(year, m + 1, day)
                for i in range(n):
                    date = start + datetime.timedelta(days=i)
                    got = nm.season_of(noise, date, header["tempMin"], header["tempMax"])
                    total += 1
                    ok += int(got[0] == s)
                starts += 1
                got = nm.season_of(noise, start, header["tempMin"], header["tempMax"])
                starts_ok += int(got[0] == s and (got[1] == start or start.month == 1 and start.day == 1))
        print(f"{name}: dates {total}, season id equal {ok}; run starts {starts}, equal {starts_ok}")


if __name__ == "__main__":
    main(sys.argv[1:])
