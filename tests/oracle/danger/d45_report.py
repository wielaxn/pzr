#!/usr/bin/env python3
"""DANGER-PROBE-4 and -5 report (server runs d4_terms.lua, d5_infection.lua, d5_bot.lua): the tables of spec/sim/player-danger.md DG11, DG11a, DG11b, DG12.

    python3 tests/oracle/danger/d45_report.py [--part 4|5|5bot|all]

Goldens: .local/golden/danger_probes/dp4_terms, dp5_inf, dp5_bot (out.jsonl). Steps are per update at the raw multiplier m = 4.5 and are divided by m here.
Part shares S (the part's weight in the overall health): Hand 10, Upper torso 35, Neck 70 (spec DG11b); Foot 20 is read from the Heavy Load events (0.0825 m x 100 / (17 S)).
"""
import argparse, json, math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local/golden/danger_probes"
M = 4.5


def load(name):
    return [json.loads(l) for l in (GOLD / name / "out.jsonl").read_text().splitlines() if l.strip()]


def per_part(x, share):
    return x * 100 / (17 * share)


def part4():
    rows = load("dp4_terms")
    cells = {r["tag"]: r for r in rows if r["kind"] == "cell"}
    print("== DG11b: Hungry 4 and Thirst 4 on three parts (step per update / m; model x 100 / (17 S), x = 0.00033 and 0.00165)")
    for part, S in (("Hand_L", 10), ("Torso_Upper", 35), ("Neck", 70)):
        for nm, x in (("hungry4", 0.00033), ("thirst4", 0.00165)):
            r = cells[f"HT_{nm}_{part}"]
            print(f"  {part:12s} {nm:8s} measured {r['mean2'] / M:+.6f}  model {-per_part(x, S):+.6f}   (regen 0.002 without: {cells['HT_none_' + part]['mean2'] / M:+.6f})")
        r = cells[f"HT_both4_{part}"]
        print(f"  {part:12s} both     measured {r['mean2'] / M:+.6f}  model {-per_part(0.00198, S):+.6f}")
    print("== DG11a: Bleeding moodle, step of an untouched Foot_L at 50 per update / m, bleeding cuts against the same cuts not bleeding (control)")
    for n in range(7):
        b, c = cells[f"BL_n{n}_bleeding"], cells[f"BL_n{n}_control"]
        print(f"  n={n}: Bleeding moodle {b['bleeding_m']}, bleeding parts {b['nbleed']}: step {b['mean2'] / M:+.6f}, control {c['mean2'] / M:+.6f}, difference {(b['mean2'] - c['mean2']) / M:+.6f}")
    b, c = cells["BL_neck_bleeding"], cells["BL_neck_control"]
    print(f"  neck alone: moodle {b['bleeding_m']}, step {b['mean2'] / M:+.6f}, control {c['mean2'] / M:+.6f}, difference {(b['mean2'] - c['mean2']) / M:+.6f}")
    print(f"  the level-4 jump (n=4 minus n=3 differences): {((cells['BL_n4_bleeding']['mean2'] - cells['BL_n4_control']['mean2']) - (cells['BL_n3_bleeding']['mean2'] - cells['BL_n3_control']['mean2'])) / M:+.6f}; model 0.0165 m on Foot (S 20): {-per_part(0.0165, 20):+.6f}")
    print("== Sick 4 (food sickness 95 of 100; Sick moodle 4) on Hand_L: step per update / m (regen without 0.002)")
    for tag in ("SK_sick0_control", "SK_sick4", "SK_foodsick0.95", "SK_foodsick95", "SK_foodsick95_inflarger", "SK_foodsick0.95_inflarger", "SK_sick4_inflarger"):
        r = cells.get(tag)
        if r:
            print(f"  {tag:28s} sick moodle {r['sick']}: {r['mean2'] / M:+.6f}")
    print(f"  Sick 4 loss model 0.0165 m on a hand: {-per_part(0.0165, 10):+.6f}")
    print("== Heavy Load (an untouched Foot_L at 100): events per update and amount per event / m")
    hl = [r for r in rows if r["kind"] == "HL"]
    for want in (3, 4):
        v = [r for r in hl if r["want"] == want]
        ups = sum(r["updates"] for r in v)
        ev = sum(r["events"] for r in v)
        amt = float(v[0]["amount_first"]) / M
        print(f"  level {want}: {len(v)} players, {ev} events in {ups} updates = {ev / ups:.4f} per update (model 0.1); amount {amt:+.5f} per event; model x = 0.0165 / ((5 - level) / 10) -> {-per_part(0.0165 / ((5 - want) / 10), 20):+.5f}")
        print(f"     the loss stops at overall health 75: end values {[round(r['overall'], 2) for r in v]}")
    print("== Poison")
    for tag in ("PO_poison30_sick", "PO_poison30_nosick"):
        r = cells[tag]
        print(f"  {tag}: sick {r['sick']} step {r['mean2'] / M:+.6f}; model (0.0035 x min(30/10, 3) = 0.0105 m on a hand) {-per_part(0.0105, 10):+.6f}")
    print("== Food Eaten timer (13,000 x hunger value; cap 11,000; only at Hunger 0) and its health term")
    for r in rows:
        if r["kind"] == "FE":
            print(f"  {r['tag']:20s} {r['item']:12s} hunger value {float(r['hunger']):+.2f} hunger stat {r['hunger0']}: timer {r['timer1']} then {r['timer2']}; part step {float(r['steps'].split()[0]) / M:+.5f} per m (regen only 0.00200, with the timer 0.01700)")
    print("== Asleep")
    for tag in ("SL_asleep_none", "SL_asleep_hungry4"):
        print(f"  {tag}: {cells[tag]['mean2'] / M:+.6f} (awake 0.002000)")
    for r in rows:
        if r["kind"] == "PR":
            print(f"  pain reserve: {r['rows']} (fall per update {(float(r['rows'].split()[0]) - float(r['rows'].split()[1])) / M:.5f} per m; model 0.005)")


def part5():
    rows = load("dp5_inf")
    print("== A: Mortality 1")
    for r in rows:
        if r["kind"] in ("A", "A2"):
            print(f"  {r['kind']} N {r['N']} dead after one update {r['dead']}" + (f" health {set(r['health'].split())}" if r["kind"] == "A" else " (bitten part, Transmission 1)"))
    print("== B: the duration drawn at the start (hours; 60 players per cell); model interval (hours) and mean")
    MODEL = {2: (0, 30 / 3600), 3: (30 / 3600, 60 / 3600), 4: (3, 12), 5: (48, 72), 6: (168, 336)}
    for r in rows:
        if r["kind"] == "B":
            lo, hi = MODEL[r["mortality"]]
            f = {"none": 1.0, "RESILIENT": 1.25, "PRONE_TO_ILLNESS": 0.75}[r["trait"]]
            print(f"  Mortality {r['mortality']} {r['trait']:17s} N {r['N']} min {r['min']:.5f} max {r['max']:.5f} mean {r['mean']:.5f}   model [{lo * f:.5f}, {hi * f:.5f}] mean {(lo + hi) / 2 * f:.5f}  inside {lo * f - 1e-6 <= r['min'] and r['max'] <= hi * f + 1e-6}")
    for r in rows:
        if r["kind"] == "E":
            print(f"  E Transmission {r['transmission']}: never-bitten bodies infected {r['never_bitten_infected']} of {r['N']}")


def part5bot():
    rows = load("dp5_bot")
    for r in rows:
        if r["kind"] == "rate":
            print(f"  multiplier {r['mult']}: {r['seconds_per_update']:.3f} game seconds per update")
    print("== C: health against p = apparent infection / 100; model 100 (1 - p^4) once at or below 99, else untouched")
    pts = []
    for r in rows:
        if r["kind"] == "C":
            for item in r["rows"].split(" "):
                k, app, h, ov, sm, ss, fev, temp, dead, hs = item.split(":")
                pts.append((r["mortality"], r["rep"], float(app) / 100, float(h), float(ov), int(sm), float(ss), dead))
    edges = [0.25, 0.3, 0.35, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.99]
    print("  fraction  n   health mean (min..max)   model     max |h - model|   Sick moodle levels seen")
    for e in edges:
        v = [x for x in pts if abs(x[2] - e) <= 0.006 + (0.004 if e < 0.9 else 0)]
        if not v:
            continue
        h = [x[3] for x in v]
        model = [100 * (1 - x[2] ** 4) if 100 * (1 - x[2] ** 4) <= 99 else 100 for x in v]
        print(f"  {e:.2f}   {len(v):3d}   {sum(h) / len(h):7.2f} ({min(h):.2f}..{max(h):.2f})   {sum(model) / len(model):7.2f}   {max(abs(a - b) for a, b in zip(h, model)):.2f}   {sorted(set(x[5] for x in v))}")
    print("  Sick moodle level against p: " + "; ".join(f"level {lv}: p from {min(x[2] for x in pts if x[5] == lv):.3f} to {max(x[2] for x in pts if x[5] == lv):.3f}" for lv in sorted(set(x[5] for x in pts))))
    for r in rows:
        if r["kind"] == "D0":
            print("  D0", r)
        if r["kind"] == "D":
            print("  D fever and health (every 500 updates, m 4.5):", r["rows"][:1500])
        if r["kind"] == "C" and r["rep"] == 9:
            last = r["rows"].split(" ")[-3:]
            print("  death run (last rows k:app:health:overall:sickm:sick:fever:temp:dead:hs):", last)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--part", default="all")
    a = ap.parse_args()
    if a.part in ("4", "all"):
        part4()
    if a.part in ("5", "all"):
        part5()
    if a.part in ("5bot", "all"):
        part5bot()


if __name__ == "__main__":
    main()
