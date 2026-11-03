#!/usr/bin/env python3
"""Check the rules of the evolved recipe, fixing, timed action, model and sound specs against explore runs of
experiments E24 to E28 (invented scripts in tests/oracle/script_kinds/scripts). Evidence tool for the spec writer.

    python3 tests/oracle/script_kinds/check_experiments.py --e24 RUN_DIR --e25 RUN_DIR --e26 RUN_DIR --e27 RUN_DIR --e28 RUN_DIR

Each RUN_DIR is a golden/explore run made with probes/scripts.lua (see README.md). Prints one line per failed
expectation and a count; exit status 0 when all hold.
"""
import argparse
import json
import sys
from pathlib import Path


def lines_of(run_dir):
    out = {}
    for text in (Path(run_dir) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") == "out" and row["text"].startswith("{"):
            line = json.loads(row["text"])
            out[line["name"]] = line
    return out


def items_of(line):
    return {i.split("|")[0]: (i.split("|")[1], i.split("|")[2]) for i in line["extra"]["items"]}


class Checker:
    def __init__(self):
        self.failed = 0
        self.total = 0

    def expect(self, label, got, want):
        self.total += 1
        if got != want:
            self.failed += 1
            print(f"FAIL {label}: got {got!r}, want {want!r}")


def e24(c, run):
    r = lines_of(run)
    p = lambda name, getter: r[name]["props"].get(getter)  # noqa: E731
    for gone in ("ZzEvoBadMax", "ZzEvoBadWater", "ZzEvoDisabled"):
        c.expect(f"E24 {gone} absent", gone in r, False)
    c.expect("E24 Zzevolvedrecipez name", "Zzz" in r, True)
    c.expect("E24 lower case keys ignored", (p("ZzEvoLowerKeys", "getBaseItem"), p("ZzEvoLowerKeys", "getMaxItems"),
                                              p("ZzEvoLowerKeys", "isCookable"), p("ZzEvoLowerKeys", "getName")),
             (None, "n:0", "b:false", "s:ZzEvoLowerKeys"))
    c.expect("E24 translated name", p("ZzEvoFull", "getName"), "s:Add Timer to Bomb")
    c.expect("E24 untranslated spaced name", p("ZzEvoMixedTemplate", "getName"), "s:Add Timer To Bomb")
    c.expect("E24 Cookable any value", [p(n, "isCookable") for n in ("ZzEvoFull", "ZzEvoUnknownKey", "ZzEvoCookableWord")],
             ["b:true"] * 3)
    c.expect("E24 bool words", (p("ZzEvoBadBool", "isHidden"), p("ZzEvoFull", "isHidden")), ("b:false", "b:true"))
    c.expect("E24 merge", (p("ZzEvoMerge", "getMaxItems"), p("ZzEvoMerge", "getName"), p("ZzEvoMerge", "getMinimumWater"),
                           p("ZzEvoMerge", "isCookable"), p("ZzEvoMerge", "getFullResultItem")),
             ("n:5", "s:Zz Second Name", "n:0.25", "b:true", "s:Base.ZzEvoResult2"))
    c.expect("E24 repeated key", (p("ZzEvoRepeatKey", "getBaseItem"), p("ZzEvoRepeatKey", "getMaxItems")), ("s:Base.Pot", "n:7"))
    c.expect("E24 no comma", (p("ZzEvoNoComma", "getResultItem"), p("ZzEvoNoComma", "getMaxItems")), ("s:ZzEvoResult", "n:3"))
    c.expect("E24 result item module", (p("ZzEvoModulesResult", "getFullResultItem"), p("ZzEvoModulesResult", "getResultItem")),
             ("s:ZzMod.ZzEvoResult", "s:ZzEvoResult"))
    c.expect("E24 no result", "getResultItem" in r["ZzEvoNoResult"]["props"], False)
    c.expect("E24 blank sound", "getAddIngredientSound" in r["ZzEvoSoundBlank"]["props"], False)
    c.expect("E24 sound", p("ZzEvoFull", "getAddIngredientSound"), "s:ZzSound")
    tpl = items_of(r["ZzEvoFull"])
    c.expect("E24 template route", sorted(tpl),
             ["Base.ZzFoodNoUse", "Base.ZzFoodTail", "Base.ZzFoodTemplateCase", "ZzMod.ZzFoodA"])
    c.expect("E24 uses", (tpl["Base.ZzFoodTail"], tpl["ZzMod.ZzFoodA"], tpl["Base.ZzFoodNoUse"], tpl["Base.ZzFoodTemplateCase"]),
             (("6", "0"), ("77", "0"), ("0", "0"), ("4", "0")))
    c.expect("E24 same template, lower case", items_of(r["ZzEvoMixedTemplate"]), tpl)
    nt = items_of(r["ZzEvoNoTemplate"])
    c.expect("E24 name route", (nt["Base.ZzFoodTail"], nt["Base.ZzFoodA"], nt["ZzMod.ZzFoodM"]),
             (("-1", "0"), ("11", "0"), ("4", "0")))
    c.expect("E24 merged key order", items_of(r["ZzEvoMerge"]), {"Base.ZzFoodA": ("12", "0")})
    c.expect("E24 other module recipe", sorted(items_of(r["ZzModEvo"])), ["ZzMod.ZzFoodA", "ZzMod.ZzFoodM"])
    c.expect("E24 module recipe full type", p("ZzModEvo", "getScriptObjectFullType"), "s:ZzMod.ZzModEvo")
    for stock, want in (("RicePot", "2"), ("PastaPan", "3"), ("Roasted Vegetables", "4"), ("Stir fry", "4")):
        c.expect(f"E24 rename reaches {stock}", items_of(r[stock]).get("Base.ZzFoodRename", ("", ""))[0], want)
    for name in ("RicePan", "PastaPot", "Stir fry Forged", "Stir fry Griddle Pan"):
        c.expect(f"E24 rename reaches {name}", "Base.ZzFoodRename" in items_of(r[name]), True)
    for gone in ("Base.ZzFoodBadUse", "Base.ZzFoodEmptyUse", "Base.ZzFoodCookedFirst", "Base.ZzFoodSpaces"):
        c.expect(f"E24 item {gone} removed", gone in {i for line in r.values() for i in items_of(line)}, False)
    lookup = r["ZzEvoFull"]["extra"]["lookup"]
    c.expect("E24 cooked lookup", lookup["base_cooked"], "ZzEvoFull;ZzEvoBadBool")


def e25(c, run):
    r = lines_of(run)
    names = lambda f: [x["props"]["getFixerName"][2:] for x in r[f]["props"]["getFixers"]]  # noqa: E731
    for gone in ("Zz Fix BadSkill", "Zz Fix BadSkillLevel", "Zz Fix BadUses", "Zz Fix BadGlobal", "Zz Fix BadModifier",
                 "Zz Fix SpacedEq"):
        c.expect(f"E25 {gone} absent", gone in r, False)
    c.expect("E25 name", "Zzz" in r, True)
    full = r["Zz Fix Full"]["props"]
    c.expect("E25 full required", full["getRequiredItem"], ["s:Base.Axe", "s:Base.HandAxe", "s:Base.Crowbar"])
    c.expect("E25 full fixers", names("Zz Fix Full"), ["Base.Hammer", "Base.Nails", "Base.Screws", "Base.Tape", "Base.Glue"])
    c.expect("E25 full uses", [x["props"]["getNumberOfUse"] for x in full["getFixers"]], ["n:1", "n:3", "n:1", "n:2", "n:1"])
    c.expect("E25 skills", [(s["props"]["getSkillName"], s["props"]["getSkillLevel"])
                            for s in full["getFixers"][0]["props"]["getFixerSkills"]],
             [("s:Woodwork", "n:2"), ("s:Mechanics", "n:1")])
    c.expect("E25 no skills without semicolon", "getFixerSkills" in full["getFixers"][2]["props"], False)
    c.expect("E25 empty skill list", r["Zz Fix EmptyParts"]["props"]["getFixers"][0]["props"]["getFixerSkills"], [])
    c.expect("E25 global", (full["getGlobalItem"]["props"]["getFixerName"], full["getConditionModifier"]), ("s:Base.DuctTape", "n:0.5"))
    g = r["Zz Fix Global"]["props"]
    c.expect("E25 global replaced", (g["getGlobalItem"]["props"]["getFixerName"], g["getGlobalItem"]["props"]["getNumberOfUse"],
                                      g["getConditionModifier"]), ("s:Base.Glue", "n:3", "n:1.25"))
    c.expect("E25 merge", (r["Zz Fix Merge"]["props"]["getRequiredItem"], names("Zz Fix Merge"),
                           r["Zz Fix Merge"]["props"]["getConditionModifier"]),
             (["s:Base.Axe", "s:Base.HandAxe"], ["Base.Hammer", "Base.Nails"], "n:3"))
    c.expect("E25 across files", (r["Zz Fix Plain"]["props"]["getRequiredItem"], names("Zz Fix Plain"),
                                  r["Zz Fix Plain"]["props"]["getConditionModifier"]),
             (["s:Base.Axe", "s:Base.HandAxe"], ["Base.Hammer", "Base.Nails"], "n:0.75"))
    c.expect("E25 disabled still listed", "Zz Fix Disabled" in r, True)
    c.expect("E25 duplicate fixers", names("Zz Fix DupFixer"), ["Base.Hammer", "Base.Hammer"])
    c.expect("E25 negative", (r["Zz Fix Negative"]["props"]["getFixers"][0]["props"]["getNumberOfUse"],
                              r["Zz Fix Negative"]["props"]["getFixers"][0]["props"]["getFixerSkills"][0]["props"]["getSkillLevel"]),
             ("n:-2", "n:-1"))
    c.expect("E25 second equals", r["Zz Fix Equals2"]["props"]["getFixers"][0]["props"]["getFixerSkills"][0]["props"]["getSkillLevel"], "n:2")
    c.expect("E25 unknown names accepted", (names("Zz Fix NoItemExists"), r["Zz Fix NoItemExists"]["extra"]["fixes"]),
             (["Base.ZzNoSuchFixer"], ["Base.ZzNoSuchItem=NOITEM"]))
    c.expect("E25 no comma", (r["Zz Fix NoComma"]["props"]["getRequiredItem"], names("Zz Fix NoComma")), (["s:Base.Axe"], ["Base.Hammer"]))
    fixes = {x.split("=")[0]: x.split("=")[1].split(";") for x in r["Zz Fix Full"]["extra"]["fixes"]}
    c.expect("E25 getFixes counts", [len(fixes[i]) for i in ("Base.Axe", "Base.HandAxe", "Base.Crowbar")], [14, 4, 3])


def e26(c, run):
    r = lines_of(run)
    p = lambda name, getter: r[name]["props"].get(getter)  # noqa: E731
    for gone in ("ZzTaBadMetabolics", "ZzTaBadTime", "ZzTaBadSoundTime", "ZzTaBadFloat", "ZzTaFloatTime", "ZzTaDisabled"):
        c.expect(f"E26 {gone} absent", gone in r, False)
    c.expect("E26 defaults", [p("ZzTaEmpty", g) for g in ("getMetabolics", "getTime", "isFaceObject", "isCantSit", "getSoundTime", "hasMuscleStrain")],
             ["o:Default", "n:-1", "b:false", "b:false", "o:action_start", "b:false"])
    c.expect("E26 upper case keys", [p("ZzTaUpperKeys", g) for g in ("getMetabolics", "getTime", "isFaceObject", "getActionAnim", "getSound")],
             ["o:HeavyWork", "n:5", "b:true", "s:ZzUpper", "s:ZzS"])
    c.expect("E26 merge", [p("ZzTaMerge", g) for g in ("getMetabolics", "getTime", "getProp1", "getProp2", "getActionAnim", "isFaceObject", "getSound")],
             ["o:LightWork", "n:20", "s:Base.Axe", "s:Base.Hammer", "s:ZzSecond", "b:false", "s:ZzThird"])
    c.expect("E26 later file", p("ZzTaFull", "getTime"), "n:99")
    c.expect("E26 bool words", (p("ZzTaBoolWords", "isFaceObject"), p("ZzTaBoolWords", "isCantSit")), ("b:true", "b:false"))
    c.expect("E26 strain", {n: p(n, "hasMuscleStrain") for n in (
        "ZzTaFull", "ZzTaUnknownPart", "ZzTaOnlyUnknownPart", "ZzTaStrainCase", "ZzTaStrainPartsReplace", "ZzTaUnknownSkill",
        "ZzTaStrainNoFactor", "ZzTaStrainZeroFactor", "ZzTaStrainNegative", "ZzTaStrainNoParts")},
        {"ZzTaFull": "b:true", "ZzTaUnknownPart": "b:true", "ZzTaOnlyUnknownPart": "b:true", "ZzTaStrainCase": "b:true",
         "ZzTaStrainPartsReplace": "b:true", "ZzTaUnknownSkill": "b:true", "ZzTaStrainNoFactor": "b:false",
         "ZzTaStrainZeroFactor": "b:false", "ZzTaStrainNegative": "b:false", "ZzTaStrainNoParts": "b:false"})
    c.expect("E26 sound times", (p("ZzTaFull", "getSoundTime"), p("ZzTaSoundTimeStart", "getSoundTime")), ("o:animation_event", "o:animation_start"))
    c.expect("E26 metabolics MAX", p("ZzTaMetaMax", "getMetabolics"), "o:MAX")
    c.expect("E26 repeat, space, negative", (p("ZzTaRepeat", "getTime"), p("ZzTaSpaceTime", "getTime"), p("ZzTaNegTime", "getTime")),
             ("n:2", "n:7", "n:-5"))
    c.expect("E26 equals in value", p("ZzTaEquals", "getProp1"), "s:a=b")
    c.expect("E26 blank value", ("getProp1" in r["ZzTaBlankValue"]["props"], p("ZzTaBlankValue", "getActionAnim")), (False, "s:ZzBlank"))
    c.expect("E26 no comma", (p("ZzTaNoComma", "getActionAnim"), p("ZzTaNoComma", "getTime")), ("s:ZzNoComma", "n:-1"))
    c.expect("E26 tag case", ("Zztimedactionz" in r), True)
    c.expect("E26 anim variable", (p("ZzTaFull", "getAnimVarKey"), p("ZzTaFull", "getAnimVarVal"), p("ZzTaFull", "getCompletionSound")),
             ("s:ZzKey", "s:ZzVal", "s:ZzDone"))


def e27(c, run):
    r = lines_of(run)
    p = lambda name, getter: r[name]["props"].get(getter)  # noqa: E731
    atts = lambda name: r[name]["extra"]["attachments"]  # noqa: E731
    for gone in ("ZzModBadScale", "ZzModBadOffset", "ZzModDoubleSpace", "ZzModTabs", "ZzModBadFloat", "ZzModAttNoId",
                 "ZzModAttEq", "ZzModDisabled"):
        c.expect(f"E27 {gone} absent", gone in r, False)
    c.expect("E27 tag text removed", "Zzz" in r, True)
    c.expect("E27 full", [p("ZzModFull", g) for g in ("getMeshName", "getTextureName", "getShaderName", "isStatic", "getFullType", "getFileName")],
             ["s:ZzMeshSecond", "s:ZzMeshSecond", "s:basicEffect", "b:true", "s:Base.null", "s:media/scripts/e27b_models_second.txt"])
    c.expect("E27 attachments merged", atts("ZzModFull"),
             ["ZzA|ZzBone|9.0000000 8.0000000 7.0000000|4.0000000 5.0000000 6.0000000|0.5000000",
              "ZzB|nil|0.0000000 0.0000000 0.0000000|0.0000000 0.0000000 0.0000000|1.0000000",
              "ZzC|nil|7.0000000 7.0000000 7.0000000|0.0000000 0.0000000 0.0000000|1.0000000"])
    c.expect("E27 texture falls back to mesh", [p(n, "getTextureName") for n in ("ZzModTextureBlank", "ZzModTextureSpaces", "ZzModLast")],
             ["s:ZzMesh2", "s:ZzMesh2", "s:ZzMeshL"])
    c.expect("E27 no mesh", ("getMeshName" in r["ZzModNoMesh"]["props"], "getTextureName" in r["ZzModNoMesh"]["props"]), (False, False))
    c.expect("E27 extra numbers", atts("ZzModExtraNumbers"), ["ZzA|nil|1.0000000 2.0000000 3.0000000|0.0000000 0.0000000 0.0000000|1.0000000"])
    c.expect("E27 bad attachment scale", atts("ZzModBadAttScale"), ["ZzA|nil|0.0000000 0.0000000 0.0000000|0.0000000 0.0000000 0.0000000|1.0000000"])
    c.expect("E27 attachment keys are case sensitive", atts("ZzModAttCase"), ["ZzA|nil|0.0000000 0.0000000 0.0000000|0.0000000 0.0000000 0.0000000|1.0000000"])
    c.expect("E27 model keys ignore case", [p("ZzModUpper", g) for g in ("getMeshName", "getTextureName", "getShaderName", "isStatic")],
             ["s:ZzMeshU", "s:ZzTexU", "s:ZzShaderU", "b:false"])
    c.expect("E27 duplicate", (p("ZzModDup", "getFullType"), p("ZzModDup", "getMeshName"), len(atts("ZzModDup")), p("ZzModDup", "getLoadedScriptBodyCount")),
             ("s:Base.null", "s:ZzMeshDupB", 2, "n:4"))
    c.expect("E27 static word", (p("ZzModStaticWord", "isStatic"), p("ZzModStaticTrue", "isStatic")), ("b:false", "b:true"))
    c.expect("E27 empty shader", p("ZzModEmptyShader", "getShaderName"), "s:basicEffect")
    c.expect("E27 repeated key", p("ZzModRepeat", "getMeshName"), "s:ZzMeshR2")
    c.expect("E27 file name", p("ZzModLast", "getFileName"), "s:media/scripts/e27_models.txt")


def e28(c, run):
    r = lines_of(run)
    g = lambda name, getter: r[name]["extra"]["gameSound"].get(getter)  # noqa: E731
    clips = lambda name: r[name]["extra"]["clips"]  # noqa: E731
    for gone in ("ZzSndBadMaster", "ZzSndBadDist", "ZzSndNoEq", "ZzSndBadVol", "ZzSndMasters3", "ZzSndDisabled"):
        c.expect(f"E28 {gone} absent", gone in r, False)
    c.expect("E28 no clip: not in the table", r["ZzSndNoClip"]["extra"], {"known": "b:false"})
    c.expect("E28 full", [g("ZzSndFull", x) for x in ("getCategory", "isLooped", "getMasterName", "getMaxDistanceOfClips")],
             ["s:ZzCat", "b:true", "s:Music", "n:40"])
    c.expect("E28 full clips", clips("ZzSndFull"), ["ZzEv1|ZzFile.ogg|0.5000000|1.5000000|2.0000000|40.0000000|true",
                                                    "ZzEv2|nil|1.0000000|1.0000000|-|-|false"])
    c.expect("E28 duplicate replaces", ([g("ZzSndDup", x) for x in ("getCategory", "isLooped")], clips("ZzSndDup")),
             (["s:General", "b:false"], ["ZzDupB|nil|1.0000000|1.0000000|-|-|false"]))
    c.expect("E28 empty value with a space", g("ZzSndEmptyValue", "getCategory"), "s:")
    c.expect("E28 case sensitive keys", (g("ZzSndUpper", "getCategory"), clips("ZzSndUpper")), ("s:General", ["nil|nil|1.0000000|1.0000000|-|-|false"]))
    c.expect("E28 bad instances ok", "ZzSndBadInst" in r, True)
    c.expect("E28 second equals dropped", clips("ZzSndEqIn"), ["ZzA|nil|1.0000000|1.0000000|-|-|false"])
    c.expect("E28 stop immediate by presence", clips("ZzSndStop"), ["ZzEv|nil|1.0000000|1.0000000|-|-|true"])
    c.expect("E28 clip entry without comma", clips("ZzSndNoComma"), ["nil|nil|1.0000000|1.0000000|-|-|false"])
    c.expect("E28 entry after clip without comma", (g("ZzSndLast", "isLooped"), clips("ZzSndLast")), ("b:false", ["ZzEvL|nil|1.0000000|1.0000000|-|-|false"]))
    c.expect("E28 masters", [g("ZzSndMasters1", "getMasterName"), g("ZzSndMasters2", "getMasterName")], ["s:Ambient", "s:VehicleEngine"])
    c.expect("E28 distances", ([g("ZzSndOnlyMin", "getMaxDistanceOfClips"), g("ZzSndOnlyMax", "getMaxDistanceOfClips")], clips("ZzSndOnlyMin"),
                               clips("ZzSndNegDist")),
             (["n:0", "n:50"], ["ZzEv|nil|1.0000000|1.0000000|5.0000000|-|false"], ["ZzEv|nil|1.0000000|1.0000000|-3.0000000|-1.0000000|false"]))
    c.expect("E28 other blocks ignored", clips("ZzSndNonClipBlock"), ["ZzEvOk|nil|1.0000000|1.0000000|-|-|false"])
    c.expect("E28 repeated key", g("ZzSndRepeatKey", "getCategory"), "s:ZzCatB")
    c.expect("E28 file only", clips("ZzSndFileOnly"), ["nil|media/sound/ZzFile.wav|1.0000000|1.0000000|-|-|false"])
    c.expect("E28 category order", r["ZzCatOrder"]["extra"]["sounds"], ["ZzSndOrderC", "ZzSndOrderB", "ZzSndOrderA"])
    c.expect("E28 category members", r["ZzCat2"]["extra"]["sounds"], ["ZzSndLast", "ZzSndNoComma"])


def e30(c, mannequin_run, timeline_run):
    m = lines_of(mannequin_run)
    p = lambda name, getter: m[name]["props"].get(getter)  # noqa: E731
    c.expect("E30 disabled mannequin absent", "ZzMqDisabled" in m, False)
    c.expect("E30 defaults", (p("ZzMqDefaults", "isFemale"), p("ZzMqDefaults", "getModelScriptName"), p("ZzMqDefaults", "getPose")),
             ("b:true", None, None))
    c.expect("E30 full", [p("ZzMqFull", g) for g in ("isFemale", "getModelScriptName", "getTexture", "getAnimSet", "getAnimState",
                                                      "getPose", "getOutfit")],
             ["b:false", "s:ZzModel", "s:ZzTex", "s:ZzSet", "s:ZzState", "s:ZzPose", "s:ZzOutfit"])
    c.expect("E30 keys ignore case", [p("ZzMqCase", g) for g in ("isFemale", "getModelScriptName", "getPose")],
             ["b:false", "s:ZzUpper", "s:ZzMixed"])
    c.expect("E30 boolean words", [p(n, "isFemale") for n in ("ZzMqBoolOne", "ZzMqBoolOneZero", "ZzMqBoolYes", "ZzMqBoolBlank",
                                                              "ZzMqBoolUpper")],
             ["b:true", "b:true", "b:false", "b:false", "b:false"])
    c.expect("E30 entry after a blank value read", p("ZzMqBoolBlank", "getModelScriptName"), "s:ZzAfterBlank")
    c.expect("E30 blank text gives none", (p("ZzMqBlankValues", "getModelScriptName"), p("ZzMqBlankValues", "getTexture")),
             (None, "s:ZzTex"))
    c.expect("E30 last entry without comma lost", (p("ZzMqNoComma", "getModelScriptName"), p("ZzMqNoComma", "getPose")),
             ("s:ZzKept", None))
    c.expect("E30 value keeps =", p("ZzMqEquals", "getModelScriptName"), "s:a=b")
    c.expect("E30 repeat resets text, keeps female", [p("ZzMqRepeat", g) for g in ("isFemale", "getModelScriptName", "getPose", "getTexture")],
             ["b:false", None, None, "s:ZzTexSecond"])
    c.expect("E30 name with spaces", (p("Zz Mq Spaced", "getName"), p("Zz Mq Spaced", "getModelScriptName")), ("s:Zz Mq Spaced", "s:ZzSp"))
    c.expect("E30 unknown key ignored", p("ZzMqUnknownKey", "getModelScriptName"), "s:ZzUk")
    c.expect("E30 mannequin list sorted ignoring case", [n for n, _ in sorted(((n, x["order"]) for n, x in m.items()), key=lambda t: t[1])],
             sorted(m, key=str.lower))
    t = lines_of(timeline_run)
    pos = lambda name: t[name]["extra"]["positions"]  # noqa: E731
    c.expect("E30 timeline keys and values", pos("ZzTl/Event/One"),
             ["ElectricityOn=2500", "Idle=7", "bad=0", "blank=0", "idle=100", "neg=-5", "spaced=42"])
    c.expect("E30 timeline repeat resets", pos("ZzTl/Event/Two"), ["other=2"])
    c.expect("E30 timeline empty and non-integer", (pos("ZzTl/Event/Empty"), pos("ZzTl/Event/Float")), ([], ["big=0", "idle=0"]))
    c.expect("E30 timeline event name", t["ZzTl/Event/One"]["props"]["getEventName"], "s:ZzTl/Event/One")


def main():
    ap = argparse.ArgumentParser()
    for n in ("e24", "e25", "e26", "e27", "e28"):
        ap.add_argument("--" + n, type=Path, required=True)
    ap.add_argument("--e30m", type=Path, default=None, help="E30 explore run with mannequin lines")
    ap.add_argument("--e30t", type=Path, default=None, help="E30 explore run with sound timeline lines")
    args = ap.parse_args()
    c = Checker()
    e24(c, args.e24)
    e25(c, args.e25)
    e26(c, args.e26)
    e27(c, args.e27)
    e28(c, args.e28)
    if args.e30m and args.e30t:
        e30(c, args.e30m, args.e30t)
    print(f"{c.total} expectations, {c.failed} failed")
    return 1 if c.failed else 0


if __name__ == "__main__":
    sys.exit(main())
