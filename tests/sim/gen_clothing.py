#!/usr/bin/env python3
"""Writes tests/sim/cases/clothing/*.jsonl for spec/sim/clothing.md (wearing, protection per body part, condition, holes, patches, weight).
Run: python3 tests/sim/gen_clothing.py. Deterministic; the output is committed. Item lists are chosen from the item scripts of the install (class A)
in .local/golden/items_dump; each case carries a `params` object the checker reads (the runner ignores it)."""
import json, re, glob
from pathlib import Path
from gen_items import call, ref, n

OUT = Path(__file__).resolve().parent / "cases" / "clothing"
FMT = "pzr-sim-scenario/1"
PARTS = 18                          # body part indexes 0 to 16 and 17 (the back)
KINDS = (("bite", True, False), ("scratch", False, False), ("bullet", False, True))
ROOT = Path(__file__).resolve().parents[2]


def case(cid, rule, steps, params, tier="exact"):
    return {"format": FMT, "id": cid, "area": "clothing", "rule": rule, "tier": tier, "note": "", "params": params, "steps": steps}


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def script_lines():
    """{full: {lowercase key: text}} of the clothing items, from the newest item dump (class B of the install's item scripts)."""
    dump = sorted(glob.glob(str(ROOT / ".local" / "golden" / "items_dump" / "2*" / "snapshots.jsonl")))[-1]
    out = {}
    for line in open(dump):
        x = json.loads(line)
        t = {}
        for ln in x.get("script", []):
            m = re.match(r"\s*(\w+)\s*=\s*([^,]+),?", ln)
            if m:
                t[m.group(1).lower()] = m.group(2).strip()
        if t.get("itemtype", "").endswith("clothing") and "bodylocation" in t:
            out[x["full"]] = t
    return out


def wear_steps(fulls, name_prefix="it"):
    """Make each item, put it in the inventory and wear it, in order. Names it0, it1, ..."""
    steps = []
    for i, full in enumerate(fulls):
        nm = f"{name_prefix}{i}"
        steps += [call("@", "instanceItem", [full], as_=nm), call("inventory", "AddItem", [ref(nm)]), call(nm, "getBodyLocation", as_=f"loc{i}"),
                  call("player", "setWornItem", [ref(f"loc{i}"), ref(nm)])]
    return steps


def read_defense(bullet_parts=()):
    """Protection readings: bite and scratch at all parts, bullet at the listed parts (the order of reads is bite 0..17, scratch 0..17, bullet at the listed parts)."""
    reads = [call("player", "getBodyPartClothingDefense", [part, bite, False], read=True) for bite in (True, False) for part in range(PARTS)]
    return reads + [call("player", "getBodyPartClothingDefense", [part, False, True], read=True) for part in bullet_parts]


def signature(t):
    return (t.get("bloodlocation", ""), t.get("bitedefense", "0"), t.get("scratchdefense", "0"), t.get("bulletdefense", "0"), t.get("neckprotectionmodifier", "1"), t.get("conditionmax", "10"))


def pick_items(lines):
    """One item per distinct signature of protection data, plus 40 items without protection (every ninth), sorted by name."""
    seen, picked = {}, []
    for full in sorted(lines):
        t = lines[full]
        prot = any(float(t.get(k, 0) or 0) > 0 for k in ("bitedefense", "scratchdefense", "bulletdefense"))
        if prot:
            seen.setdefault(signature(t), full)
    picked = sorted(seen.values())
    plain = [f for f in sorted(lines) if not any(float(lines[f].get(k, 0) or 0) > 0 for k in ("bitedefense", "scratchdefense", "bulletdefense"))]
    return picked + plain[::max(1, len(plain) // 40)][:40]


def defense_cases(lines):
    out = []
    for full in pick_items(lines):
        short = full[5:].lower()
        steps = wear_steps([full]) + read_defense(range(PARTS)) + [call("it0", "getNbrOfCoveredParts", read=True), call("it0", "getConditionMax", read=True)]
        out.append(case(f"clothing.defense.{short}", "D1", steps, {"items": [full]}))
    return write("defense.jsonl", out)


CONDITION_ITEMS = ("Base.Shoes_HideBoots", "Base.Jacket_Leather", "Base.Cuirass_Metal", "Base.Hat_HockeyHelmet", "Base.Gloves_BoxingRed", "Base.Hat_GasMask")


def condition_cases():
    out = []
    cond_max = {"Base.Shoes_HideBoots": 30, "Base.Jacket_Leather": 10, "Base.Cuirass_Metal": 5, "Base.Hat_HockeyHelmet": 10, "Base.Gloves_BoxingRed": 10, "Base.Hat_GasMask": 3}
    for full in CONDITION_ITEMS:
        for c in sorted(set(list(range(0, min(cond_max[full], 6) + 1)) + [cond_max[full] // 2, cond_max[full] - 1, cond_max[full], cond_max[full] + 3, -2])):
            steps = wear_steps([full]) + [call("it0", "setCondition", [c])] + read_defense(range(PARTS)) + [call("it0", "getCondition", read=True), call("it0", "getCurrentCondition", read=True)]
            out.append(case(f"clothing.condition.{full[5:].lower()}.{n(c)}", "D4", steps, {"items": [full], "condition": c}))
    return write("condition.jsonl", out)


LAYER_ITEMS = ["Base.Tshirt_Sport", "Base.Shirt_Denim", "Base.Jacket_Padded", "Base.Jacket_Leather", "Base.Vest_Hunting_Grey", "Base.Cuirass_Metal", "Base.Hat_HockeyHelmet",
               "Base.Hat_GasMask", "Base.Hat_BalaclavaFull", "Base.IceHockeyNeckGuard", "Base.Gorget_Rag", "Base.ThighProtective_R", "Base.Trousers_Denim", "Base.Shoes_HideBoots",
               "Base.Gloves_LeatherGlovesBrown", "Base.Gloves_IceHockeyGloves_White", "Base.Apron_Garbage", "Base.Hat_WinterHat", "Base.JacketLong_Black", "Base.Shoulderpad_Wood_R",
               "Base.Vambrace_FullMetal_Right", "Base.Codpiece_Metal", "Base.HazmatSuit", "Base.Hat_FootballHelmet", "Base.Jacket_ArmyCamoDesertNew", "Base.ThighBodyArmour_L_SWAT",
               "Base.Shinpad_R_Rigid", "Base.Shorts_ShortSport"]


def layer_cases():
    out = []
    for i, a in enumerate(LAYER_ITEMS):
        for j, b in enumerate(LAYER_ITEMS[i + 1:]):
            if (i + j) % 3:
                continue
            steps = wear_steps([a, b]) + [call("player", "getWornItems", as_="worn"), call("worn", "size", read=True)] + read_defense()
            out.append(case(f"clothing.layers.{a[5:].lower()}.{b[5:].lower()}", "D3", steps, {"items": [a, b]}))
    return write("layers.jsonl", out)


BLOOD_PART_NAMES = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R",
                    "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "Back"]
HOLE_ITEMS = ["Base.Jacket_Padded", "Base.JacketLong_Black", "Base.Shoes_HideBoots", "Base.IceHockeyNeckGuard", "Base.Tshirt_Sport", "Base.Hat_HockeyHelmet", "Base.Gloves_BoxingRed",
              "Base.Trousers_Denim"]


def hole_cases():
    out = []
    for full in HOLE_ITEMS:
        for pi, part in enumerate(BLOOD_PART_NAMES):
            steps = wear_steps([full]) + [call("player", "addHole", [{"enum": f"BloodBodyPartType.{part}"}], read=True), call("it0", "getHolesNumber", read=True),
                                          call("it0", "getCondition", read=True), call("it0", "getCondLossPerHole", read=True)] + read_defense()
            out.append(case(f"clothing.hole.{full[5:].lower()}.{part.lower()}", "C1", steps, {"items": [full], "hole_part": pi}))
    return write("holes.jsonl", out)


PATCH_FABRICS = ["Base.RippedSheets", "Base.DenimStrips", "Base.LeatherStrips"]


def patch_cases():
    out = []
    for full in ("Base.Jacket_Padded", "Base.Tshirt_Sport", "Base.Shoes_Black"):
        part = {"Base.Shoes_Black": "Foot_L"}.get(full, "Torso_Upper")
        pi = BLOOD_PART_NAMES.index(part)
        for fab in PATCH_FABRICS:
            for with_hole in (True, False):
                steps = wear_steps([full])
                if with_hole:
                    steps.append(call("player", "addHole", [{"enum": f"BloodBodyPartType.{part}"}]))
                steps += [call("@", "instanceItem", [fab], as_="fab"),
                          call("it0", "addPatch", [ref("player"), {"enum": f"BloodBodyPartType.{part}"}, ref("fab")]),
                          call("it0", "getHolesNumber", read=True), call("it0", "getPatchesNumber", read=True), call("it0", "getCondition", read=True)] + read_defense()
                out.append(case(f"clothing.patch.{full[5:].lower()}.{fab[5:].lower()}.{'hole' if with_hole else 'nohole'}", "C2", steps,
                                {"items": [full], "fabric": fab, "part": pi, "with_hole": with_hole}))
    return write("patches.jsonl", out)


def write_all():
    """All families in one file under .local/scratch (not committed), for one server session (run id clo_cases)."""
    allc = []
    for name in ("defense.jsonl", "condition.jsonl", "layers.jsonl", "holes.jsonl", "patches.jsonl"):
        allc += [json.loads(l) for l in (OUT / name).read_text().splitlines()]
    path = ROOT / ".local" / "scratch" / "clothing_all.jsonl"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in allc))
    return len(allc)


if __name__ == "__main__":
    L = script_lines()
    print("defense", defense_cases(L), "condition", condition_cases(), "layers", layer_cases(), "holes", hole_cases(), "patches", patch_cases(), "all", write_all())
