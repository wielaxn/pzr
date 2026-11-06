#!/usr/bin/env python3
"""Writes tests/sim/cases/move/*.jsonl for spec/sim/movement-combat.md (movement speed variables of a character).

Every case describes its inputs in a `desc` object (read by the model in tests/oracle/sim/model_move.py) and builds the steps
from it: wear things, set stats and body parts, call the character's update three times, read the speed variables.
Run: python3 tests/sim/gen_move.py. Deterministic; the output is committed."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

OUT = Path(__file__).resolve().parent / "cases" / "move"
UPDATES = 3                      # the first update sets the moodle levels, the second uses them, the third settles
PLAIN = "Base.Nails"             # a plain item whose weight the case sets
PLANK_WEIGHT_STEP = 0.5          # weight of one filler item inside a bag
BAGS = ["Base.Bag_ALICEpack", "Base.Bag_DuffelBag", "Base.Bag_Schoolbag", "Base.Bag_BigHikingBag", "Base.Bag_FannyPackFront",
        "Base.Bag_Satchel", "Base.Bag_ShotgunBag", "Base.Bag_MoneyBag"]
TOL = 3e-5                       # single-precision steps in the character code add up to about 1e-5; the model computes in double precision


def stat(name):
    return {"enum": f"CharacterStat.{name}"}


def part(name):
    return {"enum": f"BodyPartType.{name}"}


def case(cid, rule, desc, steps, note=""):
    return {"format": FMT, "id": cid, "area": "move", "rule": rule, "tier": "exact", "tol": TOL, "note": note, "setup": {"multiplier": 4.5, "place": "indoors"},
            "desc": desc, "steps": steps}


def wear_shoes(cond):
    steps = [call("@", "instanceItem", ["Base.Shoes_Black"], as_="shoes")]
    if cond is not None:
        steps.append(call("shoes", "setCondition", [cond]))
    steps += [call("shoes", "getBodyLocation", as_="shoes_loc"), call("player", "setWornItem", [ref("shoes_loc"), ref("shoes")]),
              call("player", "updateSpeedModifiers")]
    return steps


def wear_bag(name, fill_items):
    steps = [call("@", "instanceItem", [name], as_="bag"), call("bag", "canBeEquipped", as_="bag_loc"),
             call("player", "setWornItem", [ref("bag_loc"), ref("bag")])]
    if fill_items:
        steps += [call("bag", "getInventory", as_="bag_inv"),
                  {"op": "repeat", "n": fill_items, "steps": [call("@", "instanceItem", [PLAIN], as_="filler"),
                                                              call("filler", "setActualWeight", [PLANK_WEIGHT_STEP]),
                                                              call("bag_inv", "AddItem", [ref("filler")])]}]
    steps.append(call("player", "updateSpeedModifiers"))
    return steps


def carry(weights):
    steps = []
    for i, w in enumerate(weights):
        steps += [call("@", "instanceItem", [PLAIN], as_=f"load{i}"), call(f"load{i}", "setActualWeight", [w]),
                  call("inventory", "AddItem", [ref(f"load{i}")])]
    return steps


def injure(part_name, kind, value):
    steps = [call("player", "getBodyDamage", as_="bd"), call("bd", "getBodyPart", [part(part_name)], as_="bp")]
    setters = {"scratch": "setScratchTime", "cut": "setCutTime", "burn": "setBurnTime", "deep": "setDeepWoundTime", "bite": "setBiteTime",
               "fracture": "setFractureTime", "stitch": "setStitchTime", "pain": "setAdditionalPain", "splint": "setSplintFactor"}
    if kind in setters:
        steps.append(call("bp", setters[kind], [value]))
    elif kind == "deepflag":
        steps.append(call("bp", "setDeepWounded", [True]))
    elif kind == "glass":
        steps.append(call("bp", "setHaveGlass", [True]))
    elif kind == "bullet":
        steps.append(call("bp", "setHaveBullet", [True, 0]))
    elif kind == "bandage":
        steps.append(call("bp", "setBandaged", [True, 10.0, False, "Base.Bandage"]))
    elif kind == "splintflag":
        steps += [call("bp", "setSplint", [True, value])]
    else:
        raise ValueError(kind)
    return steps


def read_all():
    return [call("player", "calculateBaseSpeed", read=True), call("player", "getVariableFloat", ["WalkSpeed", -1.0], read=True),
            call("player", "getVariableFloat", ["RunSpeed", -1.0], read=True), call("player", "getVariableFloat", ["WalkInjury", -1.0], read=True),
            call("player", "getMoodles", as_="moodles"),
            call("moodles", "getMoodleLevel", [{"enum": "MoodleType.ENDURANCE"}], read=True),
            call("moodles", "getMoodleLevel", [{"enum": "MoodleType.HEAVY_LOAD"}], read=True),
            call("player", "getRunSpeedModifier", read=True)]


def finish(prefix_steps):
    return prefix_steps + [{"op": "repeat", "n": UPDATES, "steps": [call("player", "update")]}] + read_all()


def base_desc(**over):
    d = {"endurance": 1.0, "weights": [], "sprinting": 0, "shoes": "none", "bag": None, "fill": 0, "injuries": [], "panic": 0.0, "adrenaline": False}
    d.update(over)
    return d


def build(desc):
    steps = []
    if desc["shoes"] == "good":
        steps += wear_shoes(None)
    elif desc["shoes"] == "ruined":
        steps += wear_shoes(0)
    if desc["bag"]:
        steps += wear_bag(desc["bag"], desc["fill"])
    steps += carry(desc["weights"])
    if desc["adrenaline"]:
        steps += [call("player", "getCharacterTraits", as_="traits"), call("traits", "add", [{"enum": "CharacterTrait.ADRENALINE_JUNKIE"}])]
    if desc["sprinting"]:
        steps.append(call("player", "setPerkLevelDebug", [{"enum": "Perks.Sprinting"}, desc["sprinting"]]))
    steps.append(call("stats", "set", [stat("ENDURANCE"), desc["endurance"]]))
    if desc["panic"]:
        steps.append(call("stats", "set", [stat("PANIC"), desc["panic"]]))
    for inj in desc["injuries"]:
        steps += injure(inj[0], inj[1], inj[2] if len(inj) > 2 else None)
    return finish(steps)


def make(cid, rule, **over):
    d = base_desc(**over)
    return case(cid, rule, d, build(d))


def cases_stats():
    out = []
    for e in (1.0, 0.9, 0.76, 0.75, 0.74, 0.6, 0.51, 0.5, 0.49, 0.3, 0.26, 0.25, 0.24, 0.15, 0.11, 0.1, 0.09, 0.0):
        for shoes in ("none", "good"):
            out.append(make(f"move.speed.endurance.{n(e)}.{shoes}", "V1", endurance=e, shoes=shoes))
    return out


def cases_load():
    out = []
    for w in (0, 3, 5.9, 6, 6.1, 7.4, 7.5, 7.6, 8.9, 9, 9.1, 10.4, 10.5, 10.6, 11.9, 12, 12.1, 15, 30):
        out.append(make(f"move.speed.load.{n(w)}", "V1", weights=[w] if w else []))
    for e, w in ((0.6, 9), (0.4, 7.5), (0.2, 10.5), (0.05, 12.1)):
        out.append(make(f"move.speed.load_endurance.{n(e)}.{n(w)}", "V1", endurance=e, weights=[w], shoes="good"))
    return out


def cases_sprint():
    out = []
    for lv in range(0, 11):
        for shoes in ("none", "good"):
            out.append(make(f"move.speed.sprint.{lv}.{shoes}", "V2", sprinting=lv, shoes=shoes))
    return out


def cases_shoes():
    return [make(f"move.speed.shoes.{s}", "V3", shoes=s) for s in ("none", "good", "ruined")]


def cases_bags():
    out = []
    for bag in BAGS:
        short = bag.split("_")[1]
        for fill in (0, 4, 12):
            for shoes in ("none", "good"):
                out.append(make(f"move.speed.bag.{short}.{fill}.{shoes}", "V4", bag=bag, fill=fill, shoes=shoes))
    return out


def cases_torso():
    out = []
    for p in ("Torso_Upper", "Torso_Lower", "Head", "Neck", "Hand_L", "UpperArm_R", "ForeArm_L", "Groin"):
        for kind, v in (("scratch", 1.0), ("scratch", 3.0), ("cut", 2.0), ("burn", 1.0), ("bite", 2.0), ("deep", 1.0)):
            out.append(make(f"move.speed.injury.{p}.{kind}.{n(v)}", "V5", shoes="good", injuries=[(p, kind, v)]))
        out.append(make(f"move.speed.injury.{p}.scratch_bandaged", "V5", shoes="good", injuries=[(p, "scratch", 3.0), (p, "bandage")]))
    out.append(make("move.speed.injury.torso_all", "V5", shoes="good",
                    injuries=[("Torso_Upper", "scratch", 1.0), ("Torso_Lower", "cut", 1.0), ("Head", "burn", 1.0), ("Neck", "bite", 1.0)]))
    out.append(make("move.speed.injury.torso_all_bandaged", "V5", shoes="good",
                    injuries=[("Torso_Upper", "scratch", 1.0), ("Torso_Upper", "bandage"), ("Head", "cut", 1.0), ("Head", "bandage")]))
    return out


LEG_PARTS = ("Foot_L", "Foot_R", "LowerLeg_L", "LowerLeg_R", "UpperLeg_L", "UpperLeg_R", "Groin")
LEG_KINDS = [("scratch", 1.0), ("scratch", 2.5), ("scratch", 15.0), ("cut", 4.0), ("cut", 20.0), ("burn", 3.0), ("burn", 8.0), ("deep", 1.0),
             ("bite", 5.0), ("fracture", 5.0), ("fracture", 15.0), ("fracture", 25.0), ("stitch", 10.0), ("glass", None), ("bullet", None),
             ("deepflag", None)]


def cases_legs():
    out = []
    for p in LEG_PARTS:
        for kind, v in LEG_KINDS:
            inj = [(p, kind, v)] if v is not None else [(p, kind)]
            out.append(make(f"move.speed.leg.{p}.{kind}.{n(v) if v is not None else 'flag'}", "V6", shoes="good", injuries=inj))
        out.append(make(f"move.speed.leg.{p}.cut_bandaged", "V6", shoes="good", injuries=[(p, "cut", 20.0), (p, "bandage")]))
        out.append(make(f"move.speed.leg.{p}.fracture_splint", "V6", shoes="good",
                        injuries=[(p, "fracture", 15.0), (p, "splintflag", 5.0)]))
    out.append(make("move.speed.leg.both_feet", "V6", shoes="good", injuries=[("Foot_L", "scratch", 15.0), ("Foot_R", "scratch", 15.0)]))
    out.append(make("move.speed.leg.two_left", "V6", shoes="good", injuries=[("Foot_R", "scratch", 15.0), ("LowerLeg_R", "scratch", 15.0)]))
    out.append(make("move.speed.leg.unequal", "V6", shoes="good", injuries=[("Foot_R", "scratch", 15.0), ("Foot_L", "scratch", 5.0)]))
    out.append(make("move.speed.leg.minor_noshoes", "V6", shoes="none", injuries=[("Foot_L", "scratch", 1.0)]))
    return out


def cases_pain():
    out = []
    for p in ("UpperLeg_L", "UpperLeg_R", "Foot_L", "Torso_Upper", "Hand_R"):
        for v in (0, 10, 20, 21, 40, 80):
            out.append(make(f"move.speed.pain.{p}.{v}", "V7", shoes="good", injuries=[(p, "pain", float(v))]))
    return out


def cases_adrenaline():
    out = []
    for adr in (False, True):
        for panic in (0, 5, 7, 20, 31, 50, 66, 70, 85, 95):
            out.append(make(f"move.speed.adrenaline.{int(adr)}.{panic}", "V8", shoes="good", panic=float(panic), adrenaline=adr))
    return out


def cases_combined():
    return [
        make("move.speed.combo.1", "V9", endurance=0.4, weights=[7.5], sprinting=4, shoes="good", bag="Base.Bag_ALICEpack", fill=4,
             injuries=[("Torso_Upper", "scratch", 2.0), ("UpperLeg_L", "pain", 50.0)]),
        make("move.speed.combo.2", "V9", endurance=0.2, weights=[9], sprinting=10, shoes="none", injuries=[("Foot_R", "cut", 8.0)]),
        make("move.speed.combo.3", "V9", endurance=0.7, sprinting=6, shoes="good", panic=70.0, adrenaline=True,
             injuries=[("LowerLeg_L", "scratch", 5.0), ("Head", "cut", 1.0)]),
        make("move.speed.combo.4", "V9", endurance=0.05, weights=[12.1], sprinting=2, shoes="ruined", bag="Base.Bag_Schoolbag", fill=12),
    ]


FILES = {"endurance": cases_stats, "load": cases_load, "sprint": cases_sprint, "shoes": cases_shoes, "bags": cases_bags, "torso": cases_torso,
         "legs": cases_legs, "pain": cases_pain, "adrenaline": cases_adrenaline, "combined": cases_combined}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    total = 0
    for name, fn in FILES.items():
        cases = fn()
        (OUT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
        print(f"{name}: {len(cases)}")
        total += len(cases)
    print("total", total)


if __name__ == "__main__":
    main()
