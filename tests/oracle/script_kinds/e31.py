#!/usr/bin/env python3
"""E31: ragdoll and physics hit reaction experiments (invented scripts, names start with Zz).

    python3 tests/oracle/script_kinds/e31.py --write            # writes scripts/e31_ragdolls.txt and e31_hitreactions.txt
    python3 tests/oracle/script_kinds/e31.py --check RAGDOLL_RUN HITREACTION_RUN

The scripts have no Lua view of their values, so every case is a registration test: a script whose reading throws is
removed from the game's table, a disabled one is left out, any other is found by its name. The table below is the
expectation (present or absent) and the reason; the first column is the script name.
"""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT_R = HERE / "scripts" / "e31_ragdolls.txt"
OUT_H = HERE / "scripts" / "e31_hitreactions.txt"

END = "zzEnd = 1,"  # a good last entry, so that a bad entry before it is never the last one


def block(kind, name, entries, tail=True):
    lines = [f"    {kind} {name}", "    {"]
    lines += [f"        {e}" for e in entries]
    if tail:
        lines.append(f"        {END}")
    lines.append("    }")
    return "\n".join(lines) + "\n"


KEYS = {
    "anchor": [("bone", "int"), ("bodyPart", "int"), ("reverse", "bool"), ("original", "bool")],
    "bodypartinfo": [("part", "int"), ("calculateLength", "bool"), ("radius", "float"), ("height", "float"),
                     ("gap", "float"), ("shape", "int"), ("mass", "float"), ("offset", "vec")],
    "bodydynamics": [("part", "int"), ("linearDamping", "float"), ("angularDamping", "float"),
                     ("deactivationTime", "float"), ("linearSleepingThreshold", "float"),
                     ("angularSleepingThreshold", "float"), ("friction", "float"), ("rollingFriction", "float")],
    "constraint": [("joint", "int"), ("constraintType", "int"), ("constraintPartA", "int"), ("constraintPartB", "int"),
                   ("constraintAxisA", "vec"), ("constraintAxisB", "vec"), ("constraintPositionOffsetA", "vec"),
                   ("constraintPositionOffsetB", "vec"), ("constraintLimit", "vec"), ("constraintLimitExtended", "vec")],
}
GOOD = {"int": "3", "bool": "true", "float": "0.25", "vec": "0.0 0.5 -1.0"}
BAD = {"int": "abc", "bool": None, "float": "abc", "vec": "0.0 abc 1.0"}


def ragdoll_cases():
    """(name, header text, entries, tail, expected present, comment) for the ragdoll file."""
    cases = []

    def add(name, entries, present, why, tail=True, header=None):
        cases.append((name, header or name, entries, tail, present, why))

    for kind, keys in KEYS.items():
        full = [f"{k} = {GOOD[t]}," for k, t in keys]
        add(f"ZzR_{kind}_full", full, True, "all keys with good values")
        for k, t in keys:
            if BAD[t] is not None:
                add(f"ZzR_{kind}_bad_{k}", [f"{k} = {BAD[t]},"], False, f"{k} with a bad {t}")
            flipped = k[0].swapcase() + k[1:]
            if BAD[t] is not None:
                add(f"ZzR_{kind}_case_{k}", [f"{flipped} = {BAD[t]},"], True, "key compare is case sensitive")
        add(f"ZzR_{kind}_nokey", ["bogusKey,"], False, "entry without equals")
        add(f"ZzR_{kind}_unknown", ["bogusKey = 1,"], True, "unknown key ignored")
        k0, t0 = keys[0]
        add(f"ZzR_{kind}_lastlost", [f"{k0} = {GOOD[t0]},", f"{k0} = abc"], True, "last entry without comma lost", tail=False)
        add(f"ZzR_{kind}_blankvalue", [f"{k0} = ,"], False, "blank value for a number")
        add(f"ZzR_{kind}_noValue", [f"{k0} =,"], False, "equals with nothing")
        add(f"ZzR_{kind}_twoEquals", [f"{k0} = {GOOD[t0]} = abc,"], True, "cut at every equals, second piece used")
        add(f"ZzR_{kind}_twoEqualsBad", [f"{k0} = abc = {GOOD[t0]},"], t0 == "bool", "cut at every equals, second piece used")
        add(f"ZzR_{kind}_second_bad", [f"{k0} = {GOOD[t0]},"], True, "second definition bad (first body)")
        add(f"ZzR_{kind}_second_bad", [f"{k0} = abc,"], False, "second definition bad (name repeated)")
        add(f"ZzR_{kind}_first_bad", [f"{k0} = abc,"], False, "first definition bad")
        add(f"ZzR_{kind}_first_bad", [f"{k0} = {GOOD[t0]},"], True, "first definition bad (second body)")
        add(f"ZzR_{kind}_both_good", [f"{k0} = {GOOD[t0]},"], True, "two good definitions")
        add(f"ZzR_{kind}_both_good", [f"{k0} = {GOOD[t0]},"], True, "two good definitions (name repeated)")
        add(f"ZzR_{kind}_disabled", ["enabled = false,"], False, "enabled = false")
        add(f"ZzR_{kind}_enabledTrue", ["enabled = TRUE,"], True, "enabled = TRUE (any case)")
        add(f"ZzR_{kind}_enabledWord", ["enabled = yes,"], False, "enabled with another word disables")
        add(f"ZzR_{kind}_enabledBlank", ["enabled = ,"], True, "enabled blank keeps default")
        add(f"ZzR_{kind}_enabledUpperKey", ["Enabled = false,"], False, "common keys compare ignoring case")
        add(f"ZzR_{kind}_debugOnly", ["debugOnly = true,"], False, "debugOnly = true on a server")
        add(f"ZzR_{kind}_debugOnlyWord", ["debugOnly = abc,"], True, "debugOnly other word is false")
        add(f"ZzR_{kind}_debugOnlyUpperKey", ["DEBUGONLY = true,"], False, "common keys compare ignoring case")

    # number forms (float key mass of a body part info, int key shape)
    def float_case(tag, value, present, why):
        add(f"ZzR_float_{tag}", [f"mass = {value},"], present, f"float form {why}")
    header = "_bodypartinfo"
    # these use the body part info route by name
    cases_float = [
        ("plain", "1.5", True, "plain"), ("suffixF", "1.5f", True, "f suffix"), ("suffixD", "1.5d", True, "d suffix"),
        ("suffixUpperF", "1.5F", True, "F suffix"), ("nan", "NaN", True, "NaN"), ("inf", "Infinity", True, "Infinity"),
        ("neginf", "-Infinity", True, "-Infinity"), ("hex", "0x1p3", True, "hex float"), ("exp", "1e3", True, "exponent"),
        ("bigexp", "1e400", True, "overflow to infinity"), ("dotfirst", ".5", True, ".5"), ("dotlast", "5.", True, "5."),
        ("plus", "+2", True, "plus sign"), ("underscore", "1_0", False, "underscore"), ("twoWords", "1 5", False, "inner space"),
        ("comma", "1;5", False, "semicolon"), ("empty", "", False, "empty"), ("lowernan", "nan", False, "nan lower case"),
        ("infWord", "inf", False, "inf"), ("dotonly", ".", False, "dot only"), ("hexint", "0x10", False, "hex without p"),
        ("minus", "-0.5", True, "negative"), ("spaced", "  2.5  ", True, "outer spaces trimmed"),
    ]
    for tag, value, present, why in cases_float:
        add(f"ZzR_float_{tag}_bodypartinfo", [f"mass = {value},"], present, f"float form {why}")
    cases_int = [
        ("plain", "7", True, "plain"), ("minus", "-7", True, "negative"), ("plus", "+7", True, "plus sign"),
        ("zeros", "007", True, "leading zeros"), ("dec", "7.0", False, "decimal"), ("hex", "0x7", False, "hex"),
        ("big", "99999999999", False, "above 32 bits"), ("max", "2147483647", True, "max 32 bit"),
        ("over", "2147483648", False, "one above max"), ("min", "-2147483648", True, "min 32 bit"),
        ("exp", "1e2", False, "exponent"), ("word", "seven", False, "word"), ("spaced", "  7  ", True, "outer spaces trimmed"),
        ("inner", "7 7", False, "inner space"), ("underscore", "1_0", False, "underscore"),
    ]
    for tag, value, present, why in cases_int:
        add(f"ZzR_int_{tag}_anchor", [f"bone = {value},"], present, f"int form {why}")
    cases_vec = [
        ("plain", "1 2 3", True, "three"), ("two", "1 2", False, "two pieces"), ("one", "1", False, "one piece"),
        ("four", "1 2 3 4", True, "four pieces, fourth ignored"), ("fourbad", "1 2 3 x", True, "fourth piece never read"),
        ("double", "1  2 3", False, "two spaces"), ("tab", "1\t2\t3", False, "tabs"), ("lead", "  1 2 3", True, "leading spaces trimmed"),
        ("suffix", "1f 2d 3", True, "suffixes"), ("nan", "NaN Infinity -Infinity", True, "special words"),
        ("hex", "0x1p3 1 2", True, "hex float"), ("bad3", "1 2 x", False, "third bad"), ("bad1", "x 2 3", False, "first bad"),
        ("empty", "", False, "empty"), ("trail", "1 2 3 ", True, "trailing space trimmed"),
    ]
    for tag, value, present, why in cases_vec:
        add(f"ZzR_vec_{tag}_bodypartinfo", [f"offset = {value},"], present, f"vector form {why}")

    # a blank boolean value (the entry reader trims the entry before cutting it)
    add("ZzR_anchor_boolblank", ["reverse = ,"], True, "blank boolean value (a space after the equals) reads false")
    add("ZzR_anchor_boolblank2", ["reverse =,"], False, "boolean with nothing after equals fails")
    add("ZzR_anchor_boolword", ["reverse = no,", "original = 1,"], True, "boolean words that are not true read as false")

    # routing by name text
    add("ZzR_route_upper_ANCHOR", ["bone = abc,"], True, "suffix compare is case sensitive: no route")
    add("ZzR_route_anchors", ["bone = abc,"], False, "_anchors contains _anchor")
    add("ZzR_route_plain", ["bone = abc,", "radius = abc,", "joint = abc,", "part = abc,"], True, "no suffix: nothing read")
    add("ZzR_route_constraint_anchor", ["bone = abc,"], True, "constraint route wins over anchor")
    add("ZzR_route_constraint_anchor2", ["joint = abc,"], False, "constraint route wins over anchor (joint read)")
    add("ZzR_route_anchor_constraint", ["joint = abc,"], False, "constraint anywhere in the name")
    add("ZzR_route_bodypartinfo_anchor", ["part = abc,"], True, "anchor route wins over body part info")
    add("ZzR_route_anchor_bodydynamics", ["part = abc,"], True, "anchor route wins over dynamics")
    add("ZzR_route_bodydynamics_bodypartinfo", ["part = abc,"], False, "body part info route wins over dynamics (part read)")
    add("ZzR_route_bodydynamics_bodypartinfo2", ["linearDamping = abc,"], True, "body part info route wins over dynamics (damping unread)")
    add("ZzR_route_in_middle_constraintX", ["joint = abc,"], False, "_constraint inside a longer name")
    add("ZzR_route_noUnderscoreanchor", ["bone = abc,"], True, "anchor without the underscore: no route")
    add("ZzR_route_x_bodydynamicsX", ["linearDamping = abc,"], False, "_bodydynamics inside a longer name")
    add("ZzR_route_x_bodypartinfoX", ["radius = abc,"], False, "_bodypartinfo inside a longer name")
    add("ZzR_route_case_Bodydynamics", ["linearDamping = abc,"], True, "case sensitive: _Bodydynamics no route")
    # name with the kind word inside: removed everywhere
    add("ZzR_ragdoll_inner_anchor", ["bone = 1,"], True, "kind word removed from the name; renamed script found as Zz_inner_anchor",
        header="Zzragdoll_inner_anchor")
    return cases


def hit_cases():
    cases = []

    def add(name, entries, present, why, tail=True):
        cases.append((name, name, entries, tail, present, why))

    parts = ["pelvis", "spine", "head", "left_upper_leg", "left_lower_leg", "right_upper_leg", "right_lower_leg",
             "left_upper_arm", "left_lower_arm", "right_upper_arm", "right_lower_arm"]
    imp = [f"impulse_{p} = 5.0," for p in parts]
    up = [f"upwardImpulse_{p} = 2.0," for p in parts]
    add("ZzH_full", imp + up, True, "eleven and eleven")
    add("ZzH_few", imp[:3] + up[:2], True, "fewer than eleven")
    add("ZzH_none", [], True, "no impulses")
    add("ZzH_twelve", imp + ["impulse_extra = 1.0,"] + up, False, "twelve impulse entries")
    add("ZzH_twelveUp", imp + up + ["upwardImpulse_extra = 1.0,"], False, "twelve upward entries")
    add("ZzH_twelveMixed", imp + up + ["upwardimpulse_extra = 1.0,"], False, "lower case upwardimpulse_ counts as impulse (12th)")
    add("ZzH_badImpulse", ["impulse_head = abc,"], False, "bad impulse value")
    add("ZzH_badUp", ["upwardImpulse_head = abc,"], False, "bad upward value")
    add("ZzH_capital", ["Impulse_head = abc,"], True, "Impulse_ with a capital I matches neither")
    add("ZzH_capitalUp", ["upwardimpulse_head = abc,"], False, "key contains lowercase impulse_")
    add("ZzH_prefix", ["myimpulse_head = abc,"], False, "key contains impulse_ anywhere")
    add("ZzH_prefixUp", ["myupwardImpulse_head = abc,"], False, "key contains upwardImpulse_ anywhere")
    add("ZzH_nameIgnored", ["impulse_whatever = 1.0,", "impulse_other = 2.0,"], True, "key text after the prefix is free")
    add("ZzH_bothInKey", ["upwardImpulse_impulse_x = abc,"], False, "key with both: counted as impulse (first test)")
    add("ZzH_nokey", ["bogus,"], False, "entry without equals")
    add("ZzH_novalue", ["impulse_head =,"], False, "equals without value")
    add("ZzH_floatSuffix", ["impulse_head = 5f,", "upwardImpulse_head = 1e1,"], True, "float forms")
    add("ZzH_nan", ["impulse_head = NaN,"], True, "NaN")
    add("ZzH_unknown", ["bogus = abc,"], True, "unknown key ignored")
    add("ZzH_lastlost", ["impulse_head = 1.0,", "impulse_spine = abc"], True, "last entry without comma lost", tail=False)
    add("ZzH_disabled", ["enabled = false,"], False, "enabled = false")
    add("ZzH_debugOnly", ["debugOnly = true,"], False, "debugOnly = true")
    add("ZzH_rep", ["impulse_head = 1.0,"], True, "repeated, both good")
    add("ZzH_rep", ["impulse_head = 1.0,"], True, "repeated, both good (name repeated)")
    add("ZzH_repBadSecond", ["impulse_head = 1.0,"], False, "repeated, second bad")
    add("ZzH_repBadSecond", ["impulse_head = abc,"], False, "repeated, second bad (name repeated)")
    add("ZzH_repTwentyTwo", imp[:11], True, "repeated, 11 + 11 impulses in two bodies (list entries are per body)")
    add("ZzH_repTwentyTwo", imp[:11], True, "repeated, 11 + 11 impulses in two bodies (name repeated)")
    add("ZzH_ammoName_bullets_9mm", ["impulse_head = 1.0,"], True, "an ammo type name defined again")
    add("ZzH_blankValue", ["impulse_head = ,"], False, "blank value")
    return cases


def render(cases, kind):
    out = ["/* E31: generated by e31.py, do not edit */", "module Base", "{"]
    for name, header, entries, tail, present, why in cases:
        out.append(block(kind, header, entries, tail))
    out.append("}")
    return "\n".join(out) + "\n"


def render_ragdolls():
    # the name the game registers for the renamed script is asked for through a decoy line in a comment: the runner
    # reads every line that starts with the kind word as a name to look up
    return render(ragdoll_cases(), "ragdoll") + "/*\nragdoll Zz_inner_anchor\n*/\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", nargs=2, metavar=("RAGDOLL_RUN", "HITREACTION_RUN"))
    args = ap.parse_args()
    if args.write:
        OUT_R.write_text(render_ragdolls())
        OUT_H.write_text(render(hit_cases(), "physicsHitReaction"))
        print("written", OUT_R, OUT_H)
    if args.check:
        bad = 0
        total = 0
        for run, cases, extra in ((args.check[0], ragdoll_cases(), {"ZzR_ragdoll_inner_anchor": ("Zz_inner_anchor", False)}),
                                  (args.check[1], hit_cases(), {})):
            seen = set()
            for text in (Path(run) / "snapshots.jsonl").read_text().splitlines():
                row = json.loads(text)
                if row.get("kind") == "out" and row["text"].startswith("{"):
                    seen.add(json.loads(row["text"])["name"])
            done = set()
            for name, header, entries, tail, present, why in cases:
                if name in done:
                    continue
                done.add(name)
                # a repeated name is judged by the strictest definition: all bodies must be good to be present
                want = all(p for n, _, _, _, p, _ in cases if n == name)
                if name in extra:
                    probe, want = extra[name]
                    want = True if probe in seen else False
                    want = want  # the renamed script
                    total += 1
                    print(("ok   " if probe in seen else "FAIL ") + f"{name}: renamed script {probe} present={probe in seen}")
                    bad += probe not in seen
                    continue
                total += 1
                got = name in seen
                if got != want:
                    bad += 1
                    print(f"FAIL {name}: present={got}, expected {want} ({why})")
        print(f"{total} expectations, {bad} differences")
        sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
