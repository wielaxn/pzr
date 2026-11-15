#!/usr/bin/env python3
"""Checks the weather rules of spec/time/weather.md against probe w1 runs (.local/golden/sim/w1_year_*): the front strength, the stage list of every
real weather period, the day's fog roll against the hourly fog channel, and the period statistics.
  python3 tests/oracle/weather/check_weather.py [RUN_ID_PREFIX ...]"""
import glob
import json
import math
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_weather as W  # noqa: E402
import model_climate as MC  # noqa: E402

HOST_ZONE = "America/New_York"          # the time zone of the machine the stock runs were made on (the stock reads the host's local time, WP4)
ROOT = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim"


def load(run_id):
    path = sorted(glob.glob(str(ROOT / run_id / "2*")))[-1] + "/out.jsonl"
    return [json.loads(line) for line in open(path)]


def real_starts(rows):
    """Start events of the real period: marked, or (older runs) the ones where the hourly `run` flag turns on."""
    out, prev_run = [], False
    pending = []
    for r in rows:
        if r.get("tag") == "ev" and r["ev"] == "start":
            if r.get("real") is True:
                out.append(r)
            elif r.get("real") is None:
                pending.append(r)
        elif r.get("tag") == "h":
            if pending and r["run"] and not prev_run:
                out.append(pending[-1])
            pending = []
            prev_run = r["run"]
    return out


def check_run(run_id, verbose=False):
    rows = load(run_id)
    setup = next(r for r in rows if r.get("tag") == "setup")
    A, B, C, D = setup["offsets"]
    P = MC.AIR_NOISE_PERIOD[setup["rain"]]
    starts = real_starts(rows)
    ok_strength = ok_list = 0
    bad = []
    for ev in starts:
        h = math.floor(ev["tod"])
        minute = int((ev["tod"] - h) * 60 + 1e-6)
        old_type = ev["front"]
        s = W.front_strength(old_type, A, P, ev["age"], h, minute, ev["year"], ev["month"], ev["day"] + 1, HOST_ZONE)
        if abs(s - ev["strength"]) < 1e-4:
            ok_strength += 1
        stages, colour = W.make_period(ev["front"], ev["strength"], ev["angle"], ev["age"], ev["year"], ev["month"], ev["day"] + 1,
                                       (A, B, C, D), ev["season"], ev["mean"], setup["rain"])
        got = ev["stages"]
        same = len(got) == len(stages) and all(g[0] == m[0] and abs(g[1] - m[1]) < 1e-3 for g, m in zip(got, stages))
        ok_list += same
        if not same and len(bad) < 3:
            bad.append((ev["age"], ev["season"], ev["front"], ev["strength"], [(g[0], round(g[1], 2)) for g in got], [(m[0], round(m[1], 2)) for m in stages]))
    print(f"{run_id}: offsets {setup['offsets']} rain {setup['rain']}: {len(starts)} real periods; strength equal {ok_strength}, stage list equal {ok_list}")
    for b in bad:
        print("   differs:", b)
    return rows, setup, starts


def check_fog(run_id, rows, setup):
    """Compare the hourly fog channel with the model on every hour that is not inside a weather period (WP15)."""
    A, B, C, D = setup["offsets"]
    P = MC.AIR_NOISE_PERIOD[setup["rain"]]
    days = {}
    for r in rows:
        if r.get("tag") == "h":
            days.setdefault((r["y"], r["mo"], r["d"]), []).append(r)
    fog_days = hours = equal = 0
    for (y, mo, d), rs in days.items():
        first = rs[0]
        age0 = first["age"] - first["tod"]
        air = MC.noise(A, (age0 + 12.0 - 48.0) / P)
        has, strength, duration = W.fog_of_day(y, mo, d + 1, (A, B, C, D), first["mean"], first["dawn"], air)
        fog_days += has
        for r in rs:
            if r["run"]:
                continue
            model = W.fog_intensity(r["tod"], r["dawn"], strength, duration) if has else 0.0
            hours += 1
            equal += abs(model - r["fog"]) < 2e-3
    print(f"  fog: {fog_days} fog days of {len(days)} ({fog_days / len(days) * 100:.1f} percent); hours outside a period {hours}, equal to the model within 2e-3: {equal}")


if __name__ == "__main__":
    ids = sys.argv[1:] or sorted(p.name for p in ROOT.glob("w1_year_*"))
    for rid in ids:
        rows, setup, starts = check_run(rid)
        check_fog(rid, rows, setup)
