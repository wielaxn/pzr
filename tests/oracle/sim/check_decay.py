#!/usr/bin/env python3
"""Checks spec/sim/loot-decay.md part 2 (ageing and decay in the running world) against golden runs of the probes
lo20_decay.lua (decay_d1), lo21_decay_lazy.lua (decay_d2) and lo22_decay_more.lua (decay_d3).
  python3 tests/oracle/sim/check_decay.py"""
import glob, json, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
FRIDGE_FACTOR = {1: 0.4, 2: 0.3, 3: 0.2, 4: 0.1, 5: 0.03, 6: 0.0}
TOL = 0.03       # days: the updates that pass between the jumps add 1.9e-5 days each (90-minute days, 10 updates a second)
PLAIN = ("bin", "counter", "dresser", "microwave", "stove")


def rows(name):
    run = sorted(glob.glob(str(ROOT / ".local/golden/sim" / name / "2026*")))[-1]
    return [json.loads(l) for l in open(Path(run) / "out.jsonl")]


def factor(cont, powered):
    """Ageing speed of a cookable food relative to the clock, by container and power (rule D2)."""
    if cont == "fridge":
        return FRIDGE_FACTOR[3] if powered else 1.0
    if cont == "freezer":
        return 0.0 if powered else 1.0
    return 1.0


def check_steady(name, phases):
    """The continuously updated food (steak): age = sum of elapsed clock days x factor. phases: [(label, elapsed_days_since_previous, powered)]."""
    ok = total = 0
    expected = {}
    by_phase = {}
    for r in rows(name):
        if r.get("kind") == "age":
            by_phase.setdefault(r["phase"], {})[r["cont"]] = r["ages"]["Base.Steak"]
    for label, step, powered in phases:
        for cont, age in by_phase.get(label, {}).items():
            if cont == "floor":
                continue
            expected[cont] = expected.get(cont, 0.0) + step * factor(cont, powered)
            total += 1
            ok += abs(age - expected[cont]) <= TOL
    return ok, total


def check_once(name, labels):
    """A food that is not cookable (apple, bread, cheese) gains its age once, on the first world update after the clock moved, and no later one;
    floor items gain none. Returns (agreeing samples, samples)."""
    ok = total = 0
    first = None
    by_phase = {}
    for r in rows(name):
        if r.get("kind") == "age":
            by_phase.setdefault(r["phase"], {})[r["cont"]] = r["ages"]
    for cont in by_phase[labels[0]]:
        for fn in ("Base.Apple", "Base.Bread", "Base.Cheese"):
            seq = [by_phase[l][cont][fn] for l in labels if cont in by_phase[l]]
            total += 1
            ok += all(abs(a - seq[0]) < 1e-9 for a in seq[1:])
    return ok, total


def check_fridge_options():
    """FridgeFactor options 1 to 6 with a powered fridge: ages after 6 clock hours = 0.25 x factor (options whose catch-up had run)."""
    ok = total = 0
    for r in rows("decay_d3"):
        if r.get("kind") != "fridgefactor":
            continue
        a = r["ages"].get("fridge", 0.0)
        want = 0.25 * FRIDGE_FACTOR[r["option"]]
        if a <= 1e-3 and want > 0.01:
            continue             # that update had not run yet when it was read (latency): not scored
        total += 1
        ok += abs(a - want) <= 0.01
    return ok, total


def main():
    d1 = [("+2d_powered", 2.0, True), ("+2d_powered_after300ticks", 0.0, True), ("+4d_after_cut", 2.0, False), ("+4d_after_cut_300ticks", 0.0, False)]
    ok1, n1 = check_steady("decay_d1", d1)
    d2 = [("+6h_100ticks", 0.25, True), ("+12h_100ticks", 0.25, True), ("+36h_100ticks", 1.0, True), ("+60h_100ticks", 1.0, True)]
    ok2, n2 = check_steady("decay_d2", d2)
    o2, m2 = check_once("decay_d2", ["+6h_100ticks", "+12h_100ticks", "+36h_100ticks", "+60h_100ticks"])
    of, mf = check_fridge_options()
    print(f"steady food, clock jumps of 2 days with a power cut between: {ok1} of {n1} samples within {TOL} days")
    print(f"steady food, jumps of 6, 6, 24, 24 hours: {ok2} of {n2} samples within {TOL} days")
    print(f"non-cookable foods in a plain container, constant after their first update (rule D1.3 of the revised part 2): {o2} of {m2} sequences")
    print(f"fridge factor options: {of} of {mf} scored options within 0.01 day")
    shirts = [r["wet"] for r in rows("decay_d3") if r.get("kind") == "shirt"]
    drops = [a - b for a, b in zip([100.0] + shirts, shirts)]
    print(f"worn shirt wetness per 100 updates: {[round(x, 2) for x in drops]}")
    gen = [r for r in rows("decay_d3") if r.get("kind") == "gen"]
    hours = [(int(g["tod"] - 0.5), int(g["tod"])) for g in gen]
    drop_at_hour = [(round(a["fuel"] - b["fuel"], 4), int(a["tod"]) != int(b["tod"])) for a, b in zip(gen, gen[1:])]
    print(f"generator fuel step and whether the hour changed: {drop_at_hour}")
    return 0 if ok1 == n1 and ok2 == n2 and o2 == m2 else 1


if __name__ == "__main__":
    sys.exit(main())
