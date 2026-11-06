#!/usr/bin/env python3
"""Checks spec/sim/calendar-climate.md part 2 (rules C2 to C4) against the hourly samples of probe k7 (86 game days, one world):
python3 tools/oracle/sim.py --script tests/oracle/sim/probes/k7_climate_days.lua --id k7_climate --bot ; python3 tests/oracle/sim/check_climate.py"""
import glob, json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_climate as M

TOL = 2e-3
root = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim" / "k7_climate"
rows = [json.loads(l) for l in (sorted(glob.glob(str(root / "2*")))[-1] + "/out.jsonl" and open(sorted(glob.glob(str(root / "2*")))[-1] + "/out.jsonl"))]
setup = next(r for r in rows if r.get("tag") == "setup")
A, B, C, D = setup["offsets"]
P = M.AIR_NOISE_PERIOD[setup["rain"]]
hs = [r for r in rows if r.get("tag") == "h"]
count = {k: 0 for k in ("airmass", "airmass_temperature", "base", "temperature", "night", "daylight", "wind", "humidity")}
for r in hs:
    age, t = r["age"], r["tod"]
    L = t / 24.0
    air_t = M.noise(A, (age - 48) / P)
    count["airmass"] += abs(M.noise(A, age / P) - r["air"]) < 1e-6
    count["airmass_temperature"] += abs(air_t - r["airT"]) < 1e-6
    base = M.clerp(L, r["mean"], r["nmean"]) + 8.0 * air_t
    count["base"] += abs(base - r["base"]) < 1e-4
    dusk4 = r["dusk"] + 4.0 - (24.0 if r["dusk"] + 4.0 >= 24.0 else 0.0)
    temp = base + 1.0 - 5.0 * (1.0 - M.time_lerp_hours(t, r["dawn"] + 4.0, dusk4)) - 5.0 * M.time_lerp_hours(t, dusk4, r["dawn"] + 4.0)
    count["temperature"] += abs(temp - r["temp"]) < TOL
    night = M.clamp01(2.0 * M.time_lerp_hours(t, r["dusk"], r["dawn"]))
    count["night"] += abs(night - r["night"]) < TOL
    share = (1 - L) * r["pct"] + L * r["npct"]
    count["daylight"] += abs((1 - night) * (1 - 0.15 * share - 0.2 * r["wind"]) - r["day"]) < TOL
    wind = 0.65 * (M.noise(age / 40.0, A) + 1) / 2 * (1 - (air_t + 1) / 2) * (1 - 0.4 * share)
    count["wind"] += abs(wind - r["wind"]) < TOL
    hum = min(1.0, (1 + M.noise(C, age / P)) / 2 * M.clamp01(1 - (45 - r["temp"]) / 90) + 0.6 * r["fog"])
    count["humidity"] += abs(hum - r["hum"]) < TOL
print(f"{len(hs)} samples, offsets {setup['offsets']}, rain option {setup['rain']}")
for k, v in count.items():
    print(f"  {k}: {v} of {len(hs)}")
