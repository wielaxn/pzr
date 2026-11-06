#!/usr/bin/env python3
"""Writes tests/sim/cases/items/drainable.jsonl and condition.jsonl (rules D and K of spec/sim/items-containers.md)."""
from gen_items import call, ref, case, n, write

DRAINS = ["Base.Candle", "Base.Matches", "Base.Lighter", "Base.AlcoholWipes"]
UREADS = ["getCurrentUses", "getMaxUses", "getCurrentUsesFloat", "getUseDelta", "getActualWeight"]


def drain_cases():
    out = []
    for full in DRAINS:
        short = full[5:].lower()
        out.append(case(f"items.drain.new.{short}", "D1", [call("@", "instanceItem", [full], as_="d")] + [call("d", fn, read=True) for fn in UREADS]))
        for x in (-1, 0, 0.01, 0.25, 0.5, 0.99, 1, 2):
            out.append(case(f"items.drain.setfloat.{short}.{n(x)}", "D2", [call("@", "instanceItem", [full], as_="d"), call("d", "setCurrentUsesFloat", [x])]
                            + [call("d", fn, read=True) for fn in UREADS]))
        for uses in (0, 1, 5, 400):
            out.append(case(f"items.drain.setuses.{short}.{uses}", "D2", [call("@", "instanceItem", [full], as_="d"), call("d", "setCurrentUses", [uses])]
                            + [call("d", fn, read=True) for fn in UREADS]))
        for start, uses in ((None, 1), (None, 3), (1, 1), (2, 2), (2, 3), (1, 2), (3, 5)):
            steps = [call("@ItemContainer", "new", as_="box"), call("@", "instanceItem", [full], as_="d"), call("box", "AddItem", [ref("d")])]
            if start is not None:
                steps.append(call("d", "setCurrentUses", [start]))
            for _ in range(uses):
                steps.append(call("d", "Use"))
            steps += [call("d", "getCurrentUses", read=True), call("d", "getActualWeight", read=True), call("box", "getItems", as_="list"), call("list", "size", read=True)]
            out.append(case(f"items.drain.use.{short}.from{start}.x{uses}", "D3", steps))
    return write("drainable.jsonl", out)


def condition_cases():
    out = []
    for full in ("Base.Axe", "Base.Hammer", "Base.Bag_Schoolbag", "Base.Pan"):
        short = full[5:].lower()
        out.append(case(f"items.condition.new.{short}", "K1", [call("@", "instanceItem", [full], as_="it")] + [
            call("it", fn, read=True) for fn in ("getCondition", "getConditionMax", "isBroken", "getConditionLowerChance")]))
        for c in (-5, 0, 1, 5, 12, 13, 14, 100):
            out.append(case(f"items.condition.set.{short}.{n(c)}", "K2", [call("@", "instanceItem", [full], as_="it"), call("it", "setCondition", [c])] + [
                call("it", fn, read=True) for fn in ("getCondition", "isBroken")]))
        for m in (0, 5, 20, 100):
            out.append(case(f"items.condition.setmax.{short}.{m}", "K2", [call("@", "instanceItem", [full], as_="it"), call("it", "setConditionMax", [m]), call("it", "setCondition", [m + 5])] + [
                call("it", fn, read=True) for fn in ("getCondition", "getConditionMax", "isBroken")]))
    return write("condition.jsonl", out)


if __name__ == "__main__":
    print("drainable", drain_cases(), "condition", condition_cases())
