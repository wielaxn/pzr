#!/usr/bin/env python3
"""Checks spec/sim/clothing.md against the oracle: model_clothing.py against the golden runs of tests/oracle/clothing/ (probe runs clo_c2, clo_s1, clo_s2,
case runs clo_cases). Prints the agreement per rule.
  tests/oracle/clothing/run.sh clo_s2 PORT probes...      (see tests/oracle/clothing/README in tools/oracle/README.md)
  python3 tests/oracle/sim/check_clothing.py [--show N]"""
import argparse, collections, json, math, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import simcheck
import model_clothing as M
from check_fpf import Tally, rows

ROOT = simcheck.ROOT
SIGMA = 5.0                       # statistical comparisons: a difference of more than 5 standard errors is a disagreement


def by_kind(run_id, kind):
    return [r for r in rows(run_id) if r.get("kind") == kind]


def check_items(t):
    """D1, D2, D4 on every clothing item worn alone at full, half and zero condition (probe c2)."""
    for r in by_kind("clo_c2", "item"):
        full = r["full"]
        out = M.Outfit()
        it = out.wear(full)
        t.check("D2 covered parts", set(r["cov"].split(",")) - {""} == {M.PART_NAMES[i] for i in M.covered_parts(full)}, f"{full}: oracle {r['cov']}")
        for kind, key in (("bite", "bite"), ("scratch", "scr"), ("bullet", "bul")):
            want = {p: out.defense(p, kind) for p in range(18) if out.defense(p, kind) != 0}
            got = M.parse_parts(r[key])
            t.check("D1 defense per part", want == got, f"{full} {kind}: oracle {r[key]} model {want}")
            if "cond2" in r:
                half = M.parse_parts(r[key + "2"])
                t.check("D4 half condition keeps the defense", half == got or r["cond2"] == 0, f"{full} {kind} half")
                it["cond"] = 0
                zero = M.parse_parts(r[key + "0"])
                t.check("D4 broken item protects nothing", zero == {} and out.defense(0, kind) == 0 and not any(out.defense(p, kind) for p in range(18)), f"{full} {kind} zero")
                it["cond"] = M.condition_max(full)


def check_condition_sweep(t):
    for r in by_kind("clo_s1", "condsweep"):
        out = M.Outfit()
        out.wear(r["full"], r["c"])
        for kind, key in (("bite", "bite"), ("scratch", "scr"), ("bullet", "bul")):
            want = {p: out.defense(p, kind) for p in range(18) if out.defense(p, kind) != 0}
            t.check("D4 condition sweep", want == M.parse_parts(r[key]), f"{r['full']} cond {r['c']} {kind}")
        t.check("D4 condition percent", abs(r["pct"] - 100.0 * r["c"] / r["cm"]) < 1e-4, f"{r['full']} {r['c']}")


def check_layers(t):
    solo = {r["full"]: r for r in by_kind("clo_s1", "solo")}
    for r in by_kind("clo_s1", "pair"):
        if r["worn"] < 2:
            continue                                   # a conflicting pair: checked with the conflict matrix
        out = M.Outfit()
        out.wear(r["a"]); out.wear(r["b"])
        for kind, key in (("bite", "bite"), ("scratch", "scr"), ("bullet", "bul")):
            got = [float(x) for x in r[key].split(",")]
            want = [out.defense(p, kind) for p in range(18)]
            t.check("D3 layers add, at most 100", all(abs(a - b) < 1e-3 for a, b in zip(got, want)), f"{r['a']}+{r['b']} {kind}")


# H1: the shares of wound kinds of a hit that nothing blocks (measured on 17,000 and later more naked hits, 17 parts)
WOUND_SHARE = {"B": 0.386, "C": 0.424, "S": 0.190}
def hist_rows():
    return by_kind("clo_s1", "hist") + by_kind("clo_s4", "hist") + by_kind("clo_s5", "hist")


def z(observed, p, n):
    sd = math.sqrt(max(p * (1 - p), 1e-12) / n)
    return 0.0 if sd < 1e-6 and abs(observed - p) < 1e-9 else (observed - p) / sd if sd > 1e-6 else 99.0


def wound_expectations(b, s, f):
    """Per kind: (chance of a wound of that kind, share of those wounds in which the item did not fall, chance the item stopped a wound of that kind and did not fall)."""
    out = {}
    for k, d in (("B", b), ("C", s), ("S", s)):
        stop = (1 - f) * d / 100.0
        wound = WOUND_SHARE[k] * (1 - stop)
        keep = WOUND_SHARE[k] * (1 - f) * (1 - d / 100.0)
        out[k] = (wound, keep / wound if wound else 0.0, WOUND_SHARE[k] * stop)
    return out


def check_hit_wear(t):
    """C3, C4, F1: what a zombie wound does to the one worn item over the hit part (fresh item every hit): a hole and its condition when the wound gets through and the
    item did not fall, the chance of damage when it is stopped."""
    cells = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, collections.Counter(), collections.Counter()]))
    for r in hist_rows():
        if r["name"] == "naked":
            continue
        kind = r["key"].split(":")[1] or "none"
        e = cells[(r["name"], r["arg"], r["worn"])][kind]
        e[0] += r["n"]
        for k, v in (r["cond"].items() if isinstance(r["cond"], dict) else []):
            e[1][int(k.split(":")[1])] += v
        for k, v in (r["holes"].items() if isinstance(r["holes"], dict) else []):
            e[2][int(k.split(":")[1])] += v
    for (name, part, worn), kinds in cells.items():
        full = worn.split(",")[0]
        cond = int(name.split("@")[1]) if "@" in name else None
        out = M.Outfit()
        out.wear(full, cond)
        b, s = out.defense(part, "bite"), out.defense(part, "scratch")
        f = M.fall_chance(M.chance_to_fall(full), part)
        exp = wound_expectations(b, s, f)
        loss = M.condition_loss_per_hole(full) if M.can_have_holes(full) and part in M.covered_parts(full) else 1
        lower = M.condition_lower_chance(full)
        holes_ok = M.can_have_holes(full)
        for kind, (n, conds, holes) in kinds.items():
            if kind != "none":
                keep = exp[kind][1]
                if holes_ok:
                    t.check("C3 a wound through a holeable item makes a hole and costs its condition unless the item fell", abs(z(holes.get(1, 0) / n, keep, n)) < SIGMA and conds.get(-loss, 0) == holes.get(1, 0), f"{name} part {part} {kind}: {dict(conds)} {dict(holes)} keep {keep:.3f}")
                else:
                    q = keep / lower
                    t.check("C4 a wound through a holeless item costs one condition with chance 1 / lower chance unless the item fell", abs(z(conds.get(-1, 0) / n, q, n)) < SIGMA + 1, f"{name} part {part} {kind}: {conds.get(-1, 0) / n:.3f} vs {q:.3f}")
            else:
                dmap = {"B": b, "C": s, "S": s}
                tot = sum(exp[k][2] for k in exp)
                p = sum(exp[k][2] * M.chance_damage_after_block(dmap[k]) for k in exp) / tot if tot else 0
                if holes_ok:
                    t.check("C3 a blocked wound damages the item with chance 1 - 0.65 d", abs(z(holes.get(1, 0) / n, p, n)) < SIGMA + 1, f"{name} part {part} blocked: {holes.get(1, 0) / n:.3f} vs {p:.3f}")
                else:
                    q = p / lower
                    t.check("C4 a blocked wound costs a holeless item one condition", abs(z(conds.get(-1, 0) / n, q, n)) < SIGMA + 1, f"{name} part {part} blocked: {conds.get(-1, 0) / n:.3f} vs {q:.3f}")


def check_hits(t):
    """H1, H2, F1: the outcome of a random zombie wound at one part, against the defense of the worn items there and their chance to fall."""
    cells = collections.defaultdict(collections.Counter)
    for r in hist_rows():
        cells[(r["name"], r["arg"], r["worn"])][r["key"].split(":")[1] or "none"] += r["n"]
    for (name, part, worn), counts in cells.items():
        n = sum(counts.values())
        if name == "naked":
            for k, share in WOUND_SHARE.items():
                t.check("H1 wound kinds of an unprotected hit", abs(z(counts.get(k, 0) / n, share, n)) < SIGMA + 1, f"part {part} {k}: {counts.get(k, 0) / n:.3f} vs {share}")
            continue
        out = M.Outfit()
        full = worn.split(",")[0]
        cond = int(name.split("@")[1]) if "@" in name else None
        out.wear(full, cond)
        f = M.fall_chance(M.chance_to_fall(full), part)
        exp = {k: v[0] for k, v in wound_expectations(out.defense(part, "bite"), out.defense(part, "scratch"), f).items()}
        exp["none"] = 1 - sum(exp.values())
        rule = "F1 chance to fall and block together" if f else "H2 block chance is the defense in percent"
        for k, p in exp.items():
            t.check(rule, abs(z(counts.get(k, 0) / n, p, n)) < SIGMA, f"{name} part {part} {k}: {counts.get(k, 0) / n:.3f} vs {p:.3f}")


def check_ctf(t):
    """F1 on runs that set the value by hand (probes c20, c21): block outcome rates with the helmet, the mask, a jacket and boots."""
    for run_id, kind in (("clo_s7", "maskkey"), ("clo_s8", "ctf")):
        for r in by_kind(run_id, kind):
            full = r["full"]
            part = r.get("part", 8)
            if run_id == "clo_s7":
                continue                                    # keyed by free-text tags; the sweep of clo_s8 covers the rule
            c = {kv.split(":")[0]: int(kv.split(":")[1].split("/")[0]) for kv in r["res"].split()}
            n = sum(c.values())
            out = M.Outfit()
            out.wear(full)
            bite = r["bite"] if r["bite"] >= 0 else out.defense(part, "bite")
            scr = r["scr"] if r["scr"] >= 0 else out.defense(part, "scratch")
            exp = {k: v[0] for k, v in wound_expectations(bite, scr, M.fall_chance(r["ctf"], part)).items()}
            exp["none"] = 1 - sum(exp.values())
            for k, p in exp.items():
                t.check("F1 chance to fall set by hand: wound outcomes", abs(z(c.get(k, 0) / n, p, n)) < SIGMA, f"{r['tag']} ctf {r['ctf']} part {part} {k}: {c.get(k, 0) / n:.3f} vs {p:.3f}")


def check_fall_outcomes(t):
    """F1: a fallen item leaves the body, goes to the floor and takes no wear; the wound is made (probe c22)."""
    for r in by_kind("clo_s9", "fall"):
        part, ctf = r["part"], r["ctf"]
        f = M.fall_chance(ctf, part)
        n = sum(int(kv.rsplit("=", 1)[1]) for kv in r["res"].split("  "))
        fell = sum(int(kv.rsplit("=", 1)[1]) for kv in r["res"].split("  ") if kv.startswith("wounded|worn=false|inv=false|floor+1|cond0|holes0"))
        t.check("F1 fallen items per wound", abs(z(fell / n, f, n)) < SIGMA, f"{r['tag']} ctf {ctf}: {fell / n:.3f} vs {f:.3f}")
        bad = [kv for kv in r["res"].split("  ") if kv.startswith("stopped|worn=false") and "floor+1" in kv]
        t.check("F1 a fallen item is never counted as stopping the wound", not bad, f"{r['tag']} ctf {ctf}")


def check_perhole(t):
    """C1: the condition lost to one hole, for every clothing item that has the reading."""
    for r in by_kind("clo_s2", "perhole"):
        if "loss" in r:
            t.check("C1 condition lost per hole", r["loss"] == M.condition_loss_per_hole(r["full"]), f"{r['full']}: oracle {r['loss']} model {M.condition_loss_per_hole(r['full'])}")
            t.check("C1 maximum condition and lower chance read back", r["cm"] == M.condition_max(r["full"]) and r["lc"] == M.condition_lower_chance(r["full"]), r["full"])


def check_holecall(t):
    """C3: a hole call on a fresh item: holes (hole-capable items) or one condition (other items) with the chance of the item's defense."""
    for r in by_kind("clo_s2", "holecall"):
        full, n = "Base." + r["full"][5:], r["n"]
        part = M.PART_NAMES.index(r["part"])
        d = M.item_defense(r["full"], part, "scratch" if r["flag"] == "true" else "bite")
        p = M.chance_damage_after_block(d)
        if M.can_have_holes(r["full"]):
            t.check("C3 hole chance after a block", abs(z(r["hole"] / n, p, n)) < SIGMA, f"{r['full']} flag {r['flag']}: {r['hole'] / n:.3f} vs {p:.3f}")
            lost = {int(k.split(":")[0]): int(k.split(":")[1]) for k in r["cond"].split()}
            t.check("C1 condition lost with the hole", set(lost) <= {0, -M.condition_loss_per_hole(r["full"])}, f"{r['full']} {r['cond']}")
        else:
            q = p / M.condition_lower_chance(r["full"])
            lost = {int(k.split(":")[0]): int(k.split(":")[1]) for k in r["cond"].split()}
            t.check("C4 holeless item loses one condition", r["hole"] == 0 and abs(z(lost.get(-1, 0) / n, q, n)) < SIGMA + 1.5, f"{r['full']} flag {r['flag']}: {lost.get(-1, 0) / n:.3f} vs {q:.3f}")


def check_thermal(t):
    """T7 with holes: insulation and wind resistance of the 17 nodes after one update (probe c14)."""
    one = {"Base.Jacket_Padded", "Base.Tshirt_Sport", "Base.Trousers_Denim", "Base.Hat_WinterHat", "Base.Gloves_LeatherGlovesBrown", "Base.Shoes_Black"}
    for r in by_kind("clo_s2", "thermal"):
        full = r["full"]
        if full not in one:
            continue
        out = M.Outfit()
        it = out.wear(full)
        tag = r["tag"]
        wet = 0.0
        if tag == "hole Torso_Upper":
            out.add_hole(it, 6)
        elif tag == "half condition":
            it["cond"] = M.condition_max(full) // 2
        elif tag == "wet 50":
            wet = 0.5
        ins = [float(x) for x in r["ins"].split(",")]
        wnd = [float(x) for x in r["wind"].split(",")]
        for node in range(17):
            if tag == "hole Torso_Upper" and node == 6 and 6 not in M.covered_parts(full):
                pass
            mi, mw, _ = M.node_values(out, node, lambda i: wet)
            if tag == "hole Torso_Upper" and node == 6 and 6 not in M.covered_parts(full):
                continue
            t.check("I1 node insulation and wind resistance with holes, condition, wetness, dirt and blood", abs(mi - ins[node]) < 2e-4 and abs(mw - wnd[node]) < 2e-4,
                    f"{full} {tag} node {node}: oracle {ins[node]} {wnd[node]} model {mi:.5g} {mw:.5g}")


def expected_defense(out, bullet_parts=()):
    """The reads of simcheck-style cases: bite 0..17, scratch 0..17, then bullet at the listed parts."""
    got = [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)]
    return got + [out.defense(p, "bullet") for p in bullet_parts]


def check_cases(t):
    """The case families of tests/sim/cases/clothing (run id clo_cases): defense, condition, layers, holes, patches."""
    results = {r["id"]: r for r in rows("clo_cases") if r.get("format") == "pzr-sim-result/1"}
    for name in ("defense", "condition", "layers", "holes", "patches"):
        for line in (ROOT / "tests/sim/cases/clothing" / f"{name}.jsonl").read_text().splitlines():
            c = json.loads(line)
            r = results.get(c["id"])
            if r is None or not r["ok"]:
                t.check("cases answered", False, f"{c['id']}: {None if r is None else r.get('error')}")
                continue
            t.check("cases answered", True)
            reads, pr = r["reads"], c["params"]
            out = M.Outfit()
            its = [out.wear(f) for f in pr["items"]]
            if name == "defense":
                want = expected_defense(out, range(18)) if False else [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)] + [out.defense(p, "bullet") for p in range(18)]
                want += [len(M.covered_parts(pr["items"][0])), M.condition_max(pr["items"][0])]
                t.check("D1 case: defense of one worn item", all(abs(a - b) < 1e-4 for a, b in zip(reads, want)) and len(reads) == len(want), f"{c['id']}: {reads[:3]}...")
            elif name == "condition":
                full = pr["items"][0]
                cm = M.condition_max(full)
                its[0]["cond"] = max(0, min(cm, pr["condition"]))
                want = [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)] + [out.defense(p, "bullet") for p in range(18)]
                want += [its[0]["cond"], 100.0 * its[0]["cond"] / cm]
                t.check("D4 case: defense and condition at a set condition", all(abs(a - b) < 1e-3 for a, b in zip(reads, want)) and len(reads) == len(want), f"{c['id']}: {reads[-2:]} vs {want[-2:]}")
            elif name == "layers":
                if reads[0] < 2:                               # a conflicting pair: the later item alone is worn (W2)
                    out = M.Outfit()
                    out.wear(pr["items"][1])
                    t.check("W2 case: the later item of a conflicting pair is the one left", reads[0] == 1 and all(abs(a - b) < 1e-4 for a, b in zip(reads[1:], [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)])), c["id"])
                    continue
                want = [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)]
                t.check("D3 case: two layers", all(abs(a - b) < 1e-4 for a, b in zip(reads[1:], want)), f"{c['id']}")
            elif name == "holes":
                full = pr["items"][0]
                made = out.add_hole(its[0], pr["hole_part"])
                want = [made, len(its[0]["holes"]), its[0]["cond"], M.condition_loss_per_hole(full) if M.can_have_holes(full) else reads[3]]
                want += [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)]
                ok = reads[0] == want[0] and reads[1] == want[1] and reads[2] == want[2] and all(abs(a - b) < 1e-4 for a, b in zip(reads[4:], want[4:]))
                t.check("C2 case: a hole call and its cost", ok, f"{c['id']}: oracle {reads[:4]} model {want[:4]}")
            elif name == "patches":
                full, part = pr["items"][0], pr["part"]
                if pr["with_hole"]:
                    out.add_hole(its[0], part)
                out.add_patch(its[0], part, M.FABRIC_OF_STRIPS[pr["fabric"]])
                want = [len(its[0]["holes"]), 1, its[0]["cond"]]
                want += [out.defense(p, "bite") for p in range(18)] + [out.defense(p, "scratch") for p in range(18)]
                t.check("D6 case: a patch closes a hole and gives its own defense", all(abs(a - b) < 1e-4 for a, b in zip(reads, want)) and len(reads) == len(want), f"{c['id']}: oracle {reads[:3]} model {want[:3]}")


def check_wearing(t):
    """W1 to W3: the pair matrix of probe c3 against the group's own exclusion table (read from the game in the same run)."""
    pairs = by_kind("clo_s3", "pair")
    excl = {r["a"]: {x[1:] for x in r["grp"].split() if x.startswith("x")} for r in pairs}
    for r in pairs:
        a = r["a"]
        t.check("W2 wearing a later item replaces the same location", r.get("same") == "1", f"{a}: {r.get('same')}")
        for key in ("both", "onlya", "onlyb", "none"):
            for b in r[key].split():
                conflict = b in excl[a]
                want = "onlyb" if conflict else "both"
                t.check("W1 a later item removes exactly the worn items whose location excludes it", key == want and (b in excl[a]) == (a in excl.get(b, set())),
                        f"{a} then {b}: oracle {key}, exclusive {conflict}")


def check_patch_condition(t):
    """D7: the condition a patch gives back, for every clothing item that can have holes (probe c18)."""
    for r in by_kind("clo_s4", "patchcond"):
        if r["made"] != "true":
            continue
        out = M.Outfit()
        it = out.wear(r["full"])
        out.add_hole(it, sorted(M.covered_parts(r["full"]))[0])
        c1 = it["cond"]
        out.add_patch(it, sorted(M.covered_parts(r["full"]))[0], "Leather")
        t.check("D7 a patch gives back the hole's condition less 2, at least 1", (c1, it["cond"], r["holes"]) == (r["c1"], r["c2"], 0), f"{r['full']}: oracle {r['c1']} {r['c2']} model {c1} {it['cond']}")


def check_patch_levels(t):
    for r in by_kind("clo_s3", "patchlvl"):
        out = M.Outfit(r["tailoring"])
        it = out.wear("Base.Jacket_Padded")
        out.add_hole(it, 6)
        out.add_patch(it, 6, M.FABRIC_OF_STRIPS[r["fab"]])
        t.check("D6 patch defense by fabric and tailoring level", (r["bite"], r["scr"], r["holes"], r["cond"]) == (out.defense(6, "bite"), out.defense(6, "scratch"), 0, 10),
                f"{r['fab']} level {r['tailoring']}: oracle {r['bite']} {r['scr']} model {out.defense(6, 'bite')} {out.defense(6, 'scratch')}")


def check_wet(t):
    """R1: wetting in rain (item wetness and body wetness per update), indoors none; the shirt under a jacket stays dry (probe c7, c16)."""
    for r in by_kind("clo_s2", "wet"):
        if r["wet0"] or r["rain"] <= 0 or r["name"].startswith("dry") or "indoors" in r["name"]:
            continue
        full = r["worn"]
        u1 = [x for x in r["rows"] if x["u"] == 1][0]
        m = 4.5
        body = M.body_wet_rate(r["rain"], m, M.Outfit_covered(full))
        t.check("R1 body wetness per update in rain", abs(u1["body"] - body) < 2e-5, f"{full} rain {r['rain']}: oracle {u1['body']} model {body}")
        if full:
            want = M.item_wet_rate(full, r["rain"], m)
            t.check("R1 item wetness per update in rain", abs(float(u1["items"]) - want) < 2e-5, f"{full} rain {r['rain']}: oracle {u1['items']} model {want}")
    for r in by_kind("clo_s2", "wet"):
        if "indoors" in r["name"] and r["rain"] > 0:
            t.check("R1 no wetting indoors", all(float(x["body"]) == 0 and all(float(v or 0) == 0 for v in x["items"].split(",")) for x in r["rows"]), r["name"])
    for r in by_kind("clo_s4", "wetitem"):
        if r.get("g0") is None:
            continue
        t.check("R1 item wetness per update in rain 1 at water resistance 0 and at its own, all clothing items", abs(r["g0"] - M.item_wet_rate(r["full"], 1.0, 4.5, 0.0)) < 2e-5
                and abs(r["gown"] - M.item_wet_rate(r["full"], 1.0, 4.5)) < 2e-5, f"{r['full']}: oracle {r['g0']} {r['gown']} model {M.item_wet_rate(r['full'], 1.0, 4.5, 0.0)} {M.item_wet_rate(r['full'], 1.0, 4.5)}")
    for r in by_kind("clo_s3", "wres"):
        t.check("R1 item wetness per update falls linearly with water resistance", abs(r["per_update"] - M.item_wet_rate("Base.Tshirt_Sport", 1.0, 4.5, r["w"])) < 1e-6, f"w {r['w']}")
    for r in by_kind("clo_s3", "wmult"):
        t.check("R1 wetness per update is proportional to the update multiplier and not to the day length", abs(r["per_update"] - M.item_wet_rate("Base.Tshirt_Sport", 1.0, r["m"])) < 1e-6, f"m {r['m']} {r['minutes_per_day']}")


def check_drying(t):
    for r in by_kind("clo_s3", "dry"):
        want = M.dry_rate_shirt(r["temp"])
        t.check("R2 drying per update of a T-shirt by air temperature", abs(-r["per_update"] - want) < 0.0025, f"{r['temp']}: oracle {-r['per_update']:.5f} model {want:.5f}")


def check_speed(t):
    base = [float(x) for x in by_kind("clo_s3", "speedbase")[0]["v"].split()]
    for r in by_kind("clo_s3", "speeditem"):
        v = [float(x) for x in r["v"].split()]
        t.check("S1 run and combat speed modifiers of items change no speed reading", all(abs(v[i] - base[i]) < 1e-6 for i in (0, 1, 4, 5)), f"{r['full']}: {v}")
        t.check("S2 discomfort reading is the item's modifier and the statistic rises by 0.0125 x m x modifier", abs(v[2] - r["disc"]) < 1e-6 and abs(v[3] - 0.0125 * 4.5 * r["disc"]) < 1e-6, f"{r['full']}: {v[2:4]} vs {r['disc']}")


def check_weight(t):
    for r in by_kind("clo_s3", "wetweight"):
        for kv in r["v"].split():
            w, wt = kv.split(":")
            t.check("S3 an item weighs a quarter more when wet through", abs(float(wt) - r["base"] * (1 + 0.25 * float(w) / 100)) < 1e-4, f"{r['full']} wetness {w}")


def check_thermal_layers(t):
    """I1 (c): a T-shirt under the padded jacket, and five items together."""
    for r in by_kind("clo_s2", "thermal"):
        if r["tag"] not in ("layers", "outfit"):
            continue
        out = M.Outfit()
        for f in (["Base.Tshirt_Sport", "Base.Jacket_Padded"] if r["tag"] == "layers" else ["Base.Tshirt_Sport", "Base.Jacket_Padded", "Base.Trousers_Denim", "Base.Shoes_Black", "Base.Hat_WinterHat"]):
            out.wear(f)
        if r["tag"] == "outfit":
            out.items = [it for it in out.items if it["full"] != "Base.Jacket_Padded"]          # the hat, worn last, removes the hooded jacket whose location excludes it (W2)
        ins = [float(x) for x in r["ins"].split(",")]
        wnd = [float(x) for x in r["wind"].split(",")]
        for node in range(17):
            mi, mw, _ = M.node_values(out, node)
            t.check("I1 layers add on a node", abs(mi - ins[node]) < 2e-4 and abs(mw - wnd[node]) < 2e-4, f"{r['tag']} node {node}: oracle {ins[node]} {wnd[node]} model {mi:.5g} {mw:.5g}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--show", type=int, default=6)
    args = ap.parse_args()
    t = Tally(args.show)
    check_items(t)
    check_condition_sweep(t)
    check_layers(t)
    check_hits(t)
    check_hit_wear(t)
    check_ctf(t)
    check_fall_outcomes(t)
    check_perhole(t)
    check_holecall(t)
    check_thermal(t)
    check_thermal_layers(t)
    check_wearing(t)
    check_patch_levels(t)
    check_patch_condition(t)
    check_wet(t)
    check_drying(t)
    check_speed(t)
    check_weight(t)
    check_cases(t)
    return 1 if t.report() else 0


if __name__ == "__main__":
    sys.exit(main())
