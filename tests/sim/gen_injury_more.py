"""More case groups of tests/sim/gen_injury.py: per-update rates, healing, regeneration, the Injured moodle, bandage effects."""
from gen_items import call, n

KIND_SETUP = {
    "scratch": lambda bp, t: [call(bp, "setScratched", [True, False]), call(bp, "setScratchTime", [t])],
    "cut": lambda bp, t: [call(bp, "setCut", [True]), call(bp, "setCutTime", [t])],
    "deep": lambda bp, t: [call(bp, "generateDeepWound"), call(bp, "setDeepWoundTime", [t])],
    "bite": lambda bp, t: [call(bp, "SetBitten", [True]), call(bp, "setBiteTime", [t])],
    "burn": lambda bp, t: [call(bp, "setBurned"), call(bp, "setBurnTime", [t])],
    "fracture": lambda bp, t: [call(bp, "generateFracture", [t])],
}


def groups(g):
    case, body, part, updates, bpt, stat = g["case"], g["body"], g["part"], g["updates"], g["bpt"], g["stat"]
    mtype = g["moodle_type"]

    def wound(kind, pname, t, b):
        steps = body() + part(pname)
        bp = "bp_" + pname
        steps += KIND_SETUP[kind](bp, t)
        steps += [call(bp, "setBleedingTime", [b]), call(bp, "setAdditionalPain", [0])]
        return steps, bp

    rate, decay = [], []
    for kind in KIND_SETUP:
        for pname in ("Hand_L", "Torso_Upper", "UpperLeg_L", "Head"):
            for m in (1, 4.5, 9):
                for t in (6, 18):
                    steps, bp = wound(kind, pname, t, 0)
                    steps += updates(10) + [call(bp, "getHealth", read=True)]
                    rate.append(case(f"injury.rate.{kind}.{pname}.t{t}.m{n(m)}", "D1", steps, setup={"multiplier": m}, tol=1e-4))
    for kind in KIND_SETUP:
        for m in (4.5, 9):
            steps, bp = wound(kind, "Hand_L", 1.9, 3)
            getter = {"scratch": "getScratchTime", "cut": "getCutTime", "deep": "getDeepWoundTime", "bite": "getBiteTime", "burn": "getBurnTime", "fracture": "getFractureTime"}[kind]
            steps += updates(2000) + [call(bp, getter, read=True), call(bp, "getBleedingTime", read=True)]
            decay.append(case(f"injury.decay2.{kind}.m{n(m)}", "D2", steps, setup={"multiplier": m}, tol=1e-3))
    regen = []
    for m in (1, 4.5, 9):
        for mpd in (90, 45):
            steps = body() + part("UpperArm_L") + [call("bp_UpperArm_L", "SetHealth", [50])] + updates(20) + [call("bp_UpperArm_L", "getHealth", read=True)]
            regen.append(case(f"injury.regen.base.m{n(m)}.d{mpd}", "H1", steps, setup={"multiplier": m, "minutes_per_day": mpd}, tol=1e-4))
    for stat_name, mood, values in (("HUNGER", "hunger", (0.1, 0.16, 0.26, 0.46, 0.71)), ("THIRST", "thirst", (0.1, 0.13, 0.26, 0.71, 0.85)), ("SICKNESS", "sickness", (0.1, 0.26, 0.51, 0.76, 0.91))):
        for v in values:
            steps = body() + part("UpperArm_L") + [call("bp_UpperArm_L", "SetHealth", [50]), call("player", "getStats", as_="st"), call("st", "set", [stat(stat_name), v])]
            steps += updates(2) + [call("bp_UpperArm_L", "getHealth", read=True)]
            steps += [call("bp_UpperArm_L", "SetHealth", [50])] + updates(1) + [call("bp_UpperArm_L", "getHealth", read=True)]
            regen.append(case(f"injury.regen.{mood}.v{n(v)}", "H2", steps, setup={"multiplier": 4.5}, tol=3e-5))
    inj = []
    for ov in (100, 90, 80.5, 80.1, 80, 79.9, 79, 70, 60.5, 60.1, 60, 59.9, 50, 40.5, 40.1, 40, 39.9, 30, 28, 26, 25.5, 25.1, 25, 24.9, 24.5, 24, 23, 22, 21, 20.5, 20.1, 20, 19.9, 10, 1):
        steps = body() + [call("bd", "ReduceGeneralHealth", [100 - ov])] + updates(3) + [call("player", "getMoodles", as_="moodles"), call("moodles", "getMoodleLevel", [mtype("INJURED")], read=True)]
        inj.append(case(f"injury.moodle.injured.o{n(ov)}", "M2", steps, setup={"multiplier": 4.5}))
    band = []
    for kind in ("cut", "deep", "bite", "scratch"):
        for life in (0.5, 4):
            steps, bp = wound(kind, "Torso_Upper", 15, 4)
            steps += [call(bp, "setBandaged", [True, life, False, "Bandage"])] + updates(100)
            steps += [call(bp, "getHealth", read=True), call(bp, "bandaged", read=True), call(bp, "getBandageLife", read=True), call(bp, "isBandageDirty", read=True)]
            if kind != "bite":
                steps += [call(bp, "getPain", read=True)]
            band.append(case(f"injury.bandage.{kind}.life{n(life)}", "B1", steps, setup={"multiplier": 4.5}, tol=1e-3))
    neck = []
    for kind in KIND_SETUP:
        for m in (1, 4.5, 9):
            steps, bp = wound(kind, "Neck", 10, 0)
            neck.append(case(f"injury.neck.{kind}.m{n(m)}", "D1", steps + updates(10) + [call(bp, "getHealth", read=True)], setup={"multiplier": m}, tol=3e-4))
    elsewhere = []
    for kind in KIND_SETUP:
        for b in (0, 4):
            for upd in (1, 10):
                steps, bp = wound(kind, "Torso_Upper", 10, b)
                steps += part("Hand_R") + part("UpperArm_L") + part("Head") + updates(upd)
                steps += [call("bp_Hand_R", "getHealth", read=True), call("bp_UpperArm_L", "getHealth", read=True), call("bp_Head", "getHealth", read=True)]
                elsewhere.append(case(f"injury.elsewhere.{kind}.b{b}.u{upd}", "D6", steps, setup={"multiplier": 4.5}, tol=1e-4))
    steps = body() + part("Torso_Upper") + part("Hand_R") + [call("bp_Torso_Upper", "setBleeding", [True]), call("bp_Torso_Upper", "setBleedingTime", [4])] + updates(10)
    steps += [call("bp_Torso_Upper", "getHealth", read=True), call("bp_Hand_R", "getHealth", read=True)]
    elsewhere.append(case("injury.elsewhere.flag_only.b4.u10", "D6", steps, setup={"multiplier": 4.5}, tol=1e-4))
    two = body() + part("Hand_L") + part("UpperLeg_L") + part("Hand_R") + part("Head")
    two += KIND_SETUP["cut"]("bp_Hand_L", 10) + [call("bp_Hand_L", "setBleedingTime", [4]), call("bp_Hand_L", "setAdditionalPain", [0])]
    two += KIND_SETUP["cut"]("bp_UpperLeg_L", 10) + [call("bp_UpperLeg_L", "setBleedingTime", [2]), call("bp_UpperLeg_L", "setAdditionalPain", [0])]
    two += updates(10) + [call("bp_Hand_L", "getHealth", read=True), call("bp_UpperLeg_L", "getHealth", read=True), call("bp_Hand_R", "getHealth", read=True), call("bp_Head", "getHealth", read=True)]
    elsewhere.append(case("injury.elsewhere.two_cuts", "D6", two, setup={"multiplier": 4.5}, tol=1e-4))
    first = []
    for kind in ("scratch", "cut"):
        steps, bp = wound(kind, "Torso_Upper", 10, 0)
        first.append(case(f"injury.first.{kind}.fresh1", "D1", steps + updates(1) + [call(bp, "getHealth", read=True)], setup={"multiplier": 4.5}, tol=3e-5))
        first.append(case(f"injury.first.{kind}.fresh2", "D1", steps + updates(2) + [call(bp, "getHealth", read=True)], setup={"multiplier": 4.5}, tol=3e-5))
        late = body() + updates(3)
        w, bp = wound(kind, "Torso_Upper", 10, 0)
        late = updates(3) + w[1:] if False else None
        steps2 = body() + updates(3) + part("Torso_Upper") + KIND_SETUP[kind]("bp_Torso_Upper", 10) + [call("bp_Torso_Upper", "setBleedingTime", [0]), call("bp_Torso_Upper", "setAdditionalPain", [0])]
        first.append(case(f"injury.first.{kind}.late1", "D1", steps2 + updates(1) + [call("bp_Torso_Upper", "getHealth", read=True)], setup={"multiplier": 4.5}, tol=3e-5))
        first.append(case(f"injury.first.{kind}.late2", "D1", steps2 + updates(2) + [call("bp_Torso_Upper", "getHealth", read=True)], setup={"multiplier": 4.5}, tol=3e-5))
        steps3 = steps + updates(1) + part("Hand_R") + KIND_SETUP[kind]("bp_Hand_R", 10) + [call("bp_Hand_R", "setBleedingTime", [0]), call("bp_Hand_R", "setAdditionalPain", [0])]
        first.append(case(f"injury.first.{kind}.second_part", "D1", steps3 + updates(1) + [call("bp_Torso_Upper", "getHealth", read=True), call("bp_Hand_R", "getHealth", read=True)], setup={"multiplier": 4.5}, tol=3e-5))
    pain = []
    sweeps = [("hand", ["Hand_L"], [70, 75, 80, 85, 90, 95, 96, 97, 98, 99, 100, 105, 110, 115, 120]),
              ("all", g["PARTS"], [8, 8.5, 9, 9.5, 10, 10.1, 10.2, 10.3, 10.4, 10.5, 11, 14, 16, 18, 20, 22, 22.5, 23, 23.5, 24, 26, 28, 30, 32, 34, 34.5, 35, 35.25, 35.5, 35.75, 36, 38, 40, 42, 44])]
    for label, names, values in sweeps:
        for v in values:
            steps = body()
            for nm in names:
                steps += part(nm) + [call("bp_" + nm, "setAdditionalPain", [v])]
            steps += updates(120) + [call("player", "getStats", as_="st"), call("st", "get", [stat("PAIN")], read=True),
                                     call("player", "getMoodles", as_="moodles"), call("moodles", "getMoodleLevel", [mtype("PAIN")], read=True)]
            c = case(f"injury.moodle.pain.{label}.v{n(v)}", "M1", steps, setup={"multiplier": 4.5})
            c["rtol"] = {"0": 0.005}
            pain.append(c)
    return {"rate": rate, "decay": decay, "regen": regen, "injured": inj, "bandage": band, "painmood": pain, "first": first, "neck": neck, "elsewhere": elsewhere}
