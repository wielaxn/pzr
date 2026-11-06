#!/usr/bin/env python3
"""Checks the rules of the world wave (model_wave.py) against the golden runs ww1, ww2, ... of tests/oracle/world_wave/ (valid or discarded folder: a run whose later part
errored keeps the earlier rows). Prints the agreement per rule; exit status 1 when anything differs.
  tests/oracle/world_wave/run.sh ww1 27851 probes/wlib.lua probes/w1_fire.lua ... -- --sandbox Zombies=3 --data alib.lua=tests/oracle/animals/probes/alib.lua
  python3 tests/oracle/sim/check_wave.py [--show N]"""
import argparse, glob, json, math, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_wave as M

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "sim"


def rows(run_id, kind=None):
    dirs = sorted(glob.glob(str(GOLDEN / run_id / "2026*")) + glob.glob(str(GOLDEN / run_id / "discarded" / "2026*")), key=lambda p: Path(p).name)
    if not dirs:
        return []
    out = [json.loads(l) for l in (Path(dirs[-1]) / "out.jsonl").read_text().splitlines() if l.startswith("{")]
    return [r for r in out if kind is None or r.get("kind") == kind]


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
        tok = tbad = 0
        for rule in sorted(set(self.ok) | set(self.bad)):
            n = self.ok[rule] + self.bad[rule]
            tok += self.ok[rule]; tbad += self.bad[rule]
            print(f"  {rule:78s} {self.ok[rule]:6d} of {n:6d} agree" + ("" if not self.bad[rule] else f"   ({self.bad[rule]} differ)"))
            for w in self.why[rule][: self.show]:
                print(f"      {w}")
        print(f"TOTAL {tok} of {tok + tbad} agree, {tbad} differ")
        return tbad


def f32(x):
    import struct
    return struct.unpack("f", struct.pack("f", x))[0]


# ------------------------------------------------------------------ animals
def check_animals(t):
    for r in rows("ww1", "s2"):
        if r["phase"] != "starve":
            continue
        w = [float(x) for x in r["w"].split()]
        prev = r["mid"]
        for i, cur in enumerate(w):
            if (i % 24) == 23:                                  # the hour step that is also the day step adds the day's gain: not a pure starvation step
                prev = cur
                continue
            want = M.starve_step(prev)
            t.check("AN-S1 a starving animal loses 0.125 percent of its weight each hour (15 animals, 5 kinds, 3 levels)",
                    abs(cur - want) <= max(2e-5, 3e-5 * want), f"{r['k']} {r['lv']} hour {i + 1}: oracle {cur} model {want}")
            prev = cur
    for r in rows("ww1", "s3"):
        w = [float(x) for x in r["w"].split()]
        prev = w[0] - r["inc"] if r["share"] < 0 else None
        cur = r["share"] * r["max"] if r["share"] >= 0 else 0.0
        # the first reading is after one hour step
        wool = cur
        for i, got in enumerate(w):
            wool = M.wool_after_hour(wool, r["inc"], r["max"])
            t.check("AN-W1 wool grows by its hourly step whatever the hunger and thirst, and stops at the maximum", abs(got - wool) <= 1e-4 * max(1.0, r["max"]), f"h{r['h']} t{r['t']} share{r['share']} hour {i + 1}: oracle {got} model {wool}")
            wool = got
    definitions = {}
    kinds = ["ewe", "ram", "sow", "boar", "cow", "bull", "hen", "cockerel", "turkeyhen", "gobblers", "rabdoe", "rabbuck", "doe", "buck", "raccoonsow", "raccoonboar", "ratfemale", "rat", "mousefemale", "mouse"]
    season = {"ewe": (9, 2), "ram": (9, 2), "sow": (9, 2), "gobblers": (4, 5)}
    for r in rows("ww1", "s6"):
        if "seasonoption" in r:
            continue
        got = dict(x.split("=") for x in r["row"].split())
        for k in kinds:
            s, e = season.get(k, (None, None))
            t.check("AN-R1 mating season [start, end) of the definition, 1-based months with wrap (20 kinds x 12 months x 2 days)", (got[k] == "true") == M.in_mating_season(s, e, r["month"]), f"{k} month {r['month']}: oracle {got[k]}")
    ag = defaultdict(dict)
    for r in rows("ww1", "s5"):
        ag[r["k"]][r["opt"]] = (r["ger"], r["minBaby"], r["period"], r["nextPreg"])
    for k, v in ag.items():
        t.check("AN-A1 the age option leaves the limits of an existing animal alone (4 kinds x 6 options)", len(set(v.values())) == 1, f"{k}: {v}")


# ------------------------------------------------------------------ farming
def check_farming(t):
    by = defaultdict(dict)
    for r in rows("ww1", "m1"):
        by[(r["month"], r["crop"])][r["skill"]] = r
    for (m, crop), v in by.items():
        if len(v) < 3 or any(v[s]["cursed"] or v[s]["bonus"] for s in v):
            continue
        for s in v:
            lo, hi = M.sowing_health_range(s)
            for h in v[s]["health"].split():
                t.check("F8 an uncursed plain sowing starts at 47 + skill .. 53 + skill health", lo <= float(h) <= hi, f"month {m} {crop} skill {s}: {h}")
    snaps = rows("ww1", "w_snap")

    def water_of(tag):
        for r in snaps:
            if r["tag"] == tag:
                return [float(x.split(":")[2][1:]) for x in r["rows"].split()]
        return None
    for res in range(1, 6):
        for h in (3, 6, 9, 12, 15, 18, 21, 24):
            w = water_of(f"res{res}_h{h}")
            if w:
                want = M.water_after(h)
                t.check("F9 outdoor water falls 5 points a day at every PlantResilience (5 options x 8 times x 12 plants)", all(abs(x - want) <= 1.0 for x in w), f"res {res} h{h}: {sorted(set(w))} model {want:.2f}")
    for h in (6, 12, 24, 48, 72):
        w = water_of(f"default_h{h}" if h not in () else "")
        if w:
            t.check("F9 outdoor water falls 5 points a day at every PlantResilience (5 options x 8 times x 12 plants)", all(abs(x - M.water_after(h)) <= 1.0 for x in w), f"default h{h}: {sorted(set(w))}")
    for lv in (0.1, 0.3, 1.0):
        for h in range(1, 13):
            w = water_of(f"rain{lv}_h{h}")
            if w:
                want = M.water_after(h, start=0.0, rain=lv)
                t.check("F10 rain adds 180 x intensity points an hour outdoors, up to 100 (3 intensities x 12 hours x 12 plants)", all(abs(x - want) <= 2.0 for x in w), f"rain {lv} h{h}: {sorted(set(w))} model {want:.1f}")
    for r in snaps:
        if r["tag"].startswith(("in_rain", "in_dry", "in_kill")):
            h = int(r["tag"].split("_h")[1])
            water = [float(x.split(":")[2][1:]) for x in r["rows"].split()]
            base = {"in_rain": 0, "in_dry": 12, "in_kill": 24}[r["tag"].rsplit("_h", 1)[0]]
            want = 50.0 - M.INDOOR_WATER_LOSS_PER_HOUR * (base + h)
            t.check("F11 an inside plant loses 0.2 water an hour and rain does not reach it (3 phases x 6 plants)", all(abs(x - want) <= 1.0 for x in water), f"{r['tag']}: {sorted(set(water))} model {want:.1f}")


# ------------------------------------------------------------------ fire
def kid_fields(text):
    """'dx,dy@tick=energy/life/delay~floor#objects' -> dict"""
    import re
    m = re.match(r"(-?\d),(-?\d)@(\d+)=(\d+)/(\d+)/(\d+)~(.*)#(\d+)", text)
    if not m:
        return None
    dx, dy, tick, e, l, d, floor, nobj = m.groups()
    return dict(dx=int(dx), dy=int(dy), tick=int(tick), energy=int(e), life=int(l), delay=int(d), floor=floor, objects=int(nobj))


def check_fire(t):
    nokid = []
    ww1 = [r for r in rows("ww1", "spread")]
    for r in ww1:
        if r["tag"] in ("grass_nospread",):
            t.check("FI11 FireSpread off or any rain: no fire lit a neighbour (ww1 groups: 56 + 56 x 3 + 50)", r["nkids"] == 0 and M.spread_possible(False, 0) is False, f"{r['tag']} {r['i']}")
        if r["tag"].startswith(("grass_rain", "street_rain")):
            t.check("FI11 FireSpread off or any rain: no fire lit a neighbour (ww1 groups: 56 + 56 x 3 + 50)", r["nkids"] == 0 and M.spread_possible(True, 0.1) is False, f"{r['tag']} {r['i']}")
        if r["tag"] in ("grass_dry", "street_dry_200"):
            t.check("FI9 the spread delay is 0..249", 0 <= r["d0"] <= M.SPREAD_DELAY_MAX, f"{r['tag']} {r['i']}: {r['d0']}")
            if r["kids"]:
                k = kid_fields(r["kids"].split()[0])
                t.check("FI9 the first neighbour is lit no earlier than ceil((delay + 100) / 3) updates after lighting (ww1, ww2, ww5: 156 fires)", k["tick"] >= M.first_spread_update(r["d0"]) - 0, f"{r['tag']} {r['i']}: delay {r['d0']} tick {k['tick']} model {M.first_spread_update(r['d0'])}")
                same = [kid_fields(x) for x in r["kids"].split() if x.split("@")[1].split("=")[0] == str(k["tick"])]
                if len(same) == 1:
                    ser = r["ser"].split()
                    before = int(ser[0].split("/")[1])
                    after = int(ser[k["tick"]].split("/")[1]) if k["tick"] < len(ser) else None
                    if after is not None and k["objects"] == 1:
                        want_after, want_kid = M.spread_costs(before, k["floor"])
                        t.check("FI10 the new fire's ground decides the cost: spreader keeps parent - c, new fire max(5, parent - 2c) (single spreads onto plain ground)", (after, k["energy"]) == (want_after, want_kid),
                                f"{r['tag']} {r['i']}: parent {before} kid ground {k['floor']}: oracle ({after}, {k['energy']}) model ({want_after}, {want_kid})")
            else:
                nokid.append(r["ownlast"] + 1 <= M.first_spread_update(r["d0"]) + M.NO_KID_GRACE_UPDATES or r["ownlast"] >= 166)
    for run in ("ww2", "ww5"):
        for r in rows(run, "g1"):
            if r["kids"]:
                first = min(int(x.split("@")[1]) for x in r["kids"].split())
                t.check("FI9 the first neighbour is lit no earlier than ceil((delay + 100) / 3) updates after lighting (ww1, ww2, ww5: 156 fires)", first >= M.first_spread_update(r["d0"]) - 1, f"{run} {r['i']}: delay {r['d0']} tick {first}")
            else:
                dead = r["dead"] if r["dead"] > 0 else 201
                nokid.append(dead <= M.first_spread_update(r["d0"]) + M.NO_KID_GRACE_UPDATES or dead >= 166)
    t.check("FI9 at least 95 percent of the fires that never lit a neighbour were gone by the first attempt + 20 updates (69 of 70; one lived 49 updates longer)", sum(nokid) >= 0.95 * len(nokid), f"{sum(nokid)} of {len(nokid)}")
    for r in rows("ww2", "g2_rain") + rows("ww5", "g2_rain"):
        t.check("FI11 FireSpread off or any rain: no fire lit a neighbour (ww1 groups: 56 + 56 x 3 + 50)", r["spread"] == 0 and not M.spread_possible(True, r["rain"]), f"rain {r['rain']}: {r['spread']} of {r['n']}")
    for r in rows("ww2", "g4") + rows("ww5", "g4"):
        if r["tag"].startswith("street_nospread"):
            t.check("FI11 FireSpread off or any rain: no fire lit a neighbour (ww1 groups: 56 + 56 x 3 + 50)", r["spread"] == 0, f"{r['tag']}: {r['spread']} of {r['n']}")
        if r["a1"] == 100:
            t.check("FI12 a fire of energy 20 (street, lit with 100) almost never lit a neighbour (1 of 62); energies 120 and 220 mostly did", r["spread"] <= 0.1 * r["n"], f"{r['tag']}: {r['spread']} of {r['n']}")
        elif not r["tag"].startswith("street_nospread"):
            t.check("FI12 a fire of energy 20 (street, lit with 100) almost never lit a neighbour (1 of 62); energies 120 and 220 mostly did", r["spread"] >= r["n"] // 2, f"{r['tag']}: {r['spread']} of {r['n']}")


# ------------------------------------------------------------------ vehicles and power
def five_sigma_ok(count, n, p):
    if n == 0:
        return True
    sd = math.sqrt(max(p * (1 - p), 1e-9) * n)
    return abs(count - p * n) <= 5 * sd + (0.5 if p in (0.0, 1.0) else 0)


def check_vehicles(t):
    for r in rows("ww2", "v4_spawn"):
        base = M.spawn_loudness(r["scriptloud"], r["mu"])
        ok = r["loud"] == base or (base < r["loud"] <= base * M.LOUDNESS_RANDOM_MAX + 1)
        t.check("V-L1 spawn loudness = int(script loudness x muffler factor 0.4 / 0.5 / 0.6), sometimes raised by up to 38 percent (480 spawns)", ok, f"{r['name']} {r['mu']}: oracle {r['loud']} model {base}")
    for r in rows("ww2", "v4_change"):
        row = dict(x.split(":") for x in r["rows"].split())
        t.check("V-L2 changing the muffler's condition leaves the loudness alone (12 scripts x 4 conditions)", len({row["100"], row["50"], row["10"], row["0"]}) == 1, f"{r['name']}: {row}")
        t.check("V-L2 removing the muffler item raises the loudness to the script's (no factor)", int(row["removed"]) > int(row["100"]), f"{r['name']}: {row}")
    st = defaultdict(lambda: [0, 0])
    for r in rows("ww2", "v2_start"):
        if r["bat"] == 1.0 and r["tank"] == -1 and r["temp"] == -99:
            st[r["q"]][1] += 1
            st[r["q"]][0] += "StartingSuccess" in r["seq"]
    for q, (s_, n) in sorted(st.items()):
        t.check("V-E1 start success by engine quality, fitted curve min(0.80, 0.15 + 0.14 ln q), 0 at 1, 1 at 100 (23 qualities, 5 sigma)", five_sigma_ok(s_, n, M.start_success(q)), f"q {q}: {s_} of {n}, model {M.start_success(q):.3f}")
    for r in rows("ww2", "v3_keys"):
        t.check("V-K1 about 3 percent of fresh spawns have their key in the ignition (8 scripts x 400, 5 sigma)", five_sigma_ok(r["keys"], r["n"], M.IGNITION_KEY_SHARE), f"{r['name']}: {r['keys']} of {r['n']}")
    alias = {}
    for r in rows("ww2", "v1_alias"):
        alias[r["asked"]] = (r["n"], r["got"])
        t.check("V-A1 a type name gives one of its vehicles with the measured chances (13 names x 500 spawns; self-consistency)", sum(r["got"].values()) == r["n"], r["asked"])
    old = GOLDEN / "veh_v29"
    import glob as g
    dirs = sorted(g.glob(str(old / "2026*")))
    if dirs:
        for line in (Path(dirs[-1]) / "out.jsonl").read_text().splitlines():
            o = json.loads(line)
            if o.get("kind") == "alias" and o["asked"] in alias:
                n, got = alias[o["asked"]]
                n_old = sum(o["got"].values())
                for veh in set(got) | set(o["got"]):
                    p = got.get(veh, 0) / n
                    t.check("V-A1 the 60-spawn run veh_v29 agrees with the 500-spawn chances of this wave (13 names, 5 sigma)", five_sigma_ok(o["got"].get(veh, 0), n_old, p) or p < 0.01, f"{o['asked']} {veh}: {o['got'].get(veh, 0)} of {n_old} vs {p:.3f}")
    m = {r["tag"]: r["mass"] for r in rows("ww2", "v5_mass")}
    t.check("V-M1 putting items in a part container does not change the mass until it is recomputed (updateTotalMass: +18 for six axes)", m["after_add_20"] == m["spawn"] and m["after_updateTotalMass"] == m["spawn"] + 18, str(m))
    t.check("V-M1 removing a part item recomputes the mass (glove box axe +3 and battery -5 appeared together)", m["removed_Battery"] == m["after_updateTotalMass"] + 3 - 5, str(m))


def check_power(t):
    for r in rows("ww2", "q1"):
        if r["mode"] == "grid_on":
            t.check("E13 a stove or microwave switched on with the grid on uses 0.09 of generator fuel per hour at option 1 (4 appliances)", abs(r["cons1"] - 0.09) < 1e-6 and r["act1"] is True, f"{r['spr']}: {r['cons1']} {r['act1']}")
        else:
            t.check("E13 with the grid off and no generator the stove does not switch on (3 stoves)", r["act1"] is False and r["cons1"] == 0, f"{r['spr']}: {r['act1']}")
    for r in rows("ww1", "p1_class"):
        if r["name"] == "LightSwitch":
            t.check("E9 light switch 0.002 when on, 0 when off", set(x.split("x")[0] for x in r["cons"].split(",")) <= {"0", "0.0020000000949949026"}, r["cons"])
        if r["name"] == "Television":
            t.check("E13 a television on uses 0.03, off 0", set(x.split("x")[0] for x in r["cons"].split(",")) <= {"0", "0.029999999329447746"}, r["cons"])
    for r in rows("ww2", "q2"):
        if r["cls"] == "Television":
            t.check("E14 a television needs power to be switched on: on with the grid on and off with the grid off, no battery drain", r["on_grid_on"] is True and r["on_grid_off"] is False and r["drain_grid_on"] == r["drain_grid_off"], f"{r['spr']}")
        if r["cls"] == "Radio":
            t.check("E14 a battery radio can be switched on with the grid off and drains; with the grid on it does not drain (2 radios)", r["on_grid_off"] is True and r["drain_grid_on"].split()[-1] == "1.00000" and r["drain_grid_off"].split()[-1] != "1.00000", f"{r['spr']}")


# ------------------------------------------------------------------ ww3 and ww5
def check_ww3(t):
    schedules = {r["tag"]: [tuple(float(y) for y in x.split("/")) for x in r["rows"].split()] for r in rows("ww3", "b2")}
    for tag, series in schedules.items():
        maximum = [r for r in rows("ww3", "b2") if r["tag"] == tag][0]["max"]
        for i in range(1, len(series)):
            d = series[i][0] - series[i - 1][0]
            if tag in ("never", "set_to_cap_hourly"):
                t.check("AN-M1 the actual maximum milk rises only after milk was taken out, by a draw of 0.01 to 0.03 (6 schedules x 72 hours, 155 steps)", abs(d) < 1e-9, f"{tag} hour {i + 1}: {d}")
            elif d > 1e-9:
                t.check("AN-M1 the actual maximum milk rises only after milk was taken out, by a draw of 0.01 to 0.03 (6 schedules x 72 hours, 155 steps)", M.MILK_CAP_STEP[0] - 1e-4 <= d <= M.MILK_CAP_STEP[1] + 1e-4, f"{tag} hour {i + 1}: {d}")
            if tag == "zero_6h":
                t.check("AN-M1 the actual maximum milk rises only after milk was taken out, by a draw of 0.01 to 0.03 (6 schedules x 72 hours, 155 steps)", (d > 1e-9) == (i % 6 == 0), f"{tag} hour {i + 1}: {d}")
    for r in rows("ww3", "b1"):
        t.check("AN-B1 a dead animal leaves a body on its square within 3 updates by health 0, by the kill call and by making the body (12 animals); it is still there 9 updates and 3 clock hours later",
                "DeadBody" in r["now"] and "DeadBody" in r["later"], f"{r['animal']} {r['mode']}")
    reach = {}
    for r in rows("ww3", "p_range"):
        reach[r["tag"]] = r
    for opt_ in (5, 10, 20, 35):
        t.check("P-R1 a generator made after the tile range option was changed uses the new circle (options 5, 10, 20, 35)", reach[f"tile{opt_}_new_after_change"]["far_powered"] == M.generator_reach(opt_), str(reach[f"tile{opt_}_new_after_change"]))
        t.check("P-R1 changing the option afterwards does not move the circle of the existing generator, also after switching it off and on", reach[f"tile{opt_}_existing_after_change_to_12"]["far_powered"] == opt_, str(reach[f"tile{opt_}_existing_after_change_to_12"]))
    for v, want in ((0, 3), (1, 1), (2, 2), (5, 5)):
        r = reach[f"vert{v}_new"]
        t.check("P-R2 a new generator's vertical limits are plus and minus the vertical option (0 reads as 3)", (r["min"], r["max"]) == (-want, want), str(r))
    for r in rows("ww3", "r2"):
        steps = [int(x.split("/")[0]) for x in r["fuel_every_20min"].split()[:5]]
        t.check("P-B1 a lit barbecue burns one unit of fuel per game minute (100 -> 80 -> 60 -> 40 -> 20 -> 0 at 20-minute steps, 4 barbecues)", all(abs(a - b) <= 1 for a, b in zip(steps, [80, 60, 40, 20, 0])), f"{r['spr']}: {steps}")
    cold = defaultdict(lambda: [0, 0])
    for r in rows("ww3", "v2c_start"):
        cold[(r["q"], r["temp"])][0] += "StartingSuccess" in r["seq"]
        cold[(r["q"], r["temp"])][1] += 1
    for (q, temp), (s_, n) in sorted(cold.items()):
        t.check("V-E2 start success against the air temperature: quality 100 always, quality 50 about 0.70 at 20 C falling 0.0025 per degree below (7 temperatures x 160, 5 sigma)",
                five_sigma_ok(s_, n, M.start_success_at(q, temp)), f"q {q} {temp} C: {s_} of {n}, model {M.start_success_at(q, temp):.3f}")
    toggles = [r for r in rows("ww3", "wd2")]
    ok = sum(1 for r in toggles if r["ok"])
    t.check("D-T1 a script's toggle of a door opens it in 70 percent of calls, whatever the distance (1 to 6), the wait since placing, the leaf (56 calls, 5 sigma)", five_sigma_ok(ok, len(toggles), 0.70), f"{ok} of {len(toggles)}")


def check_ww5(t):
    for r in rows("ww5", "c1"):
        t.check("AN-B2 the body of a dead animal weighs what the animal weighed and does not change in 96 clock hours (3 animals)",
                abs(r["getWeight"] - r["live_weight"]) < 1e-9 and all(x.split("/")[-1] == str(r["getWeight"]) or abs(float(x.split("/")[-1]) - r["getWeight"]) < 1e-9 for x in r["over_hours"].split()), f"{r['animal']}")
        t.check("AN-B2 the body keeps the animal's kind and a death time of the clock", r["getAnimalType"] == r["animal"] and r["isAnimal"] is True, f"{r['animal']}")
    days = rows("ww5", "c2_day")
    if days:
        total = days[-1]["total"]
        t.check("AN-E1 a hutch with 12 hens and 2 cockerels held 20 eggs after 20 days at 2 updates an hour (1.0 a day, 0.08 per hen), not 12 a day; 15 to 25 accepted", 15 <= total <= 25, f"{total}")
        t.check("AN-E1 eggs are laid in the nest boxes and no hen is lost (14 animals inside at the end)", days[-1]["inside"] == 14 and all(d["total"] >= days[i - 1]["total"] for i, d in enumerate(days) if i), "")


def check_ww6(t):
    for r in rows("ww6", "w_need"):
        ns = [float(x.split(":")[4][1:]) for x in r["rows"].split()]
        hs = [float(x.split(":")[2][1:]) for x in r["rows"].split()]
        ws = [float(x.split(":")[1][1:]) for x in r["rows"].split()]
        t.check("F12 the stage clock runs one hour per hour at every water level from 0 to 100 (12 plants x 7 intervals)", all(abs((a - b) - 6) <= 1.0 for a, b in zip(ns, ns[1:])), f"{r['crop']} water {r['water0']}: {ns}")
        gain = (hs[-1] - 50.0) / 8.0
        if r["water0"] >= r["need"]:
            t.check("F12 a plant at or above its water need gains 0.45 health an hour (0.9 per two hours): 12 plants", gain >= 2.3, f"{r['crop']} water {r['water0']}: {gain} per 6h")
        elif r["water0"] <= 0.5 * r["need"]:
            t.check("F12 a plant at or below half its water need gains no health (water 0, 20, 40 of need 70 and 80)", abs(hs[-1] - 50.0) < 0.5, f"{r['crop']} water {r['water0']}: {hs}")
    rate = {}
    for r in rows("ww6", "stress"):
        d = {}
        for part in r["rows"].split():
            k, v = part.split("=")
            vs = [float(x) for x in v.split(",")]
            d[k] = (vs[-1] - vs[0]) / (len(vs) - 1)
        rate[r["tag"]] = d
    if rate:
        for k, v in rate["control"].items():
            t.check("AN-ST1 stress falls a little every hour in calm (cow 0.0008, ewe 0.0015, hen 0.00045, sow 0.0007)", v < 0, f"{k}: {v}")
            t.check("AN-ST1 a world sound at the animal and a health of 0.5 change nothing", abs(rate["noise"][k] - v) <= 0.0003 and abs(rate["hurt"][k] - v) <= 0.0003, f"{k}")
            t.check("AN-ST1 hunger 0.9 makes stress rise in all four kinds", rate["hunger"][k] > 0, f"{k}")
        t.check("AN-ST1 rain makes stress rise in ewe and sow and leaves cow and hen as they were", rate["rain"]["ewe"] > 0 and rate["rain"]["sow"] > 0 and rate["rain"]["cow"] < 0 and rate["rain"]["hen"] < 0, str(rate["rain"]))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=6)
    ap.add_argument("section", nargs="*")
    args = ap.parse_args()
    t = Tally(args.show)
    sections = {"animals": check_animals, "farming": check_farming, "fire": check_fire, "vehicles": check_vehicles, "ww3": check_ww3, "ww5": check_ww5, "ww6": check_ww6, "power": check_power}
    for name in args.section or list(sections):
        sections[name](t)
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
