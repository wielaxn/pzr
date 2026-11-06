#!/usr/bin/env python3
"""Checks spec/sim/farming.md against golden runs of the probes an13_farming.lua (farm1: 14 days of ten-minute updates), an23_crop_stages.lua (farm2: stage hours, options, seasons, yields)
and an24_care.lua (farm3: care).  python3 tests/oracle/sim/check_farming.py [section ...]  sections: clock first stages options seasons yields care"""
import csv, glob, json, statistics, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]


def rows(name):
    runs = sorted(glob.glob(str(ROOT / ".local/golden/sim" / name / "2026*")))
    return [json.loads(l) for l in open(Path(runs[-1]) / "out.jsonl")] if runs else []


def table():
    with open(ROOT / "spec" / "data" / "crop-stage-hours.tsv") as f:
        return {r["crop"]: r for r in csv.DictReader(f, delimiter="\t")}


def check_clock():
    """F1: the plant system's hour counter equals the number of whole clock hours passed (ten-minute updates, 14 days): 77 snapshots."""
    snaps = [r for r in rows("farm1") if r.get("tag") == "plants"]
    ok = total = 0
    for s in snaps:
        if s["label"] == "start":
            continue
        total += 1
        ok += s["hoursElapsed"] == int(s["label"][1:])
    return {"snapshots": total, "agree": ok}


def check_first():
    """F2: the first stage of each of 55 crops planted in the 14-day run (independent of the table's run) lies within 4 percent of the table's stage hours."""
    t = table()
    ok = total = 0
    for r in rows("farm1"):
        if r.get("tag") == "planted":
            hours = r["nextGrowing"]                     # the system's counter is 0 at planting
            total += 1
            ok += abs(hours - float(t[r["crop"]]["stage_hours"])) <= 0.04 * float(t[r["crop"]]["stage_hours"])
    return {"crops": total, "agree": ok}


def check_stages():
    """F3: stage hours, in the 14-day run, a plant moves to its next stage at the first snapshot (every 6 hours) at or after the due hour; checked for the plants that moved."""
    t = table()
    snaps = [s for s in rows("farm1") if s.get("tag") == "plants"]
    planted = {r["crop"]: r for r in rows("farm1") if r.get("tag") == "planted"}
    ok = total = 0
    for crop, p in planted.items():
        due = p["nextGrowing"]
        prev = 1
        for s in snaps:
            if s["label"] == "start" or crop not in s["rows"]:
                continue
            nb = s["rows"][crop]["nb"]
            if nb != prev:
                h = int(s["label"][1:])
                total += 1
                ok += due <= h <= due + 6 + 0.04 * due
                break
    return {"first changes seen": total, "agree": ok}


def check_options():
    """F4: FarmingSpeedNew divides all stage hours (0.5, 2, 4); the older Farming option 1 to 5 changes nothing (5 crops, 4 + 3 values)."""
    st = {(r["label"], r["month"], r["crop"]): r for r in rows("farm2") if r.get("tag") == "stages"}
    ok = total = 0
    for c in ("Carrots", "Tomato", "Corn", "Radishes", "Potatoes"):
        base = statistics.mean(sum(x[1] for x in run["seq"] if x[1] >= 0) for run in st[("default", 6, c)]["runs"])
        for lab, factor in (("Farming=1", 1), ("Farming=2", 1), ("Farming=4", 1), ("Farming=5", 1), ("FarmingSpeedNew=0.5", 2), ("FarmingSpeedNew=2", 0.5), ("FarmingSpeedNew=4", 0.25)):
            m = statistics.mean(sum(x[1] for x in run["seq"] if x[1] >= 0) for run in st[(lab, 6, c)]["runs"])
            total += 1
            ok += abs(m / base - factor) <= 0.02 * factor + 0.01
    return {"crop x option": total, "agree": ok}


def check_seasons():
    """F5: with the seasons option off no plant is cursed in January or July (80 plantings); stage hours do not depend on the month (55 crops x 3 other months within 4 sd or 1 percent)."""
    st = {(r["label"], r["month"], r["crop"]): r for r in rows("farm2") if r.get("tag") == "stages"}
    ok = total = 0
    for (lab, m, c), r in st.items():
        if lab == "seasons off":
            for run in r["runs"]:
                total += 1
                ok += not run["first"]["cursed"]
    t = table()
    ok2 = total2 = 0
    for c in t:
        base = statistics.mean(sum(x[1] for x in run["seq"] if x[1] >= 0) for run in st[("default", 6, c)]["runs"])
        for m in (0, 3, 9):
            mm = statistics.mean(sum(x[1] for x in run["seq"] if x[1] >= 0) for run in st[("default", m, c)]["runs"])
            total2 += 1
            ok2 += abs(mm - base) <= max(0.01 * base, 4 * float(t[c]["total_sd"]))
    return {"seasons-off plantings not cursed": total, "agree": ok, "month independence": total2, "agree ": ok2}


def check_yields():
    """F6: harvest yields rise with the plant's health; the table spans: at health 100 the smallest count is at least that of health 60 and 30 for all 55 crops, and every run succeeded."""
    ok = total = fails = 0
    for r in rows("farm2"):
        if r.get("tag") == "yield":
            tots = [[sum(c["got"].values()) for c in hr["counts"]] for hr in r["runs"]]
            total += 1
            ok += min(tots[2]) >= max(tots[0]) and statistics.mean(tots[2]) > statistics.mean(tots[1]) > statistics.mean(tots[0])
            fails += sum(1 for hr in r["runs"] for c in hr["counts"] if not c["ok"])
    return {"crops": total, "ordered": ok, "failed harvests": fails}


def check_care():
    """F7 (farm3, carrots and tomato x 10 conditions; kale is crop-specific, 48 hours, sunny, outdoors, seasons off): a watered healthy plant gains 0.45 health an hour (0.9 every second hour); a dry plant gains none;
    the first fertiliser adds 10, the second takes 25, the third takes 25 again and curses the plant (then -0.15 an hour); pests and weeds at these levels change nothing in 48 hours."""
    care = [r for r in rows("farm3") if r.get("tag") == "care"]
    if not care:
        return {}
    first, last = care[0], care[-1]
    hours = int(last["label"][1:])
    ok = total = 0
    for i, row in enumerate(first["rows"]):
        h0, h1 = row["health"], last["rows"][i]["health"]
        cond = row["cond"]
        if row["crop"] == "Kale":
            continue                      # crop-specific rates (cold-hardy leaf crop): listed in the spec, not modelled here
        total += 1
        if cond in ("water", "mildew", "aphid", "flies", "slugs", "weedy"):
            ok += abs((h1 - h0) - 0.45 * hours) < 0.01
        elif cond == "dry":
            ok += h1 == h0
        elif cond == "fert1":
            ok += abs(h0 - 60) < 1e-9 and abs((h1 - h0) - 0.45 * hours) < 0.01
        elif cond == "fert2":
            ok += abs(h0 - 35) < 1e-9 and abs((h1 - h0) - 0.45 * hours) < 0.01
        elif cond == "fert3":
            ok += abs(h0 - 10) < 1e-9 and last["rows"][i]["cursed"] and abs((h1 - h0) + 0.15 * hours) < 0.01
    return {"plants": total, "agree": ok}


SECTIONS = {"clock": check_clock, "first": check_first, "stages": check_stages, "options": check_options, "seasons": check_seasons, "yields": check_yields, "care": check_care}

if __name__ == "__main__":
    for name in sys.argv[1:] or list(SECTIONS):
        print(name, SECTIONS[name]())
