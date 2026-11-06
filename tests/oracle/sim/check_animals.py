#!/usr/bin/env python3
"""Checks spec/sim/animals-farming.md (animals, part 1) against golden runs of the probes in tests/oracle/animals/probes/.
  python3 tests/oracle/sim/check_animals.py [section ...]      sections: needs health growth (more below as they are added)"""
import glob, json, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import model_animals as M
ROOT = Path(__file__).resolve().parents[3]
REL = 2e-3


def rows(name, which=-1):
    runs = sorted(glob.glob(str(ROOT / ".local/golden/sim" / name / "2026*")))
    if not runs:
        return []
    return [json.loads(l) for l in open(Path(runs[which]) / "out.jsonl")]


def near(a, b, rel=REL, absolute=1e-7):
    return abs(a - b) <= max(absolute, rel * max(abs(a), abs(b)))


def definitions():
    ad = {}
    stages = {}
    for r in rows("an0"):
        if r.get("tag") == "AD_animals":
            ad[r["key"]] = r["v"]
        if r.get("tag") == "AD_stages":
            stages[r["key"]] = r["v"]["stages"]
    return ad, stages


def check_needs():
    """N1 to N3: hourly hunger and thirst steps of every domestic kind over 72 hours (an2): each hour is a full step or a half step; wild kinds do not move."""
    ad, _ = definitions()
    out = rows("an2")
    der = {r["kind2"]: r for r in out if r.get("tag") == "derived"}
    hrs = [r for r in out if r.get("tag") == "hour"]
    ok = total = full = half = other = 0
    wild_ok = wild_total = 0
    for k, d in der.items():
        hm, tm = ad[k].get("hungerMultiplier"), ad[k].get("thirstMultiplier")
        prev = None
        for h in hrs:
            row = h["rows"][k]
            if prev is not None and isinstance(h["label"], int):
                dh, dt = row["hunger"] - prev["hunger"], row["thirst"] - prev["thirst"]
                if ad[k].get("wild") or not hm:
                    wild_total += 1
                    wild_ok += (dh == 0 and dt == 0)
                else:
                    eh = M.need_step(hm, M.used_allele(d["genes"], "hungerresistance"))
                    et = M.need_step(tm, M.used_allele(d["genes"], "thirstresistance"))
                    fh, ft = near(dh, eh), near(dt, et)
                    hh, ht = near(dh, eh / 2), near(dt, et / 2)
                    total += 1
                    good = (fh and ft) or (hh and ht)
                    ok += good
                    full += (fh and ft)
                    half += (hh and ht)
                    other += not good
            prev = row
    return {"hours x kinds": total, "agree": ok, "full": full, "half": half, "neither": other, "wild kinds hours": wild_total, "wild unchanged": wild_ok}


def check_health():
    """N3: one hour at thirst or hunger 0.9 (an5, 60 animals of 15 kinds): loss = health loss multiplier x (1.5 - resistance gene) / 3."""
    ad, _ = definitions()
    out = rows("an5")
    der = {r["idx"]: r for r in out if r.get("tag") == "derived"}
    ok = total = 0
    for hl in (r for r in out if r.get("tag") == "hl"):
        for i, x in enumerate(hl["rows"], 1):
            m = ad[x["kind"]]["healthLossMultiplier"]
            e = M.health_loss(m, M.used_allele(der[i]["genes"], "resistance"))
            total += 1
            ok += near(x["before"]["health"] - x["health"], e, rel=2e-3, absolute=1e-6)
    return {"animal-hours": total, "agree": ok}


def check_levels():
    """N3 non-additivity (an4): no loss at 0.75 or below, the same loss at every level from 0.8 up, the same loss for hunger, thirst and both."""
    out = [r for r in rows("an4") if r.get("tag") == "e2"]
    ok = total = 0
    for r in out:
        for k, x in r["rows"].items():
            loss = x["before"]["health"] - x["health"]
            if r["mode"] == "both" and r["level"] in (0.7, 0.75):
                continue            # these rows crossed a day boundary; health is unaffected but weights are not read here
            total += 1
            if r["level"] <= 0.75:
                ok += (abs(loss) < 1e-9)
            else:
                ref = out[[q["mode"] == "hunger" and q["level"] == 1.0 for q in out].index(True)]["rows"][k]
                ok += near(loss, ref["before"]["health"] - ref["health"], rel=1e-3, absolute=1e-6)
    return {"animal x level x mode": total, "agree": ok}


def check_options():
    """N4: the stats speed option 1..6 scales the hourly steps (an4 phase 3): factors 4, 2, 1.5, 1, 0.7, 0.2 against option 4."""
    out = [r for r in rows("an4") if r.get("tag") == "e3"]
    base = {r["value"]: r for r in out}[4]
    ok = total = half = 0
    for r in out:
        for k, x in r["rows"].items():
            b = base["rows"][k]
            dh4, dt4 = b["hunger"] - b["before"]["hunger"], b["thirst"] - b["before"]["thirst"]
            if dh4 == 0:
                continue
            dh, dt = x["hunger"] - x["before"]["hunger"], x["thirst"] - x["before"]["thirst"]
            f = M.SPEED_FACTOR[r["value"]]
            total += 2
            ok += near(dh, dh4 * f, rel=5e-3) + near(dt, dt4 * f, rel=5e-3)
            half += (near(dh, dh4 * f / 2, rel=5e-3) and near(dt, dt4 * f / 2, rel=5e-3))
    return {"steps": total, "agree": ok, "of the others, sitting half steps": half}


def check_growth():
    """N5: the daily weight and size step of 29 kinds over 3 days (an2): (maximum - minimum) / growth days, growth days = stage age + whole part of stage age x (1 - age gene) / 4."""
    ad, stages = definitions()
    out = rows("an2")
    der = {r["kind2"]: r for r in out if r.get("tag") == "derived"}
    hrs = [r for r in out if r.get("tag") == "hour"]
    ok = total = 0
    for k, d in der.items():
        atg = stages[ad[k]["group"]][k]["ageToGrow"]
        days = M.growth_days(atg, M.used_allele(d["genes"], "agetogrow"))
        w = [h["rows"][k]["weight"] for h in hrs[:73]]
        s = [h["rows"][k]["size"] for h in hrs[:73]]
        for i in (0, 24, 48):
            total += 2
            ok += near(w[i + 24] - w[i], M.daily_growth(d["minWeight"], d["maxWeight"], days), rel=3e-3, absolute=1e-6)
            ok += near(s[i + 24] - s[i], M.daily_growth(d["minSize"], d["maxSize"], days), rel=3e-3, absolute=1e-6)
    return {"daily steps (weight, size)": total, "agree": ok}


def check_bounds():
    """N6: the minimum and maximum weight and size read from each of 30 animals equal the definition value times the maxWeight / maxSize gene (an2)."""
    ad, _ = definitions()
    out = rows("an2")
    ok = total = 0
    for d in (r for r in out if r.get("tag") == "derived"):
        a = ad[d["kind2"]]
        gw, gs = M.used_allele(d["genes"], "maxweight"), M.used_allele(d["genes"], "maxsize")
        for got, ref in ((d["minWeight"], M.bound(a["minWeight"], gw)), (d["maxWeight"], M.bound(a["maxWeight"], gw)),
                         (d["minSize"], M.bound(a["minSize"], gs)), (d["maxSize"], M.bound(a["maxSize"], gs))):
            total += 1
            ok += near(got, ref, rel=1e-5)
    return {"bounds": total, "agree": ok}


def check_stretch():
    """N5/N7/N8: old-age limit (life gene) and first-litter age (ageToGrow gene) equal the stretched definition values (an2)."""
    ad, _ = definitions()
    out = rows("an2")
    ok = total = 0
    for d in (r for r in out if r.get("tag") == "derived"):
        a = ad[d["kind2"]]
        if a.get("maxAgeGeriatric"):
            total += 1
            ok += d["maxAgeGer"] == M.stretch(a["maxAgeGeriatric"], M.used_allele(d["genes"], "lifeexpectancy"))
        if a.get("minAgeForBaby") is not None:
            total += 1
            ok += d["minAgeForBaby"] == M.stretch(a["minAgeForBaby"], M.used_allele(d["genes"], "agetogrow"))
    return {"limits": total, "agree": ok}


def check_stages():
    """N9: a young animal changes stage on the day its age reaches its growth days; the sex decides the adult kind (an6c, 30 animals)."""
    ad, st = definitions()
    out = rows("animB")
    der = {r["idx"]: r for r in out if r.get("tag") == "derived"}
    snaps = [r for r in out if r.get("tag") == "st"]
    ok = total = kind_ok = 0
    for i in range(30):
        first = snaps[0]["rows"][i]
        d = der[i + 1]
        group = ad[first["kind"]]["group"]
        stage = st[group][first["kind"]]
        g = M.used_allele(d["genes"], "agetogrow")
        days = M.growth_days(stage["ageToGrow"], g)
        change = next((s["rows"][i] for s in snaps if s["rows"][i].get("type") != first["type"]), None)
        total += 1
        if change is not None and change["age"] == days:
            ok += 1
        if change is not None:
            want = stage["nextStage"] if change["female"] else stage.get("nextStageMale", stage["nextStage"])
            kind_ok += change["type"] == want
    return {"young animals": total, "changed on the growth day": ok, "adult kind by sex": kind_ok}


def check_geriatric():
    """N7: the geriatric percentage read from the object, and the large hourly health loss (0.1) from the old-age fraction 0.99 (an15, 88 animals)."""
    out = rows("animB")
    g = [r for r in out if r.get("tag") == "ger"][0]["rows"]
    ok = total = big_ok = big_total = 0
    for x in g:
        if x.get("gone"):
            continue
        age = x["before"]["age"]
        total += 1
        ok += abs(x["before"]["gerPct"] - M.geriatric_percentage(age, x["ger"])) < 2e-3
        loss = x["before"]["health"] - x["health"]
        if x["f"] >= 0.99 or x["f"] <= 0.6:
            big_total += 1
            big_ok += (abs(loss - 0.1) < 0.01) if x["f"] >= 0.99 else (loss == 0)
    return {"percentage readings": total, "agree": ok, "loss at >=0.99 (0.1) or <=0.6 (0)": big_total, "agree ": big_ok}


def check_birth():
    """N10 to N12: pregnancy time rises one a day, births come when it reaches the period, litter sizes are inside the definition range, babies are 1 day old (animC)."""
    ad, _ = definitions()
    out = rows("animC")
    born = [r for r in out if r.get("tag") == "born"]
    pst = [r for r in out if r.get("tag") == "pst"]
    p1 = [r for r in out if r.get("tag") == "preg1"]
    ok = total = 0
    # pregnancy time two days before the period; after 12 and 24 hours it reads +0 and +1 (day steps), births at hour 48
    for r in pst:
        for x, e in zip(r["rows"], p1):
            if r["label"] > 47:
                continue
            total += 1
            ok += x["ptime"] == e["r1"]["period"] - 2 + r["label"] // 24
    births = {}
    for b in born:
        for x in b["babies"]:
            births.setdefault(x["mother"], []).append((b["label"], x))
    lit_ok = lit_total = age_ok = 0
    parent = {"piglet": "sow", "rabkitten": "rabdoe", "ratbaby": "ratfemale", "mousepups": "mousefemale", "lamb": "ewe", "cowcalf": "cow", "fawn": "doe", "raccoonkit": "raccoonsow"}
    for m, lst in births.items():
        kind = parent[lst[0][1]["type"]]
        lo, hi = M.litter_range(ad[kind].get("babyNbr"))
        lit_total += 1
        lit_ok += lo <= len(lst) <= hi
        age_ok += all(x["age"] == 1 and lab == 48 for lab, x in lst)
    return {"pregnancy readings": total, "agree": ok, "litters": lit_total, "litter in range": lit_ok, "born at hour 48 and 1 day old": age_ok, "mothers pregnant": len(p1), "mothers that gave birth": len(births)}


def check_products():
    """P1/P2 and N4b (animE, an18): wool and milk increase per hour from the genes; both scale by the option table; the pregnancy period and the time before the next one scale by their option."""
    ad, _ = definitions()
    out = rows("animE")
    der = {r["idx"]: r for r in out if r.get("tag") == "derived"}
    ok = total = 0
    for i in (11, 12):                       # ewes: wool increase per hour at option 4 (reading before any run)
        d = der[i]
        total += 1
        ok += near(d["woolInc"], M.wool_per_hour(d["maxWool"], M.used_allele(d["genes"], "woolinc")), rel=1e-5)
    for i in (1, 2):                         # cows: milk increase from the actual maximum
        d = der[i]
        total += 1
        ok += near(d["milkInc"], M.milk_per_hour(d["maxMilkActual"], M.used_allele(d["genes"], "milkinc")), rel=1e-4)
    wool = [r for r in out if r.get("tag") == "opt" and r["option"] == "AnimalWoolIncModifier"]
    base = {r["value"]: r for r in wool}[4]["ewesA"][0]["woolInc"]
    for r in wool:
        total += 1
        ok += near(r["ewesA"][0]["woolInc"] / base, M.PRODUCT_FACTOR[r["value"]], rel=0.02)
    milk = [r for r in out if r.get("tag") == "opt" and r["option"] == "AnimalMilkIncModifier"]
    base = {r["value"]: r for r in milk}[4]["cowsA"][0]
    for r in milk:
        total += 1
        ok += near(r["cowsA"][0]["milkInc"] / r["cowsA"][0]["maxMilk"] / (base["milkInc"] / base["maxMilk"]), M.PRODUCT_FACTOR[r["value"]], rel=0.02)
    for r in (r for r in out if r.get("tag") == "opt" and r["option"] == "AnimalPregnancyTime"):
        for kind in ("cow", "ewe", "doe", "ratfemale", "sow", "mousefemale"):
            total += 1
            ok += r["after"][kind]["period"] == M.pregnancy_days(ad[kind].get("pregnantPeriod", 8), r["value"]) or (kind == "doe" and r["after"][kind]["period"] == 8)
        total += 1
        ok += r["after"]["cow"]["next"] == int(70 * M.PREGNANCY_FACTOR[r["value"]])
    return {"readings": total, "agree": ok}


def check_age_option():
    """S4: AnimalAgeModifier 1, 2, 3, 4 adds 90, 10, 5, 1 days of age per day step (animE, calf and cow); 5 and 6 add 1 (animF, 120 hours = 5 days, two calves each)."""
    ok = total = 0
    want = {1: 90, 2: 10, 3: 5, 4: 1}
    for r in (r for r in rows("animE") if r.get("tag") == "opt" and r["option"] == "AnimalAgeModifier"):
        if r["value"] in want:
            for kind in ("cowcalf", "cow"):
                total += 1
                ok += r["after"][kind]["age"] - r["before"][kind]["age"] == want[r["value"]]
    for r in (r for r in rows("animF") if r.get("tag") == "agemod" and r["value"] in (5, 6)):
        for a0, a1 in zip(r["age0"], r["age1"]):
            total += 1
            ok += a1 - a0 == 5
    return {"age steps": total, "agree": ok}


def check_wool_age():
    """P2 (animI, 20 sheep): 24 hours at the fast wool option: sheep set to ages of 200 days or more gain 24 x the per-hour figure; sheep set to 100 or 180 gain none."""
    out = [r for r in rows("animI") if r.get("tag") == "woolage"]
    ok = total = 0
    for x in out[0]["rows"]:
        total += 1
        if x["age0"] >= 200:
            ok += near(x["wool"], 24 * x["inc"], rel=2e-3)
        else:
            ok += x["wool"] == 0
    return {"sheep": total, "agree": ok}


def check_genes_baby():
    """R7 (animF, 16 litters): shares of baby alleles equal to the mother's alleles (70 to 90 percent), to the father's (under 10), changed (12 to 20); changes are +0.2, +0.05 or -0.05."""
    out = rows("animF")
    pairs = {p["fid"]: p for p in out if p.get("tag") == "pair"}
    cls = lambda v: "M" if min(abs(v - 0.10), abs(v - 0.12)) < 1e-3 else ("F" if min(abs(v - 0.90), abs(v - 0.92)) < 1e-3 else "x")
    n = m = f = x = 0
    deltas = []
    for b in (r for r in out if r.get("tag") == "born"):
        for baby in b["babies"]:
            if baby["mother"] not in pairs:
                continue
            for g, vals in baby["genes"].items():
                for v in vals[:2]:
                    n += 1
                    c = cls(v)
                    m += c == "M"
                    f += c == "F"
                    x += c == "x"
                    if c == "x":
                        deltas.append(min((round(v - a, 2) for a in (0.10, 0.12)), key=abs))
    share = lambda k: round(100.0 * k / n, 1)
    known = sum(1 for d in deltas if d in (0.2, 0.05, -0.05))
    return {"alleles": n, "mother %": share(m), "father %": share(f), "changed %": share(x), "changes of the three sizes (of those near the mother's)": known, "mother share in 70..90": 70 <= share(m) <= 90, "father under 10": share(f) < 10, "changed 12..20": 12 <= share(x) <= 20}


def check_line():
    """N3 line (animK): 6 kinds, start levels 0.75 to 0.81: loss exactly when the level after the hour's rise is at or above 0.8; and the stats option does not change the loss (6 values)."""
    out = rows("animK")
    ad, _ = definitions()
    ok = total = 0
    for r in (r for r in out if r.get("tag") == "line"):
        for k, x in r["rows"].items():
            rise = x["hunger"] - x["before"]["hunger"]
            loss = x["before"]["health"] - x["health"]
            total += 1
            ok += (loss > 1e-6) == (x["hunger"] >= M.HEALTH_LOSS_LEVEL - 1e-9)
    base = {k: v["before"]["health"] - v["health"] for k, v in [r for r in out if r.get("tag") == "statsopt" and r["value"] == 4][0]["rows"].items()}
    for r in (r for r in out if r.get("tag") == "statsopt"):
        for k, x in r["rows"].items():
            total += 1
            ok += near(x["before"]["health"] - x["health"], base[k], rel=1e-5, absolute=1e-7)
    return {"readings": total, "agree": ok}


def check_events():
    """A1 and A4 (an8, 15 clock jumps by script): the ten-minute event fires exactly when the minute bucket changed; the cow's hourly step happens exactly when the hour of the day changed; no hour or day event."""
    ok = total = 0
    for r in (r for r in rows("an8") if r.get("tag") == "jump"):
        f, t = r["from"], r["to"]
        bucket = lambda x: int(round((x - int(x)) * 60, 6) // 10)
        total += 3
        ok += (t["ten"] - f["ten"]) == (1 if bucket(f["t"]) != bucket(t["t"]) else 0)
        ok += r["hours"] == (1 if int(f["t"]) != int(t["t"]) else 0)
        ok += (t["hour"] - f["hour"]) == 0 and (t["dayc"] - f["dayc"]) == 0
    nat = [r for r in rows("animB") if r.get("tag") == "nat"]
    for r in nat:
        evs = r["events"]
        total += 3
        ok += len(evs) == 2 and evs[0].get("ten") == 1 and evs[0].get("hour") == 1
        ok += len(evs) == 2 and evs[1].get("hours") == 1 and evs[1]["i"] == evs[0]["i"] + 1
        ok += (evs[0].get("day") == 1) == (r["label"] == "across midnight")
    return {"checks": total, "agree": ok}


def check_gerfine():
    """O1 line (animE, an19: hen, cow, rat, doe at 0.94 to 1.0 of the limit in steps of 0.0025): the 0.1 loss starts above 0.985 of the limit (percentage above 0.95), 100 animals."""
    g = [r for r in rows("animE") if r.get("tag") == "gerfine"][0]["rows"]
    ok = total = 0
    for x in g:
        if x.get("gone"):
            continue
        loss = x["before"]["health"] - x["health"]
        total += 1
        big = loss > 0.09
        ok += big == (x["f"] > 0.985 + 1e-9)
    return {"animals": total, "agree": ok}


def check_wool_edge():
    """P2 (animL): wool starts at the age of 200 days: 19 ewes set to 181..199 gain none in 24 hours (199 turned 200 and gained at most one hour), a ewe set twice acts as the last age, two ewes aged by the clock gain nothing until 200 and then 24 x the per-hour figure per day."""
    out = rows("animL")
    edge = [r for r in out if r.get("tag") == "edge"][0]
    ok = total = 0
    for x in edge["rows"]:
        total += 1
        ok += (x["wool"] == 0) if x["set"] < 199 else (0 <= x["wool"] <= 1.001 * x["inc"])
    total += 1
    ok += near(edge["twice"]["wool"], 24 * edge["twice"]["inc"], rel=2e-3)
    aged = [r for r in out if r.get("tag") == "aged"]
    for r in aged:
        for x in r["rows"]:
            total += 1
            ok += (x["wool"] == 0) if x["age"] < 200 else (x["wool"] > 0)
    return {"checks": total, "agree": ok}


SECTIONS = {"wool_edge": check_wool_edge, "gerfine": check_gerfine, "events": check_events, "line": check_line, "age_option": check_age_option, "wool_age": check_wool_age, "genes_baby": check_genes_baby, "products": check_products, "bounds": check_bounds, "stretch": check_stretch, "stages": check_stages, "geriatric": check_geriatric, "birth": check_birth, "needs": check_needs, "health": check_health, "levels": check_levels, "options": check_options, "growth": check_growth}

if __name__ == "__main__":
    want = sys.argv[1:] or list(SECTIONS)
    for name in want:
        print(name, SECTIONS[name]())
