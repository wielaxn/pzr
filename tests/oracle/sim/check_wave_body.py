#!/usr/bin/env python3
"""Checks the body figures measured in the combat wave (spec/sim/skills-traits.md T8b, spec/sim/body-skills.md N1): panic of a claustrophobic character by room size, and the nutrition
weight, calories and nutrients per update. Golden: tests/oracle/sim/run_combat_wave.sh 5 (run combatw5). Single-precision reads: the tolerance is the 32-bit resolution of the value."""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck

PANIC_RATE = 0.3375            # per update and per unit of the raw multiplier, at room size 0
PANIC_ROOM_SIZE = 63           # squares at which the rate reaches 0
WEIGHT_GAIN = 8.6667e-7        # kg per update and per unit multiplier below 75 kg
WEIGHT_LIMIT = 75.0
CALORIE_PER_KG = 1.0 / 15000   # calories lost per update per kg and per unit multiplier
NUTRIENT_RATE = {"protein": 2.8667e-4, "carbohydrate": 1.1667e-3, "lipid": 3.7667e-4}
START_CALORIES = 800.0


def close(a, b, rel=1e-4, absolute=2e-6):
    return abs(a - b) <= max(absolute, rel * max(abs(a), abs(b)))


def main():
    run_id, results = simcheck.load_results("combatw5")
    bad = []
    n = 0
    for c in simcheck.load_cases("combat", "phobia"):
        r = results[c["id"]]
        if not r["ok"]:
            bad.append((c["id"], r.get("error"))); continue
        m = c["setup"]["multiplier"]
        reads = r["reads"]
        trait = c["id"].endswith("claustrophobic") or ".m" in c["id"]
        size = reads[0]
        step = m * PANIC_RATE * max(0.0, 1.0 - size / PANIC_ROOM_SIZE) if trait else 0.0
        want = [step, 2 * step] if len(reads) == 3 else [step]
        n += 1
        for got, w in zip(reads[1:], want):
            if not close(got, w, rel=2e-5, absolute=1e-6):
                bad.append((c["id"], f"room {size} reads {reads[1:]} want {want}")); break
    for c in simcheck.load_cases("combat", "nutrition"):
        r = results[c["id"]]
        if not r["ok"]:
            bad.append((c["id"], r.get("error"))); continue
        m = c["setup"]["multiplier"]
        w0 = float(c["id"].split(".w")[1].split(".m")[0].replace("p", "."))
        for k, updates in enumerate((1, 20)):
            x = r["reads"][7 * k:7 * k + 7]
            weight, cal, prot, carb, lip, inc, dec = x
            n += 1
            want_w = w0 + (WEIGHT_GAIN * m * updates if w0 < WEIGHT_LIMIT else 0.0)
            checks = [("weight", weight, want_w, 3e-7 + 1e-7 * w0 / 100, 0), ("calories", cal - START_CALORIES, -CALORIE_PER_KG * w0 * m * updates, 0, 8e-4),
                      ("protein", prot, -NUTRIENT_RATE["protein"] * m * updates, 1e-6, 0), ("carbohydrate", carb, -NUTRIENT_RATE["carbohydrate"] * m * updates, 1e-6, 0),
                      ("lipid", lip, -NUTRIENT_RATE["lipid"] * m * updates, 1e-6, 0)]
            for name, got, want, atol, f32tol in checks:
                if abs(got - want) > max(atol, f32tol) + 2e-3 * abs(want):
                    bad.append((c["id"], f"{name} after {updates}: {got} want {want}")); break
            else:
                if inc != (w0 < WEIGHT_LIMIT) or dec:
                    bad.append((c["id"], f"flags inc {inc} dec {dec}"))
    print(f"wave body: {n} checks (phobia by room size, nutrition), golden {run_id}, {len(bad)} differ")
    for b in bad[:14]:
        print("  ", b)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
