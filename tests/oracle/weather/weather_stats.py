#!/usr/bin/env python3
"""Statistics of the weather periods in the probe w1 runs (observed) and in a sim_weather.py output (model): periods per year, front types, strongest stage,
durations, share of hours with precipitation, by season. Prints tables for spec/time/weather.md (WP-R).
  python3 tests/oracle/weather/weather_stats.py [--sim .local/weather_sim_r3.json] [RUN ...]"""
import argparse
import json
import statistics as st
from collections import Counter, defaultdict
from pathlib import Path

import sys
sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_weather as C  # noqa: E402

SEASONS = {1: "spring", 2: "summer", 3: "summer2", 4: "autumn", 5: "winter"}
KIND = {0: "start", 1: "showers", 2: "heavy", 3: "storm", 4: "clearing", 5: "moderate", 6: "drizzle", 7: "blizzard", 8: "tropical", 9: "intermezzo"}


def describe(periods, days, label):
    print(f"--- {label}: {len(periods)} periods in {days:.0f} days ({len(periods) / days * 365.25:.1f} a year)")
    kinds = Counter()
    by_season = defaultdict(list)
    for p in periods:
        ids = [s[0] for s in p["stages"]]
        top = 8 if 8 in ids else 7 if 7 in ids else 3 if 3 in ids else 2 if 2 in ids else 1 if 1 in ids else 5 if 5 in ids else 6
        kinds[KIND[top]] += 1
        by_season[p["season"]].append(p)
    print("  strongest stage:", {k: v for k, v in sorted(kinds.items())})
    st_list = [p["strength"] for p in periods]
    print(f"  front strength: min {min(st_list):.2f} median {st.median(st_list):.2f} mean {st.mean(st_list):.2f} max {max(st_list):.2f}")
    dur = [p["duration"] for p in periods]
    print(f"  duration h: min {min(dur):.1f} median {st.median(dur):.1f} mean {st.mean(dur):.1f} max {max(dur):.1f}")
    fronts = Counter(p["front"] for p in periods)
    print("  front type (+1 warm to cold, -1 cold to warm):", dict(fronts))
    for sid in sorted(by_season):
        ps = by_season[sid]
        k = Counter()
        for p in ps:
            ids = [s[0] for s in p["stages"]]
            k["storm" if 3 in ids else "tropical" if 8 in ids else "blizzard" if 7 in ids else "plain"] += 1
        print(f"  {SEASONS[sid]:8s} {len(ps):4d} periods, mean strength {st.mean(p['strength'] for p in ps):.2f}, mean duration {st.mean(p['duration'] for p in ps):5.1f} h, {dict(k)}")


def observed(run_ids):
    allp, days_total, hours, precip_hours, rain_hours = [], 0.0, 0, 0, 0
    snow_hours = 0
    for rid in run_ids:
        rows = C.load(rid)
        hs = [r for r in rows if r.get("tag") == "h"]
        days = (hs[-1]["age"] - hs[0]["age"]) / 24.0
        days_total += days
        for ev in C.real_starts(rows):
            allp.append({"front": ev["front"], "strength": ev["strength"], "season": ev["season"], "duration": ev["duration"], "stages": [(s[0], s[1]) for s in ev["stages"]]})
        hours += len(hs)
        precip_hours += sum(1 for r in hs if r["precip"] > 0)
        snow_hours += sum(1 for r in hs if r["precip"] > 0 and r["isSnow"])
    describe(allp, days_total, "observed " + ",".join(run_ids))
    print(f"  hours with precipitation: {precip_hours} of {hours} ({precip_hours / hours * 100:.1f} percent); as snow {snow_hours}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--sim")
    ap.add_argument("runs", nargs="*")
    a = ap.parse_args()
    if a.runs:
        observed(a.runs)
    if a.sim:
        worlds = json.loads(Path(a.sim).read_text())
        periods = [dict(p, stages=p["stages"]) for w in worlds for p in w["periods"]]
        days = sum(w["days"] for w in worlds)
        describe(periods, days, f"model {a.sim} ({len(worlds)} worlds)")
        ph = sum(w["precip_hours"] for w in worlds)
        tot = sum(w["days"] * 24 for w in worlds)
        print(f"  hours with precipitation: {ph} of {tot:.0f} ({ph / tot * 100:.1f} percent); in-period hours {sum(w['period_hours'] for w in worlds) / tot * 100:.1f} percent")
