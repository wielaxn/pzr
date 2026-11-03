#!/usr/bin/env python3
"""E33: kinds with no stock block (string lists, item filters, fluid filters, unique recipes, legacy recipes).

    python3 tests/oracle/legacy/check_e33.py RUN_DIR       (explore run made with probe_e33.lua and mod T48)
"""
import json
import sys
from pathlib import Path

failed = total = 0


def expect(label, got, want):
    global failed, total
    total += 1
    if got != want:
        failed += 1
        print(f"FAIL {label}: got {got!r}, want {want!r}")


def main():
    lines = {}
    counts = None
    for text in (Path(sys.argv[1]) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") != "out":
            continue
        t = row["text"]
        if t.startswith("{"):
            d = json.loads(t)
            lines[(d["kind"], d["name"])] = d
        elif t.startswith("stock counts"):
            counts = t
    # string lists
    values = lambda n: lines[("string_list", n)]["extra"]["values"]  # noqa: E731
    expect("list basic", values("ZzListBasic"), ["alpha", "beta", "gamma delta", "key = value"])
    expect("list empty", values("ZzListEmpty"), [])
    expect("list repeated definition replaces", values("ZzListRepeat"), ["three", "one"])
    expect("list disabled absent", ("string_list", "ZzListDisabled") in lines, False)
    # item filters: items allowed among the probe items
    def allowed(n):
        return sorted(e.split("=")[0] for e in lines[("item_filter", n)]["extra"]["allows"] if e.endswith("=true"))
    everything = sorted(["Base.Axe", "Base.Hammer", "Base.Nails", "Base.Log", "Base.Apple", "Base.Pistol", "Base.Bandage", "Base.WaterBottle", "Base.Plank"])
    expect("filter items", allowed("ZzFilterItems"), ["Base.Axe", "Base.Hammer"])
    expect("filter block", allowed("ZzFilterBlock"), ["Base.Axe", "Base.Log", "Base.Plank"])
    expect("filter blacklist", allowed("ZzFilterBlacklist"), ["Base.Axe", "Base.Log"])
    expect("filter only blacklist", allowed("ZzFilterOnlyBlacklist"), sorted(set(everything) - {"Base.Axe"}))
    expect("filter empty allows all", allowed("ZzFilterEmpty"), everything)
    expect("filter tags", allowed("ZzFilterTags"), ["Base.Hammer"])
    expect("filter types", allowed("ZzFilterTypes"), ["Base.Apple"])
    expect("filter keys ignore case, accumulate", allowed("ZzFilterCase"), ["Base.Axe", "Base.Hammer"])
    expect("filter slash pieces trimmed", allowed("ZzFilterSpaces"), ["Base.Axe", "Base.Log"])
    # fluid filters
    ft = lambda n: lines[("fluid_filter", n)]["extra"]["filter"]["getFilterType"]  # noqa: E731
    expect("fluid types", [ft(n) for n in ("ZzFluidWater", "ZzFluidBlack", "ZzFluidBlackBool", "ZzFluidWhiteBool", "ZzFluidMany", "ZzFluidBlock", "ZzFluidCategory")],
           ["o:Whitelist", "o:Blacklist", "o:Blacklist", "o:Blacklist", "o:Whitelist", "o:Whitelist", "o:Whitelist"])
    single = lambda n: lines[("fluid_filter", n)]["extra"]["single"]  # noqa: E731
    expect("fluid single", [single(n) for n in ("ZzFluidWater", "ZzFluidMany", "ZzFluidBlock", "ZzFluidCategory")], [True, False, False, False])
    text = lambda n: lines[("fluid_filter", n)]["props"]["getFilter"]  # noqa: E731
    expect("fluid many text", text("ZzFluidMany").split("}")[0].split("@ADDR")[1], "{<cats=[Beverage]><fluids=[Water, Bleach]><strings=2>")
    expect("fluid block text equals keys form", text("ZzFluidBlock"), text("ZzFluidMany"))
    # unique recipe
    u = lines[("unique_recipe", "ZzUnique")]["props"]
    expect("unique", [u["getBaseRecipe"], u["getItems"], u["getHungerBonus"], u["getHapinessBonus"], u["getBoredomBonus"]],
           ["s:Base.Pot", ["s:Base.Rice", "s:Base.Egg"], "n:5", "n:3", "n:-1"])
    expect("unique bad number: absent", ("unique_recipe", "ZzUniqueBad") in lines, False)
    # legacy recipe: only the ingredient lines are read
    r = lines[("legacy_recipe", "ZzOldRecipe")]["props"]
    src = [(s["props"]["getItems"], s["props"]["getCount"], s["props"]["getUse"], s["props"]["isKeep"], s["props"]["isDestroy"]) for s in r["getSource"]]
    expect("legacy sources", src, [(["s:Base.Plank"], "n:2", "n:0", "b:false", "b:false"), (["s:Base.Hammer"], "n:1", "n:0", "b:true", "b:false"),
                                   (["s:Base.Nails"], "n:1", "n:3", "b:false", "b:true")])
    expect("legacy: results empty, skills none", (r["getResults"], r["getRequiredSkillCount"]), ([], "n:0"))
    expect("stock counts", counts and counts.split(" ")[2:5], ["recipes=1", "unique=1", "filters=9"])
    print(f"{total} expectations, {failed} differences")
    sys.exit(1 if failed else 0)


main()
