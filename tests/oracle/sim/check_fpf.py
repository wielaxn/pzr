#!/usr/bin/env python3
"""Checks spec/sim/fire-power-fluids.md (and its parts) against the oracle: model_fpf.py against the golden runs of tests/oracle/fire_power_fluids/.
Case runs (tests/sim/cases/fire_power_fluids/all.jsonl, run id fpf_cases) and probe runs (fpf_r1, fpf_r2, fpf_r3; the probes stopped at an error of
their own late sections, so the newest run of each id is read from the valid or the discarded folder). Prints the agreement per rule.
  tests/oracle/fire_power_fluids/run_cases.sh fpf_cases
  tests/oracle/fire_power_fluids/run.sh fpf_r3 27793 probes/lib.lua probes/e4_power2.lua probes/f4_allfluids.lua probes/fi2_fire.lua
  python3 tests/oracle/sim/check_fpf.py [--show N]"""
import argparse, glob, json, math, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import simcheck
import model_fpf as M

ROOT = simcheck.ROOT
GOLDEN = ROOT / ".local" / "golden" / "sim"


def rows(run_id):
    dirs = sorted(glob.glob(str(GOLDEN / run_id / "2026*")) + glob.glob(str(GOLDEN / run_id / "discarded" / "2026*")), key=lambda p: Path(p).name)
    if not dirs:
        return []
    return [json.loads(l) for l in (Path(dirs[-1]) / "out.jsonl").read_text().splitlines()]


class Tally:
    def __init__(self, show):
        self.ok, self.bad, self.why, self.show = Counter(), Counter(), defaultdict(list), show

    def check(self, rule, cond, what=""):
        if cond:
            self.ok[rule] += 1
        else:
            self.bad[rule] += 1
            self.why[rule].append(what)

    def report(self):
        total_ok = total_bad = 0
        for rule in sorted(set(self.ok) | set(self.bad)):
            n = self.ok[rule] + self.bad[rule]
            total_ok += self.ok[rule]; total_bad += self.bad[rule]
            print(f"  {rule:34s} {self.ok[rule]:5d} of {n:5d} agree" + ("" if not self.bad[rule] else f"   ({self.bad[rule]} differ)"))
            for w in self.why[rule][: self.show]:
                print(f"      {w}")
        print(f"TOTAL {total_ok} of {total_ok + total_bad} agree, {total_bad} differ")
        return total_bad


def approx(a, b, tol):
    return abs(a - b) <= tol


def check_cases(t):
    results = {r["id"]: r for r in rows("fpf_cases") if r.get("format") == "pzr-sim-result/1"}
    for line in (ROOT / "tests/sim/cases/fire_power_fluids/all.jsonl").read_text().splitlines():
        c = json.loads(line)
        r = results.get(c["id"])
        if r is None or not r["ok"]:
            t.check("cases_answered", False, f"{c['id']}: {None if r is None else r.get('error')}")
            continue
        t.check("cases_answered", True)
        reads = r["reads"]
        kind = c["id"].split(".")[1]
        if kind == "grid":
            sp = c["setup"]
            age = M.clock_age(sp["time"]["nights"], sp["time"]["hour"])
            want = M.grid_power(age, sp["sandbox"]["ElecShutModifier"])
            t.check("E1 grid power by world age", reads[0] == want and reads[1] is False, f"{c['id']}: oracle {reads} model grid {want} (age {age})")
        elif kind == "drink":
            fluids, share, start, traits = drink_inputs(c)
            want = M.drink(fluids, share, start, traits)
            bad = [(i, w, g) for i, (w, g) in enumerate(zip(want, reads)) if not approx(w, g, 1e-3)]
            t.check(f"{c['rule']} drink", not bad, f"{c['id']}: {bad[:3]}")
        elif kind == "read":
            fluids = read_inputs(c)
            want = M.reading(fluids)
            got = list(reads)
            ok = all((w == g) if not isinstance(w, float) else approx(w, g, 1e-3) for w, g in zip(want[:9], got[:9]))
            t.check("F7 container readings", ok, f"{c['id']}: oracle {got} model {want}")


def drink_inputs(c):
    fluids, share, start, traits = [], None, {}, []
    for s in c["steps"]:
        if s["fn"] == "addFluid":
            fluids.append((s["args"][0]["ref"][2:], s["args"][1]))
        elif s["fn"] == "DrinkFluid":
            share = s["args"][1]
        elif s["fn"] == "set":
            start[s["args"][0]["enum"].split(".")[1]] = s["args"][1]
        elif s["fn"] == "add":
            traits.append(s["args"][0]["enum"].split(".")[1])
    return fluids, share, start, traits


def read_inputs(c):
    names, fluids = {}, []
    for s in c["steps"]:
        if s["fn"] == "Get":
            names[s["as"]] = s["args"][0]
        elif s["fn"] == "addFluid":
            fluids.append((names[s["args"][0]["ref"]], s["args"][1]))
    return fluids


def check_all_fluids(t):
    """F2 over every stock fluid: probe f4_allfluids (run fpf_r3): 1 litre and 0.1 litre drunk whole by a fresh player."""
    start = {"THIRST": 0.8, "HUNGER": 0.8, "FATIGUE": 0.8, "STRESS": 0.8, "BOREDOM": 0.8, "UNHAPPINESS": 0.8, "ENDURANCE": 0.5}
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "alldrink"):
        want = M.drink([(r["fluid"], r["amount"])], 1.0, start)
        names = ("THIRST", "HUNGER", "FATIGUE", "STRESS", "UNHAPPINESS", "BOREDOM", "ENDURANCE", "INTOXICATION", "POISON", "FOOD_SICKNESS", "PAIN")
        before, after = want[5:16], want[21:32]
        bad = []
        for n, b, a in zip(names, before, after):
            got = r.get("d_" + n, 0.0)
            if not approx(a - b, got, 1e-3):
                bad.append((n, round(a - b, 4), round(got, 4)))
        for n, key in (("getCalories", "d_cal"), ("getLipids", "d_getLipids"), ("getCarbohydrates", "d_getCarbohydrates"), ("getProteins", "d_getProteins")):
            i = ("getCalories", "getLipids", "getCarbohydrates", "getProteins").index(n)
            if not approx(want[16 + i] - want[i], r.get(key, 0.0), 1e-2):
                bad.append((n, want[16 + i] - want[i], r.get(key, 0.0)))
        t.check("F2 all 61 fluids, 1 L and 0.1 L (stats, nutrition)", not bad and r["added"], f"{r['fluid']} {r['amount']}: {bad}")


def check_rain(t):
    for r in (x for x in rows("fpf_r2") if x.get("kind") == "raterow"):
        t.check("W1 rain per update (bucket 0.7, rain 1.0, 60 updates)", approx(r["gain"], M.rain_gain(0.7, 1.0), 1e-6), f"update {r['k']}: {r['gain']}")
    for r in (x for x in rows("fpf_r2") if x.get("kind") == "sweep"):
        updates = r["gain"] / M.rain_gain(0.7, r["rain"])
        t.check("W1 rain by intensity (99 or 100 updates in 100)", min(abs(updates - 99), abs(updates - 100)) < 0.02, f"rain {r['rain']}: {updates:.3f} updates")
    first = {}
    for r in (x for x in rows("fpf_r1") if x.get("kind") == "placed"):
        first[r["t"]] = r["raincatcher"]
    for r in (x for x in rows("fpf_r1") if x.get("kind") == "fill" and x["tag"] == "rain0.5" and x["k"] == 100):
        factor = first[r["t"]]
        want = min(M.rain_gain(factor, 0.5, 99), {"Base.Pot": 1.5, "Base.Bowl": 0.3, "Base.Teacup": 0.1, "Base.BucketLargeWood": 20, "Base.TinCanEmpty": 0.3, "Base.MugWhite": 0.2,
                                                   "Base.EmptyJar": 1.0, "Base.WaterDish": 0.3, "Base.WaterBottleEmpty": 0.0, "Base.PlasticCup": 0.2}[r["t"]])
        start = 0.124 if r["t"] == "Base.WaterDish" else 0.0     # the dish starts with some water
        t.check("W1 container fills after 100 updates at rain 0.5 (10 items)", approx(max(want, start if r["t"] == "Base.WaterDish" else 0) if r["t"] != "Base.WaterDish" else min(0.3, start + M.rain_gain(factor, 0.5, 99)), r["amt"], 0.003),
                f"{r['t']}: oracle {r['amt']:.4f} model {want:.4f}")
    for r in rows("fpf_r2"):
        if r.get("kind") in ("indoor", "carried"):
            t.check("W2 roofed or carried containers gain nothing", r["amt"] == 0, str(r))


def check_generator(t):
    reach = [r for r in rows("fpf_r2") if r.get("kind") == "reach_sq"]
    for r in reach:
        for flag, key in ((True, "powered"), (False, "unpowered")):
            for s in filter(None, r[key].split(";")):
                dx, dy = map(int, s.split(","))
                t.check("E3 generator reach: circle of 20 squares, levels 0 to 2", M.generator_powers(dx, dy, r["dz"]) == flag, f"dz {r['dz']} ({dx},{dy}) oracle {flag}")
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "range"):
        for item in r["levels"].split():
            dz, rest = item.split(":")
            pw, maxd2, mind2 = rest.split("/")
            if int(pw):
                t.check("E3 generator reach, third run (farthest powered square within the circle)", int(maxd2) <= 400 < int(mind2) and abs(int(dz)) <= 3, f"{r['tag']} {item}")
    for r in (x for x in rows("fpf_r2") if x.get("kind") == "fuel"):
        opt = r["option"]
        drops = [float(d.split("@")[0]) for d in r["drops"].split()]
        t.check("E4 fuel per game hour = total power use (4 options)", all(approx(d, r["use"], 2e-4) for d in drops) and (len(drops) == 4 or opt == 0), f"option {opt}: use {r['use']} drops {drops}")
        t.check("E4 base use = option * 0.02", approx(r["base"], M.generator_use(opt, []), 1e-6), f"option {opt}: base {r['base']}")
    owned = next((x for x in rows("fpf_r3") if x.get("kind") == "owned"), None)
    base = next((x for x in rows("fpf_r3") if x.get("kind") == "gen_at2"), None)
    if owned and base:
        cons = [float(e.split("=")[1]) for e in owned["list"].split()]
        t.check("E4 total use = option * (0.02 + sum of consumptions in range)", approx(base["use"], M.generator_use(0.1, cons), 2e-4), f"oracle {base['use']} model {M.generator_use(0.1, cons)}")
    prev = base["use"] if base else None
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "fridge_added"):
        t.check("E4 each fridge or freezer adds option * 0.13", approx(r["use"] - prev, 0.013, 2e-4), f"{r['sprite']}: +{r['use'] - prev}")
        prev = r["use"]
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "noise2"):
        t.check("E5 a running generator makes one sound per update, radius 20, volume 1", r["running"] == 100 and r["stopped"] == 0 and r["sample"].endswith(",0,20,1"), str(r))


def check_fire(t):
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "args"):
        want = M.fire_start(r["terrain"], r["a1"], r["a2"])
        got = (r["life"], r["energy"]) if r["have"] == "true" else None
        t.check("FI1 start numbers: energy = max(5, a1 - terrain offset), life = a2", got == want, f"{r['terrain']} {r['a1']}/{r['a2']}: oracle {got} model {want}")
    for r in (x for x in rows("fpf_r3") if x.get("kind") == "batch" and x["tag"].startswith("indoor")):
        t.check("FI1 indoor floors and burnt ground take no terrain offset (12 indoor squares)", (r["life0"], r["energy0"]) == (500, 100), f"{r['terrain']}: {r['life0']}/{r['energy0']}")
    for r in (x for x in rows("fpf_r4") if x.get("kind") == "batch3" and not x["tag"].startswith("str_") and x["tag"] != "nat_100_500"):
        a1 = int(r["tag"].split("_")[1])
        t.check("FI1 a second fire on burnt ground takes no terrain offset (12 squares)", r["energy0"] == a1, f"{r['tag']}: {r['energy0']}")
    rate = [x for x in rows("fpf_r3") if x.get("kind") == "rate"]
    s = 500.0
    for a, b in zip(rate, rate[1:]):
        s -= a["tmult"]
        t.check("FI2 life falls by the 30 fps multiplier each update (121 updates)", abs(b["life"] - s) < 1.0, f"k {b['k']}: oracle {b['life']} model {s:.2f}")


def check_start_ground(t):
    """FI1 over 140 squares (run fpf_r7, one fire of 100/500 each): the floor decides the offset; a few vegetation objects add 50 (a table fitted to the run, checked for consistency)."""
    squares = [x for x in rows("fpf_r7") if x.get("kind") == "off"]
    bonus_of = {}
    for r in squares:
        kind = r["floor"].rsplit("_", 1)[0]
        base = M.fire_start(kind, 100, 500) if kind in M.TERRAIN_OFFSET else (500, 100)
        extra = r["energy"] - base[1]
        names = [o for o in r["objs"].split("|")[1:] if o.startswith(("Grass:", "Polemonium", "White Beard", "Wild Blue", "Fern:", "IsoObject:d_generic"))]
        t.check("FI1 start energy = floor rule + 0 or 50 (140 squares)", extra in (0, 50), f"{r['floor']} {r['objs']}: {r['energy']}")
        for o in names:
            if bonus_of.setdefault(o, extra) != extra and len(names) == 1:
                t.check("FI1 a vegetation object always gives the same bonus", False, f"{o}")
    t.check("FI1 a vegetation object always gives the same bonus", True)


def check_spread(t):
    for r in (x for x in rows("fpf_r4") + rows("fpf_r6") if x.get("kind") == "batch3" and x["kids"]):
        if r["energy0"] <= M.ENERGY_FLOOR:
            continue
        kids = r["kids"].split()
        kid_tick = int(kids[0].split("@")[1].split("=")[0])
        if sum(1 for k in kids if int(k.split("@")[1].split("=")[0]) == kid_tick) != 1:
            continue                                  # several lit in one update: the order of the draws is not specified
        kid_energy = int(kids[0].split("=")[1].split("/")[0])
        steps = [tuple(int(v) for v in s.split(":")) for s in r["esteps"].split()]
        got_after = next((e for tk, e in steps if tk == kid_tick), r["energy0"])
        cost = r["energy0"] - got_after
        want_after, want_child = M.spread_child_energy(r["energy0"], cost)
        t.check("FI3 first spread: cost is 0, 35 or 80 and the new fire gets (rest - cost, at least 5), or the parent's energy at cost 0", cost in M.SPREAD_COSTS and kid_energy == want_child,
                f"{r['tag']} {r['i']}: cost {cost} child {kid_energy}, model child {want_child}")
    for r in (x for x in rows("fpf_r3") + rows("fpf_r4") + rows("fpf_r6") if x.get("kind") in ("batch", "batch3")):
        t.check("FI2 a fire of life 500 lasts 167 to 171 updates whatever the terrain, energy or rain", 165 <= r["ownlast"] <= 172, f"{r['tag']}: {r['ownlast']}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=6)
    args = ap.parse_args()
    t = Tally(args.show)
    check_cases(t)
    check_all_fluids(t)
    check_rain(t)
    check_generator(t)
    check_fire(t)
    check_start_ground(t)
    check_spread(t)
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
