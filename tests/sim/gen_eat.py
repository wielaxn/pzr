#!/usr/bin/env python3
"""Writes tests/sim/cases/items/eat_*.jsonl for the eating rules (spec/sim/eating.md). The food list is the install's item dump (class A/B), read
from the local golden `items_dump`; the cases themselves hold only item names and numbers."""
import glob, json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_items import call, ref, case, n, write

ROOT = Path(__file__).resolve().parents[2]
STATS = ["HUNGER", "THIRST", "FATIGUE", "BOREDOM", "STRESS", "ENDURANCE", "UNHAPPINESS", "SICKNESS", "FOOD_SICKNESS", "PAIN", "MORALE", "INTOXICATION", "POISON"]
START = {"HUNGER": 0.5, "THIRST": 0.5, "FATIGUE": 0.5, "BOREDOM": 50, "STRESS": 0.5, "ENDURANCE": 0.5, "UNHAPPINESS": 50, "SICKNESS": 0.5,
         "FOOD_SICKNESS": 0.5, "PAIN": 50, "MORALE": 0.5, "INTOXICATION": 0, "POISON": 0}
SERVER = {}


def stat(name):
    return {"enum": f"CharacterStat.{name}"}


def foods():
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2026*")))
    out = []
    for line in open(Path(runs[-1]) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "item" and d["props"].get("getItemType") == "o:base:food":
            out.append(d["full"])
    return sorted(out)


def prelude(traits=(), start=None):
    s = [call("player", "getBodyDamage", as_="body"), call("player", "getNutrition", as_="nut")]
    if traits:
        s.append(call("player", "getCharacterTraits", as_="traits"))
        s += [call("traits", "add", [{"enum": f"CharacterTrait.{t}"}]) for t in traits]
    for k, v in (start or START).items():
        s.append(call("stats", "set", [stat(k), v]))
    return s


PRE = ["getHungerChange", "getThirstChange", "getStressChange", "getBoredomChange", "getUnhappyChange", "getEnduranceChange", "getCalories", "getLipids",
       "getCarbohydrates", "getProteins", "getActualWeight", "getFoodSicknessChange", "getPoisonPower", "getFluReduction", "getPainReduction"]


def reads():
    s = [call("stats", "get", [stat(k)], read=True) for k in STATS]
    s += [call("nut", fn, read=True) for fn in ("getCalories", "getLipids", "getCarbohydrates", "getProteins")]
    return s


def eat_case(cid, rule, full, frac, state=None, traits=(), start=None, twice=None, after_item=False):
    steps = prelude(traits, start)
    steps += [call("@", "instanceItem", [full], as_="food")]
    for fn, v in (state or []):
        steps.append(call("food", fn, [v]))
    steps += [call("inventory", "AddItem", [ref("food")])]
    steps += [call("food", fn, read=True) for fn in PRE]
    steps += [call("player", "Eat", [ref("food"), frac, False])]
    if twice is not None:
        steps += [call("player", "Eat", [ref("food"), twice, False])]
    steps += reads()
    steps += [call("inventory", "contains", [ref("food")], read=True)]
    if after_item:
        steps += [call("food", fn, read=True) for fn in ("getHungChange", "getThirstChange", "getActualWeight", "getCalories", "getAge")]
    return case(cid, rule, steps, tier="exact")


def base_cases():
    out = []
    for full in foods():
        for frac in (1, 0.5, 0.2):
            out.append(eat_case(f"eat.base.{full[5:].lower()}.f{n(frac)}", "EA1", full, frac))
    return write("eat_base.jsonl", out)


STATE_FOODS = ["Base.Apple", "Base.Steak", "Base.Burger", "Base.Bread", "Base.Cereal", "Base.Chocolate", "Base.Acorn", "Base.TinnedBeans", "Base.Cheese", "Base.Banana", "Base.Egg",
               "Base.AligatorGar", "Base.Millipede", "Base.BerryGeneric4", "Base.Chicken", "Base.Coffee2", "Base.Bacon"]


def state_cases():
    out = []
    states = {"fresh": [], "cooked": [("setCooked", True)], "burnt": [("setBurnt", True)], "cookedburnt": [("setCooked", True), ("setBurnt", True)],
              "stale": [("setAge", "STALE")], "rotten": [("setAge", "ROTTEN")], "rottencooked": [("setAge", "ROTTEN"), ("setCooked", True)],
              "frozen": [("setFrozen", True)], "hot": [("setHeat", 2.5)], "cold": [("setHeat", 0.2)]}
    ages = ages_of()
    for full in STATE_FOODS:
        if full not in ages:
            continue
        fresh, rotten = ages[full]
        for sname, st in states.items():
            steps = [(fn, (fresh if v == "STALE" else rotten + 0.5) if isinstance(v, str) else v) for fn, v in st]
            for frac in (1, 0.5):
                out.append(eat_case(f"eat.state.{full[5:].lower()}.{sname}.f{n(frac)}", "EA2", full, frac, steps))
    return write("eat_state.jsonl", out)


def ages_of():
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2026*")))
    res = {}
    for line in open(Path(runs[-1]) / "snapshots.jsonl"):
        d = json.loads(line)
        if d.get("kind") == "item" and d["props"].get("getItemType") == "o:base:food":
            p = d["props"]
            f, r = p.get("getDaysFresh"), p.get("getDaysTotallyRotten")
            if f and r and f.startswith("n:") and float(f[2:]) < 1e6:
                res[d["full"]] = (float(f[2:]), float(r[2:]))
    return res


TRAITS = [(), ("IRON_GUT",), ("WEAK_STOMACH",), ("HEARTY_APPETITE",), ("LIGHT_EATER",), ("COOK",), ("NUTRITIONIST",), ("NUTRITIONIST2",), ("SMOKER",),
          ("HERBALIST",), ("HIGH_THIRST",), ("LOW_THIRST",), ("RESILIENT",), ("PRONE_TO_ILLNESS",), ("OBESE",), ("IRON_GUT", "LIGHT_EATER")]
TRAIT_FOODS = ["Base.Apple", "Base.Steak", "Base.Burger", "Base.Chocolate", "Base.AligatorGar", "Base.BerryGeneric4", "Base.Cigar", "Base.Coffee2", "Base.Chicken"]


def trait_cases():
    out = []
    names = sorted({t for ts in TRAITS for t in ts})
    for full in TRAIT_FOODS:
        for ts in TRAITS:
            for frac in (1, 0.5):
                out.append(eat_case(f"eat.trait.{full[5:].lower()}.{'_'.join(t.lower() for t in ts) or 'none'}.f{n(frac)}", "EA3", full, frac, traits=ts))
    return write("eat_traits.jsonl", out)


def edge_cases():
    out = []
    for frac in (0, -0.5, 0.001, 0.999, 1.5, 3, 10):
        out.append(eat_case(f"eat.edge.apple.f{n(frac)}", "EA4", "Base.Apple", frac, after_item=True))
    for full in ("Base.Apple", "Base.Steak", "Base.Burger"):
        for frac in (0.9, 0.93, 0.94, 0.95, 0.96, 0.97, 0.975, 0.98, 0.985, 0.99, 0.995):
            out.append(eat_case(f"eat.edge.near1.{full[5:].lower()}.f{n(frac)}", "EA4", full, frac, after_item=True))
    for sname, st in (("cooked", [("setCooked", True)]), ("burnt", [("setBurnt", True)]), ("rotten", [("setAge", 9.0)])):
        for frac in (0.5, 0.8, 0.9, 0.93, 0.95, 0.97, 0.99):
            out.append(eat_case(f"eat.edge.near1state.apple.{sname}.f{n(frac)}", "EA4", "Base.Apple", frac, st, after_item=True))
    for hung in (-0.011, -0.01, -0.02, -0.03, -0.05):
        for frac in (0.3, 0.5, 0.7):
            steps = prelude() + [call("@", "instanceItem", ["Base.Apple"], as_="food"), call("food", "setHungChange", [hung])]
            steps += [call("inventory", "AddItem", [ref("food")])] + [call("food", fn, read=True) for fn in PRE]
            steps += [call("player", "Eat", [ref("food"), frac, False])] + reads() + [call("inventory", "contains", [ref("food")], read=True)]
            steps += [call("food", fn, read=True) for fn in ("getHungChange", "getThirstChange", "getActualWeight", "getCalories", "getAge")]
            out.append(case(f"eat.edge.hungset.h{n(hung)}.f{n(frac)}", "EA4", steps))
    for a, b in ((0.5, 0.5), (0.5, 1), (0.3, 0.3), (0.25, 0.5), (1, 1)):
        out.append(eat_case(f"eat.edge.apple.twice.{n(a)}.{n(b)}", "EA4", "Base.Apple", a, twice=b, after_item=True))
    # clamps: nearly full stomach, nearly empty stress and so on
    for hunger in (0.0, 0.05, 0.1, 1.0):
        for full in ("Base.Steak", "Base.Apple"):
            out.append(eat_case(f"eat.clamp.{full[5:].lower()}.h{n(hunger)}", "EA5", full, 1, start=dict(START, HUNGER=hunger, THIRST=hunger)))
    for ctl in ({"BOREDOM": 0, "UNHAPPINESS": 0, "STRESS": 0}, {"BOREDOM": 100, "UNHAPPINESS": 100, "STRESS": 1}, {"ENDURANCE": 0}, {"ENDURANCE": 1}):
        out.append(eat_case(f"eat.clamp.cheese.{'_'.join(k.lower() for k in ctl)}.{n(sum(ctl.values()))}", "EA5", "Base.Chocolate", 1, start=dict(START, **ctl)))
    # partial item after eating: values left on the item
    for full in ("Base.Apple", "Base.Steak", "Base.Burger", "Base.Cereal", "Base.Bread"):
        for frac in (0.25, 0.5, 0.75):
            out.append(eat_case(f"eat.rest.{full[5:].lower()}.f{n(frac)}", "EA6", full, frac, after_item=True))
    return write("eat_edges.jsonl", out)


def rot_cases():
    """Eating rotten food adds poison by a draw: repeated eats (300 per case) of one food in one state with the share and the days past the rotten age varied."""
    out = []
    for full in ("Base.Apple", "Base.Bread", "Base.Steak", "Base.Cheese"):
        ages = ages_of()
        fresh, rotten = ages[full]
        for past in (0.0, 0.5, 3.0, 20.0):
            for cooked in (False, True):
                for frac in (1, 0.5):
                    inner = [call("@", "instanceItem", [full], as_="food"), call("food", "setAge", [rotten + past]), call("food", "setCooked", [cooked]),
                             call("inventory", "AddItem", [ref("food")]), call("player", "Eat", [ref("food"), frac, False]),
                             call("stats", "get", [stat("POISON")], read=True), call("stats", "set", [stat("POISON"), 0])]
                    steps = [call("stats", "set", [stat("POISON"), 0])] + [{"op": "repeat", "n": 300, "steps": inner}]
                    out.append(case(f"eat.rot.{full[5:].lower()}.past{n(past)}.c{int(cooked)}.f{n(frac)}", "EA7", steps, tier="statistical"))
    out += rot_sweep_cases()
    return write("eat_rot.jsonl", out)


def rot_sweep_cases():
    """The chance of the heavier dose against the days past the rotten age (a finer sweep, share 1, uncooked)."""
    out = []
    ages = ages_of()
    for full in ("Base.Apple", "Base.Bread", "Base.Steak", "Base.Cheese", "Base.Banana", "Base.Egg"):
        if full not in ages:
            continue
        fresh, rotten = ages[full]
        for past in (0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 6.0, 10.0):
            inner = [call("@", "instanceItem", [full], as_="food"), call("food", "setAge", [rotten + past]),
                     call("inventory", "AddItem", [ref("food")]), call("player", "Eat", [ref("food"), 1, False]),
                     call("stats", "get", [stat("POISON")], read=True), call("stats", "set", [stat("POISON"), 0])]
            steps = [call("stats", "set", [stat("POISON"), 0])] + [{"op": "repeat", "n": 300, "steps": inner}]
            out.append(case(f"eat.rotsweep.{full[5:].lower()}.past{n(past)}", "EA7", steps, tier="statistical"))
    return out


if __name__ == "__main__":
    print("eat_base", base_cases(), "eat_state", state_cases(), "eat_traits", trait_cases(), "eat_edges", edge_cases(), "eat_rot", rot_cases())
