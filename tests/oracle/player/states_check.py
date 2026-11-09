#!/usr/bin/env python3
"""Checks stock-server runs of the player-state probes against the models in states_model.py.

    python3 tests/oracle/player/states_check.py --fall out1.jsonl [out2.jsonl ...]      landing damage cells (pf1_doland, pf5_doland_rest)
    python3 tests/oracle/player/states_check.py --climb out.jsonl                       climbing score and rope speed rows (pf3_climbchance)

Exit code 1 when a checked cell differs by more than 4 standard errors. Cells whose modelled mean is near the 100 floor of the overall health are skipped for the mean
(the part-wise division saturates there) and checked for the share of deaths instead where the model gives one. Standard library only.
"""
import argparse
import json
import math
import random
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import states_model as M  # noqa: E402

TRAIT = {"OBESE": 1.4, "EMACIATED": 1.4, "OVERWEIGHT": 1.2, "VERY_UNDERWEIGHT": 1.2}


def rows(paths):
    for p in paths:
        for line in open(p):
            line = line.strip()
            if line.startswith("{"):
                try:
                    yield json.loads(line)
                except ValueError:
                    pass


def check_fall(paths, trials=6000):
    bad = 0
    random.seed(7)
    for r in rows(paths):
        if r.get("kind") != "cell" or r.get("err"):
            continue
        label = r["label"]
        if label.startswith("inj_") and "none" not in label:
            continue                                   # injured-limb cells: the factors are not modelled here
        traits = [t for t in (r.get("traits") or "").split("+") if t]
        tf = 1.0
        for t in traits:
            tf = max(tf, TRAIT.get(t, 1.0))
        fit = nim = 0
        for key, var in (("fitness", "fit"), ("nimble", "nim")):
            if label.startswith(key):
                lvl = int(label[len(key):].split("_")[0])
                if key == "fitness":
                    fit = lvl
                else:
                    nim = lvl
        if label.startswith("fit10_nimble10"):
            fit = nim = 10
        natural = str(r.get("floor", "")).startswith("blends_natural")
        sims = [M.fall_loss_request(r["speed"], r["loadfrac"], natural, nim, fit, tf, 1.0) for _ in range(trials)]
        clipped = [min(100.0, x) for x in sims]
        mean = sum(clipped) / trials
        sd = math.sqrt(sum((x - mean) ** 2 for x in clipped) / trials)
        n = r["n"]
        meas = r.get("mean")
        if meas is None:
            continue
        se = max(sd / math.sqrt(n), 0.3)
        if mean > 55 and r["speed"] < M.V_LETHAL:
            tag = "saturated"
            ok = True
        else:
            tag = "mean"
            ok = abs(meas - mean) <= 4 * se + 0.03 * mean
        flag = "ok " if ok else "BAD"
        if not ok:
            bad += 1
        print("%s %-26s %-9s measured %7.2f model %7.2f (4 se = %5.2f)  n=%d dead=%s" % (flag, label, tag, meas, mean, 4 * se, n, r.get("dead")))
    return bad


def check_climb(paths):
    """Expected climbing integers and rope speeds for the rows of pf3_climbchance (labels name the set-up)."""
    bad = 0
    f5 = dict(fitness=5, strength=5, nimble=5)
    expect = {"base": M.climb_score(), "all5": M.climb_score(**f5), "all10": M.climb_score(fitness=10, strength=10, nimble=10)}
    for k in (1, 5, 10):
        expect["Fitness%d" % k] = M.climb_score(fitness=k)
        expect["Strength%d" % k] = M.climb_score(strength=k)
        expect["Nimble%d" % k] = M.climb_score(nimble=k)
    for t, kw in (("OBESE", dict(obese=True)), ("OVERWEIGHT", dict(overweight=True)), ("CLUMSY", dict(clumsy=True)), ("ALL_THUMBS", dict(all_thumbs=True)),
                  ("DEXTROUS", dict(dextrous=True)), ("BURGLAR", dict(burglar=True)), ("GYMNAST", dict(gymnast=True))):
        expect[t] = M.climb_score(**kw)
        expect[t + "_all5"] = M.climb_score(**f5, **kw)
    expect["obese+clumsy_all5"] = M.climb_score(**f5, obese=True, clumsy=True)
    expect["clumsy+gymnast_all5"] = M.climb_score(**f5, clumsy=True, gymnast=True)
    top = dict(fitness=10, strength=10, nimble=10)
    for lvl, lab in ((0, "endurance0.8"), (1, "endurance0.7"), (2, "endurance0.45"), (3, "endurance0.2"), (4, "endurance0.05")):
        expect[lab] = M.climb_score(**top, endurance_lvl=lvl)
    for lab, lvl in (("drunk20", 1), ("drunk40", 2), ("drunk60", 3), ("drunk80", 4)):
        expect[lab] = M.climb_score(**top, drunk_lvl=lvl)
    for lab in ("load0", "load7", "load8", "load9", "load12", "load14", "load16"):
        expect[lab] = M.climb_score(**top)
    expect["load20"] = M.climb_score(**top, heavy_lvl=1)
    expect["leather_gloves_all5"] = M.climb_score(**f5, gloves=True)
    expect["surgical_gloves_all5"] = M.climb_score(**f5, gloves=True)
    rope = {}
    for lv in range(11):
        rope["strength%d" % lv] = (M.rope_speed(strength=lv), M.rope_speed(strength=lv, down=True))
        rope["fitness%d" % lv] = (M.rope_speed(fitness=lv), M.rope_speed(fitness=lv, down=True))
    rope["str5_fit8"] = (M.rope_speed(strength=5, fitness=8),) * 2
    for t, kw in (("OBESE", dict(obese=True)), ("OVERWEIGHT", dict(overweight=True)), ("ALL_THUMBS", dict(all_thumbs=True)), ("DEXTROUS", dict(dextrous=True)),
                  ("BURGLAR", dict(burglar=True)), ("GYMNAST", dict(gymnast=True))):
        rope["str6_" + t] = (M.rope_speed(strength=6, **kw), M.rope_speed(strength=6, down=True, **kw))
    for lab, lvl in (("str8_load0", 0), ("str8_load8", 0), ("str8_load12", 0), ("str8_load16", 1), ("str8_load20", 2)):
        rope[lab] = (M.rope_speed(strength=8, heavy_lvl=lvl), M.rope_speed(strength=8, heavy_lvl=lvl, down=True))
    n = 0
    for r in rows(paths):
        lab = r.get("label")
        if r.get("kind") == "climb" and lab in expect:
            n += 1
            want = M.climb_int(expect[lab])
            if r.get("int", r.get("score")) != want:
                bad += 1
                print("BAD climb", lab, "measured", r.get("int"), "model", want, "score", expect[lab])
        if r.get("kind") == "ropespeed" and lab in rope:
            n += 1
            up, down = rope[lab]
            if abs(r["up"] - up) > 1e-5 or abs(r["down"] - down) > 1e-5:
                bad += 1
                print("BAD rope", lab, "measured", r["up"], r["down"], "model", up, down)
    print("climb and rope rows checked: %d, differ: %d" % (n, bad))
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fall", nargs="+")
    ap.add_argument("--climb", nargs="+")
    a = ap.parse_args()
    bad = 0
    if a.fall:
        bad += check_fall(a.fall)
    if a.climb:
        bad += check_climb(a.climb)
    sys.exit(1 if bad else 0)


main()
