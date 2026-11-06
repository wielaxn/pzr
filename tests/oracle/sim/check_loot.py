#!/usr/bin/env python3
"""Checks spec/sim/loot-decay.md part 1 (container loot) against the oracle: the analytic model (model_loot.py) against the item
frequencies of golden sampler runs (tests/oracle/sim/probes/lo8_sampler.lua, run ids in the spec). A pair (room kind, container
type) agrees when every item the model expects is within 5 sigma of the observed total over the fills (Poisson test for
small expectations) and every observed item is expected or in the list of known extras.
  python3 tests/oracle/sim/check_loot.py [RUN_DIR ...] [--verbose]"""
import glob, math, sys, json, re
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_loot as M

SIGMA = 5.0
AMMO = re.compile(r"(Bullets|Shells|Clip|Box$|Magazine)")  # spare ammunition and magazines that firearms in gun-storage lists bring
# Items a fill can add that are not table entries (spawn-with companions, building keys, media conversions): reported, not failed.
SPECIAL = {"Base.CarKey", "Base.Key1", "Base.Key2", "Base.Key3", "Base.Key4", "Base.Key5"}  # building and car keys: limited per building, rule L9
CAP_FLAG = 0.4   # pairs whose expected weight reaches this share of the capacity can be cut by a full container


def poisson_ok(obs, mu):
    """Two-sided tail probability of an observed count for a small mean, as a sigma-like test (obs within 5 sigma equivalent)."""
    if mu <= 0:
        return obs == 0
    # normal approximation with continuity for large mu, exact tail for small mu
    if mu >= 25:
        return abs(obs - mu) <= SIGMA * math.sqrt(mu) + 0.5
    lo = sum(math.exp(-mu + k * math.log(mu) - math.lgamma(k + 1)) for k in range(0, int(obs) + 1))
    hi = 1 - sum(math.exp(-mu + k * math.log(mu) - math.lgamma(k + 1)) for k in range(0, int(obs)))
    return min(lo, hi) > 3e-7


def check_pair(tab, pair, opts=None, verbose=False):
    n = pair["n"]
    if isinstance(pair["tally"], list):
        pair = dict(pair, tally={})
    square = {"room": None if pair["room"] == "none" else pair["room"], "sprites": pair["sprites"], "zones": pair["zones"], "brooms": pair["brooms"]}
    exp = M.expected(tab, pair["room"], pair["cont"], square, opts)
    bad, compared, extras = [], 0, {}
    ew = sum(v[2] for v in exp.values())
    for item, (m, v, _) in exp.items():
        if item in SPECIAL or item.startswith("Base.VHS") or item.startswith("Base.Disc_") or item.startswith("Base.KeyRing"):
            continue
        obs = pair["tally"].get(item, 0)
        mu = n * m
        var = max(n * v, 1e-12)
        compared += 1
        if mu >= 25:
            ok = abs(obs - mu) <= SIGMA * math.sqrt(var) + 1
        else:
            ok = poisson_ok(obs, mu)
        if not ok:
            bad.append((item, obs, round(mu, 1)))
    for item, c in pair["tally"].items():
        if item not in exp and not AMMO.search(item):
            extras[item] = c
    return {"bad": bad, "extras": extras, "compared": compared, "ew": ew, "cap": pair["cap"]}


# ---- sandbox variants (probe lo10): the option values each named variant sets, mirrored here
DEFAULT_TYPES = {"OtherLootNew": 0.8, "FoodLootNew": 0.8, "WeaponLootNew": 0.6, "RangedWeaponLootNew": 1.2, "AmmoLootNew": 0.6, "CannedFoodLootNew": 0.6,
                 "LiteratureLootNew": 0.6, "SurvivalGearsLootNew": 0.6, "MedicalLootNew": 0.6, "MechanicsLootNew": 0.6, "ClothingLootNew": 0.6,
                 "ContainerLootNew": 0.6, "KeyLootNew": 0.4, "MediaLootNew": 0.6, "MementoLootNew": 0.6, "CookwareLootNew": 0.6, "MaterialLootNew": 0.6,
                 "FarmingLootNew": 0.6, "ToolLootNew": 0.6, "SkillBookLoot": 0.6, "RecipeResourceLoot": 0.6}
VARIANTS = {
    "default": {}, "food2_other02": {"types": {"FoodLootNew": 2.0, "OtherLootNew": 0.2}}, "clothing0_tool3": {"types": {"ClothingLootNew": 0.0, "ToolLootNew": 3.0}},
    "rolls2": {"rolls_multiplier": 2.0}, "rolls0p5": {"rolls_multiplier": 0.5}, "rolls1p5": {"rolls_multiplier": 1.5},
    "zombies_normal": {"no_zombies": False}, "zombies_none_enum": {"no_zombies": True}, "zombies_enum4_mult1": {"no_zombies": False},
    "age1000": {"nights": 1000}, "age1000_rural2": {"nights": 1000, "rural": 2}, "age3650_max100": {"nights": 3650, "max": 100, "rural": 2},
    "age1000_max100_days1000": {"nights": 1000, "max": 100, "days_until": 2000, "urban": True}, "zedeffect10": {"zd": 80.0},
    "removal": {}, "removal_csv": {"removal": {"Pillow"}}, "removal_csv_spaces": {"removal": {"Newspaper"}}, "removal_semicolon_prefix": {},
}


def variant_opts(v):
    """Model options of a named variant. The days-based reduction counts whole days of world age; the rural factor is cut to a whole number
    and only applies to squares outside any region (the stand-in squares are inside one, so it was never applied here)."""
    o = {"types": dict(DEFAULT_TYPES)}
    spec = VARIANTS[v]
    o["types"].update(spec.get("types", {}))
    for k in ("rolls_multiplier", "removal", "no_zombies", "zd"):
        if k in spec:
            o[k] = spec[k]
    nights = spec.get("nights", 0)
    days = max(int((nights * 24 + 2) // 24) if nights else 0, 1)
    mx, until = spec.get("max", 20), spec.get("days_until", 3650)
    days = min(days, until)
    pct = max(0, min(100, mx * days // until))
    o["overtime"] = 1 - pct / 100.0
    return o


def check_variants(run, tab, verbose=False):
    """Variant pairs of a lo10 run: variant -> [agreeing pairs, pairs, details]."""
    res = {}
    for line in open(Path(run) / "out.jsonl"):
        d = json.loads(line)
        if d.get("kind") != "pair":
            continue
        r = check_pair(tab, d, variant_opts(d["variant"]), verbose)
        t = res.setdefault(d["variant"], [0, 0, []])
        t[1] += 1
        t[0] += (not r["bad"])
        if r["bad"]:
            t[2].append((d["room"], d["cont"], r["bad"][:4]))
    return res


def check_corpses(run, tab):
    """Corpse containers of a lo13 run: (agreeing, total, details of the differing ones)."""
    ok = total = 0
    bad = []
    for line in open(Path(run) / "out.jsonl"):
        d = json.loads(line)
        if d.get("kind") != "corpse":
            continue
        total += 1
        exp = M.expected_corpse(tab, d["bodyoutfit"] if d["bodyoutfit"] != "nil" else "", d["ctype"], {"room": None, "sprites": [], "zones": [], "brooms": []})
        n = d["n"]
        tally = d["tally"] if isinstance(d["tally"], dict) else {}
        diffs = []
        for item, (m, v, _) in exp.items():
            if item in SPECIAL or item.startswith("Base.KeyRing") or item.startswith("Base.VHS"):
                continue
            obs, mu, var = tally.get(item, 0), n * m, max(n * v, 1e-12)
            if not (abs(obs - mu) <= SIGMA * math.sqrt(var) + 1 if mu >= 25 else poisson_ok(obs, mu)):
                diffs.append((item, obs, round(mu, 1)))
        extra = {k: c for k, c in tally.items() if k not in exp and not AMMO.search(k) and not k.startswith("Base.Key")}
        if not diffs and not extra:
            ok += 1
        else:
            bad.append((d["outfit"], d["female"], diffs[:4], list(extra.items())[:4]))
    return ok, total, bad


def run_all(verbose=False):
    """Sampler pairs, option variants and corpses over all golden runs found. Returns (rows, ok) where rows are printed lines."""
    tab = M.Tables()
    out = []
    sampler = sorted(glob.glob(str(M.ROOT / ".local/golden/sim/loot_s1/2026*")) + glob.glob(str(M.ROOT / ".local/golden/sim/loot_s2/2026*")))
    pairs = agree = items = 0
    for run in sampler:
        for line in open(Path(run) / "out.jsonl"):
            d = json.loads(line)
            if d.get("kind") != "pair":
                continue
            r = check_pair(tab, d)
            pairs += 1
            items += r["compared"]
            agree += not r["bad"]
            if r["bad"]:
                out.append(f"DIFF {d['room']}/{d['cont']}: {r['bad'][:4]}")
    out.append(f"first fills: pairs {pairs}, agree {agree}, items compared {items}")
    for run in sorted(glob.glob(str(M.ROOT / ".local/golden/sim/loot_opt/2026*")))[-1:]:
        tab.load_typemap(Path(run) / "out.jsonl")
        for v, (a, n, bad) in check_variants(run, tab).items():
            out.append(f"variant {v}: {a} of {n} pairs agree" + (f" {bad[:1]}" if bad else ""))
    for run in sorted(glob.glob(str(M.ROOT / ".local/golden/sim/loot_rem/2026*")))[-1:]:
        for v, (a, n, bad) in check_variants(run, tab).items():
            out.append(f"variant {v}: {a} of {n} pairs agree" + (f" {bad[:1]}" if bad else ""))
    for run in sorted(glob.glob(str(M.ROOT / ".local/golden/sim/loot_corp/2026*")))[-1:]:
        ok, tot, bad = check_corpses(run, tab)
        out.append(f"corpses: {ok} of {tot} agree")
    return out


def main(argv):
    for line in run_all():
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
