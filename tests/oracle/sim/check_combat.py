#!/usr/bin/env python3
"""Checks spec/sim/movement-combat.md combat rules against the oracle: C1 (combat configuration), C3 (critical chance), F1 (jam chance, 5 sigma).
Golden: tests/oracle/sim/run_combat.sh. The table of configuration values is spec/data/combat-config.tsv (written from the oracle)."""
import glob, json, math, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_combat

SIGMA = 5.0
ROOT = simcheck.ROOT
EXPECTED = ROOT / "spec" / "data" / "combat-config.tsv"


def config_checker():
    run_id, results = simcheck.load_results("combat_config")
    expected = {}
    if EXPECTED.exists():
        for line in EXPECTED.read_text().splitlines()[1:]:
            k, cat, d, lo, hi = line.split("\t")
            expected[k] = (float(d), float(lo), float(hi))
    bad = []
    for case in simcheck.load_cases("combat", "config"):
        r = results.get(case["id"])
        key = case["id"].split(".")[-1]
        if not r or not r["ok"]:
            bad.append((case["id"], "no result")); continue
        d, hi, lo, back = r["reads"]
        if not (lo <= d <= hi) or back != d:
            bad.append((case["id"], f"default {d} max {hi} min {lo} restored {back}"))
        elif key in expected and not all(simcheck.same(a, b) for a, b in zip((d, lo, hi), expected[key])):
            bad.append((case["id"], f"table {expected[key]} oracle {(d, lo, hi)}"))
    print(f"config: {len(simcheck.load_cases('combat', 'config'))} cases, golden {run_id}, {len(bad)} differ")
    for b in bad[:12]:
        print("  ", b)
    return len(bad)


def jam_checker():
    run_id, results = simcheck.load_results("combat_jam")
    cases = simcheck.load_cases("combat", "jam")
    bad = 0
    for case in cases:
        r = results.get(case["id"])
        if not r or not r["ok"]:
            print("  no result", case["id"]); bad += 1; continue
        p = model_combat.jam_probability(case, r)
        draws = r["reads"][3:]
        n, k = len(draws), sum(1 for x in draws if x)
        sd = math.sqrt(max(n * p * (1 - p), 1e-9))
        z = (k - n * p) / sd if sd > 1e-4 else (0 if k == n * p else 99)
        if abs(z) > SIGMA:
            bad += 1
            print(f"   {case['id']}: {k}/{n} jams, expected p {p:.4f} ({n * p:.1f}), z {z:.1f}")
    print(f"jam: {len(cases)} cases, golden {run_id}, {bad} differ")
    return bad


def crit_checker():
    run_id, results = simcheck.load_results("combat_crit")
    cases = simcheck.load_cases("combat", "crit")
    bad = []
    for case in cases:
        r = results.get(case["id"])
        if not r or not r["ok"]:
            bad.append((case["id"], f"error {r and r.get('error')}")); continue
        if "desc" not in case:        # live configuration read: restored value equals the first read, the lowered key lowers the chance
            v0, first, lowered, restored = r["reads"]
            if not (restored == first and lowered < first):
                bad.append((case["id"], f"reads {r['reads']}"))
            continue
        want = model_combat.crit_reads(case, r)
        got = r["reads"][:6]
        if [want[1]] != [got[1]]:
            bad.append((case["id"], f"oracle {got} model {want}"))
    print(f"crit: {len(cases)} cases, golden {run_id}, {len(bad)} differ")
    for b in bad[:12]:
        print("  ", b)
    return len(bad)


if __name__ == "__main__":
    rc = config_checker() + crit_checker() + jam_checker()
    sys.exit(1 if rc else 0)
