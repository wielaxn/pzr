#!/usr/bin/env python3
"""Recompute the mannequin, sound timeline, trait and profession lines of a golden scripts_dump run from the install's
scripts (spec/data/character-definitions.md and spec/data/small-kinds.md). Evidence tool for the spec writer, written
from the specs' rules. Python 3.11+, standard library only.

    python3 tests/oracle/script_kinds/check_characters.py [--golden RUN_DIR] [--scripts DIR]
"""
import argparse
import collections
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import vehicle_reader as vr  # noqa: E402

ROOT = HERE.parents[2]
KIND_WORDS = {"mannequin": "mannequin", "sound_timeline": "soundTimeline", "trait": "character_trait_definition",
              "profession": "character_profession_definition"}


def blocks(scripts_dir, kind_word):
    """{name: [body, ...]} of the top level blocks of one kind in module Base, files in load order."""
    out = {}
    for _, path in vr.pzscript.script_files(scripts_dir):
        text = vr.pzscript.strip_comments(open(path, encoding="latin-1").read().replace("\r", ""))
        m = re.search(r"module\s+Base\s*\{", text)
        if not m:
            continue
        depth, i = 1, m.end()
        while depth and i < len(text):
            depth += {"{": 1, "}": -1}.get(text[i], 0)
            i += 1
        for tok in vr.tokens(text[m.end():i - 1]):
            header = tok[:tok.index("{")].strip()
            if header.split() and header.split()[0] == kind_word:
                out.setdefault(header.replace(kind_word, "").strip(), []).append(tok)
    return out


def entries(body):
    """Entries of a block with the 'cut at the first =' rule; entries without a value are dropped."""
    block = vr.parse(body).children[0]
    out = []
    for raw in block.values:
        parts = raw.split("=", 1)
        if len(parts) == 2 and parts[0].strip() and parts[1].strip():
            out.append((parts[0].strip(), parts[1].strip()))
    return out


def tbool(v):
    return v.strip().lower() == "true" or v.strip() in ("1", "1.0")


class Problems(collections.Counter):
    def check(self, label, name, want, got):
        if want != got:
            self[label] += 1
            if self[label] <= 3:
                print("  %s %s:\n    expected %r\n    golden   %r" % (label, name, want, got))


def check_mannequins(rows, scripts, problems):
    gold = {x["name"]: x for x in rows if x["kind"] == "mannequin"}
    defs = blocks(scripts, "mannequin")
    order = sorted(defs, key=str.lower)      # the list is sorted by name ignoring case
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing mannequin"] += 1
            continue
        s = {"female": True}
        for k, v in entries(defs[name][-1]):
            kl = k.lower()
            if kl == "female":
                s["female"] = tbool(v)
            elif kl in ("model", "texture", "animset", "animstate", "pose", "outfit"):
                s[kl] = v
        p = g["props"]
        problems.check("mannequin order", name, i, g["order"])
        problems.check("isFemale", name, "b:" + str(s["female"]).lower(), p["isFemale"])
        problems.check("getName", name, "s:" + name, p["getName"])
        for key, getter in (("model", "getModelScriptName"), ("texture", "getTexture"), ("animset", "getAnimSet"),
                            ("animstate", "getAnimState"), ("pose", "getPose"), ("outfit", "getOutfit")):
            problems.check(getter, name, ("s:" + s[key]) if key in s else None, p.get(getter))
    return len(defs)


def check_timelines(rows, scripts, problems):
    gold = {x["name"]: x for x in rows if x["kind"] == "sound_timeline"}
    defs = blocks(scripts, "soundTimeline")
    order = vr.hash_order(list(defs))
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing timeline"] += 1
            continue
        positions = sorted("%s=%d" % (k, int(v) if re.fullmatch(r"[+-]?\d+", v) else 0) for k, v in entries(defs[name][-1]))
        problems.check("timeline order", name, i, g["order"])
        problems.check("getEventName", name, "s:" + name, g["props"]["getEventName"])
        problems.check("positions", name, positions, g["extra"]["positions"])
    return len(defs)


def load_translations(scripts):
    path = scripts.parent / "lua/shared/Translate/EN/UI.json"
    return json.load(open(path, encoding="utf-8"))


def translate(ui, key):
    text = ui.get(key, key)
    return text.replace("<br>", "\n").replace("<BR>", "\n")


def perk_names(scripts):
    names = {}
    ig = json.load(open(scripts.parent / "lua/shared/Translate/EN/IG_UI.json", encoding="utf-8"))
    for line in open(ROOT / "spec/data/perks.tsv"):
        if line.startswith("#") or line.startswith("index"):
            continue
        _, pid, key = line.rstrip("\n").split("\t")
        names[pid] = ig.get(key, key)
    return names


def parse_boosts(value, perks):
    out = {}
    for piece in value.split(";"):
        kv = piece.split("=")
        if len(kv) >= 2:
            perk = kv[0].strip()
            if perk in perks:
                m = re.fullmatch(r"\s*([+-]?\d+)\s*", kv[1])
                out[perk] = int(m.group(1)) if m else 1
    return out


def check_traits(rows, scripts, problems):
    ui, perks = load_translations(scripts), perk_names(scripts)
    gold = {x["name"]: x for x in rows if x["kind"] == "trait"}
    defs = blocks(scripts, "character_trait_definition")
    order = vr.hash_order(list(defs))
    created = collections.OrderedDict()
    for name in order:
        d = dict(entries(defs[name][-1]))
        low = {k.lower(): v for k, v in d.items()}
        t = {"type": low["charactertrait"], "ui": low.get("uiname"), "cost": int(low.get("cost", 0)),
             "desc": low.get("uidescription"), "free": low.get("isprofessiontrait", "false").lower() == "true",
             "mp": low.get("disabledinmultiplayer", "false").lower() == "true", "excl": [], "granted": [], "recipes": [],
             "boosts": {}}
        for k, v in entries(defs[name][-1]):
            kl = k.lower()
            if kl == "xpboosts":
                t["boosts"].update(parse_boosts(v, perks))
            elif kl == "mutuallyexclusivetraits":
                t["excl"] += [x.strip() for x in v.split(";")]
            elif kl == "grantedrecipes":
                t["recipes"] += v.split(";")
            elif kl == "grantedtraits":
                t["granted"] += [x.strip() for x in v.split(";")]
        created[t["type"]] = t
        if t["granted"]:
            update_exclusive(created, t)
    # description as the shipped Lua leaves it
    for t in created.values():
        text = translate(ui, t["desc"]) if t["desc"] else ""
        infos = sorted((perks[p], ("+%d" % v) if v > 0 else str(v)) for p, v in t["boosts"].items())
        for pname, lv in infos:
            text += ("\n" if text else "") + lv + " " + pname
        t["description"] = text
    for i, (typ, t) in enumerate(created.items(), 1):
        g = gold.get(typ)
        if g is None:
            problems["missing trait"] += 1
            continue
        p = g["props"]
        problems.check("trait order", typ, i, g["order"])
        problems.check("trait getCost", typ, "n:%d" % t["cost"], p["getCost"])
        problems.check("trait getUIName", typ, "s:" + translate(ui, t["ui"]), p["getUIName"])
        problems.check("trait getDescription", typ, "s:" + t["description"], p.get("getDescription"))
        problems.check("trait isFree", typ, "b:" + str(t["free"]).lower(), p["isFree"])
        problems.check("trait isDisabledInMultiplayer", typ, "b:" + str(t["mp"]).lower(), p["isDisabledInMultiplayer"])
        problems.check("trait getMutuallyExclusiveTraits", typ, ["o:" + x for x in t["excl"]], p["getMutuallyExclusiveTraits"])
        problems.check("trait getGrantedTraits", typ, ["o:" + x for x in t["granted"]], p["getGrantedTraits"])
        problems.check("trait getGrantedRecipes", typ, ["s:" + x for x in t["recipes"]], p["getGrantedRecipes"])
        right = "" if t["cost"] == 0 else ("-" if t["cost"] > 0 else "+") + str(abs(t["cost"]))
        problems.check("trait getRightLabel", typ, "s:" + right, p["getRightLabel"])
        problems.check("trait xpBoosts", typ, sorted("%s=%d" % kv for kv in t["boosts"].items()), g["extra"]["xpBoosts"])
    return len(defs)


def is_exclusive(created, a, b):
    if b["type"] in a["excl"]:
        return True
    for gt in a["granted"]:
        gd = created.get(gt)
        if gd is not None and b["type"] in gd["excl"]:
            return True
    return False


def update_exclusive(created, a):
    """Called when trait a has just received its granted traits: a becomes exclusive with every definition that exists
    now and that a, or the definition, excludes through a's granted traits, and the reverse (spec T6)."""
    for b in created.values():
        if a is not b and (is_exclusive(created, a, b) or is_exclusive(created, b, a)):
            if b["type"] not in a["excl"]:
                a["excl"].append(b["type"])
            if a["type"] not in b["excl"]:
                b["excl"].append(a["type"])


def check_professions(rows, scripts, problems):
    ui, perks = load_translations(scripts), perk_names(scripts)
    gold = {x["name"]: x for x in rows if x["kind"] == "profession"}
    traits = {x["name"]: x for x in rows if x["kind"] == "trait"}
    defs = blocks(scripts, "character_profession_definition")
    order = vr.hash_order(list(defs))
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing profession"] += 1
            continue
        low = {k.lower(): v for k, v in entries(defs[name][-1])}
        boosts, recipes, granted = {}, [], []
        for k, v in entries(defs[name][-1]):
            kl = k.lower()
            if kl == "xpboosts":
                boosts.update(parse_boosts(v, perks))
            elif kl == "grantedrecipes":
                recipes += v.split(";")
            elif kl == "grantedtraits":
                granted += [x.strip() for x in v.split(";")]
        cost = int(low.get("cost", 0))
        text = translate(ui, low["uidescription"]) if "uidescription" in low else ""
        for pname, lv in sorted((perks[p], ("+%d" % v) if v > 0 else str(v)) for p, v in boosts.items()):
            text += ("\n" if text else "") + lv + " " + pname
        for t in granted:
            text += ("\n" if text else "") + traits[t]["props"]["getLabel"][2:]
        p = g["props"]
        problems.check("profession order", name, i, g["order"])
        problems.check("profession getCost", name, "n:%d" % cost, p["getCost"])
        problems.check("profession getUIName", name, "s:" + translate(ui, low["uiname"]), p["getUIName"])
        problems.check("profession getDescription", name, "s:" + text, p.get("getDescription"))
        problems.check("profession getGrantedTraits", name, ["o:" + x for x in granted], p["getGrantedTraits"])
        problems.check("profession getGrantedRecipes", name, ["s:" + x for x in recipes], p["getGrantedRecipes"])
        right = "" if cost == 0 else ("-" if cost > 0 else "+") + str(abs(cost))
        problems.check("profession getRightLabel", name, "s:" + right, p["getRightLabel"])
        problems.check("profession xpBoosts", name, sorted("%s=%d" % kv for kv in boosts.items()), g["extra"]["xpBoosts"])
    return len(defs)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--scripts", type=Path, default=ROOT / ".local" / "oracle-install" / "media" / "scripts")
    args = ap.parse_args()
    gdir = args.golden or sorted(p for p in (ROOT / ".local/golden/scripts_dump").glob("2*") if (p / "snapshots.jsonl").exists())[-1]
    rows = [json.loads(line) for line in open(gdir / "snapshots.jsonl")]
    status = 0
    for label, fn in (("mannequin", check_mannequins), ("sound_timeline", check_timelines), ("trait", check_traits),
                      ("profession", check_professions)):
        problems = Problems()
        n = fn(rows, args.scripts, problems)
        golden_n = sum(1 for x in rows if x["kind"] == label)
        print("%s: %d blocks in scripts, %d golden lines, differences: %s" % (label, n, golden_n, dict(problems) or 0))
        status |= bool(problems) or n != golden_n
    return status


if __name__ == "__main__":
    sys.exit(main())
