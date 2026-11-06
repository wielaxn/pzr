"""Case groups of tests/sim/gen_injury.py for the second injury pass: wound infection, bandage life, regeneration beside wounds, bleeding and the Neck.
Called from gen_injury.main like gen_injury_more; the helpers (case, body, part, updates, stat) come from gen_injury."""
from gen_items import call, n

PLAIN_BANDAGE = "Bandage"


def groups(g):
    case, body, part, updates, stat = g["case"], g["body"], g["part"], g["updates"], g["stat"]

    def wound(pname, kind, time=None, bleeding=None):
        steps = body() + part(pname)
        bp = "bp_" + pname
        if kind == "scratch":
            steps += [call(bp, "setScratched", [True, False])] + ([call(bp, "setScratchTime", [time])] if time else [])
        elif kind == "cut":
            steps += [call(bp, "setCut", [True])] + ([call(bp, "setCutTime", [time])] if time else [])
        elif kind == "deep":
            steps += [call(bp, "generateDeepWound")] + ([call(bp, "setDeepWoundTime", [time])] if time else [])
        elif kind == "deepshard":
            steps += [call(bp, "generateDeepShardWound")] + ([call(bp, "setDeepWoundTime", [time])] if time else [])
        elif kind == "bite":
            steps += [call(bp, "SetBitten", [True])] + ([call(bp, "setBiteTime", [time])] if time else [])
        elif kind == "burn":
            steps += [call(bp, "setBurned")] + ([call(bp, "setBurnTime", [time])] if time else [])
        if bleeding is not None:
            steps += [call(bp, "setBleedingTime", [bleeding])]
            if bleeding == 0:
                steps += [call(bp, "setBleeding", [False])]
        steps += [call(bp, "setAdditionalPain", [0])]
        return steps, bp

    def infected(steps, bp, level):
        return steps + [call(bp, "setInfectedWound", [True]), call(bp, "setWoundInfectionLevel", [level])]

    def reads_inf(bp):
        return [call(bp, "getWoundInfectionLevel", read=True), call(bp, "isInfectedWound", read=True)]

    # --- wound infection: growth, cap, what reduces it, what ends it
    inf = []
    for kind in ("scratch", "cut", "deep", "deepshard", "bite"):
        for m in (1, 4.5, 9):
            steps, bp = wound("Hand_L", kind, 15, 0)
            steps = infected(steps, bp, 1) + [call("bp_Hand_L", "setBandaged", [True, 1000, False, PLAIN_BANDAGE])] + updates(200) + reads_inf(bp)
            inf.append(case(f"injury.woundinf.growth.{kind}.m{n(m)}", "I5", steps, setup={"multiplier": m}, tol=4e-4))
    for level in (9.99, 10, 10.5, 25):
        steps, bp = wound("Hand_L", "scratch", 25)
        steps = infected(steps, bp, level) + updates(30) + reads_inf(bp)
        inf.append(case(f"injury.woundinf.cap.l{n(level)}", "I5", steps, tol=4e-4))
    for level in (0, 5):
        steps, bp = wound("Hand_L", "scratch", 25)
        steps = infected(steps, bp, level) + updates(400) + reads_inf(bp)
        inf.append(case(f"injury.woundinf.plain.l{n(level)}", "I5", steps, tol=4e-4))
    steps = body() + part("Hand_L") + [call("bp_Hand_L", "setInfectedWound", [True]), call("bp_Hand_L", "setWoundInfectionLevel", [5])] + updates(2) + reads_inf("bp_Hand_L")
    inf.append(case("injury.woundinf.nowound", "I5", steps, tol=4e-4))
    for a in (0.5, 2, 4):
        for m in (1, 4.5, 9):
            steps, bp = wound("Hand_L", "scratch", 25)
            steps = infected(steps, bp, 5) + [call(bp, "setAlcoholLevel", [a])] + updates(1000) + reads_inf(bp) + [call(bp, "getAlcoholLevel", read=True)]
            inf.append(case(f"injury.woundinf.alcohol.a{n(a)}.m{n(m)}", "I6", steps, setup={"multiplier": m}, tol=4e-4))
    for r in (1, 10, 50):
        steps, bp = wound("Hand_L", "scratch", 25)
        steps = infected(steps, bp, 5) + [call("player", "setReduceInfectionPower", [r])] + updates(1000) + reads_inf(bp) + [call("player", "getReduceInfectionPower", read=True)]
        inf.append(case(f"injury.woundinf.power.r{n(r)}", "I6", steps, tol=2e-3))
    for gf in (0.5, 2, 5):
        steps, bp = wound("Hand_L", "scratch", 25)
        steps = infected(steps, bp, 5) + [call(bp, "setGarlicFactor", [gf])] + updates(1000) + reads_inf(bp) + [call(bp, "getGarlicFactor", read=True)]
        inf.append(case(f"injury.woundinf.garlic.g{n(gf)}", "I6", steps, tol=4e-4))
    steps, bp = wound("Hand_L", "scratch", 25)
    steps = infected(steps, bp, 5) + [call(bp, "setAlcoholLevel", [4]), call("player", "setReduceInfectionPower", [50]), call(bp, "setGarlicFactor", [1])] + updates(1000) + reads_inf(bp)
    inf.append(case("injury.woundinf.three_sources", "I6", steps, tol=4e-4))
    for label, life, alcohol in (("alcohol_clean", 1000, True), ("alcohol_dirty", 0, True), ("plain_clean", 1000, False), ("plain_dirty", 0, False)):
        steps, bp = wound("Hand_L", "scratch", 25)
        steps = infected(steps, bp, 5) + [call(bp, "setBandaged", [True, life, alcohol, PLAIN_BANDAGE])] + updates(1000) + reads_inf(bp) + [call(bp, "getBandageLife", read=True)]
        inf.append(case(f"injury.woundinf.bandage.{label}", "I6", steps, tol=3e-2))
    # the wound heals out: a bandaged scratch with a little time left
    steps, bp = wound("Hand_L", "scratch", 0.01)
    steps = infected(steps, bp, 3) + [call(bp, "setBandaged", [True, 1000, False, PLAIN_BANDAGE])] + updates(1) + reads_inf(bp) + updates(40) + reads_inf(bp)
    inf.append(case("injury.woundinf.heals", "I5", steps, tol=4e-4))

    # --- bandage life lost per update: wound kinds, bleeding, infection (life 4, 40 updates, m 9)
    life = []
    combos = [("scratch", None, 0, False), ("scratch", None, 5, False), ("cut", 15, 0, False), ("cut", 15, 5, False), ("deep", 15, 0, False), ("deep", 15, 5, False),
              ("bite", 60, 5, False), ("bite", 60, 0, False), ("burn", 60, 0, False), ("scratch", None, 0, True), ("cut", 15, 5, True), ("cut", 15, 0, True)]
    for kind, t, b, flag in combos:
        steps, bp = wound("Torso_Upper", kind, t, b)
        if flag:
            steps = infected(steps, bp, 1)
        steps += [call(bp, "setBandaged", [True, 4, False, PLAIN_BANDAGE])] + updates(40) + [call(bp, "getBandageLife", read=True)]
        life.append(case(f"injury.bandlife.{kind}.b{n(b)}{'.inf' if flag else ''}", "B2", steps, setup={"multiplier": 9}, tol=2e-4))
    for extra in ("scratch", "burn", "fracture"):
        s2, bp2 = wound("Torso_Upper", "cut", 15, 5)
        add = {"scratch": [call(bp2, "setScratched", [True, False]), call(bp2, "setScratchTime", [10])], "burn": [call(bp2, "setBurned"), call(bp2, "setBurnTime", [60])],
               "fracture": [call(bp2, "generateFracture", [30])]}[extra]
        s2 += add + [call(bp2, "setBandaged", [True, 4, False, PLAIN_BANDAGE])] + updates(40) + [call(bp2, "getBandageLife", read=True)]
        life.append(case(f"injury.bandlife.cut_plus_{extra}", "B2", s2, setup={"multiplier": 9}, tol=2e-4))

    # --- regeneration of an untouched part beside wounds elsewhere (UpperArm_L at 50, 12 updates)
    regen = []
    others = ["Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_R", "Torso_Upper", "Torso_Lower", "UpperLeg_L"]

    def regen_case(cid, prep, rule="H3", m=4.5, tol=3e-5, updates_n=12, also=None):
        steps = body() + part("UpperArm_L") + [call("bp_UpperArm_L", "SetHealth", [50])]
        steps += prep + updates(updates_n) + [call("bp_UpperArm_L", "getHealth", read=True)]
        if also:
            steps += [call(also, "getHealth", read=True)]
        regen.append(case(cid, rule, steps, setup={"multiplier": m}, tol=tol))

    for k in range(0, 9):
        prep = []
        for pn in others[:k]:
            prep += part(pn) + [call("bp_" + pn, "setScratched", [True, False])]
        regen_case(f"injury.regen.scratches.k{k}", prep)
    for m in (1, 9):
        prep = part("Hand_R") + [call("bp_Hand_R", "setScratched", [True, False])]
        regen_case(f"injury.regen.scratches.k1.m{n(m)}", prep, m=m)
    for label, fn in (("burn", lambda b: [call(b, "setBurned"), call(b, "setBurnTime", [60])]), ("fracture", lambda b: [call(b, "generateFracture", [30])]),
                      ("stitched_cut", lambda b: [call(b, "setCut", [True]), call(b, "setStitched", [True])]),
                      ("cut_no_bleeding", lambda b: [call(b, "setCut", [True]), call(b, "setBleedingTime", [0]), call(b, "setBleeding", [False])]),
                      ("deep_no_bleeding", lambda b: [call(b, "generateDeepWound"), call(b, "setBleedingTime", [0]), call(b, "setBleeding", [False])]),
                      ("deep_bandaged", lambda b: [call(b, "generateDeepWound"), call(b, "setBandaged", [True, 4, False, PLAIN_BANDAGE])]),
                      ("cut_bandaged", lambda b: [call(b, "setCut", [True]), call(b, "setBandaged", [True, 4, False, PLAIN_BANDAGE])]),
                      ("glass_flag", lambda b: [call(b, "setHaveGlass", [True])]), ("infected_flag", lambda b: [call(b, "setInfectedWound", [True])]),
                      ("splinted_fracture", lambda b: [call(b, "generateFracture", [30]), call(b, "setSplint", [True, 3])])):
        prep = part("Hand_R") + fn("bp_Hand_R")
        regen_case(f"injury.regen.beside.{label}", prep)
    return {"woundinf": inf, "bandlife": life, "regenbeside": regen}
