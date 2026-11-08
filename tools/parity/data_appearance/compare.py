#!/usr/bin/env python3
"""Comparison of the engine's appearance data with the oracle's explore runs (harness data_appearance).

    python3 tools/parity/data_appearance/compare.py [--engine FILE] [--cases FILE] [--show N]
    python3 tools/parity/data_appearance/compare.py --self-test

The engine dump (one JSON line per case) is written by `data_appearance_probe appearance` (pz-data-appearance: the file lines) and, added to it, `actors_probe looks --append`
(pz-actors: the draws). Exact part: the lists, styles, clothing assets, decals and lookups the engine prints must
equal the golden dump line by line (stock, one mod, four mods). Statistical part: the dressing and hair draws must meet the rates of the spec (5 sigma, 6 sigma for the hair
histograms of the spec) and agree with the golden counts (two-sample test at the same sigma); deterministic
invariants (worn order, exclusion, empty cases) must be exact. Exit status 0: no difference. Python 3.11+, stdlib only.
"""
import argparse
import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
HERE = Path(__file__).resolve().parent
GOLDEN = ROOT / ".local" / "golden" / "explore"
RUNS = ROOT / "tests" / "oracle" / "appearance" / "runs.json"
DEFAULT_ENGINE = engine_out(ROOT) / "data_appearance.jsonl"
DEFAULT_CASES = HERE / "cases.tsv"
INSTALL_MEDIA = ROOT / ".local" / "oracle-install" / "media"

DRESS_SIGMAS = 5.0
HAIR_SIGMAS = 6.0
# Slack of a rate check, in draws: a rate that expects fewer than this many draws is held to the slack.
MIN_SLACK_DRAWS = 1.5
GOLDEN_LABELS = {"stock": "stock", "zzapp": "zzapp", "zzall": "zzall"}
DRESS_LABELS = {"dress_app": "dress_app", "dress_all": "dress_all"}
MOD_ITEM = "ZzApp.Zz"
# O10: brightness is drawn in [0.2, 0.9) (the oracle server sets NoBlackClothes) and saturation below 0.6; rounding the
# channels to 1/255 moves the measured saturation up to 0.611, so 0.62 is the bound the spec gives.
BRIGHTNESS_LOW, BRIGHTNESS_HIGH, SATURATION_HIGH = 0.2, 0.9, 0.62


class Report:
    def __init__(self, title):
        self.title, self.checked, self.failures = title, 0, []

    def expect(self, condition, what):
        self.checked += 1
        if not condition:
            self.failures.append(what)

    def equal(self, got, want, what):
        self.expect(got == want, f"{what}: got {got!r} want {want!r}")

    def near(self, got, want, tolerance, what):
        self.expect(abs(got - want) <= tolerance, f"{what}: got {got} want {want} +-{tolerance}")

    def rate(self, count, n, p, what, sigmas=DRESS_SIGMAS):
        """`count` successes of `n` trials with probability `p`, within `sigmas` standard deviations."""
        sd = math.sqrt(max(n * p * (1 - p), 1e-9))
        self.expect(abs(count - n * p) <= max(sigmas * sd, MIN_SLACK_DRAWS),
                    f"{what}: {count}/{n} vs p={p:.4f} (expected {n * p:.1f} +-{sigmas * sd:.1f})")

    def same_rate(self, count_a, n_a, count_b, n_b, what, sigmas=DRESS_SIGMAS):
        """Two samples of one rate: engine and golden agree within `sigmas` standard errors."""
        pooled = (count_a + count_b) / (n_a + n_b)
        se = math.sqrt(max(pooled * (1 - pooled) * (1 / n_a + 1 / n_b), 1e-12))
        slack = MIN_SLACK_DRAWS / min(n_a, n_b)
        self.expect(abs(count_a / n_a - count_b / n_b) <= max(sigmas * se, slack),
                    f"{what}: engine {count_a}/{n_a} golden {count_b}/{n_b}")


# ---- reading --------------------------------------------------------------------------------------------------

def golden_lines(label, runs):
    rows = []
    for raw in (GOLDEN / runs[label] / "snapshots.jsonl").read_text(encoding="utf-8").splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            rows.append(row.get("text") or "")
    return rows


def keyed(lines):
    """`key :: value` lines as a dict (the last one wins)."""
    by = {}
    for line in lines:
        if " :: " in line:
            key, value = line.split(" :: ", 1)
            by[key] = value
    return by


def read_cases(path):
    cases = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            cells = line.split("\t")
            cells = [c[1:-1] if len(c) >= 2 and c[0] == '"' and c[-1] == '"' else c for c in cells]
            cases.append(dict(id=cells[0], kind=cells[1], mods=cells[2], cells=cells[3:]))
    return cases


def read_engine(path):
    engine = {}
    for text in Path(path).read_text(encoding="utf-8").splitlines():
        if text.strip():
            row = json.loads(text)
            engine[row["case"]] = row
    return engine


# ---- exact part -----------------------------------------------------------------------------------------------

def check_lines(report, case, engine, runs):
    """Every line of the golden dump equals the engine's line of the same key, and no engine line is extra."""
    golden = golden_lines(GOLDEN_LABELS[case["id"]], runs)
    wanted = keyed(golden)
    got = keyed(engine["lines"])
    report.equal(len(engine["lines"]), len(golden), f"{case['id']}: number of lines")
    for key in wanted:
        report.expect(key in got, f"{case['id']}: engine has no line {key!r}")
        if key in got:
            report.equal(got[key], wanted[key], f"{case['id']}: {key}")
    for key in got:
        report.expect(key in wanted, f"{case['id']}: engine line {key!r} is not in the golden dump")


def check_decal_files(report, case, engine):
    """D5: the decal files the stock groups name, as the files say (texture, rectangle, usable)."""
    import xml.etree.ElementTree as ET
    report.equal(len(engine["lines"]), 60, "stock decal files (spec D5: 60)")
    for line in engine["lines"]:
        cells = line.split("\t")
        path = INSTALL_MEDIA / "clothing" / "clothingDecals" / (cells[0] + ".xml")
        root = ET.parse(path).getroot()
        field = lambda tag: (root.find(tag).text or "")
        x, y, w, h = (int(field(t)) for t in ("x", "y", "width", "height"))
        want = [cells[0], field("texture"), str(x), str(y), str(w), str(h), str(bool(field("texture").strip()) and x >= 0 and y >= 0 and w > 0 and h > 0).lower()]
        report.equal(cells, want, f"decal file {cells[0]}")
        report.equal(cells[2:6], ["102", "118", "52", "52"], f"decal file {cells[0]}: the rectangle every stock file has")


# ---- dressing -------------------------------------------------------------------------------------------------

def parse_counts(text):
    out = {}
    for token in text.split():
        name, count = token.rsplit("=", 1)
        out[name] = int(count)
    return out


def golden_dress(label, runs):
    """(outfit, female) -> n, empty, presence, sequences, top, stats text per item."""
    result = {}
    for line in golden_lines(label, runs):
        m = re.match(r"dress (.*) female=(true|false) n=(\d+) empty=(\d+) :: (.*)$", line)
        if m:
            key = (m.group(1), m.group(2) == "true")
            result[key] = dict(n=int(m.group(3)), empty=int(m.group(4)), presence=parse_counts(m.group(5)), stats={})
        m = re.match(r"order (.*) female=(true|false) sequences=(\d+) top=(.*) x(\d+)$", line)
        if m:
            entry = result[(m.group(1), m.group(2) == "true")]
            entry.update(sequences=int(m.group(3)), top=m.group(4), top_count=int(m.group(5)))
        m = re.match(r"stat (.*) f=(true|false) (\S+) :: (.*)$", line)
        if m:
            result[(m.group(1), m.group(2) == "true")]["stats"][m.group(3)] = parse_stat(m.group(4))
    return result


def parse_range(text):
    m = re.match(r"([\d.]+)\.\.([\d.]+) mean ([\d.]+)", text)
    return None if text == "none" else tuple(float(x) for x in m.groups())


def parse_stat(text):
    stat = {}
    m = re.search(r"hue n=(\d+) min=(-?[\d.]+) max=(-?[\d.]+) mean=(-?[\d.]+) distinct=(\d+)", text)
    stat["hue"] = dict(n=int(m.group(1)), min=float(m.group(2)), max=float(m.group(3)), mean=float(m.group(4)), distinct=int(m.group(5)))
    m = re.search(r"tintwhite=(\d+)/(\d+)", text)
    stat["tint_white"], stat["tint_total"] = int(m.group(1)), int(m.group(2))
    for name in ("bri", "sat", "r", "g", "b"):
        m = re.search(name + r"\[([^\]]*)\]", text)
        stat[name] = parse_range(m.group(1)) if m else None
    for name in ("base", "choice", "decal"):
        m = re.search(name + r"\{([^}]*)\}", text)
        stat[name] = parse_counts(m.group(1)) if m else {}
    return stat


def dress_cases(cases, engine, label):
    """(outfit, female) -> the engine's result, for the cases of one run label."""
    result = {}
    for case in cases:
        if case["kind"] == "dress" and case["id"].startswith(label + ":"):
            row = engine[case["id"]]
            result[(case["cells"][0], case["cells"][1] == "female")] = row
    return result


def check_dress_against_golden(report, label, engine_rows, golden):
    for key, grow in golden.items():
        erow = engine_rows.get(key)
        report.expect(erow is not None, f"{label} {key}: engine case missing")
        if erow is None:
            continue
        what = f"{label} {key[0]!r}/{'f' if key[1] else 'm'}"
        n_e, n_g = erow["n"], grow["n"]
        report.equal(n_e, n_g, f"{what}: number of dressings")
        report.same_rate(erow["empty"], n_e, grow["empty"], n_g, f"{what}: nothing worn")
        for item in sorted(set(erow["presence"]) | set(grow["presence"])):
            report.same_rate(erow["presence"].get(item, 0), n_e, grow["presence"].get(item, 0), n_g, f"{what}: {item}")
        if grow.get("sequences") == 1 and erow["sequences"] == 1:
            report.equal(erow["top"], grow["top"], f"{what}: worn order")
        for item, gstat in grow["stats"].items():
            check_item_stats(report, what + " " + item, erow["stats"].get(item), gstat)


def check_item_stats(report, what, estat, gstat):
    report.expect(estat is not None, f"{what}: engine has no statistics")
    if estat is None:
        return
    n = estat["count"]
    gn = gstat["hue"]["n"]
    # hue: none (0 everywhere) or 200 steps from -1.00 to 0.99
    if gstat["hue"]["distinct"] == 1:
        report.expect(estat["hue_min"] == estat["hue_max"] == 0.0, f"{what}: hue stays 0")
    else:
        report.expect(-1.0 <= estat["hue_min"] and estat["hue_max"] <= 0.99 + 1e-6, f"{what}: hue range")
        report.near(estat["hue_mean"], gstat["hue"]["mean"], DRESS_SIGMAS * 0.5774 * math.sqrt(1 / n + 1 / gn), f"{what}: hue mean")
        if min(n, gn) >= 5000:
            report.equal(estat["hue_distinct"], gstat["hue"]["distinct"], f"{what}: distinct hues")
    # tint: white or a colour
    if gstat["tint_white"] in (0, gstat["tint_total"]):
        want_white = n if gstat["tint_white"] == gstat["tint_total"] else 0
        report.equal(estat["tint_white"], want_white, f"{what}: white tints")
    else:
        report.same_rate(estat["tint_white"], n, gstat["tint_white"], gstat["tint_total"], f"{what}: white tints")
    for name, key in (("bri", "brightness"), ("sat", "saturation")):
        grange, erange = gstat[name], estat[key]
        if grange is None:
            report.expect(erange is None, f"{what}: no {key} to show")
            continue
        report.expect(erange is not None, f"{what}: {key} present")
        if erange is None:
            continue
        tolerance = DRESS_SIGMAS * 0.2 * math.sqrt(1 / n + 1 / gn)
        report.near(erange["mean"], grange[2], tolerance, f"{what}: mean {key}")
        if name == "bri":
            report.expect(BRIGHTNESS_LOW - 1e-6 <= erange["min"] and erange["max"] <= BRIGHTNESS_HIGH, f"{what}: {key} range")
        else:
            report.expect(erange["max"] <= SATURATION_HIGH, f"{what}: {key} range")
    for name in ("base", "choice", "decal"):
        e_counts, g_counts = estat[name], gstat[name]
        report.equal(sorted(e_counts), sorted(g_counts), f"{what}: {name} values")
        for value in sorted(set(e_counts) | set(g_counts)):
            report.same_rate(e_counts.get(value, 0), n, g_counts.get(value, 0), gn, f"{what}: {name} {value}")


def check_dress_expectations(report, app, everything):
    """The rules of the spec (O3 to O9, D4) checked on the engine's own numbers."""
    def rates(outfit, female, probs, sigmas=DRESS_SIGMAS):
        row = app[(outfit, female)]
        for item, p in probs.items():
            report.rate(row["presence"].get(MOD_ITEM + item, 0), row["n"], p, f"{outfit}/{female} {item}", sigmas)

    rates("ZzO_Probs", False, dict(ItA=1, ItB=.3, ItC=0, ItD=1, ItE=.5, ItF=0, ItG=.05, ItH=.95, ItI=1))
    rates("ZzO_Probs", True, dict(ItA=1, ItB=.3, ItC=0, ItD=1, ItE=.5, ItF=0, ItG=.05, ItH=.95, ItI=1))
    rates("ZzO_BadProb", False, dict(ItA=0, ItB=.5, ItC=.1, ItD=0, ItE=.5, ItF=.9, ItG=0))
    rates("ZzO_Float", False, dict(ItA=.5, ItB=1, ItC=0, ItD=1, ItE=0, ItF=0, ItG=.5, ItH=.25, ItI=0, ItJ=.1, ItK=0, ItL=0))
    rates("ZzO_Sub", False, dict(ItC=.25, Sub1=.25, Sub2=.25, Sub3=.25, ItD=.5 / 3, SubT1=.5 / 3, SubT2=.5 / 3, ItA=.1, ItB=.1))
    rates("ZzO_Nest", False, dict(ItC=.5, Sub1=1 / 6, Nest1=1 / 6, Nest2=1 / 6))
    for key in (("ZzO_Empty", False), ("ZzO_FemaleOnly", False), ("NoSuchOutfit", False), ("", False), ("   ", False),
                ("ZzO_MaleOnly", True), ("ZzO_GuidPad", False), ("ZzO_GuidMod", False)):
        report.equal(app[key]["empty"], app[key]["n"], f"dress {key}: nothing worn")
    row = app[("zzo_probs", False)]
    report.expect(row["empty"] == 0, "outfit name lookup ignores case")
    # default clothing
    d = app[("ZzO_Default", False)]
    n, pres = d["n"], d["presence"]
    vest, tshirt, decal = (pres.get("Base." + x, 0) for x in ("Vest_DefaultTEXTURE_TINT", "Tshirt_DefaultTEXTURE_TINT", "Tshirt_DefaultDECAL_TINT"))
    report.equal(pres.get("Base.Trousers_DefaultTEXTURE_HUE", 0), n, "default outfit always has default pants (hue form)")
    report.equal(vest + tshirt + decal, n, "default outfit always has exactly one default top")
    report.rate(vest, n, .5, "top is a vest half of the time")
    report.rate(decal, n, .125, "T-shirt with decal: 1/2 * 1/4")
    report.rate(tshirt, n, .375, "plain T-shirt: 1/2 * 3/4")
    for name, key in (("ZzO_PantsTint", "Base.Trousers_DefaultTEXTURE_TINT"), ("ZzO_PantsTexture", "Base.Trousers_DefaultTEXTURE"),
                      ("ZzO_PantsOnly", "Base.Trousers_DefaultTEXTURE_HUE")):
        report.equal(app[(name, False)]["presence"], {key: app[(name, False)]["n"]}, f"{name}: only the pants of its kind")
    top_only = app[("ZzO_TopOnly", False)]
    report.rate(top_only["presence"].get("Base.Tshirt_DefaultDECAL_TINT", 0), top_only["n"], .125, "top only: decal T-shirt rate")
    report.expect(not any("Trousers" in k for k in top_only["presence"]), "top only: no pants")
    report.expect(set(app[("ZzO_TopTexture", False)]["presence"]) <= {"Base.Vest_DefaultTEXTURE", "Base.Tshirt_DefaultTEXTURE", "Base.Tshirt_DefaultDECAL"},
                  "texture tops when tint is not allowed")
    report.expect("Base.Tshirt_DefaultDECAL_TINT" not in app[("ZzO_TopNoDecal", False)]["presence"], "no decal T-shirt when m_AllowTShirtDecal is false")
    for name in ("ZzO_TopTorsoHidden", "ZzO_TopChestHidden", "ZzO_TopWholeHidden"):
        report.expect("Base.Tshirt_DefaultDECAL_TINT" not in app[(name, False)]["presence"], f"{name}: no decal T-shirt while the torso is hidden")
    inactive = app[("ZzO_TopMaskInactive", False)]
    report.rate(inactive["presence"].get("Base.Tshirt_DefaultDECAL_TINT", 0), inactive["n"], .125, "an inactive hiding item does not hide the torso")
    report.equal(set(app[("ZzO_Bools", False)]["presence"]), {MOD_ITEM + "ItA", "Base.Trousers_DefaultTEXTURE_TINT"},
                 "boolean forms 0/1/FALSE/' true '/yes/blank: no top, pants, tint pants")
    report.equal(set(app[("ZzO_Bools2", False)]["presence"]), {"Base.Trousers_DefaultTEXTURE_HUE", "Base.Tshirt_DefaultTEXTURE", "Base.Vest_DefaultTEXTURE"},
                 "invalid boolean text is false even where the default is true")
    report.expect("Base.Tshirt_DefaultDECAL_TINT" in app[("ZzO_Bools3", False)]["presence"], "boolean forms 0/1/true")
    z = MOD_ITEM
    exact = [
        ("ZzO_Slots", {z + "Hat2": 100, z + "ItB": 100, z + "ItD": 100, z + "ItL": 100}, "two items of one location: the later wins"),
        ("ZzO_FullHat", {z + "FullHat": 100, z + "ItB": 100}, "a full hat removes the hat and the mask"),
        ("ZzO_Exclusive", {z + "SkirtI": 100, z + "ItB": 100}, "exclusive: skirt after pants"),
        ("ZzO_Exclusive2", {z + "PantsI": 100, z + "ItB": 100}, "exclusive both ways: pants after skirt"),
        ("ZzO_Broken", {z + "ItA": 100}, "broken items are skipped"),
        ("ZzO_Names", {z + "ItA": 100}, "an item whose script spells the clothing item name differently is not found"),
        ("Outfit", {z + "ItA": 100}, "an unnamed outfit is called Outfit"),
        ("ZzO_Dup", {z + "ItB": 100}, "two outfits of one name in one mod file: the later"),
        ("ZzO_CaseDup", {z + "ItB": 100}, "names that differ in case: the later"),
        ("ZzO_Over", {z + "ItA": 100}, "one mod keeps its own ZzO_Over"),
        ("ZzO_Unknown", {z + "ItA": 100}, "unknown elements and texture lists are harmless"),
        ("ZzO_MaleOnly", {z + "ItA": 100}, "male outfit"),
        ("ZzO_GuidCase", {z + "ItA": 50}, "a guid compares ignoring case"),
        ("ZzO_Mismatch", {"ZzApp.ZzDupGuidY": 50, "ZzApp.ZzMismatch": 50}, "a shared guid: both references give the later file"),
    ]
    for name, want, what in exact:
        report.equal(app[(name, False)]["presence"], want, what)
    report.equal(app[("ZzO_FemaleOnly", True)]["presence"], {z + "ItA": 100}, "female outfit")
    report.equal(app[("ZzO_Order", False)]["top"], ">".join(z + x for x in ("ItG", "ItA", "ItB", "ItD", "ItL", "ItC")),
                 "worn order follows the order of the locations")
    report.equal(app[("ZzO_Spawn", False)]["top"], f"{z}SpawnI>Base.ElbowPad_Right_Tactical", "spawn-with: the game's guid is found, the mod's own is not")
    check_property_statistics(report, app[("ZzO_Props", False)])
    # four mods
    a = everything
    for name, want, what in (
        ("ZzO_Over", {"ZzAppB.ZzBItem": 100}, "a later mod replaces an outfit of an earlier mod"),
        ("ZzO_Dup", {"ZzAppB.ZzBItem": 100}, "later mod, two outfits of one name in its file: the later"),
        ("ZzO_CaseDup", {"ZzAppB.ZzBItem": 100}, "later mod, name in another case"),
        ("police", {"Base.Hat_Army": 100, "Base.Shirt_Denim": 100}, "a mod outfit replaces the game outfit (case ignored)"),
        ("Police", {"Base.Hat_Army": 100, "Base.Shirt_Denim": 100}, "lookup by the game's spelling finds the replacement"),
        ("ZzO_BOnly", {"ZzAppB.ZzBItem": 100}, "mod outfit"),
        ("ZzO_FromCommon", {"ZzAppC.ZzCItem": 100}, "a broken version file: the common/ file is used"),
        ("ZzO_DMain", {"ZzAppD.ZzDItema": 50}, "outfit file with x_include: its own outfit"),
        ("ZzO_DIncluded", {"ZzAppD.ZzDItemb": 50}, "outfit file with x_include: the included outfit"),
    ):
        report.equal(a[(name, False)]["presence"], want, what)
    report.equal(a[("ZzO_BrokenFile", False)]["empty"], 20, "an outfit of the broken file does not exist")
    report.equal(a[("ZzO_MaleOnly", True)]["presence"], {"ZzAppB.ZzBItem": 100}, "the same name in the female list is another outfit")
    report.equal(a[("ZzO_MaleOnly", False)]["presence"], {z + "ItA": 100}, "the male list entry is untouched")


def check_property_statistics(report, props):
    """O5, D4: hue, tint, texture positions and decals of the items of outfit ZzO_Props (20,000 dressings)."""
    stats, n = props["stats"], props["n"]
    s = stats[MOD_ITEM + "HueI"]
    report.near(s["hue_min"], -1.0, 1e-6, "random hue: lowest value -1.00")
    report.near(s["hue_max"], 0.99, 1e-6, "random hue: highest value 0.99")
    report.equal(s["hue_distinct"], 200, "random hue: 200 values")
    report.near(s["hue_mean"], -0.005, 0.03, "random hue mean")
    report.equal(s["tint_white"], n, "an item with a hue and no tint stays white")
    for item in ("TintI", "BothI"):
        s = stats[MOD_ITEM + item]
        report.equal(s["tint_white"], 0, f"{item}: the tint is never white")
        report.expect(s["brightness"]["min"] >= 0.2 - 1e-6 and s["brightness"]["max"] <= 0.9, f"{item}: brightness within [0.2, 0.9)")
        report.near(s["brightness"]["mean"], 0.55, 0.01, f"{item}: mean brightness")
        report.expect(s["saturation"]["max"] <= 0.62, f"{item}: saturation at most 0.6 (channels are rounded)")
        report.near(s["saturation"]["mean"], 0.30, 0.01, f"{item}: mean saturation")
    s = stats[MOD_ITEM + "TexI"]
    for i in range(3):
        report.rate(s["base"].get(str(i), 0), n, 1 / 3, f"base texture {i}")
    for i in range(4):
        report.rate(s["choice"].get(str(i), 0), n, 1 / 4, f"texture choice {i}")
    hue_item = stats[MOD_ITEM + "HueI"]
    report.expect(hue_item["base"] == {"0": n} and hue_item["choice"] == {"-1": n}, "one base texture gives 0, no choices give -1")
    s = stats[MOD_ITEM + "DecalI"]
    for name, repeats in (("ZzD0", 2), ("ZzD1", 3), ("ZzD2", 3), ("ZzD3", 2)):
        report.rate(s["decal"].get(name, 0), n, repeats / 10, f"decal {name} is picked in proportion to its repeats")
    for item in ("DecalMiss", "DecalBlank"):
        report.equal(stats[MOD_ITEM + item]["decal"], {"nil": n}, f"{item}: no decal")
    report.equal(stats[MOD_ITEM + "DecalGame"]["decal"], {"ZzDSpiffo": n}, "the decal of the replacing group")


# ---- hair -----------------------------------------------------------------------------------------------------

def golden_hair(runs):
    by = keyed(golden_lines("hair", runs))
    return by


def histogram(text):
    out = {}
    for name, count in re.findall(r"(ImmutableColor \([^)]*\)|\S+?)=(\d+)(?: |$)", text):
        out[name] = int(count)
    return out


def check_hair(report, cases, engine, runs):
    golden = golden_hair(runs)
    rows = {}
    for case in cases:
        if case["kind"] == "hair":
            rows[case["cells"][0]] = engine[case["id"]]
    n = 6000
    for outfit, row in rows.items():
        what = f"hair {outfit!r}"
        for sex in ("male", "female"):
            gvalid = golden[f"valid {sex} {outfit}"].split(" ", 1)[1].split(",")
            gvalid = [] if gvalid == [""] else gvalid
            if outfit == "":
                # The oracle probe's own model of the valid styles applies the restrictions to the empty name too,
                # which the game does not (spec C3); the draws are the evidence, so compare their support instead.
                support = set(histogram(golden[f"{sex} {outfit} N={n}"])) - {"<empty>"}
                report.expect(support <= set(row[f"valid_{sex}"]), f"{what}: golden draws are valid {sex} styles")
                report.equal(set(row[sex]), set(row[f"valid_{sex}"]), f"{what}: engine draws cover its valid {sex} styles")
            else:
                report.equal(row[f"valid_{sex}"], gvalid, f"{what}: valid {sex} styles")
            check_histogram(report, f"{what} {sex}", row[sex], histogram(golden[f"{sex} {outfit} N={n}"]), n)
        check_histogram(report, f"{what} beard", row["beard"], histogram(golden[f"beard {outfit} N={n}"]), n)

    def hist(outfit, key):
        return rows[outfit][key]

    def valid(outfit, sex):
        return rows[outfit][f"valid_{sex}"]

    def share(h, name, p, label):
        report.rate(h.get(name, 0), n, p, label, HAIR_SIGMAS)

    for o in ("ZzO_None", "ZzO_HairH"):
        for sex in ("male", "female"):
            h, v = hist(o, sex), valid(o, sex)
            report.equal(set(h), set(v), f"{sex} {o}: the support is the set of valid styles")
            for name in v:
                share(h, name, 1 / len(v), f"{sex} {o} {name}")
        beard = hist(o, "beard")
        report.equal(len(beard), 13, f"beard {o}: all 13 styles including the empty one")
        for name, count in beard.items():
            report.rate(count, n, 1 / 13, f"beard {o} {name}", HAIR_SIGMAS)
    male_none = hist("ZzO_None", "male")
    report.expect(not any(x in male_none for x in ("Hat", "HatLong", "MohawkShort", "Cornrows", "Messy", "Short")), "restricted and noChoose styles are never drawn")
    report.expect("Messy" in hist("ZzO_HairA", "male"), "a restricted style is valid for the outfit named in onlyFor")
    report.expect("Short" not in hist("ZzO_HairA", "male"), "a world age above the age of a new world excludes the style")
    male_empty = hist("", "male")
    report.expect("Cornrows" in male_empty and "Hat" not in male_empty, "empty outfit name: restrictions do not apply, noChoose still does")
    h_a = hist("ZzO_HairA", "male")
    share(h_a, "CrewCut", .2 + .7 / len(valid("ZzO_HairA", "male")), "HairA CrewCut")
    share(h_a, "Picard", .1, "HairA Picard (named, though no such style exists)")
    h_af = hist("ZzO_HairA", "female")
    share(h_af, "CrewCut", .2 + .7 / len(valid("ZzO_HairA", "female")), "HairA female takes the shared entry")
    report.expect("Picard" in h_af, "a named haircut is used as written for a sex that has no such style")
    share(hist("ZzO_HairB", "male"), "Recede", .25 + .75 / len(valid("ZzO_HairB", "male")), "HairB male Recede")
    h_bf = hist("ZzO_HairB", "female")
    share(h_bf, "Long", .30 + .60 / len(valid("ZzO_HairB", "female")), "HairB female Long")
    share(h_bf, "<empty>", .10, "HairB female null gives the empty name")
    b_b = hist("ZzO_HairB", "beard")
    share(b_b, "Full", .30 + .50 / 13, "HairB beard Full")
    share(b_b, "<empty>", .20 + .50 / 13, "HairB beard null")
    report.equal(hist("ZzO_HairC", "male"), {"MohawkFan": n}, "a definition may name a restricted style")
    report.equal(hist("ZzO_HairC", "beard"), {"Goatee": n}, "beard definition")
    h_e = hist("ZzO_HairE", "male")
    share(h_e, "Recede", .70, "entries are cut at the running total (70 then 50)")
    share(h_e, "Short", .30, "the second entry gets the rest up to 100")
    report.equal(hist("ZzO_HairF", "male"), {"<empty>": n}, "null haircut")
    report.equal(hist("ZzO_HairF", "beard"), {"<empty>": n}, "null beard")
    share(hist("ZzO_HairG", "male"), "Recede", .30 + .70 / len(valid("ZzO_HairG", "male")), "HairG male uses the shared entry")
    share(hist("ZzO_HairG", "female"), "Long", .50 + .50 / len(valid("ZzO_HairG", "female")), "HairG female uses its own entry")
    report.equal(hist("zzo_hairH", "male"), {"Recede": n}, "a definition matches the outfit name exactly")
    report.expect(len(hist("ZzO_HairH", "male")) > 20, "the case of a definition's outfit name matters")
    report.equal(hist("ZzO_HairI", "male"), {"Recede": n}, "the first definition of an outfit wins")
    check_colours(report, cases, engine, golden, n)


def check_histogram(report, what, e_hist, g_hist, n):
    """Engine and golden histograms of one draw: the same values, equal rates within HAIR_SIGMAS."""
    sample = sum(e_hist.values())
    report.equal(sample, n, f"{what}: number of draws")
    for value in sorted(set(e_hist) | set(g_hist)):
        e, g = e_hist.get(value, 0), g_hist.get(value, 0)
        report.same_rate(e, sample, g, n, f"{what}: {value}", HAIR_SIGMAS)


def check_colours(report, cases, engine, golden, n):
    colour_lines = golden["common colours"]
    common = re.findall(r"ImmutableColor \([^)]*\)", colour_lines)
    report.equal(len(common), 20, "the oracle has 20 common hair colours")
    for case in cases:
        if case["kind"] != "colour":
            continue
        outfit = case["cells"][0]
        e_hist = engine[case["id"]]["colours"]
        g_hist = histogram(golden[f"colour {outfit} N={n}"])
        check_histogram(report, f"colour {outfit}", e_hist, g_hist, n)
        for colour in e_hist:
            report.expect(colour in common or colour == "ImmutableColor (0.1,0.2,0.3,1.0)", f"colour {outfit}: {colour} is from the common list or the definition")
        if outfit == "ZzO_Hair":
            report.rate(e_hist.get("ImmutableColor (0.1,0.2,0.3,1.0)", 0), n, .4, f"colour {outfit}: the forced colour, 40 percent", HAIR_SIGMAS)
            report.equal(len(e_hist), 21, f"colour {outfit}: the rest are the 20 common colours")
        else:
            report.equal(len(e_hist), 20, f"colour {outfit}: only the common colours")
            for colour, count in e_hist.items():
                report.rate(count, n, 1 / 20, f"colour {outfit} {colour}", HAIR_SIGMAS)


# ---- driver ---------------------------------------------------------------------------------------------------

def run(args):
    runs = json.loads(RUNS.read_text())
    cases = read_cases(args.cases)
    engine = read_engine(args.engine)
    report = Report("data_appearance")
    for case in cases:
        if case["kind"] == "tables":
            continue
        row = engine.get(case["id"])
        report.expect(row is not None and "probe_error" not in row, f"{case['id']}: engine case {row}")
        if row is None or "probe_error" in row:
            return report
    for case in cases:
        if case["kind"] == "lines":
            check_lines(report, case, engine[case["id"]], runs)
    for case in cases:
        if case["kind"] == "decal_files":
            check_decal_files(report, case, engine[case["id"]])
    for label in DRESS_LABELS:
        golden = golden_dress(label, runs)
        check_dress_against_golden(report, label, dress_cases(cases, engine, label), golden)
    check_dress_expectations(report, dress_cases(cases, engine, "dress_app"), dress_cases(cases, engine, "dress_all"))
    check_hair(report, cases, engine, runs)
    return report


def print_report(report, show):
    print(f"{report.title}: {report.checked} expectations, {len(report.failures)} failures")
    for failure in report.failures[:show]:
        print("  FAIL", failure)


def self_test():
    """The statistical helpers accept a fair sample and reject a biased one."""
    report = Report("self-test")
    report.rate(500, 1000, .5, "fair coin")
    report.same_rate(480, 1000, 510, 1000, "two fair samples")
    assert not report.failures, report.failures
    bad = Report("self-test")
    bad.rate(600, 1000, .5, "biased coin")
    bad.same_rate(300, 1000, 500, 1000, "two different samples")
    assert len(bad.failures) == 2, bad.failures
    assert parse_counts("a.b=3 c=4") == {"a.b": 3, "c": 4}
    assert histogram("ImmutableColor (0.1,0.2,0.3,1.0)=5 <empty>=2 Bob=7") == {"ImmutableColor (0.1,0.2,0.3,1.0)": 5, "<empty>": 2, "Bob": 7}
    print("self-test ok")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--engine", default=str(DEFAULT_ENGINE))
    parser.add_argument("--cases", default=str(DEFAULT_CASES))
    parser.add_argument("--show", type=int, default=40)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    report = run(args)
    print_report(report, args.show)
    return 1 if report.failures else 0


if __name__ == "__main__":
    sys.exit(main())
