#!/usr/bin/env python3
"""Checks spec/sim/combat-hit.md S1 to S4 (the swing duration factor of a character: calculateCombatSpeed) against the oracle.
Cases: combat.speedall.* (every weapon of the scripts, 30 draws at skill 0 and at skill 10), combat.speed.* (states: skill, Fitness, hands, Axeman, endurance, load, arm
injuries, clothing). Test of a case: every draw lies inside the model's [low, high] (1e-4 slack), and when the model's range is wider than 0.01 the draws come within 0.03 of both
ends (random factor 1.1 to 1.2 on the deterministic base). Golden: tests/oracle/sim/run_combat_wave.sh 2 (run combatw2). Model: model_swing.py."""
import glob, json, re, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_swing as M

SLACK, SPREAD = 1e-4, 0.03
INJURY_KEY = {"setScratchTime": "scratch", "setCutTime": "cut", "setBurnTime": "burn", "setDeepWoundTime": "deep", "setBiteTime": "bite", "setFractureTime": "fracture", "setStitchTime": "stitch"}


def script_lines():
    dump = sorted(glob.glob(str(simcheck.ROOT / ".local" / "golden" / "items_dump" / "2*" / "snapshots.jsonl")))[-1]
    out = {}
    for line in open(dump):
        x = json.loads(line)
        if "full" in x:
            t = {}
            for s in x["script"]:
                m = re.match(r"\s*(\w+)\s*=\s*([^,]+),?", s)
                if m:
                    t[m.group(1).lower()] = m.group(2).strip()
            out[x["full"]] = t
    return out


def check_case(case, reads, levels, scr):
    d = case["desc"]; rec = d["rec"]; t = scr[d["weapon"]]
    base_speed = float(t.get("basespeed", 1.0)); heavy = t.get("swinganim") == "Heavy"
    slow, floor = 0.0, False
    inj = d.get("injury")
    if inj:
        part, kind, value = inj
        if kind not in INJURY_KEY:
            return None
        slow, floor = M.arm_effect(part, **{INJURY_KEY[kind]: value})
    pain = d.get("pain")
    if pain:
        s2, f2 = M.arm_effect(pain[0], added=pain[1])
        slow, floor = slow + s2, floor or f2
    cloth = 1.0
    for full in d.get("wear") or []:
        cloth -= 1.0 - float(scr[full].get("combatspeedmodifier", 1.0))      # the shortfalls add
    e, l, wl = levels
    pre = M.base_value(rec, base_speed, wl, d["fitness"], e, l, d["both"], axeman=(d.get("trait") == "AXEMAN"), heavy=heavy, arm_slowing=slow, clothing=cloth)
    if floor:
        pre = 0.0           # held at the floor
    lo, hi = M.bounds(pre, heavy)
    if min(reads) < lo - SLACK or max(reads) > hi + SLACK:
        return f"draws {min(reads):.4f}..{max(reads):.4f} outside model {lo:.4f}..{hi:.4f}"
    if hi - lo > 0.01 and (max(reads) < hi - SPREAD or min(reads) > lo + SPREAD):
        return f"draws {min(reads):.4f}..{max(reads):.4f} do not reach the ends of model {lo:.4f}..{hi:.4f}"
    return ""


def main():
    scr = script_lines()
    run_id, results = simcheck.load_results("combatw2")
    run3, results3 = simcheck.load_results("combatw3")
    run_id = f"{run_id} + {run3}"
    results = dict(results, **results3)
    bad, n, skipped = [], 0, 0
    for case in simcheck.load_cases("combat", "combatspeedall"):
        r = results.get(case["id"])
        if not r or not r["ok"]:
            bad.append((case["id"], "no result")); continue
        d = case["desc"]; rec = d["rec"]
        for k, level in enumerate((0, 10)):
            wl = 0 if rec["ranged"] or rec["perk"] is None else (level if "base:axe" in rec["categories"] else max(0, level - 1))
            c = dict(case); c["desc"] = dict(d, fitness=level, both=rec["two_handed"])
            msg = check_case(c, r["reads"][30 * k:30 * k + 30], (0, 0, wl), scr)
            n += 1
            if msg:
                bad.append((case["id"] + f" skill {level}", msg))
    for case in simcheck.load_cases("combat", "combatspeed") + simcheck.load_cases("combat", "combatspeed2"):
        r = results.get(case["id"])
        if not r or not r["ok"]:
            if case["id"].endswith("Jumper_RoughWool") or "setBandaged" in case["id"]:
                continue        # the item name does not exist in this build
            bad.append((case["id"], f"error {r and r.get('error')}")); continue
        e, l, wl = r["reads"][:3]
        msg = check_case(case, r["reads"][3:], (e, l, wl), scr)
        if msg is None:
            skipped += 1
        else:
            n += 1
            if msg:
                bad.append((case["id"], msg))
    print(f"swing: {n} checked, {skipped} not modelled yet, golden {run_id}, {len(bad)} differ")
    for b in bad[:14]:
        print("  ", b)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
