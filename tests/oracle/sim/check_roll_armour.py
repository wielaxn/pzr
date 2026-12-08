#!/usr/bin/env python3
"""Checks the damage-roll model of spec/sim/weapon-melee.md (WM6, WM7, WM8, WM8a) against the stock's goldens.

The model is `model_zombie_armour.py` (the zombie's worn clothes and their holes) times the weapon roll of WM6 (uniform over the weapon's
range, times the perk and Strength modifiers, the first target doubled). It is compared with:
  - golden `wpn3_xp-*` (WPN-PROBE-XP-1): 140 first hits at skill 0, Strength 5, panic, stress and arm pain 0, a fresh Generic01 zombie each swing;
    the 50 shoves and 30 stomps of the same run (`wpn3_xp_b-*` has the same blocks again);
  - golden `wpn2_melee-*` (WPN-PROBE-MELEE-2 `dmg` and `kind` blocks): the swings of bat, hammer, sledgehammer and spear (no sharpness)
    at skills 0 to 10.
Both goldens are read from `.local/golden/` and the script says so and exits 0 when they are not there.

What is printed: per weapon the stock's mean D with its standard error against the model's mean (z), the Kolmogorov-Smirnov distance of the pooled
shape of D / (2 x MaxDamage) between stock and model, and the same for rival models that the data reject (no clothes, the defense
kinds swapped, a sandbox factor of 1; no holes is printed for information). Exit 1 when the model fails its gates:
  the pooled mean of wpn3 within 3 standard errors; the KS distance of each pooled sample below the 5 percent critical value 1.36 / sqrt(n)
  plus 0.02 (the model is sampled, not exact); the three rivals that change the clothes' kinds or factor, above it. The shove and the stomp are
  printed for information (WPN-10).

    python3 tests/oracle/sim/check_roll_armour.py [--samples N] [--seed S]
"""
import argparse
import bisect
import json
import math
import random
import re
import statistics
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_zombie_armour as arm  # noqa: E402

ROOT = arm.ROOT
GOLDEN = ROOT / ".local" / "golden"
STRENGTH_FACTOR = 1.0       # the hitting modifier at Strength 5
STOMP_BASE = (0.7, 1.0)     # WM7 e
STOMP_PER_STRENGTH = 0.2
STOMP_SHOES_POWER = 2.1     # the default start shoes' stomping power (item script, class A)
STRENGTH = 5
BARE_HANDS = (0.2, 0.4)


def weapon_ranges():
    text = (arm.MEDIA / "scripts/generated/items/weapon.txt").read_text(encoding="utf-8-sig")
    out = {}
    for name in ("BaseballBat", "Axe", "Machete", "KitchenKnife", "Hammer", "SpearCrafted", "Plank", "Sledgehammer"):
        body = re.search(r"item %s\s*\{(.*?)\n    \}" % name, text, re.S).group(1)
        keys = dict(re.findall(r"(\w+)\s*=\s*([^,\n]+),", body))
        out[name] = (float(keys["MinDamage"]), float(keys["MaxDamage"]))
    return out


def perk_modifier(category, level):
    """WI7: blunt, axe and spear scripts hit 1.1 times at the perk's levels 3 to 6 and 1.2 times from 7; other categories 1."""
    if category not in ("blunt", "axe", "spear"):
        return 1.0
    return 1.2 if level >= 7 else (1.1 if level >= 3 else 1.0)


def load(folder):
    rows = []
    with open(folder / "mod_output.jsonl") as f:
        for line in f:
            if line.strip().startswith("{"):
                try:
                    rows.append(json.loads(line))
                except ValueError:
                    pass
    return rows


def first_roll(row):
    found = re.search(r"hitchar@\d+:([\d.]+)", row.get("events", ""))
    return float(found.group(1)) if found else None


def find_run(parent, prefix):
    runs = sorted((GOLDEN / parent).glob(prefix + "-*"))
    return runs[-1] if runs else None


def ks(sample_a, sample_b):
    a, b = sorted(sample_a), sorted(sample_b)
    grid = sorted(set(a[::max(1, len(a) // 200)] + b[::max(1, len(b) // 200)]))
    return max(abs(bisect.bisect_right(a, g) / len(a) - bisect.bisect_right(b, g) / len(b)) for g in grid)


def model_factor(rng, variant):
    if variant == "model":
        return arm.hit_factor("Generic01", rng, holes=True)
    if variant == "no holes":
        return arm.hit_factor("Generic01", rng, holes=False)
    if variant == "no clothes":
        return 1.0
    garments = arm.fresh_zombie("Generic01", rng)
    part = rng.choice(arm.HIT_PARTS)
    if variant == "swapped kinds":
        bite = sum(g.defense[part][0] for g in garments if part in g.defense and part not in g.holes)
        scratch = sum(g.defense[part][1] for g in garments if part in g.defense and part not in g.holes)
        return abs(1 - min((bite * 0.5 + scratch) * arm.ARMOUR_FACTOR, arm.MAX_DEFENSE) / 100)
    if variant == "factor 1":
        bite = sum(g.defense[part][0] for g in garments if part in g.defense and part not in g.holes)
        scratch = sum(g.defense[part][1] for g in garments if part in g.defense and part not in g.holes)
        return abs(1 - min((scratch * 0.5 + bite) * 1.0, 60) / 100)
    raise ValueError(variant)


def model_roll(rng, low, high, modifier, variant):
    return rng.uniform(low, high) * modifier * 2.0 * model_factor(rng, variant)


def check_wpn3(ranges, samples, rng):
    run = find_run("wpn_probes3", "wpn3_xp")
    if run is None:
        print("skipped: no golden wpn3_xp-* under .local/golden/wpn_probes3")
        return None
    rows = [r for r in load(run) if r.get("ev") == "m1_swing"]
    names = {"bat": "BaseballBat", "axe": "Axe", "machete": "Machete", "knife": "KitchenKnife", "hammer": "Hammer", "spear": "SpearCrafted",
             "plank": "Plank"}
    stock = defaultdict(list)
    for r in rows:
        if r["tag"].startswith("xp.") and r["weapon"] in names and first_roll(r) is not None:
            stock[r["weapon"]].append(first_roll(r))
    print("wpn3_xp: first hits at skill 0, Strength 5 (stock mean +- se; model mean from %d draws)" % samples)
    pooled_stock, pooled_z = [], []
    for weapon, rolls in stock.items():
        low, high = ranges[names[weapon]]
        model = [model_roll(rng, low, high, 1.0, "model") for _ in range(samples)]
        mean, error = statistics.mean(rolls), statistics.stdev(rolls) / math.sqrt(len(rolls))
        z = (mean - statistics.mean(model)) / error
        pooled_z.append(z)
        pooled_stock += [d / (2 * high) for d in rolls]
        print("  %-8s n %2d stock %.3f +- %.3f  model %.3f  z %+.1f  undefended %.3f" % (weapon, len(rolls), mean, error,
              statistics.mean(model), z, low + high))
    return pooled_stock, pooled_z


def check_wpn2(ranges, samples, rng):
    run = find_run("wpn_probes2", "wpn2_melee")
    if run is None:
        print("skipped: no golden wpn2_melee-* under .local/golden/wpn_probes2")
        return None
    weapons = {"bat_both": ("BaseballBat", "blunt"), "2handed_bat": ("BaseballBat", "blunt"), "hammer": ("Hammer", None),
               "1handed_hammer": ("Hammer", None), "sledge_both": ("Sledgehammer", "blunt"), "heavy_sledge": ("Sledgehammer", "blunt"),
               "spear_both": ("SpearCrafted", "spear"), "spear": ("SpearCrafted", "spear")}
    observed = []
    for r in load(run):
        if r.get("ev") != "m1_swing":
            continue
        block, _, name = r["tag"].partition(".")
        name = name.split(".")[0]
        if block not in ("dmg", "kind") or name not in weapons or first_roll(r) is None:
            continue
        if name.startswith("spear") and r["atHit"].get("Weapon") != "spear":
            continue                       # the spear had broken: the swing is another weapon's
        item, category = weapons[name]
        low, high = ranges[item]
        modifier = perk_modifier(category, r.get("level", 5))
        observed.append((first_roll(r) / (2 * modifier * high), low, high))
    return observed


def pooled_ks(observed, samples, rng, variant, repeats=20):
    shape = [shape_value for shape_value, _, _ in observed]
    model = [model_roll(rng, low, high, 1.0, variant) / (2 * high) for _, low, high in observed for _ in range(repeats)]
    return ks(shape, model), len(shape)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=int, default=20000)
    parser.add_argument("--seed", type=int, default=1)
    args = parser.parse_args()
    rng = random.Random(args.seed)
    ranges = weapon_ranges()
    failed = False

    got = check_wpn3(ranges, args.samples, rng)
    if got:
        stock_shape, zs = got
        combined = sum(zs) / math.sqrt(len(zs))
        print("  combined z over the weapons %+.2f (gate: within 3)" % combined)
        failed |= abs(combined) > 3
    observed2 = check_wpn2(ranges, args.samples, rng)
    run3 = find_run("wpn_probes3", "wpn3_xp")
    pooled = []
    if run3:
        keys = {"bat": "BaseballBat", "hammer": "Hammer", "spear": "SpearCrafted", "plank": "Plank"}
        for r in load(run3):
            if r.get("ev") == "m1_swing" and r["tag"].startswith("xp.") and r["weapon"] in keys and first_roll(r) is not None:
                low, high = ranges[keys[r["weapon"]]]
                pooled.append((first_roll(r) / (2 * high), low, high))
    if observed2:
        pooled += observed2
    if not pooled:
        return 0
    print("\npooled shape of D / (2 x MaxDamage x perk modifier), the %d hits of bat, hammer, sledgehammer, spear, plank (no sharpness):" % len(pooled))
    critical = 1.36 / math.sqrt(len(pooled)) + 0.02
    for variant in ("model", "no holes", "no clothes", "swapped kinds", "factor 1"):
        distance, n = pooled_ks(pooled, args.samples, rng, variant)
        if variant == "no holes":
            print("  %-14s KS %.3f (limit %.3f)  informational: the holes shift the shape by a little" % (variant, distance, critical))
            continue
        ok = distance < critical if variant == "model" else distance >= critical
        print("  %-14s KS %.3f (limit %.3f)  %s" % (variant, distance, critical, "ok" if ok else "FAIL"))
        failed |= not ok

    runs = sorted((GOLDEN / "wpn_probes3").glob("wpn3_xp*-*"))
    if runs:
        rows_all = [r for run in runs for r in load(run) if r.get("ev") == "m1_swing"]
        stomps = [first_roll(r) for r in rows_all if r.get("tag", "").startswith("xpstomp") and first_roll(r)]
        shoves = [first_roll(r) for r in rows_all if r.get("tag", "").startswith("xpshove") and first_roll(r)]
        stomp_model = [(rng.uniform(*STOMP_BASE) + STOMP_PER_STRENGTH * STRENGTH) * STOMP_SHOES_POWER * model_factor(rng, "model")
                       for _ in range(args.samples)]
        shove_model = [model_roll(rng, BARE_HANDS[0], BARE_HANDS[1], 1.0, "model") for _ in range(args.samples)]
        for label, stock, model in (("stomp", stomps, stomp_model), ("shove", shoves, shove_model)):
            if not stock:
                continue
            distance = ks(stock, model)
            limit = 1.36 / math.sqrt(len(stock)) + 0.02
            print("%s (informational, not a gate: WPN-10): %d in the stock, mean %.3f, model mean %.3f, KS %.3f (limit %.3f) %s" % (
                label, len(stock), statistics.mean(stock), statistics.mean(model), distance, limit, "inside" if distance < limit else "outside"))
    print("RESULT", "FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
