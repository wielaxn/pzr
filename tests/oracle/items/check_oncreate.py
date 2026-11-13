#!/usr/bin/env python3
"""Checks the draws of the item creation hooks (spec/sim/item-oncreate.md, probe tests/oracle/items/s1_item_oncreate.lua, one `hook.draw` line per item).

    python3 tests/oracle/items/check_oncreate.py                     # the stock runs against the spec's model (rules OC1.. and the tables), and the two newest plain runs against each other
    python3 tests/oracle/items/check_oncreate.py --ours FILE.jsonl   # the newest plain stock run against the lines our host wrote for the same probe (two-sample test per field)
    python3 tests/oracle/items/check_oncreate.py --model-only        # only the model check of the stock runs
    python3 tests/oracle/items/check_oncreate.py --show 60           # print more problems

Runs: `.local/golden/sim/s1_oncreate` (plain, newest first) and `.local/golden/sim/s1_oncreate_year3` (the same probe with the sandbox option StartYear=3).
Make them with: python3 tools/oracle/sim.py --script tests/oracle/items/s1_item_oncreate.lua --id s1_oncreate --bot --fast-stop
                python3 tools/oracle/sim.py --script tests/oracle/items/s1_item_oncreate.lua --id s1_oncreate_year3 --bot --fast-stop --sandbox StartYear=3

Statistics: a cell is a value of one field (a title, a colour, a count). Two samples agree when every cell's share differs by at most Z standard errors
(pooled binomial) and the chi-square test over the cells is not below P_MIN; cells with fewer than MIN_CELL expected draws are merged into one cell.
The model check does the same against the probabilities the spec's tables and rules give. Exit status 0 when nothing differs.
"""
import argparse
import collections
import glob
import json
import math
import os
import re
import struct
import sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
sys.path.insert(0, os.path.join(REPO, "tools", "oracle"))
import pzscript  # noqa: E402

GOLDEN = os.path.join(REPO, ".local", "golden", "sim")
TABLES = os.path.join(REPO, "spec", "data", "item-oncreate-tables.tsv")
INSTALL = os.path.join(REPO, ".local", "oracle-install", "media")
Z = 4.5          # largest tolerated difference of a cell, in standard errors
P_MIN = 1e-5     # smallest tolerated p value of the chi-square test of one field
MIN_CELL = 5.0   # cells with fewer expected draws are merged
FIRST_YEAR = 1993


# ---------- statistics ----------

def chi2_sf(x, df):
    """P(chi-square with df degrees of freedom >= x), regularised upper incomplete gamma by series or continued fraction."""
    if df <= 0:
        return 1.0
    a, x = df / 2.0, x / 2.0
    if x <= 0:
        return 1.0
    if x < a + 1:
        term = total = 1.0 / a
        n = a
        for _ in range(1000):
            n += 1
            term *= x / n
            total += term
            if abs(term) < abs(total) * 1e-14:
                break
        return max(0.0, 1.0 - total * math.exp(-x + a * math.log(x) - math.lgamma(a)))
    b = x + 1 - a
    c = 1e300
    d = 1 / b
    h = d
    for i in range(1, 1000):
        an = -i * (i - a)
        b += 2
        d = an * d + b
        d = 1e-300 if abs(d) < 1e-300 else d
        c = b + an / c
        c = 1e-300 if abs(c) < 1e-300 else c
        d = 1 / d
        delta = d * c
        h *= delta
        if abs(delta - 1) < 1e-14:
            break
    return h * math.exp(-x + a * math.log(x) - math.lgamma(a))


def merge_small(cells):
    """cells: {value: (observed, expected)}; merges those with expected < MIN_CELL into one cell named '<rest>'."""
    out, rest_o, rest_e = {}, 0.0, 0.0
    for k, (o, e) in cells.items():
        if e == 0:
            out[k] = (o, e)
        elif e < MIN_CELL:
            rest_o += o
            rest_e += e
        else:
            out[k] = (o, e)
    if rest_e > 0 or rest_o > 0:
        out["<rest>"] = (rest_o, rest_e)
    return out


def test_cells(label, cells, n_for_se):
    """cells: {value: (observed count, expected count)}. Returns problem texts."""
    problems = []
    merged = merge_small(cells)
    chi, df = 0.0, -1
    for k, (o, e) in merged.items():
        if e <= 0:
            if o > 0:
                problems.append(f"{label}: value {k!r} seen {o:g} times, expected none")
            continue
        p = e / n_for_se
        se = math.sqrt(max(n_for_se * p * (1 - p), 1e-12))
        if abs(o - e) > Z * se:
            problems.append(f"{label}: {k!r} observed {o:g} expected {e:.1f} (+-{se:.1f})")
        chi += (o - e) ** 2 / e
        df += 1
    if df >= 1 and chi2_sf(chi, df) < P_MIN:
        problems.append(f"{label}: chi-square {chi:.1f} on {df} degrees, p {chi2_sf(chi, df):.2g}")
    return problems


def model_cells(observed, probs):
    """Observed counts {value: n} against expected probabilities {value: p}: the cells of test_cells (values outside the model get expected 0)."""
    n = sum(observed.values())
    cells = {k: (observed.get(k, 0), probs.get(k, 0.0) * n) for k in set(observed) | set(probs)}
    return cells, n


def two_sample(label, a, b):
    """Two counters of the same field: pooled binomial cells."""
    na, nb = sum(a.values()), sum(b.values())
    if na == 0 or nb == 0:
        return [f"{label}: empty sample (golden {na}, ours {nb})"] if na != nb else []
    cells = {}
    for k in set(a) | set(b):
        ca, cb = a.get(k, 0), b.get(k, 0)
        pooled = (ca + cb) / (na + nb)
        cells[k] = (ca, pooled * na, cb, pooled * nb)
    problems = []
    rest = [0.0, 0.0, 0.0, 0.0]
    chi, df = 0.0, -1
    for k, (ca, ea, cb, eb) in cells.items():
        if min(ea, eb) < MIN_CELL:
            for i, v in enumerate((ca, ea, cb, eb)):
                rest[i] += v
            continue
        pooled = (ca + cb) / (na + nb)
        se = math.sqrt(pooled * (1 - pooled) * (1 / na + 1 / nb))
        if se > 0 and abs(ca / na - cb / nb) > Z * se:
            problems.append(f"{label}: {k!r} golden {ca}/{na} ours {cb}/{nb}")
        chi += (ca - ea) ** 2 / ea + (cb - eb) ** 2 / eb
        df += 1
    if rest[1] + rest[3] > 0:
        pooled = (rest[0] + rest[2]) / (na + nb)
        se = math.sqrt(max(pooled * (1 - pooled) * (1 / na + 1 / nb), 1e-18))
        if abs(rest[0] / na - rest[2] / nb) > Z * se:
            problems.append(f"{label}: rare values together golden {rest[0]}/{na} ours {rest[2]}/{nb}")
        if rest[1] > 0 and rest[3] > 0:
            chi += (rest[0] - rest[1]) ** 2 / rest[1] + (rest[2] - rest[3]) ** 2 / rest[3]
            df += 1
    if df >= 1 and chi2_sf(chi, df) < P_MIN:
        problems.append(f"{label}: two-sample chi-square {chi:.1f} on {df} degrees, p {chi2_sf(chi, df):.2g}")
    return problems


# ---------- inputs ----------

def load_rows(path):
    rows = {}
    for raw in open(path):
        try:
            d = json.loads(raw)
        except ValueError:
            continue
        if d.get("tag") == "hook.draw":
            rows[d["item"]] = d
    return rows


def load_cutfish(path):
    """{stored weight: answer} of the slicing test rows `hook.cutfish`."""
    out = {}
    for raw in open(path):
        try:
            d = json.loads(raw)
        except ValueError:
            continue
        if d.get("tag") == "hook.cutfish":
            out[d["weight"]] = d["answer"]
    return out


def runs(name):
    return sorted(d for d in glob.glob(os.path.join(GOLDEN, name, "2026*")) if os.path.isfile(os.path.join(d, "out.jsonl")))


def load_tables():
    t = collections.defaultdict(list)
    for line in open(TABLES):
        if line.startswith("#") or line.startswith("table\t"):
            continue
        cols = line.rstrip("\n").split("\t")
        cols += [""] * (5 - len(cols))
        t[cols[0]].append((cols[1], float(cols[2]), cols[3], cols[4]))
    return t


def load_translations():
    tr = {}
    for path in glob.glob(os.path.join(INSTALL, "lua", "shared", "Translate", "EN", "*.json")):
        try:
            tr.update(json.load(open(path, encoding="utf-8")))
        except ValueError:
            pass
    return tr


def load_names():
    """The forename and surname tables the shipped Lua registers (media/lua/shared/NPCs/MainCreationMethods.lua), as translated texts."""
    tr = TR
    text = open(os.path.join(INSTALL, "lua", "shared", "NPCs", "MainCreationMethods.lua"), encoding="utf-8", errors="replace").read()
    get = lambda fn, prefix: [tr.get(prefix + n, n) for n in re.findall(fn + r'\("([^"]+)"\)', text)]
    return get("addMaleForename", "SurvivorName_"), get("addFemaleForename", "SurvivorName_"), get("addSurname", "SurvivorSurname_")


TABLE = load_tables()
TR = load_translations()
MALE, FEMALE, SURNAMES = load_names()
SCRIPTS = {full: pzscript.merged_entries(blocks) for full, blocks in pzscript.item_definitions(os.path.join(INSTALL, "scripts")).items()}


def tr(key, *args):
    text = TR.get(key, key)
    for i, a in enumerate(args, 1):
        text = text.replace(f"%{i}", str(a))
    return text


def script_list(item, key):
    value = SCRIPTS.get(item, {}).get(key)
    return [v.split(":")[-1] for v in value.split(";")] if value else []


def tags_of(item):
    return {t.split(":")[-1] for t in (SCRIPTS.get(item, {}).get("tags") or "").split(";") if t}


# ---------- the model: what the spec's tables and rules give ----------

def weights(table):
    """{id: probability} over a table's rows by weight."""
    total = sum(w for _, w, _, _ in TABLE[table])
    out = collections.defaultdict(float)
    for i, w, _, _ in TABLE[table]:
        out[i] += w / total
    return out


def relabel(probs, fmt):
    out = collections.defaultdict(float)
    for k, p in probs.items():
        out[fmt(k)] += p
    return out


def field(row, name):
    return collections.Counter(row["f"].get(name, {}))


def strip_hash(counter):
    return collections.Counter({k: v for k, v in counter.items()})


def date_probs(new, min_year, start_year):
    """{'YYYY-MM': p} of a magazine's date."""
    last = FIRST_YEAR + start_year - 1
    out = collections.defaultdict(float)
    if new:
        for m in range(1, 8):
            out[f"{last}-{m:02d}"] += 1 / 7
        return out
    span = last - min_year
    years = [min_year + y for y in range(span)] if span > 0 else [min_year]
    for y in years:
        months = range(1, 8) if y == 1993 else range(1, 13)
        for m in months:
            out[f"{y}-{m:02d}"] += 1 / len(years) / len(months)
    return out


def date_marginals(probs):
    """{'year': {...}, 'month': {...}} of a {'YYYY-MM': p} table."""
    years, months = collections.defaultdict(float), collections.defaultdict(float)
    for k, p in probs.items():
        years[k[:4]] += p
        months[k[5:]] += p
    return years, months


def split_dates(counter):
    years, months = collections.Counter(), collections.Counter()
    for k, v in counter.items():
        years[k[:4]] += v
        months[k[5:]] += v
    return years, months


def mix(parts):
    """parts: [(weight, {k: p})] -> {k: p}."""
    out = collections.defaultdict(float)
    for w, probs in parts:
        for k, p in probs.items():
            out[k] += w * p
    return out


def colour_text(rgb):
    """A colour as the probe writes it: three decimals of the single-precision channels."""
    return ",".join(f"{struct.unpack('f', struct.pack('f', float(x)))[0]:.3f}" for x in rgb.split(","))


def colour_probs(table):
    out = collections.defaultdict(float)
    total = sum(w for _, w, _, _ in TABLE[table])
    for name, w, rgb, _ in TABLE[table]:
        out[colour_text(rgb)] += w / total
    return out


def all_colours_but_last():
    rows = TABLE["colour"][:-1]
    out = collections.defaultdict(float)
    for _, _, rgb, _ in rows:
        out[colour_text(rgb)] += 1 / len(rows)
    return out


class Checks:
    def dates(self, observed, probs):
        """A date is a year and a month: each marginal against the model, and no date the model never gives (1993 stops at July)."""
        years, months = split_dates(observed)
        py, pm = date_marginals(probs)
        self.compare("year", years, py)
        self.compare("month", months, pm)
        self.support("date", observed, {k for k, p in probs.items() if p > 0})

    def __init__(self, label):
        self.label, self.problems, self.count = label, [], 0

    def compare(self, what, observed, probs):
        self.count += 1
        cells, n = model_cells(observed, probs)
        self.problems += test_cells(f"{self.label} {what}", cells, n)

    def same(self, what, a, b):
        self.count += 1
        if dict(a) != dict(b):
            self.problems.append(f"{self.label} {what}: {dict(a)} against {dict(b)}")

    def support(self, what, observed, allowed):
        self.count += 1
        bad = {k: v for k, v in observed.items() if k not in allowed}
        if bad:
            self.problems.append(f"{self.label} {what}: values outside the model {dict(list(bad.items())[:4])}")


def display_of(row):
    d = field(row, "display")
    return next(iter(d)) if d else ""


def check_row(item, row, start_year):
    c = Checks(item)
    hook = row["hook"].split(".")[-1]
    new = "new" in tags_of(item)
    disp = display_of(row)
    uniform_tables = {
        "onCreateBrochure": ("md:literatureTitle", "brochure", lambda i: f"Print_Media_{i}_title"),
        "onCreateFlier": ("md:literatureTitle", "flier", lambda i: f"Print_Media_{i}_title"),
        "onCreateCatalogue": ("md:literatureTitle", "catalogue", lambda i: f"Catalog_IGUI_{i}"),
        "onCreateRpgManual": ("md:literatureTitle", "rpg_manual", lambda i: f"RPGmanual_IGUI_RPG_{i}"),
        "onCreateLocket": ("md:collectibleKey", "locket", lambda i: f"Locket_IGUI_Photo_{i}"),
        "onCreateDoodle": ("md:literatureTitle", "doodle", lambda i: f"Doodle_IGUI_Photo_{i}_#"),
        "onCreateDoodleKids": ("md:literatureTitle", "doodle_kids", lambda i: f"Doodle_IGUI_Photo_{i}_#"),
        "onCreatePhoto": ("md:literatureTitle", "photo_list", lambda i: f"OldPhoto_IGUI_Photo_{i}_#"),
        "onCreateSecretPhoto": ("md:literatureTitle", "secret_photo_list", lambda i: f"SecretPhoto_IGUI_Photo_{i}_#"),
        "onCreateRacyPhoto": ("md:literatureTitle", "racy_photo_list", lambda i: f"RacyPhoto_IGUI_Photo_{i}_#"),
        "onCreateVeryOldPhoto": ("md:literatureTitle", "very_old_photo_list", lambda i: f"VeryOldPhoto_IGUI_Photo_{i}_#"),
        "onCreatePostcard": ("md:literatureTitle", "postcard", lambda i: f"Postcard_IGUI_Photo_{i}_#"),
        "onCreateOldNewspaper": ("name", "old_newspaper_list", lambda i: tr("IGUI_Newspaper_Name", disp, tr("IGUI_NewspaperTitle_" + i))),
        "onCreateDogTagPet": ("name", "pet_name_list", lambda i: tr("IGUI_ItemWithDisplayName", disp, tr("IGUI_PetName_" + i))),
        "onCreateGenericMail": ("name", "generic_mail_list", lambda i: tr("IGUI_" + i)),
        "onCreateLetterHandwritten": ("name", "letter_handwritten_list", lambda i: tr("IGUI_" + i)),
        "onCreateSnowGlobe": ("name", "postcard_list", lambda i: tr("IGUI_SnowGlobeOf", disp, tr("IGUI_Photo_" + i))),
        "scratchTicketWinner": ("name", "scratch_ticket_prize", lambda i: tr("IGUI_ScratchingTicketNameWinner", disp, i)),
    }
    if hook in uniform_tables:
        fld, table, fmt = uniform_tables[hook]
        probs = relabel(weights(table) if table != "postcard" else {i: 1 / len(TABLE[table]) for i, _, _, _ in TABLE[table]}, fmt)
        c.compare(fld, field(row, fld), probs)
    elif hook == "onCreateStockCertificate":
        probs = mix([(0.5, relabel(weights("stock_certificate_1_list"), lambda i: f"{disp} ({tr('IGUI_' + i)})")),
                     (0.5, relabel(weights("stock_certificate_2_list"), lambda i: f"{disp} ({tr('IGUI_' + i)})"))])
        c.compare("name", field(row, "name"), probs)
        c.compare("world_model", field(row, "world_model"), {"StockCertificate2": 0.5, "Base.StockCertificate1": 0.5})
    elif hook == "onCreatePaperwork":
        c.compare("world_model", field(row, "world_model"), {f"Paperwork{n}": 1 / 6 for n in range(1, 7)})
    elif hook in ("onCreateDispatchNewNewspaper", "onCreateHeraldNewNewspaper", "onCreateKnewsNewNewspaper", "onCreateTimesNewNewspaper", "onCreateRecentNewspaper"):
        papers = {i: iss.split(",") for i, _, _, iss in TABLE["newspaper"]}
        fixed = {"onCreateDispatchNewNewspaper": "NationalDispatch", "onCreateHeraldNewNewspaper": "KentuckyHerald", "onCreateKnewsNewNewspaper": "KnoxKnews",
                 "onCreateTimesNewNewspaper": "LouisvilleSunTimes"}.get(hook)
        chosen = {fixed: 1.0} if fixed else {i: 1 / len(papers) for i in papers}
        probs = collections.defaultdict(float)
        for paper, pp in chosen.items():
            issues = [papers[paper][-1]] if "newspaper_new" in tags_of(item) else papers[paper]
            for issue in issues:
                probs[f"Print_Media_{issue}_title"] += pp / len(issues)
        c.compare("md:literatureTitle", field(row, "md:literatureTitle"), probs)
    elif hook == "onCreateRecipeMagazine":
        c.same("md:literatureTitle", field(row, "md:literatureTitle"), {item: row["n"]})
    elif hook == "onCreateSubjectBook":
        subjects = set(script_list(item, "book_subject"))
        tg = tags_of(item)
        hard = bool(tg & {"hardcover", "hollowbook", "fancybook"})
        soft = "softcover" in tg
        cover = ("HARDCOVER" if hard else "SOFTCOVER") if hard != soft else "BOTH"
        cand = [i for i, _, cv, subs in TABLE["book"] if (cv == "BOTH" or cover == "BOTH" or cv == cover) and subjects & set(subs.split(","))]
        c.compare("md:literatureTitle", field(row, "md:literatureTitle"), {f"IGUI_BookTitle_{i}": 1 / len(cand) for i in cand} if cand else {})
    elif hook in ("onCreateSubjectMagazine", "onCreateTVMagazine", "onCreateHottieZ"):
        if hook == "onCreateSubjectMagazine":
            subjects = script_list(item, "magazine_subject")
            mags = [i for i, _, _, _ in TABLE["magazine"]] if not subjects else \
                [i for s in subjects for i, _, _, subs in TABLE["magazine"] if s.lower() in [x.lower() for x in subs.split(",")]]
            counted = collections.Counter(mags)
            title = collections.Counter()
            for k, v in field(row, "md:literatureTitle").items():
                m = re.match(r"^IGUI_MagazineTitle_(.*)_\d+_#$", k)
                title[m.group(1) if m else k] += v
            c.compare("magazine", title, {i: n / len(mags) for i, n in counted.items()})
            c.dates(field(row, "date"), date_probs(new, 1993 if new else 1970, start_year))
        elif hook == "onCreateTVMagazine":
            c.dates(field(row, "date"), date_probs(new, 1993 if new else 1953, start_year))
        else:
            probs = mix([(0.95, date_probs(new, 1953, start_year)), (0.05, date_probs(new, 1973, start_year))])
            c.dates(field(row, "date"), probs)
            hunk = sum(v for k, v in field(row, "md:literatureTitle").items() if k.startswith("HunkZ"))
            c.compare("variant", collections.Counter({"hunk": hunk, "hottie": row["n"] - hunk}), {"hunk": 0.05, "hottie": 0.95})
    elif hook.endswith("Schematic") or hook == "onCreateSewingPattern":
        table, chance = {"onCreateExplosivesSchematic": ("explosive_schematic_list", 40), "onCreateMeleeWeaponSchematic": ("melee_schematic_list", 30),
                         "onCreateBlacksmithToolsSchematic": ("blacksmith_schematic_list", 50), "onCreateArmorSchematic": ("armor_schematic_list", 30),
                         "onCreateCookwareSchematic": ("cookware_schematic_list", 40), "onCreateSurvivalSchematic": ("survival_schematic_list", 40),
                         "onCreateSewingPattern": ("sewing_pattern_list", 0)}[hook]
        size = int(sum(w for _, w, _, _ in TABLE[table]))
        counts = collections.defaultdict(float)
        counts["1"] += 1 - chance / 100
        if chance:
            for r in range(2, size + 1):
                counts[str(min(5, r))] += chance / 100 / (size - 1)
        c.compare("learned_count", field(row, "learned_count"), counts)
        picks = collections.Counter()
        for k, v in field(row, "learned").items():
            for rid in k.split(";"):
                picks[rid] += v
        c.compare("recipe", picks, weights(table))
    elif hook in ("onCreateComicBook", "onCreateComicBookRetail"):
        comics = {i: (int(iss), pr == "true") for i, _, iss, pr in TABLE["comic_book"]}
        pool = {i: v for i, v in comics.items() if hook == "onCreateComicBook" or v[1]}
        titles, deciles = collections.Counter(), collections.Counter()
        for k, v in field(row, "md:literatureTitle").items():
            base, _, issue = k.removeprefix("IGUI_ComicTitle_").partition("#")
            titles[base] += v
            issues = comics.get(base, (0, False))[0]
            if (issue != "") != (issues > 0):
                c.problems.append(f"{item} comic {base!r}: issue number {'present' if issue else 'absent'} for {issues} issues")
            elif issue:
                if int(issue) >= issues:
                    c.problems.append(f"{item} comic {base!r}: issue {issue} of {issues}")
                deciles[min(9, int(10 * (int(issue) + 0.5) / issues))] += v
        c.compare("comic", titles, {i: 1 / len(pool) for i in pool})
        allowed = set()
        for base, (issues, _) in comics.items():
            title = tr("IGUI_ComicTitle_" + base)
            if issues == 0:
                allowed.add(tr("IGUI_MagazineNameNoIssue", disp, title))
            else:
                allowed |= {tr("IGUI_MagazineName", disp, title, "#" + str(n).zfill(len(str(issues)))) for n in range(issues)}
        c.support("name (issue number padded to the digits of the issue count)", field(row, "name"), allowed)
        expected = collections.defaultdict(float)
        for base, (issues, _) in pool.items():
            for n in range(issues):
                expected[min(9, int(10 * (n + 0.5) / issues))] += 1 / len(pool) / issues
        with_issue = sum(p for p in expected.values())
        c.compare("issue position in tenths", deciles, {b: p / with_issue for b, p in expected.items()})
    elif hook == "onCreateRecipeClipping":
        c.compare("learned", field(row, "learned"), relabel(weights("food_recipe_list"), tr))
    elif hook in ("onCreateLipstick", "onCreateFabricRoll"):
        c.compare("colour", field(row, "colour"), colour_probs("color_lipstick_list"))
    elif hook == "onCreateSprayPaint":
        c.compare("colour", field(row, "colour"), colour_probs("color_spray_paint_list"))
    elif hook == "onCreateToyPlane":
        c.compare("colour", field(row, "colour"), colour_probs("color_toy_plane_list"))
    elif hook == "onCreateRandomColor":
        c.compare("colour", field(row, "colour"), all_colours_but_last())
    elif hook == "onCreateGasMask":
        want = ("GasmaskFilter", "filterType") if "gasmask" in tags_of(item) else ("RespiratorFilters", "filterType") if "respirator" in tags_of(item) else \
               ("RagFilter", "filterType") if "improvisedgasmask" in tags_of(item) else ("Oxygen_Tank", "tankType")
        c.same("md:" + want[1], field(row, "md:" + want[1]), {want[0]: row["n"]})
        bins = collections.Counter()
        for k, v in field(row, "used_delta").items():
            bins[min(9, int(float(k) * 10 + 1e-9))] += v
        c.compare("used_delta in tenths", bins, {b: 0.1 for b in range(10)})
    elif hook in ("onCreateIDCard", "onCreateIDCardMale", "onCreateIDCardFemale", "onCreateMonogram", "onCreateBusinessCard", "onCreateBusinessCardNolan"):
        female_share = {"onCreateIDCardMale": 0.0, "onCreateIDCardFemale": 1.0}.get(hook, 0.5)
        mset, fset = set(MALE), set(FEMALE)
        classes = collections.Counter()
        for name, v in field(row, "name").items():
            body = name[len(disp) + 2:] if name.startswith(disp + ": ") else name
            body = re.sub(r" \(.*\)$", "", body)
            first = body.split(" ")[0]
            classes["female-only" if first in fset and first not in mset else "male-only" if first in mset and first not in fset else "both" if first in mset else "unknown"] += v
        fo = sum(1 for n in FEMALE if n not in mset) / len(FEMALE)
        mo = sum(1 for n in MALE if n not in fset) / len(MALE)
        probs = {"female-only": female_share * fo, "male-only": (1 - female_share) * mo,
                 "both": female_share * (1 - fo) + (1 - female_share) * (1 - mo)}
        c.compare("forename class", classes, probs)
        if hook in ("onCreateBusinessCard",):
            jobs = collections.Counter()
            for name, v in field(row, "name").items():
                m = re.search(r" \((.*)\)$", name)
                jobs[m.group(1) if m else name] += v
            c.compare("job", jobs, relabel({i: 1 / len(TABLE["job"]) for i, _, _, _ in TABLE["job"]}, lambda i: tr("IGUI_" + i)))
        if hook.startswith("onCreateIDCard") or hook == "onCreateMonogram":
            if "locked_by" in row["num"]:
                s = row["num"]["locked_by"]
                n = s["n"]
                sd = 1000000 / math.sqrt(12)
                if abs(s["mean"] - 499999.5) > Z * sd / math.sqrt(n):
                    c.problems.append(f"{item} locked_by mean {s['mean']:.0f} outside 500000 +- {Z * sd / math.sqrt(n):.0f}")
                if s["min"] < 0 or s["max"] > 999999:
                    c.problems.append(f"{item} locked_by outside 0..999999")
    elif hook in ("onCreateHairDyeBottle", "onCreateSodaCan"):
        fluid_colours = collections.Counter()
        for k, v in field(row, "fluid").items():
            fluid_colours[k.split("/")[1]] += v
        c.same("colour equals the container colour", field(row, "colour"), fluid_colours)
    elif hook == "onCreatePopBottle":
        mapped, pop = collections.Counter(), 0
        fixed = {"Cola": "1.000,0.000,0.000", "GingerAle": "0.000,0.000,1.000", "SodaLime": "0.000,1.000,0.000", "SodaPop": "1.000,0.800,0.000"}
        for k, v in field(row, "fluid").items():
            name, col = k.split("/")
            mapped[fixed.get(name, col)] += v
            pop += v if name == "SodaPop" else 0
        c.same("colour by fluid", field(row, "colour"), mapped)
        c.same("model index", field(row, "model_index"), {k: v for k, v in {"1": pop, "0": row["n"] - pop}.items() if v})
    elif hook == "onCreateFishingRod":
        for name in ("md:fishing_LineType", "md:fishing_HookType"):
            seen = field(row, name)
            if len(seen) < 2:
                c.problems.append(f"{item} {name}: only {len(seen)} value")
            c.compare(name, seen, {k: 1 / len(seen) for k in seen})
    return c


def model_check(rows, start_year, label):
    problems, checked = [], 0
    for item, row in sorted(rows.items()):
        if item == "":
            continue
        c = check_row(item, row, start_year)
        checked += c.count
        problems += [f"[{label}] {p}" for p in c.problems]
    return problems, checked


# ---------- two samples ----------

def compare_runs(gold, ours, label):
    problems = []
    for item in sorted(set(gold) | set(ours)):
        if item not in gold or item not in ours:
            problems.append(f"{label} {item}: only in {'golden' if item in gold else 'ours'}")
            continue
        g, o = gold[item], ours[item]
        for name in sorted(set(g["f"]) | set(o["f"])):
            if name == "date" and name in g["f"] and name in o["f"]:
                (gy, gm), (oy, om) = split_dates(collections.Counter(g["f"][name])), split_dates(collections.Counter(o["f"][name]))
                problems += two_sample(f"{label} {item} year", gy, oy) + two_sample(f"{label} {item} month", gm, om)
            elif name in g["f"] and name in o["f"]:
                problems += two_sample(f"{label} {item} {name}", collections.Counter(g["f"][name]), collections.Counter(o["f"][name]))
            elif name in ("display", "world_scale", "base_hunger"):
                continue
            else:
                problems.append(f"{label} {item}: field {name!r} only in {'golden' if name in g['f'] else 'ours'}")
        for name in sorted(set(g["num"]) | set(o["num"])):
            gs, os_ = g["num"].get(name), o["num"].get(name)
            if gs is None or os_ is None:
                problems.append(f"{label} {item}: number {name!r} only in {'golden' if gs else 'ours'}")
            elif gs["min"] == gs["max"]:
                if not (math.isclose(os_["min"], gs["min"], rel_tol=1e-5, abs_tol=1e-5) and math.isclose(os_["max"], gs["max"], rel_tol=1e-5, abs_tol=1e-5)):
                    problems.append(f"{label} {item} {name}: golden constant {gs['min']} ours {os_['min']}..{os_['max']}")
            else:
                if "sd" in gs and "sd" in os_:
                    se = math.sqrt(gs["sd"] ** 2 / gs["n"] + os_["sd"] ** 2 / os_["n"])
                else:
                    se = (gs["max"] - gs["min"]) / math.sqrt(12) * math.sqrt(1 / gs["n"] + 1 / os_["n"])
                if abs(gs["mean"] - os_["mean"]) > Z * se:
                    problems.append(f"{label} {item} {name}: mean golden {gs['mean']:.1f} ours {os_['mean']:.1f} (+-{se:.1f})")
    return problems


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ours", help="JSON lines of our host for the plain probe (compared with the newest plain stock run)")
    ap.add_argument("--ours-year3", help="JSON lines of our host for the run with the sandbox option StartYear=3")
    ap.add_argument("--model-only", action="store_true")
    ap.add_argument("--show", type=int, default=25)
    args = ap.parse_args()
    plain, year3 = runs("s1_oncreate"), runs("s1_oncreate_year3")
    if not plain:
        sys.exit("no stock run: python3 tools/oracle/sim.py --script tests/oracle/items/s1_item_oncreate.lua --id s1_oncreate --bot --fast-stop")
    problems, summary = [], []
    gold = load_rows(os.path.join(plain[-1], "out.jsonl"))
    summary.append(f"golden {plain[-1]}: {len(gold)} items with a creation hook, {sum(r['n'] for r in gold.values())} items made")
    if len(gold) != 367:
        problems.append(f"the build has 367 items with a creation hook, the golden run has {len(gold)}")
    p, n = model_check(gold, 1, "plain")
    problems += p
    cut = load_cutfish(os.path.join(plain[-1], "out.jsonl"))
    for weight, answer in cut.items():
        want = "true" if struct.unpack("f", struct.pack("f", weight))[0] > struct.unpack("f", struct.pack("f", 0.6))[0] else "false"
        if answer != want:
            problems.append(f"slicing test at stored weight {weight}: golden {answer}, the rule (more than 0.6) gives {want}")
    n += len(cut)
    summary.append(f"model check of the plain run: {n} tests, {len(p)} differences")
    if year3:
        g3 = load_rows(os.path.join(year3[-1], "out.jsonl"))
        p, n = model_check({k: v for k, v in g3.items() if v["hook"].split(".")[-1] in DATE_HOOKS}, 3, "StartYear=3")
        problems += p
        summary.append(f"model check of the StartYear=3 run ({year3[-1]}): {n} tests on the date hooks, {len(p)} differences")
    if not args.model_only:
        if args.ours:
            ours = load_rows(args.ours)
            p = compare_runs(gold, ours, "plain")
            if load_cutfish(args.ours) != cut:
                p.append(f"slicing test rows: golden {cut}, ours {load_cutfish(args.ours)}")
            summary.append(f"golden against ours ({args.ours}): {len(ours)} items, {len(p)} differences")
            problems += p
        elif len(plain) >= 2:
            p = compare_runs(gold, load_rows(os.path.join(plain[-2], "out.jsonl")), "run-to-run")
            summary.append(f"the two newest plain stock runs against each other: {len(p)} differences")
            problems += p
        if args.ours_year3 and year3:
            p = compare_runs(load_rows(os.path.join(year3[-1], "out.jsonl")), load_rows(args.ours_year3), "StartYear=3")
            summary.append(f"StartYear=3 golden against ours: {len(p)} differences")
            problems += p
    print("\n".join(summary))
    for p in problems[: args.show]:
        print("  " + p)
    if len(problems) > args.show:
        print(f"  ... {len(problems) - args.show} more")
    sys.exit(1 if problems else 0)


DATE_HOOKS = {"onCreateSubjectMagazine", "onCreateTVMagazine", "onCreateHottieZ"}

if __name__ == "__main__":
    main()
