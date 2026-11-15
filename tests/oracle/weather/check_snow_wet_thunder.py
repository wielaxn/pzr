#!/usr/bin/env python3
"""Checks WP19 (snow strength), WP20 (wet ground) and WP21 (thunder) of spec/time/weather.md against the runs of probes w3, w5 and w2.
  python3 tests/oracle/weather/check_snow_wet_thunder.py [snow w3_snow_a | wet w5_wet | thunder w2_storm]"""
import glob
import json
import math
import statistics as st
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim"


def load(run_id):
    paths = sorted(glob.glob(str(ROOT / run_id / "2*"))) or sorted(glob.glob(str(ROOT / run_id / "discarded" / "2*")))
    rows = []
    for line in open(paths[-1] + "/out.jsonl"):
        try:
            rows.append(json.loads(line))
        except ValueError:
            pass
    return rows


def snow(run_id):
    rows = [r for r in load(run_id) if r.get("tag") == "h"]
    prev = None
    exact = miss = rainy_ok = rainy = skipped = 0
    detail = []
    for r in rows:
        if prev is not None and not r["jump"] and r["ticks"] == 60 and not prev["jump"]:
            pred = max(0.0, min(10.0, prev["snowStr"] + r["fall"] - (r["melt"] + r["rain"])))
            if r["rain"] == 0:
                if abs(pred - r["snowStr"]) < 1e-3:
                    exact += 1
                else:
                    miss += 1
                    if len(detail) < 6:
                        detail.append((round(r["age"], 1), round(prev["snowStr"], 3), r["fall"], round(r["melt"], 3), round(r["snowStr"], 3), round(pred, 3)))
            else:
                rainy += 1
                rainy_ok += (r["snowStr"] <= max(0.0, pred) + 1e-3)
        else:
            skipped += 1
        prev = r
    print(f"{run_id}: {len(rows)} hours; no-rain hours: exact {exact}, differ {miss}; rain hours {rainy} (strength not above the sum rule: {rainy_ok}); skipped {skipped}")
    for d in detail:
        print("   differ:", d)
    fr = [r["snowFrac"] for r in rows]
    print(f"   snow strength max {max(r['snowStr'] for r in rows):.2f}, hours with fraction above 0.2: {sum(f > 0.2 for f in fr)}, above 0: {sum(f > 0 for f in fr)}; snow hours {sum(1 for r in rows if r['isSnow'] and r['precip'] > 0)}")
    print("   snow target of the cell equals int(100 fraction):", sum(1 for r in rows if r["cellTarget"] == int(100 * r["snowFrac"])), "of", len(rows))


def wet(run_id):
    rows = [r for r in load(run_id) if r.get("tag") == "r"]
    setup = next(r for r in load(run_id) if r.get("tag") == "setup")
    print("setup:", setup)
    by = {}
    for r in rows:
        by.setdefault(r["phase"], []).append(r)
    for ph, rs in by.items():
        dt = (rs[-1]["ms"] - rs[0]["ms"]) / 1000.0
        dtk = rs[-1]["tick"] - rs[0]["tick"]
        print(f"{ph:8s} ticks {dtk:4d} wall {dt:6.1f}s rain {rs[-1]['rain']:.3f} thirty {rs[-1]['thirty']:.3f} mult {rs[-1]['mult']:.3f}  wet {rs[0]['wet']:.4f}->{rs[-1]['wet']:.4f}  size {rs[0]['size']:.4f}->{rs[-1]['size']:.4f}  mud {rs[0]['mud']:.4f}->{rs[-1]['mud']:.4f}  temp {rs[-1]['temp']:.1f}")
    return rows


def thunder(run_id):
    rows = load(run_id)
    started = next(r for r in rows if r.get("tag") == "storm_started")
    end = next(r for r in rows if r.get("tag") == "storm_end")
    ev = [r for r in rows if r.get("tag") == "thunder"]
    print("clouds at start:", started["clouds"], "front strength", started["frontStrength"], "angle", started["angle"])
    print("clouds at end:", end["clouds"], "wall ms", end["wall_ms"], "ticks", end["ticks"], "events", end["events"], "multiplier", end["multiplier"])
    wall = end["wall_ms"] / 1000.0
    strikes = [e for e in ev if e["strike"]]
    print(f"{len(ev)} events in {wall:.0f} s wall ({len(ev) / wall:.3f} per second): strikes {len(strikes)}, with lightning {sum(1 for e in strikes if e['light'])}, rumble among strikes {sum(1 for e in strikes if e['rumble'])}, rumbles only {sum(1 for e in ev if not e['strike'])}")
    ts = sorted(e["ms"] / 1000.0 for e in ev)
    gaps = [b - a for a, b in zip(ts, ts[1:])]
    if gaps:
        print(f"gaps s: min {min(gaps):.2f} median {st.median(gaps):.2f} mean {st.mean(gaps):.2f} max {max(gaps):.2f}")
    return ev


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else ""
    rid = sys.argv[2] if len(sys.argv) > 2 else ""
    {"snow": snow, "wet": wet, "thunder": thunder}[what](rid)
