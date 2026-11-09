#!/usr/bin/env python3
"""Checks the server probes of the interaction, death, stats and inventory slices against the rules of spec/sim/player-*.md.
    python3 tests/oracle/player/check_player_mine.py            # newest valid run of each probe under .local/golden/sim/
Exit 1 when a check fails. Standard library only."""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "sim"
bad = []


def newest(run_id):
    runs = sorted(p for p in (GOLD / run_id).glob("*/out.jsonl") if p.parent.name != "discarded")
    if not runs:
        return None
    return [json.loads(l) for l in runs[-1].read_text().splitlines() if l.startswith("{")]


def check(ok, what):
    print(("ok   " if ok else "FAIL ") + what)
    if not ok:
        bad.append(what)


def by(rows, tag, **kw):
    return [r for r in rows if r.get("tag") == tag and all(r.get(k) == v for k, v in kw.items())]


def death():
    rows = newest("player_death_d1")
    if rows is None:
        return print("skip death (no run)")
    k = by(rows, "after Kill")[0]
    check(k["dead"] and k["health"] == 0 and k["bodyhealth"] == 0 and "OnCharacterDeath" in k["events"] and "OnPlayerDeath" not in k["events"], "PE3 kill sets health 0 and fires only the character-death event")
    check(by(rows, "bodies after Kill")[0]["n"] == 0, "PE3 no body before die")
    d = by(rows, "after die")[0]
    check(d["bodies"] == 1 and d["floor"] == 2 and d["inv"] == 0, "PE4 body made, two hand items on the floor, inventory empty")
    b = by(rows, "body")[0]
    check(b["explored"] and b["isPlayer"] == "true" and not b["wasZombie"] and b["reanimate"] == -1 and b["items"] == 3, "PE6 body flags and 3 items")
    limits = {1: (0, 0), 2: (0, 0.00834), 3: (0, 0.01667), 4: (0, 12), 5: (48, 72), 6: (168, 336)}
    for r in by(rows, "reanimate", transmission=1, infected=1):
        lo, hi = limits[r["reanimate_option"]]
        vals = [float(x) for x in r["deltas_hours"].split(",")]
        check(all(lo - 1e-3 <= v <= hi + 1e-3 for v in vals), f"PE7 option {r['reanimate_option']} delays inside {lo}..{hi}")
    for r in by(rows, "reanimate", transmission=4):
        check(all(float(x) < 0 for x in r["deltas_hours"].split(",")), f"PE7 transmission 4 never reanimates (infected={r['infected']})")
    for r in by(rows, "reanimate", transmission=3):
        check(all(float(x) >= 0 for x in r["deltas_hours"].split(",")), f"PE7 transmission 3 always reanimates (infected={r['infected']})")
    texts = {r["hours"]: r["text"] for r in by(rows, "survived")}
    check(texts.get(1) == "1 hour" and texts.get(25) == "1 day, 1 hour" and texts.get(8760) == "1 year, 5 days", "PE9 survived texts")


def engine():
    rows = newest("player_interact_engine")
    if rows is None:
        return print("skip engine (no run)")
    for tag, n in (("time100_m1", 100), ("time100_m2", 50), ("time100_m4.5", 23), ("time60_default", 60)):
        check(by(rows, tag)[0]["updates_run"] == n, f"PJ2 {tag} finishes at update {n}")
    check(by(rows, "time-1")[0]["remaining"] == 1, "PJ2 maximum -1 never finishes")
    check("perform@0.090" in by(rows, "forceComplete_at_10")[0]["events"], "PJ3 forced completion performs")
    check(by(rows, "forceStop_at_10")[0]["events"] == "start,stop", "PJ3 forced stop")
    stops = {(r["call"], r["stopOnWalk"], r["stopOnRun"], r["stopOnAim"]): r["remaining"] == 0 for r in by(rows, "stop_rule")}
    check(stops[("StopAllActionQueueWalking", True, False, False)] and not stops[("StopAllActionQueueWalking", False, True, False)], "PJ5 walking call needs stopOnWalk")
    check(stops[("StopAllActionQueueRunning", False, True, False)] and not stops[("StopAllActionQueueRunning", True, False, False)], "PJ5 running call needs stopOnRun")
    unhappy = {r["level"]: r["maxTime"] for r in by(rows, "adjust_unhappy")}
    check(unhappy.get(2) == 150 and unhappy.get(3) == 175 and unhappy.get(4) == 200, "Lua time lengthening by Unhappy level")


def stats():
    rows = newest("player_stats_inv")
    if rows is None:
        return print("skip stats (no run)")
    s = {r["level"]: r["dsanity"] for r in by(rows, "sanity_panic")}
    check(abs(s[2] + 3.0e-7) < 1.5e-7 and abs(s[3] + 4.8e-7) < 1.5e-7 and abs(s[4] + 8.0e-7) < 1.5e-7, "PQ1 sanity steps")
    m = by(rows, "morale")
    check(abs(m[0]["after1"] - 0.70005) < 1e-4 and abs(m[1]["after1"] - m[1]["start"]) < 1e-6, "PQ2 morale refill and nicotine block")
    check(all(abs(r["stat"] - (r["level"] / 5 - 1)) < 1e-6 for r in by(rows, "fitness_stat")), "PQ4 fitness statistic")
    a = by(rows, "anger")[0]
    check(abs(-a["per_update"] / (a["multiplier"] * a["dmpd"]) - 1e-4) < 1e-6, "PQ5 anger decrease 0.0001")
    f = by(rows, "fever_growth")[0]
    check(abs(f["per_update"] - 4.8796e-3) < 2e-5 and abs(by(rows, "fever_reduce")[0]["per_update"] + 2 * 4.8796e-3) < 4e-5, "PQ3 fever growth and reduction")
    pri = by(rows, "set primary bat")[0]
    check("OnEquipPrimary" in pri["events"] and by(rows, "set primary bat again")[0]["events"] == "", "PN2 equip event once")
    check("onItemFall" in by(rows, "dropHeavyItems with bag in hand")[0]["events"], "PN6 heavy drop")


death(); engine(); stats()
sys.exit(1 if bad else 0)
