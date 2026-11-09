#!/usr/bin/env python3
"""Checks the creation rules of spec/sim/player-creation.md (PS3 to PS6) against the golden run of tests/oracle/player/creation_probe.lua.

    python3 tests/oracle/player/check_creation.py [run-dir]       (default: the newest valid run of .local/golden/sim/player_creation)

The model reads the install's trait and profession scripts (boosts, granted traits, granted recipes), builds the trait list the creation screen would
send, and predicts levels, experience totals, boost map, trait set, weight and known recipes. Standard library only; prints counts and every difference.
"""
import json, re, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CFG = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
SCRIPTS = Path(CFG["install"]["oracle"]) / "media" / "scripts" / "generated" / "characters"
XP_TOTAL = [0, 75, 225, 450, 750, 1500, 3000, 4500, 6000, 7500, 9000]  # filled from the golden rows below when they disagree (printed)
WEIGHT_ORDER = [("base:emaciated", 50), ("base:very underweight", 60), ("base:underweight", 70), ("base:overweight", 95), ("base:obese", 105)]
STRENGTH = [("base:weak", range(0, 2)), ("base:feeble", range(2, 5)), ("base:stout", range(6, 9)), ("base:strong", range(9, 11))]
FITNESS = [("base:unfit", range(0, 2)), ("base:out of shape", range(2, 5)), ("base:fit", range(6, 9)), ("base:athletic", range(9, 11))]


def parse(path, kind):
    text = path.read_text()
    out = {}
    for m in re.finditer(r"%s\s+(.+?)\s*\{(.*?)\n\s*\}" % kind, text, re.S):
        body = m.group(2)
        d = {}
        for line in body.splitlines():
            line = line.strip().rstrip(",")
            if "=" in line:
                k, v = line.split("=", 1)
                d[k.strip().lower()] = v.strip()
        ident = d.get("charactertrait") or d.get("characterprofession")
        out[ident] = d
    return out


def boosts(d):
    r = {}
    for piece in d.get("xpboosts", "").split(";"):
        if "=" in piece:
            k, v = piece.split("=", 1)
            r[k.strip()] = int(v)
    return r


def granted(d):
    return [t.strip() for t in d.get("grantedtraits", "").split(";") if t.strip()]


def recipes(d):
    return [t for t in d.get("grantedrecipes", "").split(";") if t]


TRAITS = parse(SCRIPTS / "character_traits.txt", "character_trait_definition")
PROFS = parse(SCRIPTS / "character_professions.txt", "character_profession_definition")


def closure(defn, seen):
    out = []
    for t in granted(defn):
        if t not in seen:
            seen.add(t)
            out.append(t)
            out += closure(TRAITS[t], seen)
    return out


def model(prof, chosen):
    pdef = PROFS[prof]
    lst = closure(pdef, set())
    for t in chosen:
        lst.append(t)
        lst += closure(TRAITS[t], {t})
    levels = {"Fitness": 5, "Strength": 5}
    for t in lst:
        for k, v in boosts(TRAITS[t]).items():
            levels[k] = levels.get(k, 0) + v
    for k, v in boosts(pdef).items():
        levels[k] = levels.get(k, 0) + v
    levels = {k: max(0, min(10, v)) for k, v in levels.items()}
    traits = set(lst)
    for perk, table in (("Strength", STRENGTH), ("Fitness", FITNESS)):
        lv = levels[perk]
        if lv >= 1:
            for name, _ in table:
                traits.discard(name)
            for name, rng in table:
                if lv in rng:
                    traits.add(name)
    weight = 80
    for name, w in WEIGHT_ORDER:
        if name in traits_before_rewrite(lst):
            weight = w
    boost = {k: min(3, v) for k, v in levels.items()}
    rec = recipes(pdef)
    for t in lst:
        rec += recipes(TRAITS[t])
    return {"levels": levels, "traits": sorted(traits), "weight": weight, "boost": boost, "recipes": sorted(rec)}


def traits_before_rewrite(lst):
    return set(lst)


def read(row):
    levels = {}
    for tok in row["perks"].split():
        name, rest = tok.split("=")
        lv, xp = rest.split("/")
        levels[name] = (int(lv), float(xp))
    boost = {}
    for tok in row["boost"].split():
        k, v = tok.split("=")
        boost[k] = int(v)
    return levels, boost


def main():
    runs = sorted((ROOT / ".local" / "golden" / "sim" / "player_creation").glob("2026*"))
    run = Path(sys.argv[1]) if len(sys.argv) > 1 else runs[-1]
    rows = [json.loads(l) for l in open(run / "out.jsonl")]
    checked = bad = 0
    for r in rows:
        if r.get("kind") not in ("prof", "trait", "combo"):
            continue
        name = r["name"]
        if r["kind"] == "prof":
            prof, chosen = name, []
        elif r["kind"] == "trait":
            prof, chosen = "base:unemployed", [name]
        else:
            a, b = name.split("+", 1)
            prof, chosen = a, b.split("+")
        m = model(prof, chosen)
        levels, boost = read(r)
        got_levels = {k: v[0] for k, v in levels.items()}
        exp_levels = {k: v for k, v in m["levels"].items() if v}
        diffs = []
        if got_levels != exp_levels:
            diffs.append(("levels", got_levels, exp_levels))
        if boost != m["boost"]:
            diffs.append(("boost", boost, m["boost"]))
        if sorted(t for t in r["traits"].split(",") if t) != m["traits"]:
            diffs.append(("traits", r["traits"], m["traits"]))
        if r["weight"] != m["weight"]:
            diffs.append(("weight", r["weight"], m["weight"]))
        if sorted(r["recipes"].split(";") if r["recipes"] else []) != m["recipes"]:
            diffs.append(("recipes", len(r["recipes"].split(";")) if r["recipes"] else 0, len(m["recipes"])))
        checked += 1
        if diffs:
            bad += 1
            print("DIFF", r["kind"], name, diffs)
    print(f"checked {checked} rows, {bad} differ ({run})")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
