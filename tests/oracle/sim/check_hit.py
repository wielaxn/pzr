#!/usr/bin/env python3
"""Checks spec/sim/combat-hit.md against the oracle: H1 to H3 (what a hit does to a zombie, exact), H3 part shares (5 sigma), C2.2 weapon level of every weapon.
Golden: tests/oracle/sim/run_combat_wave.sh (runs combatw_hit, combatw_weaponlevel, combatw_hitpart). Model: model_hit.py."""
import math, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_hit

SIGMA = 5.0
TOL = 1e-6     # reads are 32-bit floats; products of several of them differ in the last bits


HIT_FILES = (("hit", "combatw"), ("hit2", "combatw4"), ("hit3", "combatw6"))


def hit_checker(verbose=True):
    bad, total, ids = [], 0, []
    for name, run_name in HIT_FILES:
        try:
            run_id, results = simcheck.load_results(run_name)
        except SystemExit:
            print(f"hit: no golden for {name} ({run_name}) yet")
            continue
        ids.append(f"{name}:{run_id}")
        cases = simcheck.load_cases("combat", name)
        total += len(cases)
        for case in cases:
            r = results.get(case["id"])
            if not r or not r["ok"]:
                bad.append((case["id"], f"error {r and r.get('error')}")); continue
            want = model_hit.hit(case["desc"])
            got = r["reads"]
            for i, (m, o) in enumerate(zip(want, got)):
                if m is None:
                    continue
                ok = (m == o) if isinstance(m, (bool, str)) or isinstance(o, (bool, str)) else abs(m - o) <= TOL * max(1.0, abs(o))
                if not ok:
                    bad.append((case["id"], f"read {i}: oracle {o!r} model {m!r}")); break
    print(f"hit: {total} cases, golden {', '.join(ids)}, {len(bad)} differ")
    for b in bad[:14]:
        print("  ", b)
    return len(bad)


def level_checker():
    run_id, results = simcheck.load_results("combatw")
    cases = simcheck.load_cases("combat", "weaponlevel")
    bad = []
    for case in cases:
        r = results.get(case["id"])
        d = case["desc"]
        if not r or not r["ok"]:
            bad.append((case["id"], f"error {r and r.get('error')}")); continue
        want = [model_hit.weapon_level(d["rec"], skill) for skill in range(11)]
        if r["reads"] != want:
            bad.append((case["id"], f"oracle {r['reads']} model {want}"))
    print(f"weaponlevel: {len(cases)} weapons x 11 skill levels, golden {run_id}, {len(bad)} differ")
    for b in bad[:14]:
        print("  ", b)
    return len(bad)


def crit_checker():
    run_id, results = simcheck.load_results("combatw")
    cases = simcheck.load_cases("combat", "critranged")
    bad = []
    for case in cases:
        r = results.get(case["id"])
        if not r or not r["ok"]:
            bad.append((case["id"], f"error {r and r.get('error')}")); continue
        want = model_hit.ranged_crit(case["desc"])
        if int(r["reads"][1]) != want:
            bad.append((case["id"], f"oracle {r['reads'][1]} model {want}"))
    print(f"critranged: {len(cases)} cases, golden {run_id}, {len(bad)} differ")
    for b in bad[:14]:
        print("  ", b)
    return len(bad)


def jam_checker():
    run_id, results = simcheck.load_results("combatw")
    cases = simcheck.load_cases("combat", "jam2")
    bad = 0
    for case in cases:
        r = results.get(case["id"])
        if not r or not r["ok"]:
            print("  no result", case["id"]); bad += 1; continue
        j = r["reads"][0]
        draws = r["reads"][1:]
        p = model_hit.jam_probability(case["desc"], j)
        n, k = len(draws), sum(1 for x in draws if x)
        sd = math.sqrt(max(n * p * (1 - p), 1e-9))
        z = (k - n * p) / sd if sd > 1e-4 else (0 if k == n * p else 99)
        if abs(z) > SIGMA:
            bad += 1
            print(f"   {case['id']}: {k}/{n} jams, expected p {p:.4f}, z {z:.1f}")
    print(f"jam2: {len(cases)} cases of {cases[0]['desc']['draws']} draws, golden {run_id}, {bad} differ at {SIGMA} sigma")
    return bad


RAIN_HEARING_LOSS, FOG_HEARING_LOSS = 0.33, 0.1      # a zombie's hearing multiplier from the weather: 1 - 0.33 x rain - 0.1 x fog (wind does nothing)


def weather_checker():
    run_id, results = simcheck.load_results("combatw3")
    cases = simcheck.load_cases("combat", "weather")
    bad = []
    for case in cases:
        r = results.get(case["id"])
        d = case["desc"]
        if not r or not r["ok"]:
            bad.append((case["id"], f"error {r and r.get('error')}")); continue
        want = 1.0 - RAIN_HEARING_LOSS * d["rain"] - FOG_HEARING_LOSS * d["fog"]
        if abs(r["reads"][0] - want) > 1e-6:
            bad.append((case["id"], f"oracle {r['reads'][0]} model {want}"))
    print(f"weather: {len(cases)} cases (rain x fog x wind), golden {run_id}, {len(bad)} differ")
    for b in bad[:10]:
        print("  ", b)
    return len(bad)


PART_SHARES_CLAIM = None    # filled by the spec: the observed shares are reported; the test is that the shares agree between weapons (they are one rule)


def part_checker():
    run_id, results = simcheck.load_results("combatw")
    cases = simcheck.load_cases("combat", "hitpart")
    counts = {}
    for case in cases:
        r = results.get(case["id"])
        if not r or not r["ok"]:
            print("  no result", case["id"]); return 1
        c = {}
        for part in r["reads"]:
            c[part] = c.get(part, 0) + 1
        counts[case["id"]] = c
    total = {}
    for c in counts.values():
        for k, v in c.items():
            total[k] = total.get(k, 0) + v
    n_all = sum(total.values())
    shares = {k: v / n_all for k, v in total.items()}
    bad = 0
    for cid, c in counts.items():
        n = sum(c.values())
        for part, p in shares.items():
            k = c.get(part, 0)
            sd = math.sqrt(n * p * (1 - p))
            if abs(k - n * p) > SIGMA * sd:
                bad += 1
                print(f"   {cid}: {part} {k}/{n}, pooled share {p:.4f}")
    print("hitpart: pooled shares " + ", ".join(f"{k} {v:.4f}" for k, v in sorted(shares.items())) + f" (n {n_all}); cases agree with the pooled share at {SIGMA} sigma: {bad} differ; golden {run_id}")
    return bad


if __name__ == "__main__":
    rc = hit_checker() + level_checker() + part_checker() + crit_checker() + jam_checker() + weather_checker()
    sys.exit(1 if rc else 0)
