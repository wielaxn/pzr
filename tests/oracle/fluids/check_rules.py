#!/usr/bin/env python3
"""Recompute fluid and energy definition values of spec/data/fluids.md from the install's scripts and compare them
with the newest golden fluids_dump run. Evidence tool for the spec writer (no game code). Python 3.11+, stdlib only.

    python3 tests/oracle/fluids/check_rules.py
"""
import collections
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "craft_recipes"))
import pzscript  # noqa: E402
from check_rules import hash_order, murmur64a  # noqa: E402

CATEGORIES = ["Beverage", "Alcoholic", "Hazardous", "Medical", "Industrial", "Colors", "Dyes", "HairDyes", "Paint",
              "Fuel", "Poisons", "Water"]
BUILT_IN = ["Water", "Petrol", "RubbingAlcohol", "TaintedWater", "Beer", "Whiskey", "SodaPop", "Coffee", "Tea", "Wine",
            "Bleach", "Blood", "Honey", "Mead", "Acid", "SpiffoJuice", "SecretFlavoring", "CarbonatedWater", "CowMilk",
            "SheepMilk", "CleaningLiquid", "AnimalBlood", "AnimalGrease", "Dye", "HairDye", "Paint", "PoisonWeak",
            "PoisonNormal", "PoisonStrong", "PoisonPotent", "AnimalMilk"]
POISON_INFO_CLASS = "zombie.entity.components.fluids.PoisonInfo"   # fixed class text, as the golden shows it
FILTER_PREFIX = "zombie.entity.components.fluids.FluidFilter@ADDR"   # fixed text before the filter's contents
SCALED = {"fatiguechange", "hungerchange", "stresschange", "thirstchange"}


def f32(text):
    return struct.unpack("<f", struct.pack("<f", float(text)))[0]


def main():
    gdir = sorted(p for p in (ROOT / ".local/golden/fluids_dump").glob("2*") if (p / "snapshots.jsonl").exists())[-1]
    rows = [json.loads(l) for l in open(gdir / "snapshots.jsonl")]
    scripts = {r["name"]: r for r in rows if r["kind"] == "fluid_script"}
    fluids = {r["name"]: r for r in rows if r["kind"] == "fluid"}
    energies = {r["name"]: r for r in rows if r["kind"] == "energy_script"}
    tr_dir = ROOT / ".local/oracle-install/media/lua/shared/Translate/EN"
    fluid_text = json.load(open(tr_dir / "Fluids.json", encoding="utf-8"))
    entity_text = json.load(open(tr_dir / "Entity.json", encoding="utf-8"))
    blocks, energy_blocks, names, energy_names = {}, {}, [], []
    for _, path in pzscript.script_files(ROOT / ".local/oracle-install/media/scripts"):
        for module in pzscript.parse_file(open(path, encoding="latin-1").read()):
            for b in module.children:
                if b.kind == "fluid":
                    blocks.setdefault(b.name, []).append(b)
                    names += [b.name] if b.name not in names else []
                if b.kind == "energy":
                    energy_blocks.setdefault(b.name, []).append(b)
                    energy_names += [b.name] if b.name not in energy_names else []
    problems = collections.Counter()
    colour_text = {}

    def expect(kind, name, prop, want, got):
        if want != got:
            problems[f"{kind} {prop}"] += 1
            if problems[f"{kind} {prop}"] <= 2:
                print("DIFF", kind, name, prop, "want", want, "golden", got)

    for i, name in enumerate(hash_order(names), 1):
        expect("fluid_script", name, "order", i, scripts[name]["order"])
        expect("fluid", name, "order", i, fluids[name]["order"])
    for i, name in enumerate(hash_order(energy_names), 1):
        expect("energy_script", name, "order", i, energies[name]["order"])
    for name, defs in blocks.items():
        s, f = scripts[name]["props"], fluids[name]["props"]
        keys, cats, props, poison = {}, [], {}, {}
        for b in defs:
            keys.update({k.strip().lower(): v.strip() for k, v in b.entries if v and v.strip() and k.strip()})
            for c in b.children:
                kind = c.kind.lower()
                if kind == "categories":
                    cats += [k.strip() for k, v in c.entries if v is None and k.strip()]
                elif kind == "properties":
                    props.update({k.strip().lower(): v.strip() for k, v in c.entries if v and v.strip()})
                elif kind == "poison":
                    poison.update({k.strip().lower(): v.strip() for k, v in c.entries if v and v.strip()})
        built_in = next((t for t in BUILT_IN if t.lower() == name.lower()), None)
        expect("fluid_script", name, "getFluidType", "o:" + (built_in or "Modded"), s.get("getFluidType"))
        expect("fluid_script", name, "getFluidTypeString", None if built_in else "s:" + name, s.get("getFluidTypeString"))
        expect("fluid", name, "getFluidTypeString", "s:" + (built_in or name), f.get("getFluidTypeString"))
        want_cats = "o:[" + ", ".join(c for c in CATEGORIES if c in cats) + "]"
        expect("fluid_script", name, "getCategories", want_cats, s.get("getCategories"))
        expect("fluid", name, "getCategories", want_cats, f.get("getCategories"))
        dn = fluid_text.get(keys.get("displayname"), keys.get("displayname", "Fluid"))
        expect("fluid_script", name, "getDisplayName", "s:" + dn, s.get("getDisplayName"))
        expect("fluid", name, "getTranslatedName", "s:" + dn, f.get("getTranslatedName"))
        expect("fluid", name, "getTranslatedNameLower", "s:" + dn.lower(), f.get("getTranslatedNameLower"))
        ref = keys.get("colorreference")
        if ref:
            colour_text.setdefault(ref, set()).add(s["getColor"])
        expect("fluid", name, "getColor", s.get("getColor"), f.get("getColor"))
        for key in ("fatiguechange", "hungerchange", "stresschange", "thirstchange", "unhappychange", "calories",
                    "carbohydrates", "lipids", "proteins", "alcohol", "flureduction", "painreduction",
                    "endurancechange", "foodsicknesschange"):
            getter = next(g for g in s if g.lower() == "get" + key)
            v = f32(props.get(key, "0"))
            if key in SCALED:
                v = f32(v / 100.0)
            if key == "foodsicknesschange":
                v = float(int(v))
            expect("fluid_script", name, getter, v, float(s[getter][2:]))
            if f.get("getProperties"):
                expect("fluid", name, "getProperties." + getter, v, float(f["getProperties"]["props"][getter][2:]))
        has_props = any(f32(props.get(k, "0")) != 0.0 for k in props)
        expect("fluid_script", name, "hasPropertiesSet", "b:" + str(has_props).lower(), s.get("hasPropertiesSet"))
        expect("fluid", name, "has getProperties", has_props, "getProperties" in f)
        effect = poison.get("maxeffect", "None")
        expect("fluid_script", name, "getPoisonMaxEffect", "o:" + effect, s.get("getPoisonMaxEffect"))
        expect("fluid_script", name, "getPoisonMinAmount", f32(poison.get("minamount", "1")), float(s["getPoisonMinAmount"][2:]))
        expect("fluid_script", name, "getPoisonDiluteRatio", f32(poison.get("diluteratio", "0")), float(s["getPoisonDiluteRatio"][2:]))
        expect("fluid", name, "isPoisonous", "b:" + str(effect != "None").lower(), f.get("isPoisonous"))
        expect("fluid", name, "getDisplayName", s.get("getDisplayName"), f.get("getDisplayName"))
        expect("fluid", name, "getScript", "o:Script:Base." + name, f.get("getScript"))
        want_info = {"class": POISON_INFO_CLASS, "props": {"getFluid": "o:Fluid:" + name}} if effect != "None" else None
        expect("fluid", name, "getPoisonInfo", want_info, f.get("getPoisonInfo"))
        if f.get("getProperties"):
            level = {"None": 0, "Mild": 1, "Medium": 2, "Severe": 3, "Extreme": 4, "Deadly": 100}[effect]
            expect("fluid", name, "getProperties.getPoison", float(7 * level),
                   float(f["getProperties"]["props"]["getPoison"][2:]))
        for list_key, getter in (("blendwhitelist", "getBlendWhitelist"), ("blendblacklist", "getBlendBlackList")):
            child = next((c for b in defs for c in b.children if c.kind.lower() == list_key), None)
            got = s.get(getter)
            if child is None:
                expect("fluid_script", name, getter, None, got)
                continue
            fcats = [k.strip() for c in child.children if c.kind.lower() == "categories" for k, v in c.entries if v is None]
            fnames = [k.strip() for c in child.children if c.kind.lower() == "fluids" for k, v in c.entries if v is None]
            built = [t for t in BUILT_IN if t in fnames]
            if not fcats and not fnames:
                text = FILTER_PREFIX + "{EMPTY_FILTER}"
            else:
                text = (FILTER_PREFIX + "{<cats=[" + ", ".join(c for c in CATEGORIES if c in fcats) + "]><fluids=["
                        + ", ".join(built) + "]><strings=" + str(len(fnames)) + ">}")
            expect("fluid_script", name, getter + ".getFilter", text, got["props"]["getFilter"][2:])
        version = float(murmur64a(("Base." + name + "".join(scripts[name]["bodies"])).encode("utf-8")))
        expect("fluid_script", name, "getScriptVersion", version, float(s["getScriptVersion"][2:]))
    for ref, texts in colour_text.items():
        if len(texts) != 1:
            problems["colour name gives two texts"] += 1
    for name, defs in energy_blocks.items():
        e = energies[name]["props"]
        keys = {}
        for b in defs:
            keys.update({k.strip().lower(): v.strip() for k, v in b.entries if v and v.strip() and k.strip()})
        dn = entity_text.get(keys.get("displayname"), keys.get("displayname"))
        expect("energy_script", name, "getDisplayName", "s:" + dn, e.get("getDisplayName"))
        version = float(murmur64a(("Base." + name + "".join(energies[name]["bodies"])).encode("utf-8")))
        expect("energy_script", name, "getScriptVersion", version, float(e["getScriptVersion"][2:]))
        rgb = keys["color"].split(":")
        expect("energy_script", name, "getColor", "o:Color (" + ",".join(rgb) + ",1.0)",
               e.get("getColor"))
    print(f"fluids {len(blocks)}, energies {len(energy_blocks)}, colour names {len(colour_text)}; golden {gdir.name}")
    print("differences:", dict(problems) or "none")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
