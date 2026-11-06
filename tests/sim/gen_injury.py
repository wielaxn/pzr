#!/usr/bin/env python3
"""Writes tests/sim/cases/injury/*.jsonl and all.jsonl for spec/sim/injury-medicine.md. Run: python3 tests/sim/gen_injury.py (deterministic; the output is committed)."""
import json
from pathlib import Path
from gen_items import call, ref, n, FMT

OUT = Path(__file__).resolve().parent / "cases" / "injury"
PARTS = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
         "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R"]


def bpt(name):
    return {"enum": f"BodyPartType.{name}"}


def stat(name):
    return {"enum": f"CharacterStat.{name}"}


def moodle_type(name):
    return {"enum": f"MoodleType.{name}"}


def case(cid, rule, steps, setup=None, tier="exact", tol=None, rtol=None):
    c = {"format": FMT, "id": cid, "area": "injury", "rule": rule, "tier": tier, "setup": setup or {"multiplier": 4.5}, "steps": steps}
    if tol is not None:
        c["tol"] = tol
    return c


def body():
    return [call("player", "getBodyDamage", as_="bd")]


def part(name, as_=None):
    return [call("bd", "getBodyPart", [bpt(name)], as_=as_ or "bp_" + name)]


def updates(k):
    return [{"op": "repeat", "n": k, "steps": [call("player", "update")]}]


def read_parts(names):
    out = []
    for nm in names:
        out += part(nm) + [call("bp_" + nm, "getHealth", read=True)]
    return out


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    return len(cases)


def weight_cases():
    out = []
    for nm in PARTS:
        for h in (0, 25, 50, 90, 100):
            steps = body() + part(nm) + [call("bp_" + nm, "SetHealth", [h]), call("bd", "calculateOverallHealth"),
                                         call("bd", "getOverallBodyHealth", read=True), call("bd", "getHealth", read=True)]
            out.append(case(f"injury.weight.{nm}.{n(h)}", "P2", steps, tol=1e-4))
    combos = [("Hand_L", "Hand_R", "Foot_L"), ("Torso_Upper", "Head"), ("Head", "Neck"), ("Torso_Upper", "Torso_Lower", "Head", "Neck"),
              ("UpperArm_L", "UpperLeg_R", "Groin"), tuple(PARTS[:8]), tuple(PARTS)]
    for i, combo in enumerate(combos):
        for h in (20, 60):
            steps = body()
            for nm in combo:
                steps += part(nm) + [call("bp_" + nm, "SetHealth", [h])]
            steps += [call("bd", "calculateOverallHealth"), call("bd", "getOverallBodyHealth", read=True)]
            out.append(case(f"injury.weight.combo{i}.{n(h)}", "P2", steps, tol=1e-4))
    return out


def general_cases():
    out = []
    for x in (1, 5, 10, 33, 50, 80, 99, 100, 150):
        steps = body() + [call("bd", "ReduceGeneralHealth", [x]), call("bd", "calculateOverallHealth"), call("bd", "getOverallBodyHealth", read=True)]
        steps += read_parts(["Hand_L", "ForeArm_R", "UpperArm_L", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Foot_L"])
        out.append(case(f"injury.general.x{n(x)}", "P4", steps, tol=1e-3))
    return out


def death_cases():
    out = []
    sets = {"all": PARTS, "vital4": ["Torso_Upper", "Torso_Lower", "Head", "Neck"], "head": ["Head"], "neck": ["Neck"], "torso_u": ["Torso_Upper"],
            "vital4_groin_legs": ["Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L", "UpperLeg_R"],
            "head_neck_torsoU": ["Head", "Neck", "Torso_Upper"], "head_neck_torsoL": ["Head", "Neck", "Torso_Lower"]}
    for key, names in sets.items():
        steps = body()
        for nm in names:
            steps += part(nm) + [call("bp_" + nm, "SetHealth", [0])]
        steps += updates(1) + [call("player", "isDead", read=True), call("bd", "getOverallBodyHealth", read=True)]
        out.append(case(f"injury.death.{key}", "P3", steps, tol=1e-3))
    return out


def bleeding_moodle_cases():
    out = []
    for k in range(0, 9):
        for bt in (0.5, 6):
            steps = body()
            for nm in PARTS[:k]:
                steps += part(nm) + [call("bp_" + nm, "setBleeding", [True]), call("bp_" + nm, "setBleedingTime", [bt])]
            steps += updates(1) + [call("bd", "getNumPartsBleeding", read=True), call("player", "getMoodles", as_="moodles"),
                                   call("moodles", "getMoodleLevel", [moodle_type("BLEEDING")], read=True)]
            out.append(case(f"injury.moodle.bleeding.k{k}.bt{n(bt)}", "M3", steps))
    return out


def main():
    counts = {}
    groups = {"weight": weight_cases(), "general": general_cases(), "death": death_cases(), "bleeding": bleeding_moodle_cases()}
    try:
        import gen_injury_more
        groups.update(gen_injury_more.groups(globals()))
    except ImportError:
        pass
    try:
        import gen_injury_wounds
        groups.update(gen_injury_wounds.groups(globals()))
    except ImportError:
        pass
    allc = []
    for name, cs in groups.items():
        counts[name] = write(name, cs)
        allc += cs
    counts["all"] = write("all", allc)
    print(counts)


if __name__ == "__main__":
    main()
