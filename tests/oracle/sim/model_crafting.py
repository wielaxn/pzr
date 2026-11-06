"""Model of spec/sim/crafting.md (craft recipes performed through the executor calls, and evolved-recipe additions), written from the spec's
rules only. Recipe lines come from the golden recipes dump of the install (class A data through class B output). It predicts, for a case
the runner provisioned (notes say which stock item stands for which input), what the executor reports.
"""
import re
from collections import Counter

LINE = re.compile(r"^(input|output):(item|fluid|energy)\s+(\S+)\s*(.*)$")


def parse_io(line):
    """One ioLines entry -> dict(kind, resource, amount, mode, items, tags, flags, mapper). Only what the spec's rules use."""
    m = LINE.match(line)
    kind, resource, amount, rest = m.groups()
    d = {"kind": kind, "resource": resource, "amount": 1.0, "mode": "use", "items": [], "tags": [], "flags": [], "mapper": None, "variable": False}
    if amount.startswith("variable"):
        d["variable"] = True
        d["amount"] = float(re.findall(r"[\d.]+", amount)[0])
    else:
        d["amount"] = float(amount)
    br = re.search(r"\[([^\]]*)\]", rest.split("tags[")[0].split("flags[")[0])
    if kind == "input" and br:
        d["items"] = [x.split(":")[-1] for x in br.group(1).split(";") if x]
    t = re.search(r"tags\[([^\]]*)\]", rest)
    if t:
        d["tags"] = t.group(1).split(";")
    f = re.search(r"flags\[([^\]]*)\]", rest)
    if f:
        d["flags"] = f.group(1).split(";")
    mo = re.search(r"mode:(\w+)", rest)
    if mo:
        d["mode"] = mo.group(1).lower()
    if kind == "output":
        d["result"] = rest.split()[0] if rest.split() else None
        if d["result"] and d["result"].startswith("mapper:"):
            d["mapper"] = d["result"][7:]
    return d


def recipe_lines(dump_recipe):
    return [parse_io(x) for x in dump_recipe["extra"]["ioLines"] if LINE.match(x)]


def provisioned(notes):
    """notes of the runner ('input 2 <- Base.Log x4') -> {input index: (full type, count)}"""
    out = {}
    for n in notes:
        m = re.match(r"input (\d+) <- (\S+) x(\d+)", n)
        if m:
            out[int(m.group(1))] = (m.group(2), int(m.group(3)))
    return out


def predict(dump_recipe, notes):
    """Expected reports of a performed recipe. Input indexes count the input lines only, in reading order."""
    lines = recipe_lines(dump_recipe)
    inputs = [l for l in lines if l["kind"] == "input" and l["resource"] == "item"]
    prov = provisioned(notes)
    keep, consumed, destroy = Counter(), Counter(), Counter()
    for i, line in enumerate(inputs):
        if i not in prov:
            continue
        full, count = prov[i]
        if line["mode"] == "keep":
            keep[full] += 1
        else:
            consumed[full] += count
            if line["mode"] == "destroy":
                destroy[full] += count
    created = Counter()
    for line in lines:
        if line["kind"] == "output" and line["resource"] == "item" and not line["mapper"] and line.get("result"):
            created[line["result"]] += int(line["amount"])
    return {"keep": keep, "consumed": consumed, "destroy": destroy, "created_direct": created}


# ---------------------------------------------------------------- the part that comes back (spec/sim/crafting.md R15)
def swap_pairs(dump_recipe):
    """Recipes that swap a worn part: a tool input of one item type that is destroyed (and may be broken), a second input of one item type that is
    consumed and passes its condition on, and an output of the tool's type. Returns (tool type, part type) for each such pair."""
    lines = recipe_lines(dump_recipe)
    inputs = [l for l in lines if l["kind"] == "input" and l["resource"] == "item"]
    outputs = [l for l in lines if l["kind"] == "output" and l["resource"] == "item" and not l["mapper"]]
    pairs = []
    for tool in inputs:
        if tool["mode"] != "destroy" or "AllowDestroyedItem" not in tool["flags"] or len(tool["items"]) != 1:
            continue
        if not any(o.get("result") == tool["items"][0] for o in outputs):
            continue
        for part in inputs:
            if part["mode"] == "use" and "InheritCondition" in part["flags"] and len(part["items"]) == 1 and part["items"][0] != tool["items"][0]:
                pairs.append((tool["items"][0], part["items"][0]))
    return pairs


def returned_parts(dump_recipe):
    """Items the used-items step puts back: for a swap recipe, one new item of the part's type per performed craft."""
    return Counter("Base." + part if "." not in part else part for _tool, part in swap_pairs(dump_recipe))


def swapped_conditions(tool_condition, part_condition):
    """(condition of the created tool, condition of the part that comes back): the two conditions change places."""
    return part_condition, tool_condition


# ---------------------------------------------------------------- rules added by the follow-up runs (spec/sim/crafting.md R3, R14, R15, E-rules)
TIME_STEP_SHARE = 0.05          # share of the script time taken off per skill level above the requirement (follow-up run, 14 recipes x 11 levels)
STATE_FACTOR = {"fresh": 1.0, "cooked": 1.3, "burnt": 1.0 / 3.0, "rotten": 5.0 / 11.0}   # reading of a food's hunger by state (follow-up run)
SAME_OBJECT_UNHAPPY = -5.0      # a food added to a dish that stays the same item
SPICE_UNHAPPY_PER_USE = -2.0


def craft_time(script_time, level, required_level):
    """Time of a recipe for a character whose skill is `level`: the script time less a whole-number twentieth of it for every level above the requirement."""
    return script_time - int(script_time * TIME_STEP_SHARE) * max(0, level - required_level)


def performs(inputs_matched, levels, required):
    """The executor performs a recipe when every item input is matched and every required skill is met (exactly or above)."""
    return inputs_matched and all(levels.get(perk, 0) >= need for perk, need in required.items())


def hand_can_perform(in_hand_craft, is_build):
    """The 'can be performed now' check is true for hand crafts and buildables, false for recipes that need a bench or any surface."""
    return in_hand_craft or is_build


def effective_use(use, raw_hunger, state="fresh"):
    """Hundredths of hunger a food adds: the recipe's use, but no more than the ingredient (as it is now) has."""
    reads = abs(raw_hunger) * STATE_FACTOR[state]
    return min(use, int(reads * 100 + 1e-4))


def added_share(use, raw_hunger, state="fresh"):
    """Share of the ingredient's own nutrition (and calories) that joins the dish."""
    if raw_hunger >= 0:
        return 0.0
    return effective_use(use, raw_hunger, state) / 100.0 / abs(raw_hunger)


UNBOOSTED_XP_SHARE = 0.25       # experience a real player gets per listed award point when the skill has no profession boost (follow-up run: 113 recipes)
