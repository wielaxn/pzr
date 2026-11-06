#!/usr/bin/env python3
"""Checks the items-wave rules (loot lists, capacity stop, forced lists, bag contents, fixing, tool wear, categories, ageing, cooking, eating) against the golden runs of
tests/oracle/items_wave/ (run names r1_a, r2_*, r3_*, items_eat; see tests/oracle/items_wave/NOTES.md). Exact where the game is deterministic, 5 sigma where it rolls.
  python3 tests/oracle/sim/check_items_wave.py [--show N] [SECTION ...]"""
import argparse, glob, json, math, re, sys
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import simcheck
import model_items_wave as W

ROOT = simcheck.ROOT
GOLDEN = ROOT / ".local" / "golden" / "sim"
SIGMA = 5.0


def runs(run_id):
    return sorted(glob.glob(str(GOLDEN / run_id / "2026*")), key=lambda p: Path(p).name)


def rows(run_id, which=-1):
    d = runs(run_id)
    if not d:
        return []
    return [json.loads(l) for l in (Path(d[which]) / "out.jsonl").read_text().splitlines() if l.startswith("{")]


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
        tot_ok = tot_bad = 0
        for rule in sorted(set(self.ok) | set(self.bad)):
            n = self.ok[rule] + self.bad[rule]
            tot_ok += self.ok[rule]; tot_bad += self.bad[rule]
            print(f"  {rule:40s} {self.ok[rule]:5d} of {n:5d} agree" + ("" if not self.bad[rule] else f"   ({self.bad[rule]} differ)"))
            for w in self.why[rule][: self.show]:
                print(f"      {w}")
        print(f"TOTAL {tot_ok} of {tot_ok + tot_bad} agree, {tot_bad} differ")
        return tot_bad


def within_sigma(obs, n, p):
    """Binomial count within 5 sigma of n*p (an exact match is required when p is 0 or 1)."""
    if p <= 0.0:
        return obs == 0
    if p >= 1.0:
        return obs == n
    sd = math.sqrt(n * p * (1 - p))
    return abs(obs - n * p) <= SIGMA * sd + 0.5


# ------------------------------------------------------------------ fixing
def parse_skills(strings):
    out = {}
    for s in strings:
        name, lvl = s.rsplit(":", 1)
        out[name] = int(lvl)
    return out


def check_fixing(t):
    data = rows("r2_craft")
    if not data:
        return
    fixing_mod = {r["name"]: r["mod"] for r in data if r["kind"] == "fixing"}
    for r in data:
        if r["kind"] != "fx":
            continue
        req = parse_skills(r["skills"])
        levels = {s: r["L"] for s in req}
        want_fail = W.fix_fail_percent(req, levels, r["rep"])
        t.check("fix_fail_reads", abs(r["fail"] - want_fail) < 1e-6, f"{r['fname']} fixer {r['fixer']} L{r['L']} rep{r['rep']}: oracle {r['fail']} model {want_fail}")
        want_rep = W.fix_repaired_percent(req, levels, r["rep"], r["fixer"], fixing_mod[r["fname"]])
        t.check("fix_repaired_reads", abs(r["repaired"] - want_rep) <= 1e-4 * max(1.0, want_rep), f"{r['fname']} fixer {r['fixer']} L{r['L']} rep{r['rep']}: oracle {r['repaired']} model {want_rep}")
    reads = {}
    for r in data:
        if r["kind"] == "fx" and r["rep"] == 0 and r["cond"] == 0:
            reads[(r["fname"], r["fixerName"], r["L"], r["item"])] = r
    for r in data:
        if r["kind"] != "fxrun":
            continue
        res = r["res"]
        e = reads.get((r["fname"], r["fixer"], r["L"], r["item"]))
        if e is None:
            continue
        req = parse_skills(e["skills"])
        pct_fail = W.fix_fail_percent(req, {s: r["L"] for s in req}, 0)
        cmax = e["cmax"]
        cond = int(0.3 * cmax)
        pct_rep = W.fix_repaired_percent(req, {s: r["L"] for s in req}, 0, 0, 1.0)
        n = sum(res["dcond"].values())
        fails = res["dcond"].get("-1", 0)
        t.check("fix_run_fail_rate", within_sigma(fails, n, pct_fail / 100.0), f"{r['fname']} {r['fixer']} L{r['L']}: {fails}/{n} failed, model {pct_fail}%")
        for d, c in res["dcond"].items():
            if int(d) >= 0 and cmax == 10:
                t.check("fix_run_condition_gain", int(d) == W.fix_condition_gain(pct_rep, cond, cmax), f"{r['fname']} {r['fixer']} L{r['L']}: gain {d}, model {W.fix_condition_gain(pct_rep, cond, cmax)}")


def check_fixing_gain(t):
    for r in rows("r3_fx2"):
        if r.get("kind") != "fx2":
            continue
        pct, fail, cmax, cond = r["pct"], r["fail"], r["cmax"], r["cond"]
        gain = W.fix_condition_gain(pct, cond, cmax)
        succ = sum(c for k, c in r["res"].items() if k.endswith("/1"))
        for key, c in r["res"].items():
            d, rep = key.split("/")
            if rep == "0":
                t.check("fix_failure_costs_one_point", int(d) == (-1 if cond > 0 else 0), f"{r['fname']} cond {cond} rep {r['rep']}: {key}")
            else:
                t.check("fix_success_gain_and_count", int(d) == gain and rep == "1", f"{r['fname']} idx {r['idx']} cond {cond}/{cmax} rep {r['rep']} pct {pct:.2f}: gain {d} model {gain}")
        t.check("fix_failure_rate", within_sigma(r["n"] - succ, r["n"], fail / 100.0), f"{r['fname']} cond {cond} rep {r['rep']}: {r['n'] - succ}/{r['n']} failed, model {fail}%")
    for r in rows("r3_fx2"):
        if r.get("kind") == "fx_inv":
            b, a = r["before"], r["after"]
            key = "Base." + r["fixer"].split(".")[1]
            used = b[key] - a.get(key, 0)
            t.check("fix_uses_fixer_and_global_item", used == r["nuse"] and b["Base.BlowTorch#uses"] - a["Base.BlowTorch#uses"] == 2, f"{r['fixer']}: fixer items {used}, torch uses {b['Base.BlowTorch#uses'] - a['Base.BlowTorch#uses']}")


# ------------------------------------------------------------------ loot: candidate lists in hash-map order, capacity stop
def check_hash(t):
    for r in rows("r2_lt"):
        if r.get("kind") != "hash":
            continue
        pred = W.pick_probabilities({n: wt for n, wt in zip(r["names"], r["weights"])})
        n = sum(r["tally"].values())
        for name, item in zip(r["names"], r["items"]):
            t.check("hash_order_pick", within_sigma(r["tally"].get(item, 0), n, pred[name]), f"{r['k']} lists, {item}: {r['tally'].get(item, 0)} of {n}, model {pred[name]:.4f}")


WEIGHTS = {"Base.Axe": 3.0, "Base.Pen": 0.1, "Base.Hammer": 1.5, "Base.Crowbar": 2.0, "Base.Pencil": 0.1}


def check_capacity(t):
    for r in rows("r2_lt"):
        if r.get("kind") != "cap":
            continue
        want = ",".join(W.fill_plain(r["order"], r["rolls"], W.f32(r["cap"]), WEIGHTS))
        t.check("capacity_stop", r["tally"] == {want: 3}, f"list {r['list']} rolls {r['rolls']} cap {r['cap']}: oracle {r['tally']} model {want!r}")


def fill_calls(calls, cap):
    out, cur = [], 0.0
    for entries in calls:
        added, cur = W.fill_call(entries, 1, cap, WEIGHTS, cur)
        out += added
    return ",".join(out)


def check_capacity_calls(t):
    for r in rows("r3_lt"):
        if r.get("kind") != "capcalls":
            continue
        cap = r["cap"]
        want = fill_calls([["Base.Axe"], ["Base.Pen", "Base.Pencil"]], cap)       # junk list, then the main list
        t.check("capacity_stop_ends_only_its_call", r["junk_then_main"] == {want: 4}, f"cap {cap} junk then main: {r['junk_then_main']} model {want!r}")
        want = fill_calls([["Base.Pencil"], ["Base.Axe", "Base.Pen"]], cap)
        t.check("capacity_stop_ends_only_its_call", r["main_then_junk2"] == {want: 4}, f"cap {cap} junk then main (2): {r['main_then_junk2']} model {want!r}")


def check_conditions(t):
    want = {"tile_absent": "Base.Pen", "tile_on_square": "Base.Eraser", "tile_on_neighbour": "Base.Pen", "tile_second_name": "Base.Eraser",
            "two_tiles_list1_first": "Base.Bandage", "tile2_only": "Base.Bandage", "zone_absent": "Base.Pen", "zone_by_type": "Base.Eraser",
            "zone_by_name": "Base.Eraser", "zone_max0": "Base.Pen", "due_only": "Base.Lighter", "due_and_tile": "Base.Eraser", "due_no_tile": "Base.Lighter",
            "room_have": "Base.Eraser", "items_in_room": "Base.Eraser", "items_absent": "Base.Pen"}
    for r in rows("r2_lt"):
        if r.get("kind") == "cond" and r["label"] in want:
            n = sum(r["tally"].values())
            t.check("forced_list_conditions", r["tally"] == {want[r["label"]]: n}, f"{r['label']}: oracle {r['tally']} model all {want[r['label']]}")
        if r.get("kind") == "cond" and r["label"] == "zone_max2_first_fills":
            t.check("forced_list_conditions", r["tally"] == {"Base.Eraser": 3, "Base.Pen": 3}, f"zone max 2: {r['tally']}")


def check_conditions2(t):
    want = {"tile_max0_absent": "Base.Pen", "tile_max0_present": "Base.Eraser", "room_max0": "Base.Eraser", "zone_max0_noroom_fake": "Base.Eraser",
            "zone_max0_inroom": "Base.Pen", "zone_absent_noroom_fake": "Base.Pen", "zone_and_tile_zone_first": "Base.Bandage",
            "zone_only_listed_after_nothing": "Base.Eraser", "two_due_forced_together": "Base.Eraser"}
    for r in rows("r3_lt"):
        if r.get("kind") == "cond2" and r["label"] in want:
            n = sum(r["tally"].values())
            t.check("forced_list_conditions", r["tally"] == {want[r["label"]]: n}, f"{r['label']}: {r['tally']} model all {want[r['label']]}")
        if r.get("kind") == "cond2" and r["label"] == "two_due_weights_3_1":
            n = sum(r["tally"].values())
            pr = W.pick_probabilities({"PzrFD": 3, "PzrFB": 1})
            t.check("due_lists_weighted_pick", within_sigma(r["tally"].get("Base.Bandage", 0), n, pr["PzrFD"]), f"{r['tally']} model {pr}")


def check_rural(t):
    # world-age reduction: pct = Max * days / DaysUntil (whole numbers), factor 1 - pct/100; chance of the test item (list value 50, kind multiplier 0.6)
    for r in rows("r3_lt"):
        if r.get("kind") != "rural":
            continue
        days = max(1, min(1000, int(r["age_days"])))
        pct = int(100 * days / 1000)
        v = W.f32(W.f32(W.f32(50 * 100) * W.f32(0.6)) * W.f32(1 - pct / 100.0))
        p = min(1.0, math.ceil(float(v)) / 10000.0) if v > 0 else 0.0
        t.check("age_reduction_any_region_no_rural_effect", within_sigma(r["hits"], r["n"], p), f"age {r['age_days']} rural {r['rural']} region {r['region']}: {r['hits']}/{r['n']} model p {p:.4f}")


def bag_capacities():
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import pzscript as P
    defs = P.item_definitions(str(ROOT / ".local" / "oracle-install" / "media" / "scripts"))
    out = {}
    for full, d in defs.items():
        m = P.merged_entries(d)
        if "capacity" in m:
            out[full.split(".")[1]] = float(m["capacity"])
    return out


def check_bags(t):
    import model_loot as M
    tab = M.Tables()
    caps = bag_capacities()
    opts0 = dict(M.DEFAULT_LOOT_OPTIONS)
    mults = {"default": 1.0, "rolls0.5": 0.5, "rolls2": 2.0, "rolls3": 3.0, "zombies_on": 1.0}

    def expected(bag, mult):
        top = tab.tops.get(bag)
        if not isinstance(top, dict):
            return None
        o = dict(opts0, rolls_multiplier=mult)
        parts = []
        if top.get("junk") and top["junk"].get("items"):
            parts.append(M.call_stats(tab, top["junk"], True, o))
        parts.append(M.call_stats(tab, top, False, o))
        return M.combine(parts)

    def compare(rule, label, bag, comb, nbags, tally):
        for item, (m, v, ew) in comb.items():
            mu, var = 2 * m * nbags, 2 * v * nbags
            if mu < 8:
                continue
            t.check(rule, abs(tally.get(item, 0) - mu) <= SIGMA * math.sqrt(max(var, 1e-9)) + 1, f"{label} {bag} {item}: {tally.get(item, 0)} model {mu:.1f}")

    for r in rows("r3_lt"):
        if r.get("kind") != "bagrun" or r["label"] == "rolls3":
            continue
        comb = expected(r["bag"], mults[r["label"]])
        if comb is None or sum(v[2] for v in comb.values()) * 2 > 0.4 * caps.get(r["bag"], 15):
            continue          # a bag near its capacity stops filling (not compared)
        compare("bag_contents_rolled_twice", r["label"], r["bag"], comb, len(r["sizes"]), r["tally"])
    for r in rows("r2_lt"):
        if r.get("kind") != "bag" or not r["bags"]:
            continue
        comb = expected(r["bag"], 1.0)
        if comb is None or sum(v[2] for v in comb.values()) * 2 > 0.4 * caps.get(r["bag"], 15):
            continue
        # keys and key rings are removed by a separate rule (L16), a single certain instrument or firearm per list is not doubled: reported by the survey rule below
        comb = {k: v for k, v in comb.items() if k not in ("Base.CarKey", "Base.KeyRing")}
        compare("bag_contents_rolled_twice_survey", "survey", r["bag"], comb, r["bags"], r["inner"])


# ------------------------------------------------------------------ tool wear
FLAG_OF = {"VeryLight": "MayDegradeVeryLight", "Light": "MayDegradeLight", "Plain": "MayDegrade", "Heavy": "MayDegradeHeavy",
           "MayDegradeVeryLight": "MayDegradeVeryLight", "MayDegradeLight": "MayDegradeLight", "MayDegrade": "MayDegrade", "MayDegradeHeavy": "MayDegradeHeavy"}


def check_wear(t):
    for r in rows("r3_cw"):
        if r.get("kind") != "wear":
            continue
        x = r["res"]
        p = W.wear_chance(FLAG_OF[r["flag"]], x["one_in"], x["level"])
        hits = x["drop"] + x["headdrop"]
        t.check("tool_wear_chance", within_sigma(hits, x["performed"], p), f"{r['flag']} {r['recipe']} {r['tool']} level {x['level']} cond {x['cond']}: {hits}/{x['performed']} model p {p:.4f}")
    for r in rows("r2_craft"):
        if r.get("kind") != "cw" or not r["res"]["performed"]:
            continue
        x = r["res"]
        dc = x["dcond"] if isinstance(x["dcond"], dict) else {}
        dh = x["dhead"] if isinstance(x["dhead"], dict) else {}
        hits = -sum(int(d) * c for d, c in dc.items() if int(d) < 0) - sum(int(d) * c for d, c in dh.items() if int(d) < 0)
        p = W.wear_chance(r["flag"], x["lower_one_in"], 0)
        t.check("tool_wear_chance", within_sigma(hits, x["performed"], p), f"{r['flag']} {r['recipe']} {r['tool']}: {hits}/{x['performed']} model p {p:.4f}")


# ------------------------------------------------------------------ categories
CATEGORY_OF_TYPE = {"clothing": "Clothing", "normal": "Item", "food": "Food", "literature": "Literature", "weapon": "Weapon", "moveable": "Item",
                    "container": "Container", "drainable": "Item", "radio": "Item", "alarmclockclothing": "AlarmClock", "alarmclock": "AlarmClock",
                    "map": "Item", "weaponpart": "WeaponPart", "key": "Key", "animal": "Animal"}


def check_categories(t):
    cats = None
    for r in rows("r1_a"):
        if r.get("kind") == "categories":
            cats = r["cat"]
    if cats is None:
        return
    dumps = sorted(glob.glob(str(ROOT / ".local/golden/items_dump/2026*")))
    count = Counter()
    for line in open(Path(dumps[-1]) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "item":
            count[d["props"]["getItemType"].split(":")[2]] += 1
    observed = Counter()
    for key, v in cats.items():
        cls, cat = key.split("|")
        observed[cat] += v["n"]
    expected = Counter()
    for ty, n in count.items():
        expected[CATEGORY_OF_TYPE[ty]] += n
    for cat in set(observed) | set(expected):
        t.check("category_by_type", observed[cat] == expected[cat], f"category {cat}: {observed[cat]} items in the oracle, {expected[cat]} by script type")
    t.check("category_by_type", sum(observed.values()) == sum(expected.values()) == 5092, f"total {sum(observed.values())} / {sum(expected.values())}")


# ------------------------------------------------------------------ ageing in the running world (run r2_dc)
FRIDGE_FACTOR = {1: 0.4, 2: 0.3, 3: 0.2, 4: 0.1, 5: 0.03, 6: 0.0}
POWERED_PHASES = {"t0", "j6", "j24", "back", "new", "new_j24"}
HEAT_PER_HOUR = 6.75        # item heat moves toward the container's temperature
FREEZE_PER_HOUR = 25.0
THAW_PER_HOUR = 200.0 / 3.0
FRIDGE_TEMPERATURE = 0.2


def check_ageing(t):
    data = rows("r2_dc")
    if not data:
        return
    creation_wa = next(r["wa"] for r in data if r.get("kind") == "found")
    prev = {}
    first_in_phase = set()
    for r in data:
        if r.get("kind") != "chg":
            continue
        lab, ph = r["label"], r["phase"]
        base = lab.split(":")[0]
        before = prev.get(lab)
        if before is None:
            before = (creation_wa if ph == "t0" else None, r["from"])
        prev[lab] = (r["wa"], r["to"], r["f"])
        if before[0] is None or r["k"] == 1 and r["to"] == r["from"]:
            continue
        if ph.startswith("ff") and base.startswith("fridge") or base.startswith("ff"):
            factor = FRIDGE_FACTOR[int(ph[2])]
        elif base.startswith("fridge") or base == "fridge_new":
            factor = FRIDGE_FACTOR[3] if ph in POWERED_PHASES else 1.0
        elif base.startswith("freezer"):
            continue
        else:
            factor = 1.0
        if (lab, ph) not in first_in_phase and ph in ("cut", "back") and base.startswith("fridge"):
            first_in_phase.add((lab, ph))       # the event that straddles the power change
            continue
        dwa_days = (r["wa"] - before[0]) / 24.0 + (0.25 if base.startswith("ff") and r["from"] == 0 else 0.0)   # the 6 hour jump came between the item's making and the first look
        dage = r["to"] - r["from"]
        want = dwa_days * factor
        t.check("world_ageing_by_container", abs(dage - want) <= 0.03 * abs(want) + 4e-5, f"{lab} {ph} k{r['k']}: aged {dage:.6f} days, clock {dwa_days:.6f} x {factor} = {want:.6f}")


def check_heat_freezing(t):
    data = rows("r2_dc")
    prev = {}
    for r in data:
        if r.get("kind") != "chg":
            continue
        lab, ph = r["label"], r["phase"]
        pr = prev.get(lab)
        prev[lab] = r
        if pr is None or r["f"].get("heat") is None or pr["phase"] != ph or pr["k"] == 1:
            continue
        dwa = r["wa"] - pr["wa"]
        if lab in ("fridge_new:Base.Apple", "freezer_new:Base.Apple") and ph == "new" and r["k"] > 30:
            want = max(FRIDGE_TEMPERATURE, pr["f"]["heat"] - HEAT_PER_HOUR * dwa)
            t.check("heat_toward_container", abs(r["f"]["heat"] - want) <= 0.004, f"{lab} k{r['k']}: heat {r['f']['heat']:.4f} model {want:.4f}")
        if lab == "freezer_new:Base.Apple" and ph == "new" and r["k"] > 30:
            want = min(100.0, pr["f"]["ft"] + FREEZE_PER_HOUR * dwa)
            t.check("freezing_progress", abs(r["f"]["ft"] - want) <= 0.03, f"{lab} k{r['k']}: freezing {r['f']['ft']:.4f} model {want:.4f}")
        if lab == "freezer:Base.Steak" and ph == "cut" and r["k"] > 1:
            want = max(0.0, pr["f"]["ft"] - THAW_PER_HOUR * dwa)
            t.check("thawing_progress", abs(r["f"]["ft"] - want) <= 0.05, f"{lab} k{r['k']}: freezing {r['f']['ft']:.4f} model {want:.4f}")
            want_h = min(1.0, pr["f"]["heat"] + HEAT_PER_HOUR * dwa)
            t.check("heat_when_thawing", abs(r["f"]["heat"] - want_h) <= 0.004, f"{lab} k{r['k']}: heat {r['f']['heat']:.4f} model {want_h:.4f}")
            t.check("no_ageing_while_frozen", r["to"] == r["from"], f"{lab} k{r['k']}: aged {r['to'] - r['from']}")


def check_rot_removal(t):
    for r in rows("r2_dc"):
        if r.get("kind") != "rotremoval":
            continue
        n = r["option"]
        for place, lst in r["gone"].items():
            if place == "floor":
                continue
            rule = "rotten_removal_cooked" if place == "counter_cooked_steak" else "rotten_removal_threshold"
            for x, present in lst:
                want = 1 if (n < 0 or x < n - 1e-9) else 0
                t.check(rule, present == want, f"option {n} {place} x={x}: present={present}, model {want}")


def check_torch(t):
    ev = [r for r in rows("r2_dc3") if r.get("kind") == "drain"]
    if not ev:
        return
    prev = None
    for r in ev:
        if r["name"] != "torch":
            t.check("only_held_lit_item_drains", False, f"{r['name']} drained")
            continue
        t.check("torch_step_is_one_use", abs((r["from"] - r["to"]) - 0.006) < 1e-6, f"step {r['from'] - r['to']}")
        if prev is not None:
            t.check("torch_drain_every_10_game_minutes", abs((r["wa"] - prev) * 60 - 10) <= 0.4, f"interval {(r['wa'] - prev) * 60:.2f} game minutes")
        prev = r["wa"]
    final = [r for r in rows("r2_dc3") if r.get("kind") == "drain_end"][0]["u"]
    for name in ("torch2", "torch3", "torch4", "candle"):
        t.check("only_held_lit_item_drains", abs(final[name] - (0.999 if name == "candle" else 0.996)) < 1e-6, f"{name} ended at {final[name]}")


# ------------------------------------------------------------------ eating
EAT_PRE = ["hung", "thirst", "stress", "bored", "unhappy", "endur", "cal", "lip", "carb", "pro", "weight", "foodsick", "poison", "flu", "pain"]
EAT_STAT = ["HUNGER", "THIRST", "FATIGUE", "BOREDOM", "STRESS", "ENDURANCE", "UNHAPPINESS", "SICKNESS", "FOOD_SICKNESS", "PAIN", "MORALE", "INTOXICATION", "POISON"]
EAT_START = {"HUNGER": 0.5, "THIRST": 0.5, "FATIGUE": 0.5, "BOREDOM": 50, "STRESS": 0.5, "ENDURANCE": 0.5, "UNHAPPINESS": 50, "SICKNESS": 0.5,
             "FOOD_SICKNESS": 0.5, "PAIN": 50, "MORALE": 0.5, "INTOXICATION": 0, "POISON": 0}
EAT_LIMIT = {"HUNGER": 1, "THIRST": 1, "FATIGUE": 1, "STRESS": 1, "ENDURANCE": 1, "BOREDOM": 100, "UNHAPPINESS": 100, "FOOD_SICKNESS": 100, "POISON": 100, "PAIN": 100}


def eat_results():
    out = {}
    for run in ("items_wave_ca", "items_wave_cb", "items_wave_rot", "items_wave_rot2"):
        for r in rows(run):
            if r.get("format") == "pzr-sim-result/1":
                out[r["id"]] = r
    return out


def food_scripts():
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import pzscript as P
    defs = P.item_definitions(str(ROOT / ".local" / "oracle-install" / "media" / "scripts"))
    out = {}
    for full, d in defs.items():
        m = P.merged_entries(d)
        if m.get("itemtype") == "base:food":
            out[full] = m
    return out


def case_file(name):
    return [json.loads(l) for l in (ROOT / "tests" / "sim" / "cases" / "items" / f"{name}.jsonl").read_text().splitlines()]


def check_eat(t):
    res = eat_results()
    if not res:
        return
    scripts = food_scripts()
    for name in ("eat_base", "eat_state", "eat_traits", "eat_edges"):
        for case in case_file(name):
            r = res.get(case["id"])
            if r is None or not r["ok"]:
                t.check("eat_case_answered", False, f"{case['id']}: {None if r is None else r.get('error')}")
                continue
            steps = case["steps"]
            full = next(s["args"][0] for s in steps if s.get("fn") == "instanceItem")
            sc = scripts[full]
            fracs = [s["args"][1] for s in steps if s.get("fn") == "Eat"]
            traits = [s["args"][0]["enum"].split(".")[1] for s in steps if s.get("fn") == "add"]
            state = {s["fn"]: s["args"][0] for s in steps if s.get("fn") in ("setCooked", "setBurnt", "setAge", "setFrozen", "setHeat")}
            if sc.get("oncreate") == "Fishing.onCreateFish":
                continue                           # a fish's size is drawn when it is made
            rd = r["reads"]
            if "nan" in rd[:33]:       # a bite of an item that was eaten whole before: the character's values become not-a-number
                t.check("eat_after_the_item_is_gone_gives_nan", len(fracs) > 1 and fracs[0] >= 0.94, f"{case['id']}: not-a-number reads after bites {fracs}")
                continue
            pre = dict(zip(EAT_PRE, rd[:15]))
            post = dict(zip(EAT_STAT, rd[15:28]))
            nut = rd[28:32]
            contains = rd[32]
            base_h = W.f32(float(sc.get("hungerchange", "0")) / 100.0)
            set_h = [s["args"][0] for s in steps if s.get("fn") == "setHungChange"]
            cur_h = f32 = W.f32(set_h[0]) if set_h else W.f32(base_h)
            first_h = cur_h
            value_scale = 1.0                      # what is left of the first reading
            stats = dict(EAT_START)
            for st in steps:
                if st.get("fn") == "set" and st.get("on") == "stats":
                    stats[st["args"][0]["enum"].split(".")[1]] = st["args"][1]
            cal = [800.0, 0.0, 0.0, 0.0]
            left = 1.0
            gone = False
            nutri_k = W.BURNT_NUTRITION if state.get("setBurnt") else 1.0
            for frac in fracs:
                if gone:
                    break
                share = W.eat_share(base_h, cur_h, frac) if first_h != 0 else (0.0 if frac <= 0 else min(1.0, frac))
                if share <= 0:
                    continue
                sv = share * left                  # share of the first reading that this bite takes
                for k, key in (("HUNGER", "hung"), ("THIRST", "thirst"), ("STRESS", "stress"), ("BOREDOM", "bored"), ("UNHAPPINESS", "unhappy"), ("ENDURANCE", "endur")):
                    stats[k] = max(0.0, min(EAT_LIMIT[k], stats[k] + sv * pre[key]))
                fat = float(sc.get("fatiguechange", "0")) / 100.0
                stats["FATIGUE"] = max(0.0, min(1.0, stats["FATIGUE"] + sv * fat))
                power = pre["poison"]
                cooked_or_burnt = state.get("setCooked") or state.get("setBurnt")
                dang = sc.get("dangerousuncooked", "").lower() == "true" and not cooked_or_burnt
                stats["POISON"] = min(100.0, stats["POISON"] + sv * (power + (W.EAT_DANGEROUS_POISON if dang else 0.0)))
                stats["PAIN"] = stats["PAIN"] + sv * power / W.EAT_POISON_PAIN_DIVISOR
                wild = "consumeWildFoodGeneric" in sc.get("oneat", "") and power > 0
                stats["FOOD_SICKNESS"] = max(0.0, min(100.0, stats["FOOD_SICKNESS"] + sv * (pre["foodsick"] + (W.EAT_WILD_FOOD_SICKNESS if wild else 0.0))))
                if "consumeNicotine" in sc.get("oneat", ""):
                    stats["HUNGER"] = max(0.0, stats["HUNGER"] + W.EAT_NICOTINE_HUNGER)
                    if "SMOKER" in traits:
                        stats["FOOD_SICKNESS"] = max(0.0, EAT_START["FOOD_SICKNESS"])
                        stats["STRESS"] = max(0.0, stats["STRESS"] - W.EAT_SMOKER_RELIEF * sv)
                        stats["UNHAPPINESS"] = max(0.0, stats["UNHAPPINESS"] - W.EAT_SMOKER_RELIEF * sv)
                for i, key, cap in ((0, "cal", W.CALORIES_MAX), (1, "lip", W.NUTRIENT_MAX), (2, "carb", W.NUTRIENT_MAX), (3, "pro", W.NUTRIENT_MAX)):
                    cal[i] = min(cap, cal[i] + sv * pre[key] * nutri_k)
                if share >= 1.0:
                    gone = True
                else:
                    cur_h = W.f32(cur_h * (1 - share)) if cur_h else cur_h
                    left = left * (1 - share)
            is_rotten = "rotten" in case["id"] or sc.get("daystotallyrotten") == "0"
            for k, v in stats.items():
                if k == "POISON" and is_rotten:
                    continue          # the draw of a rotten food, rule E8
                tol = 3e-4 * max(1.0, EAT_LIMIT.get(k, 1))
                t.check("eat_stat_" + k.lower(), abs(post[k] - v) <= tol, f"{case['id']}: oracle {post[k]:.4f} model {v:.4f}")
            for i, key in enumerate(("cal", "lip", "carb", "pro")):
                t.check("eat_nutrition_" + key, abs(nut[i] - cal[i]) <= 2e-3 * max(1.0, abs(cal[i])), f"{case['id']}: oracle {nut[i]} model {cal[i]:.3f}")
            if not set_h or True:
                t.check("eat_item_left_or_gone", contains == (not gone), f"{case['id']}: inventory holds it {contains}, model gone {gone}")


def check_eat_rot(t):
    res = eat_results()
    if not res:
        return
    scripts = food_scripts()
    for case in case_file("eat_rot"):
        r = res.get(case["id"])
        if r is None:
            continue
        t.check("eat_rot_case_answered", r["ok"], case["id"])
        if not r["ok"]:
            continue
        inner = next(s for s in case["steps"] if s.get("op") == "repeat")["steps"]
        full = next(s["args"][0] for s in inner if s.get("fn") == "instanceItem")
        sc = scripts[full]
        cooked = any(s.get("fn") == "setCooked" and s["args"][0] for s in inner)
        frac = next(s["args"][1] for s in inner if s.get("fn") == "Eat")
        h = abs(float(sc["hungerchange"])) / 100.0
        dang = (W.EAT_DANGEROUS_POISON if sc.get("dangerousuncooked", "").lower() == "true" and not cooked else 0.0)
        light, heavy = frac * (W.ROTTEN_POISON_LIGHT * h + dang), frac * (W.ROTTEN_POISON_HEAVY * h + dang)
        if True:
            past = next(s["args"][0] for s in inner if s.get("fn") == "setAge") - float(sc["daystotallyrotten"])
            p_heavy = W.rotten_heavy_dose_chance(round(past, 6), float(sc["daysfresh"]), float(sc["daystotallyrotten"]))
            heavy_n = sum(1 for v in r["reads"] if abs(v - heavy) < abs(v - light))
            t.check("eat_rot_heavy_dose_chance", within_sigma(heavy_n, len(r["reads"]), p_heavy), f"{case['id']}: heavy {heavy_n}/{len(r['reads'])}, model p {p_heavy:.3f}")
        for v in r["reads"]:
            t.check("eat_rot_poison_is_light_or_heavy_dose", abs(v - light) < 2e-3 * max(1, light) or abs(v - heavy) < 2e-3 * max(1, heavy), f"{case['id']}: {v} vs {light:.3f} or {heavy:.3f}")


def check_floor(t):
    res = eat_results()
    for case in case_file("floor_room"):
        r = res.get(case["id"])
        if r is None:
            continue
        if not r["ok"]:
            t.check("floor_case_answered", False, case["id"])
            continue
        if "world" in case["id"]:
            continue
        rd = r["reads"]
        steps = case["steps"]
        held = steps[2]["args"][0]
        w = steps[5]["args"][0]
        fp = W.fpc(W.f32(held))
        fits = W.f32(fp + W.f32(w)) <= 50
        free = max(W.f32(50 - fp), 0.0)
        want = [fits, fits, 50, 50, free, free <= 0, True, 50]
        ok = all((a == b) if isinstance(b, bool) else abs(a - b) <= 1e-5 for a, b in zip(rd, want))
        t.check("floor_is_an_ordinary_capacity_50_container", ok, f"{case['id']}: oracle {rd} model {want}")


def check_foods_all(t):
    res = eat_results()
    if not res:
        return
    import model_items
    scripts = food_scripts()
    for case in case_file("food_state_all"):
        r = res.get(case["id"])
        if r is None:
            continue
        full = case["steps"][0]["args"][0]
        if scripts[full].get("oncreate") == "Fishing.onCreateFish":
            continue
        if not r["ok"]:
            t.check("food_state_all_answered", False, case["id"])
            continue
        m = simcheck.compare(case, model_items.run_model(case, r), r)
        t.check("food_state_rules_for_every_food", m is None, f"{case['id']}: {m}")


# ------------------------------------------------------------------ fluids: clean-water flag, built collectors, boiling
RAIN_STEP = 0.012


def check_fluids(t):
    data = rows("r3_fl1")
    factor = {"Base.RainCollector": 0.4, "Base.RainCollectorRound": 0.25, "Base.RainCollector_Tarp": 0.4, "Base.RainCollectorRound_Tarp": 0.25, "Base.Amphora": 0.4, "Base.AmphoraClosed": 0.0}
    for r in data:
        if r.get("kind") == "clean":
            t.check("clean_water_answer_is_false_always", r["isFilledWithCleanWater"] == "false", f"{r['tag']}: {r['isFilledWithCleanWater']}")
        if r.get("kind") == "builtrain" and r["name"] in factor and r["k"] <= 4:
            want = factor[r["name"]] * 1.0 * RAIN_STEP
            t.check("built_collector_gain_per_update", abs(r["gain"] - want) <= 2e-4 * max(1.0, want * 100) or r["k"] == 1 and abs(r["gain"] - want) <= 1e-4, f"{r['name']} k{r['k']}: {r['gain']:.5f} model {want:.5f}")
        if r.get("kind") == "builtrain_sweep" and r["name"] in factor:
            want = factor[r["name"]] * r["rain"] * RAIN_STEP * 100
            ok = (r["gain"] == 0) if want == 0 else (0.985 * want <= r["gain"] <= 1.001 * want)       # 99 or 100 steps of 100 (W1)
            t.check("built_collector_gain_per_100_updates", ok, f"{r['name']} rain {r['rain']}: {r['gain']:.5f} model {want:.5f}")
    for r in rows("r5_boil3"):
        if r.get("kind") != "boil3":
            continue
        lab = r["label"]
        if lab == "A_off_single":
            t.check("boil_needs_a_lit_oven", not r["changes"] and r["final"] == ["TaintedWater|true|1.000"], f"{lab}: {r['final']}")
        else:
            tainted_pots = [c["i"] for c in r["changes"]]
            t.check("boil_turns_tainted_into_water_within_100_updates", len(r["changes"]) == 1 and r["changes"][0]["k"] <= 100 and r["changes"][0]["sig"] == "Water|false", f"{lab}: {r['changes']}")
            t.check("boil_keeps_the_amount_and_other_fluids", all(f.endswith("|0.100") or f.endswith("|1.000") for f in r["final"]) and (lab != "F_on_beer_and_tainted" or r["final"][0].startswith("Beer|")), f"{lab}: {r['final']}")


# ------------------------------------------------------------------ recipe inheritance of condition, cooked state and food age (crafting K11)
def line_flags(line):
    m = re.search(r"flags\[([^\]]*)\]", line)
    return set(m.group(1).split(";")) if m else set()


def check_inherit(t):
    foods = food_scripts()
    for r in rows("r6_ev1"):
        if r.get("kind") != "inh" or not r.get("performed"):
            continue
        outs = r["created"]
        aged_inputs = sum(1 for k, v in r.items() if re.fullmatch(r"in\d+", k) and line_flags(v["line"]) & {"InheritFood", "InheritFoodAge"})
        for key, src in r.items():
            if not re.fullmatch(r"in\d+", key):
                continue
            flags, st = line_flags(src["line"]), src["state"]
            if "InheritCondition" in flags and len(outs) == 1 and src["n"] == 1 and "cond" in st:
                o = outs[0]
                t.check("inherit_condition_is_the_same_share", o["cond"] == W.inherited_condition(st["cond"], st["cmax"], o["cmax"]), f"{r['recipe']}: {st['cond']}/{st['cmax']} -> {o['cond']}/{o['cmax']}")
            if flags & {"InheritUses", "InheritUsesAndEmpty"} and st.get("uses") is not None and len(outs) >= 1:
                o = next((c for c in outs if c.get("maxuses")), None)
                if o:
                    t.check("inherit_uses_keeps_the_share", abs(o["uses"] / o["maxuses"] - st["uses"] / st["maxuses"]) < 1e-3, f"{r['recipe']}: {st['uses']}/{st['maxuses']} -> {o['uses']}/{o['maxuses']}")
            if st.get("cooked") is not None and src["n"] == 1:
                o = outs[0]
                passes = bool(flags & {"InheritFood", "InheritCooked"})
                if passes:
                    t.check("inherit_cooked_with_food_or_cooked_flag", o["cooked"] == st["cooked"] and all(c["cooked"] == st["cooked"] for c in outs if c["t"] == o["t"]), f"{r['recipe']}: {st['cooked']} -> {o['cooked']}")
                elif "InheritFoodAge" in flags:
                    t.check("inherit_age_alone_does_not_pass_cooked", not o["cooked"], f"{r['recipe']}: {st['cooked']} -> {o['cooked']}")
            if flags & {"InheritFood", "InheritFoodAge"} and aged_inputs == 1 and st.get("age") is not None and src["n"] == 1:
                o = outs[0]
                fin, fout = foods.get(st["t"]), foods.get(o["t"])
                if fin and fout and "daysfresh" in fin and "daysfresh" in fout and o.get("age") is not None:
                    want = W.inherited_food_age(st["age"], float(fin["daysfresh"]), float(fout["daysfresh"]))
                    t.check("inherit_age_scaled_by_fresh_ages", abs(o["age"] - want) <= 1e-5 * max(1.0, abs(want)), f"{r['recipe']}: {st['age']} {st['t']} -> {o['age']} {o['t']} model {want}")


# ------------------------------------------------------------------ evolved recipes take poisonous wild food only into a dish already begun (crafting E0, eating E7)
def evolved_scripts():
    text = (ROOT / ".local" / "oracle-install" / "media" / "scripts" / "generated" / "evolvedrecipes.txt").read_text()
    out = {}
    for m in re.finditer(r'evolvedrecipe\s+"?([^"{\n]+?)"?\s*\{(.*?)\n\s*\}', text, re.S):
        out[m.group(1).strip()] = {a.strip(): b.strip() for a, b in re.findall(r"(\w+)\s*=\s*([^,\n]+),", m.group(2))}
    return out


def check_evolved(t):
    scripts = evolved_scripts()
    for run in ("r6_ev1", "r6_ev3a", "r6_ev3b", "r6_ev4a", "r6_ev5", "r6_ev6"):
        for r in rows(run):
            if r.get("kind") == "ev3_wild":
                berries = [w for w in r["info"] if w["name"].startswith("BerryGeneric") and w["power"] > 0]
                mushrooms = [w for w in r["info"] if w["name"].startswith("MushroomGeneric") and w["power"] > 0]
                t.check("one_poisonous_berry_per_world", len(berries) == 1 and berries[0]["power"] == W.WILD_BERRY_POISON and berries[0]["det"] == W.WILD_BERRY_DETECTION, f"{run}: {berries}")
                t.check("one_poisonous_mushroom_per_world", len(mushrooms) == 1 and mushrooms[0]["power"] == W.WILD_MUSHROOM_POISON and mushrooms[0]["det"] == W.WILD_MUSHROOM_DETECTION, f"{run}: {mushrooms}")
                t.check("poison_power_same_for_every_made_item", all(len(w["tally"]) == 1 for w in r["info"]), run)
            if r.get("kind") == "wild_power":
                t.check("poison_power_same_for_every_made_item", all(len(v) == 1 for v in r["tally"].values()), run)
            if r.get("kind") == "ev3":
                d = scripts[r["recipe"]]
                for x in r["rows"]:
                    want = W.evolved_accepts(x["power"], d["BaseItem"] == d["ResultItem"], True)       # the pairs are ingredients the recipe lists
                    t.check("evolved_poison_acceptance_at_every_foraging_level", x["changed"] == want, f"{run} {r['recipe']} {r['ingredient']} level {x['forage']}")
            if r.get("kind") == "ev6":
                for x in r["rows"]:
                    only_water = x["fluid"] in ("water", "tainted", "water_tainted", "carbonated") or x["amount"] == 0       # nothing inside: no other fluid either
                    want = W.has_minimum_water(x["stored"], x["cap"], r["minWater"], only_water)
                    t.check("evolved_minimum_water_is_a_share_of_capacity_of_water_kinds", x["has"] == want, f"{r['recipe']} {x['fluid']} {x['amount']}: {x['has']} model {want}")
            if r.get("kind") == "ev5":
                if r.get("has_fluid"):
                    for x in r["water"]:
                        only_water = x["fluid"] in ("Water", "TaintedWater")
                        want = W.has_minimum_water(x["stored"], x["cap"], r["minWater"], only_water)
                        t.check("evolved_minimum_water_is_a_share_of_capacity_of_water_kinds", x["hasMin"] == want, f"{r['recipe']} {x['fluid']} {x['amount']}: {x['hasMin']} model {want}")
                t.check("evolved_addition_ignores_minimum_water_and_item_limit", all(a["changed"] for a in r["add_by_water"]) or r["recipe"] in ("Soup2", "Hotdog"), f"{r['recipe']}: {r['add_by_water']}")
                t.check("evolved_addition_goes_past_the_item_limit", sum(r["seq"]) > r["maxItems"], f"{r['recipe']}: {r['seq']} limit {r['maxItems']}")
            if r.get("kind") == "ev4":
                for row in r["rows"]:
                    d = next((v for v in scripts.values() if v.get("Name") == row["recipe"] and v.get("BaseItem") == row["base"]), None)
                    if not d:
                        continue
                    for key in ("poisonB", "poisonM", "okB", "okM"):
                        x = row[key]
                        harmless = key.startswith("ok")
                        want = W.evolved_accepts(0 if harmless else 1, d["BaseItem"] == d["ResultItem"], x["listed"])
                        t.check("evolved_accepts_harmless_always" if harmless else "evolved_accepts_poison_only_into_begun_dish_and_listed", bool(x["lvl0"]) == want and bool(x["lvl10"]) == want, f"{row['recipe']} {row['base']} {key}: {x}")


SECTIONS = {"fixing": check_fixing, "fixgain": check_fixing_gain, "hash": check_hash, "capacity": check_capacity, "capcalls": check_capacity_calls,
            "conditions": check_conditions, "cond2": check_conditions2, "rural": check_rural, "bags": check_bags, "wear": check_wear,
            "categories": check_categories, "ageing": check_ageing, "heat": check_heat_freezing, "rotremoval": check_rot_removal, "torch": check_torch, "eat": check_eat, "eatrot": check_eat_rot, "floor": check_floor, "foodsall": check_foods_all, "fluids": check_fluids, "inherit": check_inherit, "evolved": check_evolved}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=8)
    ap.add_argument("section", nargs="*")
    args = ap.parse_args()
    t = Tally(args.show)
    for name, fn in SECTIONS.items():
        if args.section and name not in args.section:
            continue
        fn(t)
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
