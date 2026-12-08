#!/usr/bin/env python3
"""Report of WPN-PROBE-ARMOUR-1 (tests/oracle/weapons/wpn5_armour_suite.lua through melee_runs.lua blocks armdress, armdressed, armnaked;
spec/sim/weapon-melee.md WM8a, spec/sim/clothing.md D1 to D5, spec/data/clothing-outfits.md O3 to O7).

    python3 tests/oracle/weapons/wpn5_armour_report.py RUN [RUN ...] [--part env|dress|spread|order|garments|swings|all] [--model N] [--json OUT]

RUN is a folder of `.local/motion/` or `.local/golden/wpn_probes5/` (its mod_output.jsonl) or such a file. Several runs are pooled and also printed one by one (the spread
between runs is the noise of the stock).

env:    the sandbox values and the clock of the run, the solo character's worn items.
dress:  per fresh Generic01 zombie: garments per zombie, the set of body locations (one garment a location?), the item sets, holes per zombie, the armour factor
        of the ten hit parts from the character's own defense call (mean, share bare, share at a jacket's factor or better, per part), the same factor rebuilt from the
        item getters (scratch, bite, covered parts, holes: they must agree), the stability of the read 10 updates later, the zombie's inventory against its worn items;
        next to it the model of tests/oracle/sim/model_zombie_armour.py as it is and with its two missing rules (one garment a location, the outermost layer first).
spread:  per run the creation numbers and garment shares and the spread between runs against the standard error inside a run.
garments: the script numbers of every garment type seen (scratch, bite, neck modifier, can have holes, covered parts).
order:  from the holes of the stock's zombies: which garment of a pair takes the hole when both cover the part (the outermost layer first?).
swings: the damage number D of the bat at dressed and naked zombies: range, mean, the probability integral transform of every dressed swing under the zombie's own ten
        factors (uniform when D = roll x the factor of a part drawn from the ten), naked swings inside 1.6 to 2.2.
Standard library only (the model needs the install's files; --model 0 skips it).
"""
import argparse
import collections
import json
import math
import random
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "sim"))

BODY = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck",
        "Groin", "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"]
HIT_PARTS = 10
NECK = 9
ARMOUR_FACTOR, MAX_DEFENSE, SCRATCH_SHARE = 2.0, 85.0, 0.5
JACKET_FACTOR = 0.55                 # a jacket over a jumper: 2 x (12.5 + 10) = 45 -> 0.55; alone (25, 10): 0.55 too
BAT_UNDEFENDED = (1.6, 2.2)          # twice MinDamage to twice MaxDamage of the bat (WM6, WM7)


def load(path):
    p = Path(path)
    p = p / "mod_output.jsonl" if p.is_dir() else p
    rows = []
    with open(p) as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    rows.append(json.loads(line))
                except ValueError:
                    pass
    return rows


def factor(bite, scratch):
    total = min((min(100.0, scratch) * SCRATCH_SHARE + min(100.0, bite)) * ARMOUR_FACTOR, MAX_DEFENSE)
    return abs(1.0 - total / 100.0)


def parse_def(text):
    """'b0,...,b17;s0,...,s17' -> (bites, scratches) as floats (nan for a read that failed)."""
    b, _, s = text.partition(";")

    def nums(t):
        out = []
        for v in t.split(","):
            try:
                out.append(float(v))
            except ValueError:
                out.append(float("nan"))
        return out
    return nums(b), nums(s)


def hit_factors(defense_text):
    b, s = parse_def(defense_text)
    return [factor(b[i], s[i]) for i in range(HIT_PARTS)]


class Item:
    def __init__(self, text):
        f = text.split("|")
        self.loc, self.full, self.cond, self.can_holes = f[0], f[1], f[2], f[3] == "true"
        self.scratch, self.bite = float(f[4]), float(f[5])
        self.holes_n = int(float(f[7])) if f[7].replace(".", "").isdigit() else -1
        self.holed = {int(x) for x in f[8].split("+") if x.isdigit()}
        self.covered = {int(x) for x in f[9].split("+") if x.isdigit()}
        self.neck = float(f[10]) if len(f) > 10 and f[10].replace(".", "").isdigit() else 1.0
        self.name = f[1].split(".")[-1]


def items_of(text):
    return [Item(t) for t in text.split(";") if t]


def factors_from_items(items):
    out = []
    for i in range(HIT_PARTS):
        live = [it for it in items if i in it.covered and i not in it.holed]
        mod = lambda it: it.neck if i == NECK else 1.0
        out.append(factor(sum(it.bite * mod(it) for it in live), sum(it.scratch * mod(it) for it in live)))
    return out


def mean_se(xs):
    if len(xs) < 2:
        return (xs[0] if xs else float("nan")), float("nan")
    return statistics.mean(xs), statistics.stdev(xs) / math.sqrt(len(xs))


def share(xs, pred):
    return 100.0 * sum(1 for x in xs if pred(x)) / len(xs) if xs else float("nan")


def share_se(p, n):
    return 100.0 * math.sqrt((p / 100.0) * (1 - p / 100.0) / n) if n else float("nan")


def zombies(rows):
    seen, out = set(), []
    for r in rows:
        if r.get("ev") == "arm_z" and r.get("k") not in seen:
            seen.add(r["k"])
            out.append(r)
    return out


def summarise(zs):
    """Everything the dress part prints, as numbers, for a list of arm_z rows."""
    res = {"n": len(zs)}
    if not zs:
        return res
    res["female"] = sum(1 for z in zs if z.get("female") == "true")
    res["outfits"] = dict(collections.Counter(z.get("outfit") for z in zs))
    wornN = [z["wornN"] for z in zs]
    res["worn_n"] = dict(sorted(collections.Counter(wornN).items()))
    res["worn_mean"] = statistics.mean(wornN)
    parsed = [items_of(z["worn"]) for z in zs]
    res["two_in_one_location"] = sum(1 for its in parsed if len({it.loc for it in its}) < len(its))
    res["jumper_and_hoodie"] = sum(1 for its in parsed if any("Jumper" in it.name or "Sweater" in it.name for it in its) and any("Hoodie" in it.name for it in its))
    holes_item = [sum(max(it.holes_n, 0) for it in its) for its in parsed]
    holes_call = [z["holes"] for z in zs]
    res["holes_mean"], res["holes_se"] = mean_se(holes_call)
    res["holes_by_visual_mean"] = statistics.mean([sum(len(it.holed) for it in its) for its in parsed])
    res["holes_dist"] = dict(sorted(collections.Counter(holes_call).items()))
    res["holes_item_matches_visual"] = sum(1 for its in parsed if all(it.holes_n == len(it.holed) for it in its))
    per_zombie, per_part = [], [[] for _ in range(HIT_PARTS)]
    rebuilt_bad = 0
    pairs = []
    for z, its in zip(zs, parsed):
        f = hit_factors(z["def"])
        g = factors_from_items(its)
        if any(abs(a - b) > 1e-4 for a, b in zip(f, g)):
            rebuilt_bad += 1
        per_zombie.append(statistics.mean(f))
        for i, v in enumerate(f):
            per_part[i].append(v)
            pairs.append(v)
    res["factor_mean"], res["factor_se"] = mean_se(per_zombie)
    res["bare_share"] = share(pairs, lambda v: v >= 0.9999)
    res["bare_se"] = share_se(res["bare_share"], len(zs))
    res["jacket_or_better"] = share(pairs, lambda v: v <= JACKET_FACTOR + 1e-6)
    res["jacket_se"] = share_se(res["jacket_or_better"], len(zs))
    res["rebuilt_disagree"] = rebuilt_bad
    res["per_part_bare"] = [round(share(p, lambda v: v >= 0.9999), 1) for p in per_part]
    res["per_part_mean"] = [round(statistics.mean(p), 3) for p in per_part]
    levels = collections.Counter(round(v, 2) for v in pairs)
    res["factor_levels"] = {k: round(100.0 * c / len(pairs), 2) for k, c in sorted(levels.items(), reverse=True)}
    res["stable"] = sum(1 for z in zs if z.get("same") == 1)
    res["inv_equal_worn"] = sum(1 for z in zs if z.get("invN") == z["wornN"] and z.get("wornLateN") == z["wornN"])
    res["inv_mean"] = statistics.mean([z["invN"] for z in zs if isinstance(z.get("invN"), (int, float))] or [float("nan")])
    res["inv_kept"] = sum(1 for z in zs if z.get("inv") is not None)
    res["stable_after_inventory"] = sum(1 for z in zs if z.get("sameAfterInv") == 1)
    late = [items_of(z.get("wornLate", "")) for z in zs]
    res["late_conditions"] = dict(sorted(collections.Counter(int(float(it.cond)) for its in late for it in its if it.cond.replace(".", "").isdigit()).items()))
    extra = collections.Counter()
    for z, its in zip(zs, parsed):
        worn_types = collections.Counter(it.full for it in its)
        inv_types = collections.Counter(t for t in (z.get("inv") or "").split(",") if t)
        for t, c in (inv_types - worn_types).items():
            extra[t] += c
    res["inventory_beyond_worn"] = dict(extra.most_common(12))
    sets = collections.Counter(tuple(sorted(it.name for it in its)) for its in parsed)
    res["sets_top"] = [(", ".join(k), round(100.0 * c / len(zs), 2)) for k, c in sets.most_common(14)]
    garments = collections.Counter(it.name for its in parsed for it in its)
    res["garment_share"] = {k: round(100.0 * c / len(zs), 1) for k, c in garments.most_common(40)}
    locs = collections.Counter((it.loc, it.name) for its in parsed for it in its)
    res["loc_of"] = {f"{k[0]}:{k[1]}": c for k, c in locs.most_common(60)}
    return res


def hole_order(zs):
    """For each pair of garments that both cover a part and one of them holds a hole there while the other does not: count who holds it."""
    outer = collections.Counter()
    for z in zs:
        its = items_of(z["worn"])
        for i in range(HIT_PARTS if False else 18):
            cover = [it for it in its if i in it.covered]
            holed = [it for it in cover if i in it.holed]
            clean = [it for it in cover if i not in it.holed]
            for h in holed:
                for c in clean:
                    outer[(h.loc, c.loc, h.name, c.name, c.can_holes)] += 1
    return outer


# the numbers other sources give for a fresh Generic01 zombie: (mean factor, share bare, share at a jacket's factor or better, holes per zombie)
# 'task' is the old spec's gate (model as it stands), 'ours' is crates/plugins/runtime/lua/tests/zombie_armour_creation.rs (WPN-9+8c, 20,000 zombies; standard errors by the stock's n)
OTHERS = {"task gate (model as it stands)": (0.839, 53.0, 25.0, 2.9), "ours (WPN-9+8c test)": (0.850, 53.8, 23.9, 2.94)}


def run_spread(runs):
    """(mean over runs, sd between runs, number of runs) of factor, bare share, jacket share, holes."""
    vals = []
    for _, rows in runs:
        zs = zombies(rows)
        if zs:
            r = summarise(zs)
            vals.append((r["factor_mean"], r["bare_share"], r["jacket_or_better"], r["holes_mean"]))
    if len(vals) < 3:
        return None
    return [(statistics.mean(c), statistics.stdev(c)) for c in zip(*vals)], len(vals)


def print_gates(s, spread=None):
    print("\n== creation numbers against the other sources (z = (stock - other) / the stock's standard error) ==")
    se = (s["factor_se"], s["bare_se"], s["jacket_se"], s["holes_se"])
    mine = (s["factor_mean"], s["bare_share"], s["jacket_or_better"], s["holes_mean"])
    print(f"stock ({s['n']} zombies): factor {mine[0]:.4f} +- {se[0]:.4f}, bare {mine[1]:.2f} +- {se[1]:.2f}, jacket or better {mine[2]:.2f} +- {se[2]:.2f}, holes {mine[3]:.3f} +- {se[3]:.3f}")
    for name, other in OTHERS.items():
        zs = [(m - o) / e for m, o, e in zip(mine, other, se)]
        line = f"  {name}: factor {other[0]}, bare {other[1]}, jacket {other[2]}, holes {other[3]}: z {zs[0]:+.1f}, {zs[1]:+.1f}, {zs[2]:+.1f}, {zs[3]:+.1f}"
        if spread:
            (stats, n) = spread
            zr = [(o - m) / (sd / math.sqrt(n)) for o, (m, sd) in zip(other, stats)]
            line += f"; against the {n} runs' own spread (mean +- sd / sqrt {n}) z {zr[0]:+.1f}, {zr[1]:+.1f}, {zr[2]:+.1f}, {zr[3]:+.1f}"
        print(line)
    if spread:
        (stats, n) = spread
        print("  runs: " + ", ".join(f"{k} {m:.4f} (sd {sd:.4f})" for k, (m, sd) in zip(("factor", "bare", "jacket", "holes"), stats)))


LAYER_OUTER_FIRST = ["base:jacket", "base:sweater", "base:tshirt", "base:tanktop"]


def layer_violations(zs):
    """Holes that sit under a whole outer garment: an inner garment of the chest holed at a part while an outer one (jacket over sweater over shirt) covers it unholed and can have holes."""
    rank = {loc: i for i, loc in enumerate(LAYER_OUTER_FIRST)}
    checked = violated = 0
    for z in zs:
        its = items_of(z["worn"])
        for part in range(18):
            cover = [it for it in its if part in it.covered and it.loc in rank]
            for inner in cover:
                if part not in inner.holed:
                    continue
                for outer in cover:
                    if rank[outer.loc] < rank[inner.loc] and outer.can_holes:
                        checked += 1
                        violated += part not in outer.holed
    return checked, violated


def joint_shares(zs):
    parsed = [{it.name for it in items_of(z["worn"])} for z in zs]
    n = len(zs)

    def has(d, prefix):
        return any(x.startswith(prefix) for x in d)
    out = {}
    for name, f in (("jumper", lambda d: has(d, "Jumper")), ("hoodie", lambda d: has(d, "Hoodie")), ("sweater location", lambda d: has(d, "Jumper") or has(d, "Hoodie")),
                    ("jacket", lambda d: has(d, "Jacket")), ("hat", lambda d: has(d, "Hat_")), ("glasses", lambda d: has(d, "Glasses")), ("ring", lambda d: has(d, "Ring")),
                    ("watch", lambda d: has(d, "WristWatch")), ("t-shirt", lambda d: has(d, "Tshirt")), ("tank top", lambda d: has(d, "Vest")),
                    ("underwear", lambda d: has(d, "Briefs") or has(d, "Boxers")),
                    ("hoodie and tank top", lambda d: has(d, "Hoodie") and has(d, "Vest")), ("hoodie and t-shirt", lambda d: has(d, "Hoodie") and has(d, "Tshirt")),
                    ("jumper and tank top", lambda d: has(d, "Jumper") and has(d, "Vest")), ("jumper and t-shirt", lambda d: has(d, "Jumper") and has(d, "Tshirt")),
                    ("hat and glasses", lambda d: has(d, "Hat_") and has(d, "Glasses"))):
        c = sum(1 for d in parsed if f(d))
        out[name] = (100.0 * c / n, 100.0 * math.sqrt(c / n * (1 - c / n) / n))
    return out


def model_numbers(n, faithful, seed):
    import model_zombie_armour as arm
    rng = random.Random(seed)
    n = n
    fac, holes, jack, bare, cnt = [], [], 0, 0, 0
    per_part_bare, per_part_mean = [0] * HIT_PARTS, [0.0] * HIT_PARTS
    for _ in range(n):
        gs = arm.worn_garments("Generic01", rng)
        if faithful:
            gs = one_per_location(gs, arm)
        arm.add_creation_holes(gs, rng) if not faithful else add_holes_outer_first(gs, rng, arm)
        h = sum(len(g.holes) for g in gs)
        fs = [arm.damage_factor(gs, p) for p in arm.HIT_PARTS]
        fac.append(statistics.mean(fs))
        holes.append(h)
        for i, v in enumerate(fs):
            per_part_bare[i] += v >= 0.9999
            per_part_mean[i] += v
        for v in fs:
            cnt += 1
            if v >= 0.9999:
                bare += 1
            if v <= JACKET_FACTOR + 1e-6:
                jack += 1
    return {"factor_mean": statistics.mean(fac), "holes_mean": statistics.mean(holes), "bare_share": 100.0 * bare / cnt, "jacket_or_better": 100.0 * jack / cnt,
            "per_part_bare": [round(100.0 * b / n, 1) for b in per_part_bare], "per_part_mean": [round(m / n, 3) for m in per_part_mean]}


_LOCATION_OF = {}


def location_of(name, arm):
    """The body location word a clothing file's item script gives (the install's item script, class A)."""
    if not _LOCATION_OF:
        for item, keys in arm.clothing_scripts().items():
            _LOCATION_OF[item] = keys.get("BodyLocation", "")
    return _LOCATION_OF.get(arm.item_by_clothing_file().get(name, ""), "")


def one_per_location(gs, arm):
    """The later garment of a body location replaces the earlier one; the garments are ordered inner to outer by the layer the stock's holes show (shirt, sweater, jacket; socks, shoes)."""
    kept = {}
    for g in gs:
        kept[location_of(g.name, arm)] = g
    order = {"base:tanktop": 1, "base:tshirt": 1, "base:sweater": 2, "base:jacket": 3, "base:socks": 1, "base:shoes": 2}
    return sorted(kept.values(), key=lambda g: order.get(location_of(g.name, arm), 0))


def add_holes_outer_first(gs, rng, arm):
    arm.add_creation_holes(gs, rng)


def print_dress(label, s):
    print(f"\n== dress: {label}: {s['n']} zombies ==")
    if s["n"] == 0:
        return
    print(f"female {s['female']}; outfits {s['outfits']}")
    print(f"garments per zombie: mean {s['worn_mean']:.3f}, distribution {s['worn_n']}")
    print(f"zombies with two garments in one body location: {s['two_in_one_location']} of {s['n']}; with a jumper/sweater and a hoodie: {s['jumper_and_hoodie']}")
    print(f"holes per zombie (item getter): mean {s['holes_mean']:.4f} +- {s['holes_se']:.4f} (by the visuals {s['holes_by_visual_mean']:.4f}); item count equals visual count for {s['holes_item_matches_visual']} of {s['n']}")
    print(f"holes distribution {s['holes_dist']}")
    print(f"armour factor of the ten hit parts (character call): mean per zombie {s['factor_mean']:.4f} +- {s['factor_se']:.4f}; bare (1.0) {s['bare_share']:.2f} +- {s['bare_se']:.2f} percent; "
          f"at a jacket's {JACKET_FACTOR} or better {s['jacket_or_better']:.2f} +- {s['jacket_se']:.2f} percent")
    print(f"the same rebuilt from the item getters disagrees for {s['rebuilt_disagree']} zombies")
    print("per part (hand L/R, forearm L/R, upper arm L/R, torso up/low, head, neck): bare share " + str(s["per_part_bare"]) + "; mean " + str(s["per_part_mean"]))
    print(f"factor levels (percent of zombie-parts): {s['factor_levels']}")
    print(f"read again 10 updates later: identical for {s['stable']} of {s['n']}, and after the inventory call {s['stable_after_inventory']}; item conditions in the inventory {s['late_conditions']}; inventory size and worn-item count equal the visuals' count for {s['inv_equal_worn']} (inventory mean {s['inv_mean']:.2f}; item lists kept for {s['inv_kept']}); "
          f"inventory beyond the worn items: {s['inventory_beyond_worn']}")
    print("garment share (percent of zombies): " + str(s["garment_share"]))
    print("item sets: " + "; ".join(f"{k} {v}%" for k, v in s["sets_top"]))
    print("locations: " + str(s["loc_of"]))


def garment_table(zs):
    """The script numbers of every garment type seen (from the first zombie that wore it): location, scratch, bite, neck modifier, covered parts, can have holes."""
    seen = {}
    for z in zs:
        for it in items_of(z["worn"]):
            if it.full not in seen:
                seen[it.full] = it
    return seen


def print_garments(zs):
    print("\n== garments seen: type, body location, scratch defense, bite defense, neck modifier, can have holes, covered parts (0 to 17 as the body list) ==")
    for full, it in sorted(garment_table(zs).items(), key=lambda kv: (kv[1].loc, kv[0])):
        print(f"  {full:<44} {it.loc:<24} scratch {it.scratch:>5g} bite {it.bite:>5g} neck x{it.neck:g} holes {'yes' if it.can_holes else 'no '} covers {sorted(it.covered)}")


def print_spread(runs):
    """Per run: the creation numbers and some garment shares; the spread between runs against the standard error inside a run (the stock's own noise)."""
    keys = ["factor mean", "bare share", "jacket or better", "holes", "hoodie", "jumper", "jacket", "hat", "glasses", "tank top"]
    table = []
    for name, rows in runs:
        zs = zombies(rows)
        if not zs:
            continue
        s = summarise(zs)
        j = joint_shares(zs)
        table.append((name, [s["factor_mean"], s["bare_share"], s["jacket_or_better"], s["holes_mean"], j["hoodie"][0], j["jumper"][0], j["jacket"][0], j["hat"][0], j["glasses"][0], j["tank top"][0]],
                      [s["factor_se"], s["bare_se"], s["jacket_se"], s["holes_se"], j["hoodie"][1], j["jumper"][1], j["jacket"][1], j["hat"][1], j["glasses"][1], j["tank top"][1]]))
    print(f"\n== spread between {len(table)} runs of {len(table[0][1]) and 'the dressing'} (each run: mean, then the standard error inside the run) ==")
    print("  run".ljust(34) + "".join(k.rjust(18) for k in keys))
    for name, vals, ses in table:
        print(f"  {name[-24:]:<32}" + "".join(f"{v:>11.4f}+-{e:.4f}" if i in (0, 3) else f"{v:>11.2f}+-{e:.2f}" for i, (v, e) in enumerate(zip(vals, ses))))
    if len(table) >= 3:
        sds = [statistics.stdev([t[1][i] for t in table]) for i in range(len(keys))]
        inside = [statistics.mean([t[2][i] for t in table]) for i in range(len(keys))]
        means = [statistics.mean([t[1][i] for t in table]) for i in range(len(keys))]
        print("  " + "mean over runs".ljust(32) + "".join(f"{m:>18.4f}" if i in (0, 3) else f"{m:>18.2f}" for i, m in enumerate(means)))
        print("  " + "sd between runs".ljust(32) + "".join(f"{v:>18.4f}" if i in (0, 3) else f"{v:>18.2f}" for i, v in enumerate(sds)))
        print("  " + "se inside a run".ljust(32) + "".join(f"{v:>18.4f}" if i in (0, 3) else f"{v:>18.2f}" for i, v in enumerate(inside)))
        print("  " + "sd / se (1 = chance only)".ljust(32) + "".join(f"{(a / b if b else float('nan')):>18.2f}" for a, b in zip(sds, inside)))


def print_order(zs):
    c = hole_order(zs)
    print("\n== order of the holes: a garment holds a hole at a part while another garment covering it does not (holer, other) ==")
    by_pair = collections.Counter()
    for (hl, cl, hn, cn, can), n in c.items():
        by_pair[(hl, cl, can)] += n
    for (hl, cl, can), n in sorted(by_pair.items(), key=lambda kv: -kv[1])[:40]:
        print(f"  holed {hl:>22}  while {cl:>22} stays whole (that one can have holes: {can}): {n}")
    inner_whole = collections.Counter()
    for (hl, cl, hn, cn, can), n in c.items():
        inner_whole[(hl, cl)] += n
    contradictions = [(a, b) for (a, b) in inner_whole if (b, a) in inner_whole and a < b]
    print(f"location pairs seen in both directions (the layer order is not a fixed order): {contradictions}")


def swing_rows(rows, prefix):
    return [r for r in rows if r.get("ev") == "m1_swing" and str(r.get("tag", "")).startswith(prefix)]


def first_hit(r):
    for part in (r.get("hits") or "").split(","):
        try:
            return float(part)
        except ValueError:
            pass
    return None


def pit(d, factors, lo, hi):
    """P(D' <= d) when D' = U(lo, hi) x f for a part drawn uniformly (the zombie's ten factors)."""
    return statistics.mean([min(1.0, max(0.0, (d / f - lo) / (hi - lo))) if f > 0 else 1.0 for f in factors])


def ks_uniform(xs):
    xs = sorted(xs)
    n = len(xs)
    d = max(max((i + 1) / n - x, x - i / n) for i, x in enumerate(xs))
    return d, 1.36 / math.sqrt(n)


def print_swings(rows, label):
    lo, hi = BAT_UNDEFENDED
    dressed, naked = swing_rows(rows, "armdressed"), swing_rows(rows, "armnaked")
    print(f"\n== swings: {label} ==")
    for name, rs in (("dressed", dressed), ("naked", naked)):
        ds = [d for d in (first_hit(r) for r in rs) if d is not None]
        if not ds:
            print(f"{name}: no hits ({len(rs)} swings)")
            continue
        m, se = mean_se(ds)
        print(f"{name}: {len(ds)} hits of {len(rs)} swings: D mean {m:.3f} +- {se:.3f}, sd {statistics.pstdev(ds):.3f}, min {min(ds):.3f}, max {max(ds):.3f}; "
              f"below {lo}: {sum(1 for d in ds if d < lo - 1e-3)}, above {hi}: {sum(1 for d in ds if d > hi + 1e-3)}")
        if name == "naked":
            worn = [r.get("armWornN") for r in rs]
            print(f"  worn items read at the swing: {dict(collections.Counter(worn))}; defense strings all zero: "
                  f"{sum(1 for r in rs if set(r.get('armDef', '').replace(';', ',').split(',')) <= {'0', ''})} of {len(rs)}")
    ps, expected_means, outside = [], [], 0
    for r in dressed:
        d = first_hit(r)
        if d is None or not r.get("armDef"):
            continue
        fs = hit_factors(r["armDef"])
        ps.append(pit(d, fs, lo, hi))
        expected_means.append(statistics.mean(fs) * (lo + hi) / 2)
        if not any(lo - 1e-3 <= d / f <= hi + 1e-3 for f in fs if f > 0):
            outside += 1
    if ps:
        ks, crit = ks_uniform(ps)
        ds = [first_hit(r) for r in dressed if first_hit(r) is not None]
        print(f"dressed: D inside no factor's range (factor x 1.6 to 2.2) for {outside} of {len(ps)} swings; probability integral transform KS {ks:.3f} (limit {crit:.3f}); "
              f"mean D {statistics.mean(ds):.3f} against the mean the zombies' own factors give {statistics.mean(expected_means):.3f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--part", default="all")
    ap.add_argument("--model", type=int, default=100000)
    ap.add_argument("--json", default=None)
    a = ap.parse_args()
    per_run = [(Path(r).name or r, load(r)) for r in a.runs]
    out = {}
    if a.part in ("env", "all"):
        for name, rows in per_run:
            for r in rows:
                if r.get("ev") in ("arm_env", "arm_player"):
                    print(f"[{name}] {r['ev']}: {json.dumps({k: v for k, v in r.items() if k not in ('kind', 'ms', 'n')})}")
    if a.part in ("dress", "order", "garments", "spread", "all"):
        pooled = []
        for name, rows in per_run:
            zs = zombies(rows)
            pooled += zs
            if len(per_run) > 1 and a.part in ("dress", "all"):
                print_dress(name, summarise(zs))
        s = summarise(pooled)
        out["dress"] = s
        if a.part in ("dress", "all"):
            print_dress("pooled" if len(per_run) > 1 else per_run[0][0], s)
            if a.model:
                for faithful in (False, True):
                    m = model_numbers(a.model, faithful, 20261122)
                    print(f"model ({'one garment a location' if faithful else 'as it stands'}, {a.model} draws): factor {m['factor_mean']:.4f}, holes {m['holes_mean']:.3f}, "
                          f"bare {m['bare_share']:.2f}, jacket or better {m['jacket_or_better']:.2f}; per part bare {m['per_part_bare']}, mean {m['per_part_mean']}")
            print_gates(s, run_spread(per_run))
            print("\n== shares of garments and pairs (percent of zombies +- standard error) ==")
            for k, (v, e) in joint_shares(pooled).items():
                print(f"  {k}: {v:.2f} +- {e:.2f}")
            if len(per_run) > 1:
                print("\n== the runs against each other ==")
                a_, b_ = summarise(zombies(per_run[0][1])), summarise(zombies(per_run[1][1]))
                for key, se_key in (("factor_mean", "factor_se"), ("bare_share", "bare_se"), ("jacket_or_better", "jacket_se"), ("holes_mean", "holes_se")):
                    d = a_[key] - b_[key]
                    se = math.hypot(a_[se_key], b_[se_key])
                    print(f"  {key}: {a_[key]:.4f} against {b_[key]:.4f}: z {d / se:+.2f}")
        if a.part in ("spread", "dress", "all") and len(per_run) >= 2:
            print_spread(per_run)
        if a.part in ("garments", "all"):
            print_garments(pooled)
        if a.part in ("order", "all"):
            print_order(pooled)
            c, v = layer_violations(pooled)
            print(f"holes under a whole outer garment of the chest (jacket over sweater over shirt): {v} of {c} cases")
    if a.part in ("swings", "all"):
        for name, rows in per_run:
            print_swings(rows, name)
    if a.json:
        Path(a.json).write_text(json.dumps(out, indent=1, default=str))


if __name__ == "__main__":
    main()
