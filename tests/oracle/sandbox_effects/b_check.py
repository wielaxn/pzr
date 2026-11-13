#!/usr/bin/env python3
"""b_check: tests the rules of the part B sandbox effects (spec fragment SB-Z, SB-L, SB-T, SB-S, SB-X, SB-C) against the three goldens
.local/golden/sim/sandbox_b_a, sandbox_b_b and sandbox_b_c (written by b_probe_a.lua, b_probe_b.lua and b_probe_c.lua).
Usage: python3 tests/oracle/sandbox_effects/b_check.py       (standard library only; prints one verdict per rule and exits 1 on a failure)
Shares are tested at 4 sigma, wound tables by the chi-square of the four outcomes (3 degrees of freedom, 16.3 = p 0.001), exact rules exactly.
"""
import glob
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "sim"
FAILS = []


def rows(run):
    files = sorted(glob.glob(str(GOLD / run / "*" / "out.jsonl")))
    if not files:
        raise SystemExit(f"no golden for {run}")
    return [json.loads(line) for line in open(files[-1])]


def verdict(name, ok, detail=""):
    print(("ok   " if ok else "FAIL ") + name + (("  " + detail) if detail else ""))
    if not ok:
        FAILS.append(name)


def share_ok(k, n, p, sigmas=4.0):
    sd = math.sqrt(n * p * (1 - p)) or 1.0
    return abs(k - n * p) <= sigmas * sd


def wound_model(a, b, c, n):
    pn = max(0.0, min(1.0, (a + 1) / 100))
    pl = max(0.0, min(1.0, (99 - b) / 100))
    pb = max(0.0, min(1.0, (99 - c) / 100))
    pw = 1 - pn
    return [n * pn, n * pw * (1 - pb) * (1 - pl), n * pw * (1 - pb) * pl, n * pw * pb]


def thresholds(side, option, melee=-5):
    a, b, c = 15 + melee, 65, 85
    if side == "BEHIND":
        a, b, c = a - 15, b - 35, c - 25
        give = {1: (15, 35, 25), 2: (7, 23, 17)}
    elif side in ("LEFT", "RIGHT"):
        a, b, c = a - 30, b - 27, c - 7
        give = {1: (30, 27, 7), 2: (15, 15, 4)}
    else:
        return a, b, c
    ga, gb, gc = give.get(option, (0, 0, 0))
    return a + ga, b + gb, c + gc


def check_a(a):
    # X: experience multipliers
    by = {}
    for r in a:
        if r.get("kind") == "xp" and not r["toggle"]:
            by.setdefault(r["perk"], {})[r["m"]] = r["delta"]
    with_option = {p: v for p, v in by.items() if any(r2["hasopt"] for r2 in a if r2.get("kind") == "xp" and r2["perk"] == p)}
    verdict("SB-X1 35 skills have an option", len(with_option) == 35, str(len(with_option)))
    linear = all(abs(v[m] - v[1] * m) < 1e-3 for v in with_option.values() for m in (0, 0.5, 3, 10))
    verdict("SB-X1 per-skill option is linear in the gain", linear)
    verdict("SB-X1 base gain 25 or 100", all(v[1] in (25, 100) for v in with_option.values()))
    verdict("SB-X1 category skills gain nothing", all(v[1] == 0 for p, v in by.items() if p not in with_option) and len(by) - len(with_option) == 7)
    glob_rows = [r for r in a if r.get("kind") == "xp" and r["toggle"]]
    base = {r["perk"]: r["delta"] for r in glob_rows if r["global"] == 1}
    verdict("SB-X1 global applies with the toggle and per-skill is ignored", all(abs(r["delta"] - base[r["perk"]] * r["global"]) < 1e-3 for r in glob_rows))
    nb = [r for r in a if r.get("kind") == "xp_noboost"][0]
    verdict("SB-X1 no multiplier without the boost flag", nb["delta"] == 100)
    # R: wound table
    for r in a:
        if r.get("kind") != "rear":
            continue
        t = thresholds(r["side"], r["rear"], r["melee"])
        model = wound_model(*t, r["N"])
        obs = [r["count"].get(k, 0) for k in ("none", "scratch", "cut", "bite")]
        chi = sum((o - m) ** 2 / m for o, m in zip(obs, model) if m > 0.5)
        zero_ok = all(o == 0 for o, m in zip(obs, model) if m == 0)
        verdict(f"SB-Z14 {r['side']} option {r['rear']}", chi < 16.3 and zero_ok, f"chi2 {chi:.1f}")
    # W: wound infection
    levels = {r["factor"]: r["level"] for r in a if r.get("kind") == "woundlevel"}
    sumlevels = 0.5 + 0.8
    ok = all(abs(levels[f] - min(100.0, sumlevels * 10 * f)) < 1e-3 for f in levels)
    verdict("SB-C5 wound infection formula", ok, str(levels))
    # Z1 speed mix
    for r in a:
        if r.get("kind") == "speedmix" and r["speed"] == 4:
            p = r["sprinter_pct"] / 100
            n = r["n"]
            s = r["byspeed"]
            ok = share_ok(s.get("1", 0), n, p)
            rest = n - s.get("1", 0)
            if rest:
                ok = ok and share_ok(s.get("2", 0), rest, 0.5)
            verdict(f"SB-Z1 speed 4 sprinter {r['sprinter_pct']}", ok, str(s))
        if r.get("kind") == "speedmix" and r["speed"] in (1, 2, 3):
            verdict(f"SB-Z1 speed {r['speed']} all one kind", list(r["byspeed"].keys()) == [str(r["speed"])])
    # Z7 crawl under vehicle
    chance = {1: 0.0, 2: 0.05, 3: 0.10, 4: 0.25, 5: 0.50, 6: 0.75, 7: 1.0}
    for r in a:
        if r.get("kind") == "crawlveh":
            verdict(f"SB-Z7 option {r['option']}", share_ok(r["counts"].get("true", 0), r["n"], chance[r["option"]], 4.5), str(r["counts"]))
    # Z8 active only at 09:00 (day)
    ao = {r["option"]: r for r in a if r.get("kind") == "activeonly"}
    verdict("SB-Z8 option 1 all active", ao[1]["inactive"].get("true", 0) == 0)
    verdict("SB-Z8 option 2 all inactive and kind 3", ao[2]["inactive"].get("true", 0) == 60 and list(ao[2]["speed"]) == ["3"])
    verdict("SB-Z8 option 3 all active by day", ao[3]["inactive"].get("true", 0) == 0)
    # Z4 cognition 4 with door opening
    cg = [r for r in a if r.get("kind") == "cognition"]
    for r in cg:
        if r["option"] == 4:
            verdict(f"SB-Z4 option 4 at {r['door_pct']}", share_ok(r["counts"].get("1", 0), r["n"], r["door_pct"] / 100, 4.5), str(r["counts"]))
        if r["option"] == 1:
            verdict("SB-Z4 option 1", r["counts"] == {"1": r["n"]})
    # Z9 fake dead
    fd = {r["option"]: r["counts"] for r in a if r.get("kind") == "fakedead"}
    verdict("SB-Z9 fake dead 1, 2 stay and 3 never", fd[1] == {"true": 40} and fd[2] == {"true": 40} and fd[3] == {"false": 40})
    # T: day-night cycle at 09:00
    dn = {r["option"]: r for r in a if r.get("kind") == "daynight"}
    verdict("SB-T2 option 3 both day and night at 09:00", dn[3]["isDay"] is True and dn[3]["isNight"] is True and dn[1]["isNight"] is False)
    nl = [r["climate"] for r in a if r.get("kind") == "nightlength"]
    verdict("SB-T5 night length changes nothing", all(c == nl[0] for c in nl))
    # S: skeleton share
    for r in a:
        if r.get("kind") == "skeleton":
            p = 1 / (15 - r["option"])
            verdict(f"SB-T6 skeleton share at {r['option']}", share_ok(r["counts"].get("true", 0), r["n"], p), str(r["counts"]))
    # O: options at start
    o0 = {r["name"]: r["v"] for r in a if r.get("kind") == "opt0"}
    verdict("SB-S1 defaults at start (run a)", o0["WaterShut"] == "2" and o0["WaterShutModifier"] == "14" and o0["Alarm"] == "4")


def check_b(b):
    o0 = {r["name"]: r["v"] for r in b if r.get("kind") == "opt0"}
    verdict("SB-S1 a dedicated server draws no shut-off days", o0["WaterShut"] == "9" and o0["ElecShut"] == "7" and o0["WaterShutModifier"] == "14" and o0["ElecShutModifier"] == "14" and o0["AlarmDecayModifier"] == "14")
    al = [r for r in b if r.get("kind") == "alarms"][0]
    verdict("SB-S4 alarmed share at option 6 (1 in 4 of buildings with more than two rooms)", share_ok(al["alarmed_big"], al["big"], 0.25) and al["alarmed_small"] == 0, f"{al['alarmed_big']} of {al['big']}")
    verdict("SB-S3 decay days uniform 0 to 179", al["decay_min"] == 0 and al["decay_max"] == 179 and abs(al["decay_mean"] - 89.5) < 3)
    dec = [int(x) for x in [r for r in b if r.get("kind") == "alarm_decays"][0]["values"].split(",") if x]
    bins = [sum(1 for d in dec if lo <= d < lo + 30) for lo in range(0, 180, 30)]
    exp = len(dec) / 6
    verdict("SB-S3 decay days flat over six 30-day bins", sum((x - exp) ** 2 / exp for x in bins) < 20.5, str(bins))
    for r in b:
        if r.get("kind") == "cognition2":
            if r["option"] in (2, 3):
                verdict(f"SB-Z4 fresh zombies at option {r['option']} are unset", r["counts"] == {"-1": r["n"]})
            if r["option"] == 4:
                verdict("SB-Z4 option 4 at 50 (fresh)", share_ok(r["counts"].get("1", 0), r["n"], 0.5, 4.5))
    pool = {}
    for r in b:
        if r.get("kind") == "crawlveh2":
            k, n = pool.get(r["option"], (0, 0))
            pool[r["option"]] = (k + r["counts"].get("true", 0), n + r["n"])
    for opt, p in ((2, 0.05), (3, 0.10), (4, 0.25)):
        k, n = pool[opt]
        verdict(f"SB-Z7 hold-out option {opt}", share_ok(k, n, p, 4.0), f"{k} of {n}")
    at = {r["tag"]: r for r in b if r.get("kind") == "attached"}
    s = at["start value 40"]
    verdict("SB-Z10 attached weapons at 40", share_ok(s["counts"].get("1", 0), s["n"], 0.40))
    r2 = at["runtime value 100 (cached?)"]
    verdict("SB-R2 the chance is read once", share_ok(r2["counts"].get("1", 0), r2["n"], 0.40) and r2["counts"].get("1", 0) < 100)


def check_c(c):
    ld = {r["option"]: r for r in c if r.get("kind") == "lockeddraw"}
    door = {1: 0.0, 2: 0.05, 3: 0.10, 4: 0.50, 5: 0.60, 6: 0.70}
    window = {1: 0.05, 2: 0.10, 3: 0.50, 4: 0.60, 5: 0.70, 6: 0.70}
    for v in range(1, 7):
        r = ld[v]
        verdict(f"SB-L10 doors at option {v}", share_ok(r["locked_doors"], r["doors"], door[v]) if door[v] else r["locked_doors"] == 0, f"{r['locked_doors']} of {r['doors']}")
        verdict(f"SB-L10 windows at option {v} (shifted table)", share_ok(r["locked_windows"], r["windows"], window[v]), f"{r['locked_windows']} of {r['windows']}")
    at = {r["tag"]: r for r in c if r.get("kind") == "attached2"}
    verdict("SB-Z10 chance 100 gives every zombie a weapon", at["start (chance 100)"]["counts"] == {"1": 150})
    verdict("SB-Z10 remove zombie loot skips a weapon whose multiplier is 0", at["remove zombie loot, melee loot 0"]["counts"].get("0", 0) > 5 and at["keep zombie loot, melee and ranged loot 0"]["counts"] == {"1": 150})
    cyc = {r["tag"]: r for r in c if r.get("kind") == "cycle"}

    def inside(r, key, lo, hi):
        return r[key]["lo"] >= lo - 1e-6 and r[key]["hi"] <= hi + 1e-6

    verdict("SB-T3 no weather", cyc["ClimateCycle 2"]["precip"]["hi"] == 0 and cyc["ClimateCycle 2"]["wind"]["hi"] == 0)
    verdict("SB-T3 endless rain ranges", inside(cyc["ClimateCycle 3"], "precip", 0.1, 0.5) and inside(cyc["ClimateCycle 3"], "wind", 0.0, 0.3))
    verdict("SB-T3 endless storm ranges", inside(cyc["ClimateCycle 4"], "precip", 0.5, 1.0) and inside(cyc["ClimateCycle 4"], "wind", 0.3, 1.0))
    verdict("SB-T3 endless snow", inside(cyc["ClimateCycle 5"], "precip", 0.1, 0.5) and inside(cyc["ClimateCycle 5"], "temp", -20, 0) and cyc["ClimateCycle 5"]["snowing_samples"] >= cyc["ClimateCycle 5"]["n"] - 2)
    verdict("SB-T3 endless blizzard with fog", inside(cyc["ClimateCycle 6"], "precip", 0.5, 1.0) and inside(cyc["ClimateCycle 6"], "temp", -20, 0) and cyc["ClimateCycle 6"]["fog"]["lo"] > 0.1)
    verdict("SB-T3 blizzard with no fog", cyc["ClimateCycle 6 with FogCycle 2"]["fog"]["hi"] == 0)
    verdict("SB-T3 fog cycle", cyc["FogCycle 2 (ClimateCycle 1)"]["fog"]["hi"] == 0 and inside(cyc["FogCycle 3 (ClimateCycle 1)"], "fog", 0.1, 1.0) and cyc["FogCycle 3 (ClimateCycle 1)"]["fog"]["mean"] > 0.3)
    dn = {r["option"]: r for r in c if r.get("kind") == "daynight2"}
    verdict("SB-T2 endless day after a midnight", dn[2]["season"]["getDawn"] == 0 and dn[2]["season"]["getDusk"] == 0 and dn[2]["season"]["getDaylight"] == 24 and dn[2]["isNight"] is False)
    verdict("SB-T2 endless night after a midnight", dn[3]["season"]["getDaylight"] == 0 and dn[3]["isDay"] is False and dn[3]["isNight"] is True and dn[3]["strength"] == 0)
    verdict("SB-T2 normal cycle", 6.5 < dn[1]["season"]["getDawn"] < 7.5 and 21 < dn[1]["season"]["getDusk"] < 22)


def main():
    check_a(rows("sandbox_b_a"))
    check_b(rows("sandbox_b_b"))
    check_c(rows("sandbox_b_c"))
    print(f"{len(FAILS)} failed" if FAILS else "all passed")
    return 1 if FAILS else 0


if __name__ == "__main__":
    sys.exit(main())
