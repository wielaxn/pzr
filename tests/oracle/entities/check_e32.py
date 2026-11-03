#!/usr/bin/env python3
"""Experiment E32 (invented entities and skins): expectations from spec/data/entity-components.md and xui-skins.md.

    python3 tests/oracle/entities/check_e32.py --entities RUN_DIR [--skins RUN_DIR]

RUN_DIR are explore runs made with probes/scripts.lua headers `KIND = "entity"` and `KIND = "xui_skin"`, MARKS { "Zz" },
extra mod T41 (tests/oracle/entities/make_e32.py). Prints one line per failed expectation and a count.
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import blockreader as br  # noqa: E402
import check_entities as ce  # noqa: E402
import check_skins as cs  # noqa: E402
import skinmodel as sm  # noqa: E402

ROOT = br.ROOT
MOD = ROOT / ".local/scratch/script_mods/T41/42/media/scripts"
failed = total = 0


def expect(label, got, want):
    global failed, total
    total += 1
    if got != want:
        failed += 1
        print(f"FAIL {label}: got {got!r}, want {want!r}")


def lines_of(run):
    out = {}
    for text in (Path(run) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") == "out" and row["text"].startswith("{"):
            line = json.loads(row["text"])
            out[line["name"]] = line
    return out


def comp(line, ctype):
    return next((c for c in line["extra"]["components"] if c["type"] == ctype), None)


def p(line, ctype, getter):
    c = comp(line, ctype)
    return None if c is None else c["props"].get(getter)


REMOVED = {"ZzEntScriptComponent", "ZzEntMetaTag", "ZzEntDisabled", "ZzEntTemplateSprite", "ZzEntTemplateUnknown",
           "ZzBenchBadChannel", "ZzBenchLowerChannel", "ZzLogicBadMode", "ZzWallBadType", "ZzWallBadSign", "ZzWallSignWord",
           "ZzMenuBadTime"}


def read_mod_entities():
    blocks = {}
    for rel in ("e32a_entities.txt",):
        text = (MOD / rel).read_text()
        for module, b in br.top_blocks(text, "entity"):
            blocks.setdefault(b.id, []).append(b)
    return blocks


def check_entities(run):
    r = lines_of(run)
    blocks = read_mod_entities()
    extra_names = {"ZzSpRepeat", "ZzEntUiRepeat"}   # second definitions in zz_second/
    all_names = set(blocks) | extra_names
    for name in sorted(all_names):
        expect(f"{name} present", name in r, name not in REMOVED)
    # components of entities with unusual blocks
    expect("none: no components", (r["ZzEntNone"]["props"]["hasComponents"], r["ZzEntNone"]["extra"]["components"]), ("b:false", []))
    expect("bogus: only UiConfig", [c["type"] for c in r["ZzEntBogus"]["extra"]["components"]], ["UiConfig"])
    expect("undefined: only UiConfig", [c["type"] for c in r["ZzEntUndefined"]["extra"]["components"]], ["UiConfig"])
    expect("lower case component name: none", r["ZzEntLowerComponent"]["extra"]["components"], [])
    expect("unknown block: still has UiConfig", [c["type"] for c in r["ZzEntUnknownBlock"]["extra"]["components"]], ["UiConfig"])
    # UiConfig
    def ui(name):
        return (p(r[name], "UiConfig", "getXuiSkinName"), p(r[name], "UiConfig", "getEntityStyle"), p(r[name], "UiConfig", "isUiEnabled"))
    expect("ui full", ui("ZzEntUiFull"), ("s:ZzSkin", "s:ZzStyleA", "b:false"))
    expect("ui case", ui("ZzEntUiCase"), ("s:ZzSkin", "s:ZzStyleB", "b:true"))
    expect("ui words", ui("ZzEntUiWords"), ("s:ZzSkin", None, "b:false"))
    expect("ui one", ui("ZzEntUiOne"), (None, None, "b:false"))
    expect("ui blank", ui("ZzEntUiBlank"), (None, None, "b:true"))
    expect("ui repeat (3 definitions)", ui("ZzEntUiRepeat"), ("s:ZzSkin", "s:ZzStyleC", "b:true"))
    expect("ui unknown skin", ui("ZzEntUiUnknownSkin"), ("s:ZzNoSuchSkin", "s:ZzStyleA", "b:true"))
    expect("ui template only", ui("ZzEntTemplateUiOnly"), (None, None, "b:true"))
    expect("ui template + own", ui("ZzEntTemplateUi"), (None, None, "b:false"))
    names = {
        "ZzEntUiFull": "Zz Alias A", "ZzEntUiCase": "Workstation", "ZzEntUiWords": "Workstation",
        "ZzEntUiOne": "Generic Entity", "ZzEntUiBlank": "Generic Entity", "ZzEntUiUnknownSkin": "Generic Entity",
        "ZzEntUiUnknownStyle": "Workstation", "ZzEntUiSkin2": "Zz From Skin2", "ZzEntUiStyleD": "Zz Added To Default",
        "ZzEntUiStyleDSkin": "Zz Added To Default",
    }
    for n, want in names.items():
        expect(f"{n} display name (debug)", p(r[n], "UiConfig", "getDisplayNameDebug"), "s:" + want)
    expect("recipe with ui", comp(r["ZzEntRecipeUi"], "CraftRecipeComponent")["translationName"], "Zz Alias A")
    expect("recipe without ui", comp(r["ZzEntRecipeNoUi"], "CraftRecipeComponent")["translationName"], "ZzEntRecipeNoUi")
    # sprite config through the model
    model_names = [n for n in blocks if n.startswith("ZzSp") and n != "ZzSpRepeat" and n in r]
    for n in model_names:
        sc = [c for c in blocks[n][0].children if c.id == "SpriteConfig"][0]
        ce.check_sprite(n, comp(r[n], "SpriteConfig"), sc)
    rep = comp(r["ZzSpRepeat"], "SpriteConfig")["props"]
    expect("sprite repeat health", rep["getHealth"], "n:20")
    expect("sprite repeat tiles", [t.split("_")[-1] for t in rep["getAllTileNames"]] and len(rep["getAllTileNames"]), 2)
    expect("sprite repeat valid", rep["isValid"], "b:true")
    # bench
    expect("bench query", p(r["ZzBenchOk"], "CraftBench", "getRecipeTagQuery"), "s:forge;primitiveforge")
    expect("bench query sorted, duplicates kept", p(r["ZzBenchQuery"], "CraftBench", "getRecipeTagQuery"), "s:advancedforge;forge;forge;primitiveforge")
    expect("bench blacklist", p(r["ZzBenchBlacklist"], "CraftBench", "getRecipeTagQuery"), "s:forge-primitiveforge")
    expect("bench black only", p(r["ZzBenchBlackOnly"], "CraftBench", "getRecipeTagQuery"), "s:-forge")
    print("channels:", {n: (comp(r[n], "CraftBench").get("fluidChannels"), comp(r[n], "CraftBench").get("energyChannels")) for n in ("ZzBenchOk", "ZzBenchQuery")})
    # logic
    lg = lambda n, t, g: p(r[n], t, g)  # noqa: E731
    expect("logic ok", [lg("ZzLogicOk", "CraftLogic", g) for g in ("getRecipeTagQuery", "getStartMode", "getInputsGroupName", "getOutputsGroupName", "getActionAnim")],
           ["s:forge", "o:Automatic", "s:in_g", "s:out_g", "s:Zz_Anim"])
    expect("logic defaults", [lg("ZzLogicDefaults", "CraftLogic", g) for g in ("getRecipeTagQuery", "getStartMode", "getInputsGroupName")], [None, "o:Manual", None])
    expect("drying passive", [lg("ZzLogicPassive", "DryingCraftLogic", g) for g in ("getRecipeTagQuery", "getStartMode")], ["s:forge", "o:Passive"])
    expect("logic repeat", [lg("ZzLogicRepeat", "CraftLogic", g) for g in ("getRecipeTagQuery", "getStartMode")], ["s:forge", "o:Passive"])
    # wall covering
    w = r["ZzWallOk"]
    expect("wall ok", [p(w, "WallCoveringConfig", g) for g in ("getTypeString", "getSignIndex", "getSignSpriteName", "getName")],
           ["s:plaster", "n:35", "s:constructedobjects_signs_01_35", "s:Zz Name"])
    expect("wall no type", p(r["ZzWallNoType"], "WallCoveringConfig", "getTypeString"), None)
    # context menu
    me = comp(r["ZzMenuOk"], "ContextMenuConfig")["entries"]
    expect("menu entries", len(me), 3)
    expect("menu first", [me[0].get(k) for k in ("getMenu", "getIcon", "getTimedAction", "getOpenWindow", "getCustomSubmenu", "getCustomFunction", "getExtraParam", "getAllowDistance", "getTime")],
           ["s:ZzMenu", "s:Zz_Icon", "s:ZzAction", "s:ZzWin", "s:ZzSub", "s:Zz.fn", "s:zz", "b:true", "n:12"])
    expect("menu second", [me[1].get(k) for k in ("getMenu", "getAllowDistance", "getTime")], ["s:ZzMenu2", "b:true", "n:5"])
    expect("menu third", [me[2].get(k) for k in ("getMenu", "getAllowDistance", "getTime")], [None, "b:false", "n:5"])
    expect("menu word", comp(r["ZzMenuDistanceWord"], "ContextMenuConfig")["entries"][0]["getAllowDistance"], "b:false")
    expect("menu entry-level keys ignored", comp(r["ZzMenuValues"], "ContextMenuConfig")["entries"], [])
    expect("menu repeat", [e["getMenu"] for e in comp(r["ZzMenuRepeat"], "ContextMenuConfig")["entries"]], ["s:ZzFirst", "s:ZzSecond"])
    expect("menu unknown block", len(comp(r["ZzMenuUnknownBlock"], "ContextMenuConfig")["entries"]), 1)


def check_skins(run):
    recipes = sm.recipe_name_table(cs.MEDIA)
    scripts = sm.load_skins(cs.MEDIA / "scripts", recipes, mod_dirs=[MOD])
    print("skin scripts (with the mod):", {n: (len(s.imports), len(s.entities), len(s.styles), len(s.colors)) for n, s in scripts.items() if n.startswith("Zz") or n == "default"})
    cs.check_skin_lines(Path(run), scripts, subset=True)
    cs.check_styles(Path(run), scripts, subset=True)
    global total, failed
    total += cs.total
    failed += cs.failed
    # a skin in another module is not a skin
    other = lines_of(run).get("ZzSkinOther")
    expect("other module: no skin", other["extra"] if other else None, {"noSkin": True})
    expect("other module: skin script exists", other is not None, True)


def check_skin_faults(run):
    names = set(lines_of(run))
    expect("skin faults: the good skin loads and the world starts", "ZzSkinOk" in names, True)
    for bad in ("ZzSkinBadComponent", "ZzSkinBadColor", "ZzSkinDefaultEntity", "ZzSkinDotStyle", "ZzSkinDefaultStyle",
                "ZzSkinBadOrder", "ZzSkinSecondBodyBad"):
        expect(f"skin fault {bad} removes the skin", bad in names, False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--entities", required=True)
    ap.add_argument("--skins")
    ap.add_argument("--skin-faults")
    args = ap.parse_args()
    check_entities(args.entities)
    if args.skins:
        check_skins(args.skins)
    if args.skin_faults:
        check_skin_faults(args.skin_faults)
    print(f"{total} expectations, {failed} differences")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
