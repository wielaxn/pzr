#!/usr/bin/env python3
"""Checker for spec/sim/trait-effects.md: reads the goldens of the trait probes (tests/oracle/traits/t1_det.lua, t2_stat.lua, t3_misc.lua) and tests the rules
of the spec against a tiny model written from the rules (no engine code). Goldens: .local/golden/sim/traits_t1|t2|t3/<run>/out.jsonl (never committed).

  python3 tests/oracle/traits/check_traits.py [--t1 RUNDIR] [--t2 RUNDIR] [--t3 RUNDIR]

Each rule prints PASS or FAIL with the counts; the exit code is the number of FAIL lines. Statistical rules use a 5 sigma band.
"""
import argparse, json, math, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLD = ROOT / ".local" / "golden" / "sim"
FAILS = 0


def latest(name):
    runs = sorted(p for p in (GOLD / name).iterdir() if p.is_dir() and p.name != "discarded")
    return runs[-1]


def load(run):
    return [json.loads(line) for line in (run / "out.jsonl").read_text().splitlines() if line.strip()]


def report(rule, ok, detail=""):
    global FAILS
    FAILS += 0 if ok else 1
    print(f"{'PASS' if ok else 'FAIL'}  {rule}  {detail}")


def close(a, b, rel=1e-5, ab=1e-6):
    return abs(a - b) <= max(ab, rel * max(abs(a), abs(b)))


def z_binom(k, n, p):
    sd = math.sqrt(n * p * (1 - p))
    return abs(k - n * p) / sd if sd else (0 if k == n * p else 99)


# ---------------------------------------------------------------- A: calls per trait (TR1 to TR9, TR12, TR14)
GRAPPLE = {"very underweight": 0.8, "emaciated": 0.6, "overweight": 1.1, "obese": 1.05, "strong": 1.25, "athletic": 1.25, "brave": 1.1, "cowardly": 0.9, "speeddemon": 1.15}
DMG_DEALT = {"underweight": 0.8, "very underweight": 0.6, "emaciated": 0.4}
RECOVERY = {"obese": 0.4, "overweight": 0.7, "very underweight": 0.7, "emaciated": 0.3}


def model_A(name, base):
    m = dict(base)
    m["grapple"] = GRAPPLE.get(name, 1.0)
    m["dmgdealt"] = DMG_DEALT.get(name, 1.0)
    m["recov"] = base["recov"] * RECOVERY.get(name, 1.0)
    m["detect"] = {"deaf": 2.0, "keenhearing": 6.5, "hardofhearing": 2.5}.get(name, 3.5)
    m["hearmod"] = 4.5 if name == "hardofhearing" else 1.0
    m["climb"] = 2.0 if name in ("gymnast", "dextrous", "burglar") else 0.0
    m["chop"] = 1.0 if name == "axeman" else 0.8
    m["axespeed"] = 0.95 if name == "axeman" else 1.0
    m["weather"] = 1.0 if name == "outdoorsman" else 1.5
    m["endloss"] = 1.2 if name == "asthmatic" else 1.0
    m["exert"] = base["exert"] * (0.9 if name == "jogger" else 1.0)
    m["aimdelay"] = base["aimdelay"] * {"dextrous": 0.8, "allthumbs": 1.2}.get(name, 1.0)
    m["rmax"] = base["rmax"] * 1.2 if name == "eagleeyed" else (base["rmin"] if name == "shortsighted" else base["rmax"])
    m["blur"] = 1.0 if name == "shortsighted" else 0.0
    pm = {"cowardly": 2.0, "brave": 0.3, "desensitized": 0.0}.get(name, 1.0)
    for key in ("panic1", "panic3", "panicf"):
        m[key] = base[key] * pm
    return m


def check_A(rows):
    A = {r["trait"]: r for r in rows if r.get("kind") == "A"}
    base = A["none"]
    keys = [k for k in base if k not in ("kind", "trait", "panicval")]
    bad = []
    for name, r in A.items():
        m = model_A(name, base)
        for k in keys:
            tol = 2e-3 if k == "blur" else 1e-5
            if not close(r[k], m[k], rel=tol):
                bad.append((name, k, r[k], m[k]))
    report("TR-A calls per trait (98 sets x %d figures) agree with the model" % len(keys), not bad, f"differ={bad[:6]}")
    A2 = [r for r in rows if r.get("kind") == "A2"]
    report("TR-A2 short sighted with glasses: no blur, full sight range", all(r["blur"] < 1e-6 and r["rmax"] == base["rmax"] for r in A2 if r["glasses"]) and all(r["rmax"] == base["rmin"] for r in A2 if not r["glasses"]))


# ---------------------------------------------------------------- B: sleeping
def check_B(rows):
    B = [r for r in rows if r.get("kind") == "B"]
    m = 4.5
    hours = m / (2 * 90.0 * 60.0) * 60.0 / 60.0  # elapsed hours per update: 1 / minutes_per_day / 60 * m / 2
    elapsed = 1.0 / 90.0 / 60.0 * m / 2.0
    bad = []
    for r in B:
        s = set(r["set"].split("+"))
        d = r["f1"] - r["fatigue0"]
        if r["asleep"]:
            mul = (0.5 if "insomniac" in s else 1.0) * (1.4 if "nightowl" in s else 1.0)
            tm = 0.75 if "needslesssleep" in s else (1.18 if "needsmoresleep" in s else 1.0)
            if r["fatigue0"] <= 0.3:
                exp = -elapsed / (7.0 * tm) * 0.3 * mul
            else:
                exp = -elapsed / (5.0 * tm) * 0.7 * mul
        else:
            exp = 0.0000345 * m / 3.0 * (max(1 - 0.5, 0.3) if False else 1.0)
            continue
        if not close(d, exp, rel=2e-3):
            bad.append((r["set"], r["fatigue0"], d, exp))
    report("TR-B asleep fatigue loss per update (insomniac, nightowl, hours needed) = model", not bad, f"cases={sum(1 for r in B if r['asleep'])} differ={bad[:4]}")
    awake = {(r["set"], r["fatigue0"]): r["f1"] - r["fatigue0"] for r in B if not r["asleep"]}
    ok = all(close(awake[(s, f)] / awake[("none", f)], {"needslesssleep": 0.7, "needsmoresleep": 1.3}.get(s, 1.0), rel=2e-3) for (s, f) in awake)
    report("TR-B awake fatigue gain x0.7 / x1.3", ok)


# ---------------------------------------------------------------- C: weight thresholds
def model_C(trait, w, c):
    gain = 1000.0
    if w < 90 and trait == "weightgain":
        gain = 700.0
    if w > 70 and trait == "weightloss":
        gain = 1800.0
    gain += (w - 80) * 40.0
    lose = min(0.0, (w - 70) * 30.0)
    return "inc" if c > gain else ("dec" if c < lose else "none")


def check_C(rows):
    C = [r for r in rows if r.get("kind") == "C"]
    bad = []
    for r in C:
        got = "inc" if r["inc"] else ("dec" if r["dec"] else "none")
        if model_C(r["trait"], r["w"], r["c1"]) != got:  # the rule sees the calories after the update's burn
            bad.append((r["trait"], r["w"], r["c"], got))
    report("TR-C calories needed to gain or lose weight (weightgain, weightloss) = model", not bad, f"cases={len(C)} differ={bad[:4]}")
    secs = 1.5
    bad = []
    for r in C:
        if r["inc"] and not r["lot"]:
            exp = 1.3e-5 * min(1.0, r["c1"] / 4000.0) * secs
        elif r["dec"]:
            exp = -8.5e-6 * min(1.0, abs(r["c1"]) / 2500.0) * secs
        else:
            continue
        if not close(r["dw"], exp, rel=2e-3, ab=1e-9):
            bad.append((r["trait"], r["w"], r["c"], r["dw"], exp))
    report("TR-C weight change per update (1.3e-5 gain, 8.5e-6 loss per game second)", not bad, f"differ={bad[:3]}")


# ---------------------------------------------------------------- D: cold
def check_D(rows):
    D = [r for r in rows if r.get("kind") == "D"]
    bad = []
    for r in D:
        rate = 0.0112 * 4.5
        if r["room"]:
            f = {"pronetoillness": 0.5, "resilient": 1.5}.get(r["trait"], 1.0)
            exp = -rate * f
        else:
            f = {"pronetoillness": 1.2, "resilient": 0.8}.get(r["trait"], 1.0)
            exp = rate * f
        if not close(r["c1"] - r["c0"], exp, rel=1e-3) or not close(r["c20"] - r["c0"], 20 * exp, rel=1e-3):
            bad.append((r["trait"], r["room"], r["c1"] - r["c0"], exp))
    report("TR-D cold strength per update (outdoors +, indoors rested -; prone x1.2/x0.5, resilient x0.8/x1.5)", not bad, f"cases={len(D)} differ={bad[:3]}")


# ---------------------------------------------------------------- E: smoker
def model_E(m, u):
    since, nic = 0.0, 0.0
    for _ in range(u):
        since += 1e-4 * m
        if since > 1:
            nic += 0.00005 / 8 * min(10.0, math.floor(since / 10) + 1) * m
    return min(nic, 0.51), since


def check_E(rows):
    E = [r for r in rows if r.get("kind") == "E" and r["trait"] == "smoker"]
    bad = []
    for r in E:
        nic, since = model_E(r["m"], r["u"])
        if not close(r["nic"], nic, rel=2e-3, ab=2e-4) or not (close(r["since"], since, rel=2e-3) or (since > 10 and r["since"] == 10)):
            bad.append((r["m"], r["u"], r["nic"], nic, r["since"], since))
    other = [r for r in rows if r.get("kind") == "E" and r["trait"] != "smoker" and (r["nic"] != 0 or r["since"] != 0)]
    report("TR-E smoker nicotine withdrawal (0.00005/8 x min(10, floor(t/10)+1) per update once t > 1; t += 1e-4 per update)", not bad and not other, f"points={len(E)} differ={bad[:3]}")


# ---------------------------------------------------------------- F: poison
def check_F(rows):
    F = [r for r in rows if r.get("kind") == "F" and "err" not in r]
    bad = []
    for r in F:
        s = set(r["set"].split("+"))
        iron, weak = "irongut" in s, "weakstomach" in s
        f = r["food"]
        if f == "poisonpower10":
            p = 10.0 * r["pct"]
            p = p / 2 if iron else p
            p = p * 2 if weak else p
            p += 15.0 * r["pct"]  # the made item is also raw and dangerous
            if not close(r["poison"], p):
                bad.append((r["set"], f, r["poison"], p))
        elif f == "rawegg":
            p = 0.0 if iron else 15.0
            if not close(r["poison"], p):
                bad.append((r["set"], f, r["poison"], p))
        elif f == "rawbacon":
            if not close(r["poison"], 15.0 * r["pct"]):
                bad.append((r["set"], f, r["poison"]))
        elif f == "drink_TaintedWater":
            p = 10.5
            p = 0.0 if iron else p
            if weak:
                p *= 1.2
            if not close(r["poison"], p, rel=1e-5):
                bad.append((r["set"], f, r["poison"], p))
        elif f == "drink_Bleach":
            if r["poison"] != 100:
                bad.append((r["set"], f, r["poison"]))
        elif f == "drink_Water" and r["poison"] != 0:
            bad.append((r["set"], f, r["poison"]))
    report("TR-F poison from food and drink by Iron Gut and Weak Stomach", not bad, f"cases={len(F)} differ={bad[:4]}")


# ---------------------------------------------------------------- H: footsteps
GAIT = {"sneak_walk": 0.25, "walk": 0.5, "strafe": 0.5, "run": 0.75, "sprint": 1.0}


def model_radius(set_, room, shoes, gait):
    vol = GAIT[gait] * 1.4
    if "graceful" in set_:
        vol *= 0.6
    if "clumsy" in set_:
        vol *= 1.2
    if not shoes:
        vol *= 0.5
    vol *= 0.99  # lightfoot level 0
    if gait == "sneak_walk":
        vol *= 1.14  # sneak spot modifier level 0
    rad = math.ceil(vol * 10 - 1e-9)
    if gait == "sneak_walk":
        rad = max(1, rad)
    if room:
        rad = int(rad * 0.5)
    return rad


def check_H(rows):
    H = [r for r in rows if r.get("kind") == "H"]
    bad, rate_bad = [], []
    for r in H:
        exp = model_radius(set(r["set"].split("+")), r["room"], r["shoes"], r["gait"])
        radii = {int(x.split(":")[0]) for x in r["radii"].split()} if r["radii"] else set()
        if radii != {exp}:
            bad.append((r["set"], r["room"], r["shoes"], r["gait"], r["radii"], exp))
        p = 0.25 if r["gait"] == "sneak_walk" else 0.5  # one in max(2, ...): sneaking one in 4 + Lightfoot level
        if z_binom(r["n"], 80, p) > 5:
            rate_bad.append((r["gait"], r["n"]))
    report("TR-H footstep radius by gait, trait, shoes, room = model", not bad, f"cells={len(H)} differ={bad[:3]}")
    report("TR-H share of calls that make a sound (1/2 walking, 1/4 sneaking)", not rate_bad, f"differ={rate_bad[:3]}")


# ---------------------------------------------------------------- I: hit force
def check_I(rows):
    I = [r for r in rows if r.get("kind") == "I"]
    base = {r["d"]: r["force"] for r in I if r["trait"] == "none"}
    ok = all(close(r["force"], base[r["d"]] * {"strong": 1.4, "weak": 0.6}.get(r["trait"], 1.0), rel=1e-4) for r in I)
    report("TR-I melee hit force x1.4 (strong), x0.6 (weak)", ok, f"cases={len(I)}")


# ---------------------------------------------------------------- statistical (t2)
def check_t2(rows):
    W = [r for r in rows if r.get("kind") == "W" and r["N"] == 6000]
    exp = {"none": 89, "thickskinned": 86, "thinskinned": 92}  # base chance 15 - 5 = 10; x1.3 and /1.3 as whole numbers; wound when a 0..99 roll is above it
    bad = [(r["trait"], r["wounds"], z_binom(r["wounds"], r["N"], exp[r["trait"]] / 100.0)) for r in W if z_binom(r["wounds"], r["N"], exp[r["trait"]] / 100.0) > 5]
    report("TR-W frontal zombie attack: P(wound) = 0.89 / 0.86 (thick) / 0.92 (thin)", not bad, f"{[(r['trait'], r['wounds']) for r in W]} off={bad}")
    behind = [r for r in rows if r.get("kind") == "W" and r["N"] == 1000]
    report("TR-W attack from behind always wounds", all(r["wounds"] == r["N"] for r in behind))
    S = [r for r in rows if r.get("kind") == "S"]
    exp = {"none": 0.40, "irongut": 0.20, "weakstomach": 0.80}
    bad = [(r["trait"], r["heavy"]) for r in S if z_binom(r["heavy"], r["N"], exp[r["trait"]]) > 5]
    report("TR-S spoiled food: P(heavy poison) = chance / 2 (Iron Gut), x 2 (Weak Stomach)", not bad, f"{[(r['trait'], r['heavy']) for r in S]}")
    M = {(r["option"], r["trait"]): r for r in rows if r.get("kind") == "M"}
    ok = all(close(M[(o, "resilient")]["mean"], M[(o, "none")]["mean"] * 1.25, rel=0.02) and close(M[(o, "pronetoillness")]["mean"], M[(o, "none")]["mean"] * 0.75, rel=0.02) for o in (4, 5))
    ok = ok and all(close(M[(o, t)]["max"], M[(o, "none")]["max"] * f, rel=0.01) for o in (4, 5) for t, f in (("resilient", 1.25), ("pronetoillness", 0.75)))
    report("TR-M infection duration x1.25 (resilient), x0.75 (prone to illness)", ok)
    J = {r["trait"]: r for r in rows if r.get("kind") == "J"}
    exp = {"none": 0.92, "dextrous": 0.94, "allthumbs": 0.90}
    bad = [(t, J[t]["cleared"]) for t in J if z_binom(J[t]["cleared"], J[t]["N"], exp[t]) > 5]
    report("TR-J clearing a jam: 0.92 / 0.94 (dextrous) / 0.90 (all thumbs) at full condition", not bad, f"{[(t, J[t]['cleared']) for t in J]}")
    K2 = {(r["trait"], r["step"]): r for r in rows if r.get("kind") == "K2"}
    s_none, s_hemo = K2[("none", "blood")], K2[("hemophobic", "blood")]
    exp_gain = 2 * 3.333e-7 * (4.5 / 0.8) * (1.0 / 3.0)
    report("TR-K hemophobic stress per update = blood x 3.333e-7 x m/0.8 x dmpd", close(s_hemo["stress1"] - s_none["stress1"], exp_gain, rel=0.01), f"diff={s_hemo['stress1'] - s_none['stress1']:.3e} exp={exp_gain:.3e}")
    b_none, b_hemo = K2[("none", "bleeding")], K2[("hemophobic", "bleeding")]
    exp = 0.2 * (1 - b_none["health"] / 100.0) * b_none["bleeding"] * b_none["thirty"]
    report("TR-K hemophobic panic from bleeding: extra 0.2 x (1 - health/100) x parts x thirty-fps multiplier", close(b_hemo["panic1"] - b_none["panic1"], exp, rel=0.02), f"diff={b_hemo['panic1'] - b_none['panic1']:.4f} exp={exp:.4f}")
    V = {(r["trait"], r["speed"]): r for r in rows if r.get("kind") == "V" and "trait" in r}
    ok = all(close(V[("fasthealer", s)]["mean"] / V[("none", s)]["mean"], 0.8, rel=0.06) and close(V[("slowhealer", s)]["mean"] / V[("none", s)]["mean"], 1.2, rel=0.06) for s in (5, 10))
    report("TR-V vehicle hit damage x0.8 (fast healer), x1.2 (slow healer)", ok, f"{ {k: round(v['mean'], 3) for k, v in V.items()} }")
    AIM = {r["trait"]: r for r in rows if r.get("kind") == "AIM"}
    dn = AIM["none"]["d0"] - AIM["none"]["d1"]
    dm = AIM["marksman"]["d0"] - AIM["marksman"]["d1"]
    report("TR-AIM aiming delay runs down x1.1 faster (marksman): 0.625 x m per update", close(dm / dn, 1.1, rel=1e-3) and close(dn, 0.625 * AIM["none"]["mult"], rel=1e-3))
    FX = [r for r in rows if r.get("kind") == "FX"]
    def can(trait, lvl):
        if lvl >= 9 and trait in ("overweight", "obese", "very underweight", "emaciated"):
            return False
        if lvl >= 6 and trait in ("obese", "very underweight", "emaciated"):
            return False
        return True
    report("TR-FX Fitness experience gate by weight trait", all(r["can"] == can(r["trait"], r["fitness"]) for r in FX), f"cases={len(FX)}")
    F = [r for r in rows if r.get("kind") == "F" and r["speed"] == 3.0]
    base = next(r for r in F if r["trait"] == "none")["mean"]
    mult = {"obese": 1.4, "emaciated": 1.4, "overweight": 1.2, "very underweight": 1.2, "underweight": 1.0}
    bad = [(r["trait"], r["mean"] / base) for r in F if r["trait"] != "none" and abs(r["mean"] / base - mult[r["trait"]]) > 0.1]
    report("TR-F fall health loss x1.4 (obese, emaciated), x1.2 (overweight, very underweight) at speed 3.0 (250 falls each)", not bad, f"ratios={[(r['trait'], round(r['mean'] / base, 3)) for r in F]}")


def check_t3(rows):
    D = [r for r in rows if r.get("kind") == "D"]
    for obj in ("door", "window"):
        none = next(r for r in D if r["obj"] == obj and r["trait"] == "none")
        bur = next(r for r in D if r["obj"] == obj and r["trait"] == "burglar")
        report(f"TR-D {obj} forcing: damage every attempt; burglar half of the attempts", none["damaged"] == none["N"] and z_binom(bur["damaged"], bur["N"], 0.5) < 5, f"none={none['damaged']} burglar={bur['damaged']}")
    T = {r["trait"]: r for r in rows if r.get("kind") == "T"}
    if T:
        a, b = 500 - T["none"]["h1"], 500 - T["axeman"]["h1"]
        report("TR-T tree damage x1.5 with an axe (axeman), whole number below", b == int(500 - 1.5 * a) and True or abs(b - 1.5 * a) <= 1, f"none={a} axeman={b}")
    R = {r["trait"]: r for r in rows if r.get("kind") == "R"}
    n = R["none"]["falls"]
    # model: injury chance = loss/100; fracture chance given injury = (int(raw x 55) + trait term) / 100, raw fitted on 'none' (derived constant: injury rate 0.2 and base term 32)
    p_none = R["none"]["fractures"] / n
    exp = {"underweight": 1.0, "overweight": 1.2 * 42.0 / 32.0, "very underweight": 1.2 * 42.0 / 32.0, "obese": 1.4 * 52.0 / 32.0, "emaciated": 1.4 * 52.0 / 32.0}
    bad = []
    for t, f in exp.items():
        p = p_none * f
        z = z_binom(R[t]["fractures"], n, p) if p < 1 else 0
        if z > 4:
            bad.append((t, R[t]["fractures"], round(n * p, 1), round(z, 1)))
    report("TR-R fall fractures per fall: x(injury chance 1.4 or 1.2) x(fracture term (32 + 20 or 10)/32) against the trait-less rate", not bad, f"counts={[(t, R[t]['fractures']) for t in R]} differ={bad}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--t1")
    ap.add_argument("--t2")
    ap.add_argument("--t3")
    args = ap.parse_args()
    t1 = load(Path(args.t1) if args.t1 else latest("traits_t1"))
    t2 = load(Path(args.t2) if args.t2 else latest("traits_t2"))
    t3 = load(Path(args.t3) if args.t3 else latest("traits_t3"))
    for rows in (t1, t2, t3):
        errs = [r for r in rows if r.get("kind") == "err"]
        if errs:
            print("probe errors:", [(e["label"], e["err"][:50]) for e in errs])
    for fn in (check_A, check_B, check_C, check_D, check_E, check_F, check_H, check_I):
        fn(t1)
    check_t2(t2)
    check_t3(t3)
    print(f"{FAILS} rule(s) FAIL")
    return FAILS


if __name__ == "__main__":
    sys.exit(main())
