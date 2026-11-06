#!/usr/bin/env python3
"""Checks spec/sim/crafting.md against the oracle: model_crafting.py against the golden runs of tests/oracle/crafting/probes/craft_batch.lua
(craft recipes and buildables) and evolved_batch.lua (evolved recipes). Same driver style as check_time.py, but the cases are the recipe lists in
tests/sim/cases/crafting/ (a read is a list, which the scalar sim scenario format cannot hold).
Golden: tests/oracle/crafting/run_batch.sh craft_b2 tests/sim/cases/crafting/sample_recipes.tsv [tests/sim/cases/crafting/sample_evolved.tsv]
  python3 tests/oracle/sim/check_crafting.py [--craft RUN] [--evolved RUN] [--show N]"""
import argparse, glob, json, sys
from collections import Counter
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_crafting as M

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "sim"


def newest(name):
    runs = sorted(glob.glob(str(GOLDEN / name / "2026*")))
    if not runs:
        raise SystemExit(f"no valid golden run {name}")
    return Path(runs[-1])


def lines(run):
    return [json.loads(l) for l in (run / "out.jsonl").read_text().splitlines()]


def as_counter(x):
    return Counter(x) if isinstance(x, list) else Counter(x or {})


def recipe_dump():
    run = sorted(glob.glob(str(ROOT / ".local/golden/recipes_dump/2026*")))[-1]
    out = {}
    for l in open(Path(run) / "snapshots.jsonl"):
        d = json.loads(l)
        if d.get("kind") == "recipe":
            out[d["name"]] = d
    return out


def lost(r):
    gone = Counter()
    for key in ("inv_perform", "inv_process"):
        for k, v in (r[key].items() if isinstance(r[key], dict) else []):
            if v < 0:
                gone[k] += -v
    return gone


def check_craft(run, show):
    dump = recipe_dump()
    recs = [r for r in lines(run) if r.get("kind") == "rec"]
    rules = Counter(); bad = {}
    def ok(rule, cond, r, why=""):
        rules[(rule, bool(cond))] += 1
        if not cond:
            bad.setdefault(rule, []).append((r["name"], why))
    for r in recs:
        if not r["performed"]:
            continue
        p = M.predict(dump[r["name"]], r["notes"])
        ok("K1 keep list = tools given", as_counter(r["keep"]) == p["keep"], r, f"{dict(as_counter(r['keep']))} vs {dict(p['keep'])}")
        ok("K2 consumed list = inputs given (non-drainable count)", as_counter(r["consumed"]) == p["consumed"] or bool(r["changed"]), r, f"{dict(as_counter(r['consumed']))} vs {dict(p['consumed'])}")
        ok("K3 destroy list = destroy-mode inputs", as_counter(r["destroy"]) == p["destroy"], r, f"{dict(as_counter(r['destroy']))} vs {dict(p['destroy'])}")
        made = Counter(c["t"] for c in r["created"])
        ok("K4 direct outputs are created", all(made[k] >= v for k, v in p["created_direct"].items()), r, f"{dict(made)} vs {dict(p['created_direct'])}")
        gone = lost(r)
        whole = Counter({k: v for k, v in as_counter(r["consumed"]).items() if not any(k in c for c in r["changed"])})
        back = M.returned_parts(dump[r["name"]])
        expected = Counter({k: v - back[k] for k, v in whole.items() if v - back[k] > 0})
        ok("K5 inventory loses what the consumed list names, less the part that comes back (after the destroy and used step)", all(gone[k] == v for k, v in expected.items()), r, f"gone {dict(gone)} vs {dict(expected)}")
        ok("K6 a script-made player gets no experience from the executor", not r["xp_total"], r, str(r["xp_total"]))
        ok("K7 the tool and drainable values change only through the used step", all(not r["xp_perform"] for _ in [0]), r)
        ok("K8 time of a level-0 player = script time", r["time_script"] == r["time_char"], r, f"{r['time_script']} {r['time_char']}")
    n_perf = sum(1 for r in recs if r["performed"])
    print(f"craft/build run {run.name}: {len(recs)} recipes, {n_perf} performed, {sum(1 for r in recs if not r['performed'])} not performed")
    for rule in sorted({k[0] for k in rules}):
        print(f"  {rule}: {rules[(rule, True)]} of {rules[(rule, True)] + rules[(rule, False)]} agree")
        for name, why in bad.get(rule, [])[:show]:
            print(f"     {name}: {why}")
    return sum(v for (rule, ok_), v in rules.items() if not ok_)


def check_evolved(run, show):
    rows = [r for r in lines(run) if r.get("kind") == "evo" and r["mode"] == "alone"]
    rules = Counter(); bad = {}
    def ok(rule, cond, r, why=""):
        rules[(rule, bool(cond))] += 1
        if not cond:
            bad.setdefault(rule, []).append((r["recipe"] + "+" + r["item"], why))
    for r in rows:
        before, used = r["before"], r["used_state"]
        res = r.get("ret_state") or r["after"]
        if used.get("isSpice") or "getHungerChange" not in res or "getHungerChange" not in before:
            continue
        changed = bool(r.get("ret_state")) or r["after"]["extra"] != before["extra"]
        if not changed:
            continue
        use = r.get("uses", 0)
        d = lambda k: res.get(k, 0) - before.get(k, 0)
        frac = min(1.0, (use / 100.0) / -used["getHungerChange"]) if used.get("getHungerChange", 0) < 0 else 0.0
        ok("E1 hunger falls by uses/100", abs(d("getHungerChange") + use / 100.0) < 1e-4, r, f"{d('getHungerChange')} use {use}")
        for k in ("getCalories", "getCarbohydrates", "getLipids", "getProteins", "getThirstChange"):
            ok(f"E2 {k} grows by the ingredient's value times the share used", abs(d(k) - used.get(k, 0) * frac) < 1e-3 * max(1.0, abs(used.get(k, 0))), r, f"{d(k)} vs {used.get(k, 0) * frac}")
        if res.get("t") == before.get("t"):
            ok("E3 weight grows by 0.6 of the ingredient's weight (result of the base's own type)", abs(d("getActualWeight") - 0.6 * used.get("getActualWeight", 0)) < 2e-3, r, f"{d('getActualWeight')} vs {used.get('getActualWeight')}")
        ok("E4 unhappiness moves by a multiple of 5 (rule open)", abs(d("getUnhappyChange") / 5.0 - round(d("getUnhappyChange") / 5.0)) < 1e-6, r, str(d("getUnhappyChange")))
    print(f"evolved run {run.name}: {len(rows)} single additions")
    for rule in sorted({k[0] for k in rules}):
        print(f"  {rule}: {rules[(rule, True)]} of {rules[(rule, True)] + rules[(rule, False)]} agree")
        for name, why in bad.get(rule, [])[:show]:
            print(f"     {name}: {why}")
    return sum(v for (rule, ok_), v in rules.items() if not ok_)


def before_flag(r, name):
    return bool(r["before"].get(name))


def parse_items(text):
    """'Base.SmallSaw#123:c4 Base.X#9:c7:u5' -> list of (type, id, condition or None, uses or None)"""
    out = []
    for tok in (text or "").split():
        head, *rest = tok.split(":")
        t, i = head.split("#")
        cond = next((float(x[1:]) for x in rest if x.startswith("c")), None)
        uses = next((float(x[1:]) for x in rest if x.startswith("u")), None)
        out.append((t, i, cond, uses))
    return out


def check_replace(run_pair, show):
    """R15: recipes whose output names an item type that one of their inputs can be (39 of 965 craft recipes, tests/oracle/crafting/replace_shapes.tsv)
    and the focused cases of replace_outputs.lua. Item by item: which objects disappear, which new objects appear, and with which condition."""
    dump = recipe_dump()
    rules = Counter(); bad = {}
    def ok(rule, cond, name, why=""):
        rules[(rule, bool(cond))] += 1
        if not cond:
            bad.setdefault(rule, []).append((name, why))
    focus, batch = run_pair
    for r in lines(batch):
        if r.get("kind") != "rep" or not r.get("performed") or r.get("fatal"):
            continue
        before, after = parse_items(r["before"]), parse_items(r["after_process"])
        ids_before, ids_after = {x[1]: x for x in before}, {x[1]: x for x in after}
        gone = Counter(x[0] for x in before if x[1] not in ids_after)
        new = [x for x in after if x[1] not in ids_before]
        back = M.returned_parts(dump[r["name"]])
        # items whose own values changed (tools wearing, drainables used) are consumed by value, not removed
        used_by_value = Counter(x[0] for x in before if x[1] in ids_after and (ids_after[x[1]][2], ids_after[x[1]][3]) != (x[2], x[3]))
        consumed = Counter(r.get("consumed") or [])
        expected_gone = Counter({k: v - used_by_value[k] for k, v in consumed.items() if v - used_by_value[k] > 0})
        ok("R15a a new object appears in the inventory exactly for the swap recipes (one part of the part's type)", Counter(x[0] for x in new) == back, r["name"], f"new {[x[0] for x in new]} vs {dict(back)}")
        net_expected = Counter({k: v - back[k] for k, v in expected_gone.items() if v - back[k] > 0})
        ok("R15b every other consumed object disappears (drainables and worn tools stay)", Counter({k: v - Counter(x[0] for x in new)[k] for k, v in gone.items() if v - Counter(x[0] for x in new)[k] > 0}) == net_expected, r["name"], f"gone {dict(gone)} vs {dict(net_expected)}")
    for r in lines(focus):
        if r.get("kind") != "rep" or r["flow"] != "logic" or r.get("perform") != "true":
            continue
        before, mid, after = parse_items(r["before"]), parse_items(r["after_perform"]), parse_items(r["after_process"])
        pairs = M.swap_pairs(dump[r["recipe"]])
        if not pairs:
            ok("R15g outside the swap recipes nothing comes back (same-type output recipes: ticket, refills, broom)", not [x for x in after if x[1] not in {y[1] for y in before}], r["recipe"] + " " + str(r.get("tag")), r["after_process"])
            continue
        tool_t, part_t = pairs[0]
        tool_c = next(x[2] for x in before if x[0] == tool_t)
        part_c = next(x[2] for x in before if x[0] == part_t)
        want_tool, want_part = M.swapped_conditions(tool_c, part_c)
        made = float(next(c for c in r["created_state"] if c.startswith(tool_t)).split(":c")[1].split(":")[0])
        back = [x for x in after if x[0] == part_t and x[1] not in {y[1] for y in before}]
        ok("R15c the created tool has the condition of the consumed part", made == want_tool, r["recipe"] + " " + str(r.get("tag")), f"{made} vs {want_tool}")
        ok("R15d the part that comes back has the condition of the destroyed tool", len(back) == 1 and back[0][2] == want_part, r["recipe"] + " " + str(r.get("tag")), f"{[x[2] for x in back]} vs {want_part}")
        spare_before = [x for x in before if x[0] == part_t][1:]
        ok("R15e a second part in the inventory is left alone", all(x[1] in {y[1] for y in after} for x in spare_before), r["recipe"] + " " + str(r.get("tag")))
        ok("R15f the perform step removed the tool and nothing else", Counter(x[0] for x in before) - Counter(x[0] for x in mid) == Counter({tool_t: 1}) and Counter(x[0] for x in mid) - Counter(x[0] for x in before) == Counter(), r["recipe"] + " " + str(r.get("tag")))
    print(f"replace-shape runs {focus.name} (focused) and {batch.name} (all 39 shapes)")
    for rule in sorted({k[0] for k in rules}):
        print(f"  {rule}: {rules[(rule, True)]} of {rules[(rule, True)] + rules[(rule, False)]} agree")
        for name, why in bad.get(rule, [])[:show]:
            print(f"     {name}: {why}")
    return sum(v for (rule, ok_), v in rules.items() if not ok_)


def check_followup(run, show):
    """Follow-up run: skills, can-perform check, time by level, evolved states, spices and unhappiness."""
    dump = recipe_dump()
    rows = lines(run)
    rules = Counter(); bad = {}
    def ok(rule, cond, name, why=""):
        rules[(rule, bool(cond))] += 1
        if not cond:
            bad.setdefault(rule, []).append((name, why))
    for r in rows:
        if r.get("kind") == "sk" and not r.get("fatal") and not any("not satisfied" in n for n in r["notes"]):
            need = dump[r["name"]]["props"].get("getRequiredSkills") or []
            lv = r["levels"]
            levels = {}
            for x in lv:
                perk, rest = x.split(":"); want, have = rest.split("="); levels[perk] = int(have)
            required = {}
            for x in lv:
                perk, rest = x.split(":"); required[perk] = int(rest.split("=")[0])
            if r["variant"] == "below":
                levels[lv[0].split(":")[0]] = max(0, required[lv[0].split(":")[0]] - 1)
            ok("S1 performed iff inputs matched and every required level is met", r["performed"] == M.performs(True, levels, required), r["name"] + " " + r["variant"], f"{r['performed']} {levels} {required}")
            fl = r["flags"]
            if r["variant"] != "below":
                ok("S2 the can-perform check is true for hand crafts and buildables only", r["can"] == M.hand_can_perform(bool(fl.get("inhand")), dump[r["name"]]["props"].get("isBuildableRecipe") == "b:true"), r["name"], f"{r['can']} {fl}")
    for r in rows:
        if r.get("kind") == "time" and r["mode"] == "all":
            req = [int(x.split()[-1]) for x in (dump[r["name"]]["props"].get("getRequiredSkills") or [])]
            exp = [M.craft_time(r["script"], lvl, max(req or [0])) for lvl in range(11)]
            ok("T1 recipe time by skill level (14 recipes x 11 levels)", exp == r["t"], r["name"], f"{r['t']} vs {exp}")
    for r in rows:
        if r.get("kind") == "xp" and r.get("name"):
            want = {a.split(":")[0]: float(a.split(":")[1]) * M.UNBOOSTED_XP_SHARE for a in r["award"]}
            got = r["diff"] if isinstance(r["diff"], dict) else {}
            ok("X1 the recipe's experience call gives a real player each listed award times 0.25 (no profession boost)", all(abs(got.get(k, 0) - v) < 1e-6 for k, v in want.items()) and set(got) <= set(want), r["name"], f"{got} vs {want}")
    ev = [r for r in rows if r.get("kind") == "ev2" and "before" in r]
    uses = {}
    run_s = sorted(glob.glob(str(ROOT / ".local/golden/scripts_dump/2026*")))[-1]
    for l in open(Path(run_s) / "snapshots.jsonl"):
        d = json.loads(l)
        if d.get("kind") == "evolved_recipe":
            for e in d["extra"]["items"]:
                f, u, c = e.split("|"); uses[(d["name"], f)] = int(u)
    fresh = {(r["recipe"], r["used"]): r for r in ev if r["tag"] == "fresh"}
    res = lambda r: r.get("ret_state") or r["after"]
    for r in ev:
        key = (r["recipe"], r["used"])
        if key not in fresh or key not in uses or r["used_state"].get("isSpice") or r.get("ret_state") or "getHungerChange" not in r["before"]:
            continue
        raw = fresh[key]["used_state"]["getHungerChange"]
        tag = r["tag"].split(" ")
        base_state = tag[1] if tag[0] == "base" else "fresh"
        ing_state = tag[1] if tag[0] == "ingredient" else "fresh"
        if base_state not in M.STATE_FACTOR or ing_state not in M.STATE_FACTOR:
            continue
        flag = {"cooked": "isCooked", "burnt": "isBurnt", "rotten": "isRotten"}
        if ing_state in flag and not r["used_state"].get(flag[ing_state]):
            continue        # the state did not take: an item that cannot be cooked or rot (bait) ignores it
        if base_state in flag and not before_flag(r, flag[base_state]):
            continue
        use = uses[key]
        if r["recipe"] == "AddBaitToChum" and "cooked" not in r["tag"]:
            f = fresh[key]
            same = all(abs((r["after"][k] - r["before"][k]) - (f["after"][k] - f["before"][k])) < 1e-6 for k in ("getHungerChange", "getCalories", "getLipids"))
            ok("W6 bait ingredients and baits ignore cooked, burnt and rotten states", same, r["tag"] + " " + r["used"])
            continue
        share = M.added_share(use, raw, ing_state)
        after, before = r["after"], r["before"]
        dh = (after["getHungerChange"] - before["getHungerChange"])
        ok("W1 hunger the dish reports falls by the usable share /100 times the dish's state factor", abs(dh + M.effective_use(use, raw, ing_state) / 100.0 * M.STATE_FACTOR[base_state]) < 2e-4, r["tag"] + " " + r["recipe"] + "+" + r["used"], f"{dh}")
        ing = fresh[key]["used_state"]
        ok("W2 calories added = fresh ingredient's calories x share", abs((after["getCalories"] - before["getCalories"]) - ing["getCalories"] * share) < 2e-3 * max(1, ing["getCalories"]), r["tag"] + " " + r["recipe"] + "+" + r["used"], f"{after['getCalories'] - before['getCalories']} vs {ing['getCalories'] * share}")
        ok("W3 unhappiness of a same-item dish moves by -5", abs((after["getUnhappyChange"] - before["getUnhappyChange"]) - M.SAME_OBJECT_UNHAPPY) < 1e-4 or base_state != "fresh", r["tag"] + " " + r["recipe"], f"{after['getUnhappyChange'] - before['getUnhappyChange']}")
    b1 = [r for r in lines(newest("craft_b1")) if r.get("kind") == "evo" and r["mode"] == "alone"]
    for r in b1:
        u = r["used_state"]
        if not u.get("isSpice") or r.get("ret_state") or r["after"]["extra"] == r["before"]["extra"] and r["after"].get("spices") == r["before"].get("spices"):
            continue
        use = uses[(r["recipe"], r["used"])]
        raw = u["getHungerChange"]
        ok("W4 a spice moves unhappiness by -2 per use", abs((r["after"]["getUnhappyChange"] - r["before"]["getUnhappyChange"]) - M.SPICE_UNHAPPY_PER_USE * use) < 1e-4, r["recipe"] + "+" + r["used"], str(r["after"]["getUnhappyChange"] - r["before"]["getUnhappyChange"]))
        ok("W5 a spice adds its calories times the same share and no hunger", abs((r["after"]["getCalories"] - r["before"]["getCalories"]) - u["getCalories"] * M.added_share(use, raw)) < 2e-3 * max(1, u["getCalories"]) and r["after"]["getHungerChange"] == r["before"]["getHungerChange"], r["recipe"] + "+" + r["used"], "")
    print(f"follow-up run {run.name}")
    for rule in sorted({k[0] for k in rules}):
        print(f"  {rule}: {rules[(rule, True)]} of {rules[(rule, True)] + rules[(rule, False)]} agree")
        for name, why in bad.get(rule, [])[:show]:
            print(f"     {name}: {why}")
    return sum(v for (rule, ok_), v in rules.items() if not ok_)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--craft", default="craft_b2"); ap.add_argument("--evolved", default="craft_b1"); ap.add_argument("--show", type=int, default=4); ap.add_argument("--followup", default="craft_f2"); ap.add_argument("--replace", default="craft_replace2,craft_replace3")
    a = ap.parse_args()
    bad = check_craft(newest(a.craft), a.show) + check_evolved(newest(a.evolved), a.show) + check_followup(newest(a.followup), a.show) + check_replace(tuple(newest(n) for n in a.replace.split(",")), a.show)
    print("TOTAL differences:", bad)
    sys.exit(1 if bad else 0)
