#!/usr/bin/env python3
"""Checker for the per-zombie stat rules of spec/sim/zombie-behaviour.md (B2, B3): reads census runs of tests/oracle/zombies/zrun.py
(labels D_*, B_speed*, B_base*) and tests the option -> stat table. Prints a table of observed values per run and the rule verdicts.
    python3 tests/oracle/sim/check_lore.py            Standard library only. Our own code."""
import collections
import glob
import json
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "zombies"

# option value -> allowed per-zombie values (the "table" of the spec); None = any of the listed with equal chance
STRENGTH = {1: {5}, 2: {3}, 3: {1}, 4: {1, 2, 3, 4}}
MEMORY = {1: {1250}, 2: {800}, 3: {500}, 4: {25}, 5: {1250, 800, 500, 25}, 6: {800, 500, 25}}
SIGHT = {1: {1}, 2: {2}, 3: {3}, 4: {1, 2, 3}, 5: {2, 3}}
HEARING = SIGHT
TOUGH_HP = {1: (3.5, 3.8), 2: (1.5, 1.8), 3: (0.5, 0.8), 4: (0.5, 3.8)}  # measured D_all1..4; a first reading of the source said 1.8 to 2.1 for 2


def load(label):
    dirs = sorted(glob.glob(str(GOLD / (label + "-*"))))
    if not dirs:
        return None, None
    z, s = [], []
    for l in open(dirs[-1] + "/lines.jsonl"):
        r = json.loads(l)
        if r.get("t") == "z":
            z.append(r)
        elif r.get("t") == "s":
            s.append(r)
    return z, s


def num(v):
    try:
        return float(v)
    except ValueError:
        return v


def run_stat(label, opts, verdicts):
    z, s = load(label)
    if z is None:
        print(f"{label}: no run")
        return
    obs = {k: collections.Counter(num(r[k]) for r in s) for k in ("strength", "memory", "sight", "hearing", "cognition", "speedType")}
    print(label, len(s), "zombies;", {k: dict(sorted(v.items(), key=lambda kv: str(kv[0]))) for k, v in obs.items()})
    hp = [r["hp"] for r in z]
    if not hp:
        return
    print("   hp min %.3f max %.3f mean %.3f" % (min(hp), max(hp), statistics.mean(hp)))
    for key, table, opt in (("strength", STRENGTH, "Strength"), ("memory", MEMORY, "Memory"), ("sight", SIGHT, "Sight"), ("hearing", HEARING, "Hearing")):
        if opt in opts:
            allowed = table[opts[opt]]
            bad = [v for v in obs[key] if v not in allowed]
            verdicts.append((f"{label} {opt}={opts[opt]}", not bad and all(obs[key].get(a, 0) > 0 for a in allowed) if len(s) > 40 else not bad, f"observed {sorted(obs[key])}"))
    if "Toughness" in opts:
        lo, hi = TOUGH_HP[opts["Toughness"]]
        verdicts.append((f"{label} Toughness={opts['Toughness']} health in [{lo},{hi}]", all(lo - 0.001 <= h <= hi + 0.001 for h in hp), f"min {min(hp):.3f} max {max(hp):.3f}"))


def main():
    verdicts = []
    for k in (1, 2, 3, 4):
        opts = {n: k for n in ("Strength", "Memory", "Sight", "Hearing", "Toughness")}
        run_stat(f"D_all{k}", opts, verdicts)
    run_stat("D_default", {"Strength": 2, "Memory": 2, "Sight": 5, "Hearing": 5, "Toughness": 4}, verdicts)
    run_stat("D_all5", {"Memory": 5, "Sight": 5, "Hearing": 5}, verdicts)
    run_stat("D_mem6", {"Memory": 6}, verdicts)
    for sp in ("B_speed1", "B_speed2", "B_speed3", "B_speed4_sp30", "B_base_1", "B_base_2", "B_base_3"):
        z, _ = load(sp)
        if z:
            print(sp, "speedType", dict(collections.Counter(r["speed"] for r in z)), "walk", dict(collections.Counter(str(r["walk"])[:5] for r in z).most_common(6)))
    cog = {k: load(f"D_all{k}")[1] for k in (1, 2, 3, 4)}
    if all(cog.values()):
        c1 = {num(r["cognition"]) for r in cog[1]}
        c23 = {num(r["cognition"]) for r in cog[2] + cog[3]}
        c4 = [num(r["cognition"]) for r in cog[4]]
        share = sum(1 for v in c4 if v == 1) / len(c4)
        sd = (0.25 / len(c4)) ** 0.5
        verdicts.append(("B3 Cognition 1 gives 1; 2 and 3 leave it unset (-1); 4 gives 1 with chance DoorOpeningPercentage (0.5)", c1 == {1.0} and c23 == {-1.0} and abs(share - 0.5) < 5 * sd and set(c4) <= {0.0, 1.0},
                         f"cognition 1 {sorted(c1)}, 2/3 {sorted(c23)}, 4 share {share:.2f} of {len(c4)}"))
    for sp, want in (("B_speed1", {1}), ("B_speed2", {2}), ("B_speed3", {3})):
        z, _ = load(sp)
        if z:
            verdicts.append((f"B2 {sp} speed type", {r["speed"] for r in z} == want, f"{sorted({r['speed'] for r in z})} of {len(z)}"))
    ok = True
    for name, good, detail in verdicts:
        print(("PASS " if good else "FAIL ") + name + " " + detail)
        ok &= good
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
