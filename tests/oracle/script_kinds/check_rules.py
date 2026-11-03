#!/usr/bin/env python3
"""Recompute the evolved recipe, fixing and timed action values of spec/data/evolved-recipes.md, fixing.md and
timed-actions.md from the install's scripts and compare them with a golden scripts_dump run. Evidence tool for the
spec writer, written from the spec's rules (no game code). Python 3.11+, standard library only.

    python3 tests/oracle/script_kinds/check_rules.py [--golden RUN_DIR] [--scripts DIR]

Prints, per kind, the number of lines and the number of values that differ from the golden.
"""
import argparse
import collections
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzscript  # noqa: E402

BLOCK = re.compile(r"(^|[{}])\s*([^{}]*?)\s*\{([^{}]*)\}", re.S)


def java_hash(text):
    h = 0
    for i in range(0, 2 * len(text), 2):
        h = (31 * h + int.from_bytes(text.encode("utf-16-le")[i:i + 2], "little")) & 0xFFFFFFFF
    return h


def table_size(n):
    size = 16
    while n > 0.75 * size:
        size *= 2
    return size


def hash_order(names):
    """Names in the order of a Java hash table filled in the given order (spec O1): ascending bucket, ties first-seen."""
    size = table_size(len(names))
    bucket = lambda n: (java_hash(n) ^ (java_hash(n) >> 16)) & (size - 1)  # noqa: E731
    return sorted(names, key=bucket)


def old_style_entries(body):
    """(key, value) of each comma-delimited entry with an '='; the value is everything after the first '='."""
    out = []
    for piece in body.split(","):
        if "=" in piece and piece.strip():
            k, v = piece.split("=", 1)
            out.append((k.strip(), v.strip()))
    return out


def blocks_of(scripts_dir, kind):
    """[(module, name, body)] of every top level block of the given kind in load order (flat blocks only)."""
    found = []
    for _, path in pzscript.script_files(scripts_dir):
        text = pzscript.strip_comments(open(path, encoding="latin-1").read().replace("\r", ""))
        for module in re.finditer(r"module\s+(\S+)\s*\{", text):
            depth, i = 1, module.end()
            while depth and i < len(text):
                depth += {"{": 1, "}": -1}.get(text[i], 0)
                i += 1
            inner = text[module.end():i - 1]
            for m in re.finditer(r"(?:^|[}\s])" + kind + r"[ \t]+([^{}\n]*?)\s*\{([^{}]*)\}", inner):
                found.append((module.group(1), m.group(1).replace(kind, "").strip(), m.group(2)))
    return found


def murmur64a(data, seed=0xE17A1465):
    """MurmurHash64A (public algorithm), signed result (spec item-derived-properties R3)."""
    m, mask = 0xC6A4A7935BD1E995, (1 << 64) - 1
    h = (seed ^ (len(data) * m)) & mask
    for i in range(0, len(data) - len(data) % 8, 8):
        k = int.from_bytes(data[i:i + 8], "little")
        k = (k * m) & mask
        k ^= k >> 47
        k = (k * m) & mask
        h = ((h ^ k) * m) & mask
    tail = data[len(data) - len(data) % 8:]
    if tail:
        h ^= int.from_bytes(tail, "little")
        h = (h * m) & mask
    h ^= h >> 47
    h = (h * m) & mask
    h ^= h >> 47
    return h - (1 << 64) if h >> 63 else h


def check_versions(rows, kinds):
    """The script version of every line equals MurmurHash64A over the full type and the definition bodies."""
    bad = 0
    total = 0
    for x in rows:
        if x.get("kind") in kinds:
            total += 1
            text = x["props"]["getScriptObjectFullType"][2:] + "".join(x["bodies"])
            want = float(murmur64a(text.encode("utf-8")))
            got = float(x["props"]["getScriptVersion"][2:])
            if want != got:
                bad += 1
    return total, bad


def golden_lines(rows, kind):
    return {x["name"]: x for x in rows if x.get("kind") == kind}


def s(value):
    return "s:" + value


def number(value):
    value = float(value)
    return "n:" + (str(int(value)) if value == int(value) and abs(value) < 1e15 else repr(value))


def float32(x):
    import struct
    return struct.unpack("f", struct.pack("f", x))[0]


def compare(label, name, want, got, problems):
    if want != got:
        problems[label] += 1
        if problems[label] <= 3:
            print(f"  {label} {name}: expected {want!r}, golden {got!r}")


def same_number(a, b):
    try:
        return float(a[2:]) == float(b[2:])
    except (ValueError, TypeError):
        return a == b


def check_evolved(rows, scripts, items_rows, translations):
    gold = golden_lines(rows, "evolved_recipe")
    defs = collections.OrderedDict()
    for module, name, body in blocks_of(scripts, "evolvedrecipe"):
        r = defs.setdefault(name, {"module": module, "name": name, "template": None, "max": 0, "cook": False,
                                   "water": 0.0, "orig": None, "display": None, "hidden": False, "frozen": False,
                                   "ifcooked": False, "spices": False, "sound": None, "base": None, "result": None})
        r["display"] = translations.get(name, name)
        r["orig"] = name
        for k, v in old_style_entries(body):
            if k == "BaseItem": r["base"] = v
            elif k == "Name": r["display"], r["orig"] = translations.get(v, v), v
            elif k == "ResultItem": r["result"] = v
            elif k == "Cookable": r["cook"] = True
            elif k == "MaxItems": r["max"] = int(v)
            elif k == "AddIngredientIfCooked": r["ifcooked"] = v.lower() == "true"
            elif k == "AddIngredientSound": r["sound"] = v or None
            elif k == "CanAddSpicesEmpty": r["spices"] = v.lower() == "true"
            elif k == "IsHidden": r["hidden"] = v.lower() == "true"
            elif k == "AllowFrozenItem": r["frozen"] = v.lower() == "true"
            elif k == "Template": r["template"] = v
            elif k == "MinimumWater": r["water"] = float32(float(v))
    order = hash_order(list(defs))
    problems = collections.Counter()
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        compare("order", name, i, g["order"], problems)
        r, p = defs[name], g["props"]
        compare("getBaseItem", name, s(r["base"]), p.get("getBaseItem"), problems)
        compare("getFullResultItem", name, s(r["result"]), p.get("getFullResultItem"), problems)
        compare("getResultItem", name, s(r["result"].split(".")[-1]) if r["result"] else None, p.get("getResultItem"), problems)
        compare("getMaxItems", name, number(r["max"]), p.get("getMaxItems"), problems)
        if not same_number(number(r["water"]), p.get("getMinimumWater")):
            problems["getMinimumWater"] += 1
        compare("isCookable", name, "b:" + str(r["cook"]).lower(), p.get("isCookable"), problems)
        compare("isHidden", name, "b:" + str(r["hidden"]).lower(), p.get("isHidden"), problems)
        compare("isAllowFrozenItem", name, "b:" + str(r["frozen"]).lower(), p.get("isAllowFrozenItem"), problems)
        compare("getName", name, s(r["display"]), p.get("getName"), problems)
        compare("getOriginalname", name, s(r["orig"]), p.get("getOriginalname"), problems)
        compare("getUntranslatedName", name, s(name), p.get("getUntranslatedName"), problems)
        compare("getAddIngredientSound", name, s(r["sound"]) if r["sound"] else None, p.get("getAddIngredientSound"), problems)
    # items: keys, uses and cooked flags, then the order of each recipe's item list
    templates = {n: (r["template"] or n).lower() for n, r in defs.items()}
    item_entries = collections.OrderedDict()
    for full, definitions in pzscript.item_definitions(scripts).items():
        merged = pzscript.merged_entries(definitions)
        if "evolvedrecipe" in merged:
            item_entries[full] = merged["evolvedrecipe"]
    # all-items order (craft-recipes O4): modules in first-seen order, hash order of the names inside a module
    seen = list(pzscript.item_definitions(scripts))
    all_items = []
    for module in dict.fromkeys(f.split(".", 1)[0] for f in seen):
        names = [f.split(".", 1)[1] for f in seen if f.startswith(module + ".")]
        all_items += [module + "." + n for n in hash_order(names)]
    recipe_items = {n: collections.OrderedDict() for n in defs}
    for full in all_items:
        if full not in item_entries:
            continue
        keys = collections.OrderedDict()
        for piece in item_entries[full].split(";"):
            piece = piece.strip()
            cooked, use = False, 0
            if ":" in piece:
                key, use_text = piece.split(":")[0], piece.split(":")[1]
                if "|" in use_text:
                    cooked = "Cooked" in use_text.split("|")
                    use = int(use_text.split("|")[0])
                else:
                    use = int(use_text)
            else:
                key = piece
            key = {"RicePot": "Rice", "RicePan": "Rice", "PastaPot": "Pasta", "PastaPan": "Pasta",
                   "Roasted Vegetables": "Stir fry"}.get(key, key)
            keys[key] = (use, cooked)
        name = full.split(".", 1)[1]
        for key in hash_order(list(keys)):
            use, cooked = keys[key]
            targets = [key] if key in defs else []
            targets += [n for n in defs if templates[n] == key.lower() and n not in targets]
            for n in targets:
                recipe_items[n][name] = (full, use, cooked)
    for name in order:
        g = gold.get(name)
        if g is None:
            continue
        keys = list(recipe_items[name])
        # the recipe's own list is a hash table keyed by the item name
        ordered = [recipe_items[name][k] for k in hash_order(keys)]
        want = [f"{f}|{u}|{1 if c else 0}" for f, u, c in ordered]
        compare("items", name, want, g["extra"]["items"], problems)
    # lookup: the recipes offered for a fresh item of the recipe's base or result type (list order), cooked or not
    for name in order:
        g = gold.get(name)
        if g is None:
            continue
        for label, full in (("base", defs[name]["base"]), ("result", defs[name]["result"])):
            if full is None:
                continue
            for cooked in (False, True):
                want = ";".join(n for n in order if (not cooked or defs[n]["ifcooked"])
                                and full in (defs[n]["base"], defs[n]["result"]))
                got = g["extra"]["lookup"][label + ("_cooked" if cooked else "")]
                compare("lookup", name + "/" + label + ("_cooked" if cooked else ""), want, got, problems)
    return len(defs), problems


def check_fixing(rows, scripts):
    gold = golden_lines(rows, "fixing")
    defs = collections.OrderedDict()
    for module, name, body in blocks_of(scripts, "fixing"):
        r = defs.setdefault(name, {"require": None, "fixers": [], "global": None, "mod": 1.0})
        for k, v in old_style_entries(body):
            if k == "Require":
                r["require"] = (r["require"] or []) + [x.strip() for x in v.split(";")]
            elif k == "GlobalItem":
                r["global"] = (v.split("=")[0], None, int(v.split("=")[1])) if "=" in v else (v, None, 1)
            elif k == "ConditionModifier":
                r["mod"] = float32(float(v.strip()))
            elif k == "Fixer":
                if ";" not in v:
                    r["fixers"].append((v.split("=")[0], None, int(v.split("=")[1])) if "=" in v else (v, None, 1))
                else:
                    skills = []
                    for part in v.split(";")[1:]:
                        a, b = part.strip().split("=")[:2]
                        skills.append((a.strip(), int(b.strip())))
                    head = v.split(";")[0].strip()
                    if "=" in head:
                        a, b = head.split("=")
                        r["fixers"].append((a, skills, int(b)))
                    else:
                        r["fixers"].append((head, skills, 1))
    order = hash_order(list(defs))
    problems = collections.Counter()

    def fixer_value(f):
        name, skills, uses = f
        props = {"getFixerName": s(name), "getNumberOfUse": number(uses)}
        if skills:
            props["getFixerSkills"] = [{"class": "zombie.scripting.objects.Fixing$FixerSkill",
                                        "props": {"getSkillLevel": number(lv), "getSkillName": s(sk)}} for sk, lv in skills]
        return {"class": "zombie.scripting.objects.Fixing$Fixer", "props": props}

    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        r, p = defs[name], g["props"]
        compare("order", name, i, g["order"], problems)
        compare("getRequiredItem", name, [s(x) for x in r["require"]] if r["require"] else None, p.get("getRequiredItem"), problems)
        compare("getFixers", name, [fixer_value(f) for f in r["fixers"]], p.get("getFixers", []), problems)
        compare("getGlobalItem", name, fixer_value(r["global"]) if r["global"] else None, p.get("getGlobalItem"), problems)
        if not same_number(number(r["mod"]), p.get("getConditionModifier")):
            problems["getConditionModifier"] += 1
        # FixingManager.getFixes: fixings (list order) that require the item
        want = []
        for item in r["require"] or []:
            want.append(item + "=" + ";".join(n for n in order if item in (defs[n]["require"] or [])))
        compare("fixes", name, want, g["extra"]["fixes"], problems)
    return len(defs), problems


def float32_text(text):
    """The text of a float as the oracle writes attachment numbers: seven decimals of the 32-bit value."""
    text = "%.7f" % float32(float(text))
    return text[1:] if text == "-0.0000000" else text      # the oracle writes a negative zero without its sign


def new_style_files(scripts_dir, kind):
    """[(relative path in lowercase, module, Block)] for every top level block of the given kind in load order."""
    found = []
    for rel, path in pzscript.script_files(scripts_dir):
        try:
            modules = pzscript.parse_file(open(path, encoding="latin-1").read())
        except EOFError:
            break
        for module in modules:
            for block in module.children:
                if block.kind == kind:
                    found.append(("media/scripts/" + rel, module.name, block))
    return found


def check_models(rows, scripts):
    gold = golden_lines(rows, "model")
    defs = collections.OrderedDict()
    counts = collections.Counter()
    for rel, module, block in new_style_files(scripts, "model"):
        name = block.name.replace("model", "").strip()
        m = defs.setdefault(name, {"mesh": None, "texture": None, "shader": None, "static": True, "atts": collections.OrderedDict(),
                                   "file": None})
        counts[name] += 1
        if counts[name] > 1:        # a repeated definition resets the plain settings and the name, not the attachments
            m.update(mesh=None, texture=None, shader=None, static=True)
        m["file"] = rel
        for child in block.children:
            if child.kind == "attachment":
                a = m["atts"].setdefault(child.name, {"bone": None, "offset": "0 0 0", "rotate": "0 0 0", "scale": 1.0})
                for k, v in child.entries:
                    if v is None:
                        continue
                    if k == "bone": a["bone"] = v
                    elif k in ("offset", "rotate"): a[k] = v
                    elif k == "scale":
                        try: a["scale"] = float(v)
                        except ValueError: pass
        for k, v in block.entries:
            if v is None or not v:
                continue
            k = k.lower()
            if k == "mesh": m["mesh"] = v
            elif k == "texture": m["texture"] = v
            elif k == "shader": m["shader"] = v
            elif k == "static": m["static"] = v.lower() == "true"
    order = hash_order(list(defs))
    problems = collections.Counter()
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        m, p = defs[name], g["props"]
        full = "Base." + (name if counts[name] == 1 else "null")
        compare("order", name, i, g["order"], problems)
        compare("getMeshName", name, s(m["mesh"]) if m["mesh"] else None, p.get("getMeshName"), problems)
        tex = m["texture"] or m["mesh"]
        compare("getTextureName", name, s(tex) if tex else None, p.get("getTextureName"), problems)
        compare("getShaderName", name, s(m["shader"] or "basicEffect"), p.get("getShaderName"), problems)
        compare("isStatic", name, "b:" + str(m["static"]).lower(), p.get("isStatic"), problems)
        compare("getFullType", name, s(full), p.get("getFullType"), problems)
        compare("getFileName", name, s(m["file"]), p.get("getFileName"), problems)
        compare("getAttachmentCount", name, number(len(m["atts"])), p.get("getAttachmentCount"), problems)
        want = []
        for aid, a in m["atts"].items():
            off = " ".join(float32_text(x) for x in a["offset"].split(" "))
            rot = " ".join(float32_text(x) for x in a["rotate"].split(" "))
            want.append(f"{aid}|{a['bone'] or 'nil'}|{off}|{rot}|{float32_text(a['scale'])}")
        compare("attachments", name, want, g["extra"]["attachments"], problems)
    return len(defs), problems


def check_sounds(rows, scripts):
    gold = golden_lines(rows, "sound")
    defs = collections.OrderedDict()
    for rel, module, block in new_style_files(scripts, "sound"):
        name = block.name.replace("sound", "").strip()
        sound = {"category": "General", "loop": False, "master": "Primary", "clips": []}
        defs[name] = sound            # a repeated definition replaces the earlier one completely
        for k, v in block.entries:
            if k == "category": sound["category"] = v if v is not None else sound["category"]
            elif k == "loop": sound["loop"] = (v or "").lower() == "true"
            elif k == "master": sound["master"] = v
        for child in block.children:
            if child.kind != "clip":
                continue
            clip = {"event": None, "file": None, "volume": 1.0, "pitch": 1.0, "min": None, "max": None, "stop": False}
            for k, v in child.entries:
                if k == "event": clip["event"] = v
                elif k == "file": clip["file"] = v
                elif k == "volume": clip["volume"] = float(v)
                elif k == "pitch": clip["pitch"] = float(v)
                elif k == "distanceMin": clip["min"] = int(v)
                elif k == "distanceMax": clip["max"] = int(v)
                elif k == "stopImmediate": clip["stop"] = True
            sound["clips"].append(clip)
    order = hash_order(list(defs))
    problems = collections.Counter()
    table = []          # the sound table: scripts with at least one clip, in list order
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        d = defs[name]
        compare("order", name, i, g["order"], problems)
        known = bool(d["clips"])
        compare("known", name, "b:" + str(known).lower(), g["extra"]["known"], problems)
        if known:
            table.append(name)
            gs = g["extra"]["gameSound"]
            compare("category", name, s(d["category"]), gs.get("getCategory"), problems)
            compare("looped", name, "b:" + str(d["loop"]).lower(), gs.get("isLooped"), problems)
            compare("master", name, s(d["master"]), gs.get("getMasterName"), problems)
            maxes = [c["max"] for c in d["clips"] if c["max"] is not None]
            compare("maxdistance", name, number(float(max(maxes + [0]))), gs.get("getMaxDistanceOfClips"), problems)
            want = sorted("%s|%s|%s|%s|%s|%s|%s" % (c["event"] or "nil", c["file"] or "nil", float32_text(c["volume"]),
                                                    float32_text(c["pitch"]),
                                                    float32_text(c["min"]) if c["min"] is not None else "-",
                                                    float32_text(c["max"]) if c["max"] is not None else "-",
                                                    str(c["stop"]).lower()) for c in d["clips"])
            compare("clips", name, sorted(set(want)), g["extra"]["clips"], problems)
    cats = golden_lines(rows, "sound_category")
    names = sorted({defs[n]["category"] for n in table})
    compare("categories", "all", names, sorted(cats), problems)
    for cat in names:
        compare("category order", cat, [n for n in table if defs[n]["category"] == cat], cats[cat]["extra"]["sounds"], problems)
    return len(defs), problems


def check_timed(rows, scripts):
    gold = golden_lines(rows, "timed_action")
    defs = collections.OrderedDict()
    for module, name, body in blocks_of(scripts, "timedAction"):
        r = defs.setdefault(name, {})
        for k, v in old_style_entries(body):
            r[k.lower()] = v
    order = hash_order(list(defs))
    problems = collections.Counter()
    for i, name in enumerate(order, 1):
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        r, p = defs[name], g["props"]
        compare("order", name, i, g["order"], problems)
        compare("getMetabolics", name, "o:" + r.get("metabolics", "Default"), p.get("getMetabolics"), problems)
        compare("getTime", name, number(int(r.get("time", -1))), p.get("getTime"), problems)
        compare("isFaceObject", name, "b:" + str(r.get("faceobject", "false").lower() == "true").lower(), p.get("isFaceObject"), problems)
        compare("isCantSit", name, "b:" + str(r.get("cantsit", "false").lower() == "true").lower(), p.get("isCantSit"), problems)
        for key, getter in (("prop1", "getProp1"), ("prop2", "getProp2"), ("actionanim", "getActionAnim"),
                            ("animvarkey", "getAnimVarKey"), ("animvarval", "getAnimVarVal"), ("sound", "getSound"),
                            ("completionsound", "getCompletionSound")):
            compare(getter, name, s(r[key]) if key in r else None, p.get(getter), problems)
        compare("getSoundTime", name, "o:" + r.get("soundtime", "action_start"), p.get("getSoundTime"), problems)
        strain = bool(r.get("musclestrainparts")) and float(r.get("musclestrainfactor", 0)) > 0
        compare("hasMuscleStrain", name, "b:" + str(strain).lower(), p.get("hasMuscleStrain"), problems)
        compare("getName", name, s(name), p.get("getName"), problems)
        compare("getFullType", name, s("Base." + name), p.get("getFullType"), problems)
    return len(defs), problems


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--scripts", type=Path, default=ROOT / ".local" / "oracle-install" / "media" / "scripts")
    args = ap.parse_args()
    gdir = args.golden or sorted(p for p in (ROOT / ".local/golden/scripts_dump").glob("2*") if (p / "snapshots.jsonl").exists())[-1]
    rows = [json.loads(line) for line in open(gdir / "snapshots.jsonl")]
    idump = sorted((ROOT / ".local/golden/items_dump").glob("2*"))[-1] / "snapshots.jsonl"
    items_rows = [json.loads(line) for line in open(idump)]
    items_rows = [x for x in items_rows if x.get("kind") == "item"]
    translations = json.load(open(args.scripts.parent / "lua/shared/Translate/EN/Recipes.json"))
    status = 0
    for label, fn in (("evolved_recipe", lambda: check_evolved(rows, args.scripts, items_rows, translations)),
                      ("fixing", lambda: check_fixing(rows, args.scripts)),
                      ("timed_action", lambda: check_timed(rows, args.scripts)),
                      ("model", lambda: check_models(rows, args.scripts)),
                      ("sound", lambda: check_sounds(rows, args.scripts))):
        count, problems = fn()
        golden_count = len(golden_lines(rows, label))
        print(f"{label}: {count} blocks in scripts, {golden_count} golden lines, differences: "
              f"{dict(problems) if problems else 0}")
        status |= bool(problems) or count != golden_count
    total, bad = check_versions(rows, {"evolved_recipe", "fixing", "timed_action", "model", "sound", "vehicle", "mannequin", "sound_timeline", "animation_mesh", "physics_shape", "clock", "engine_rpm", "runtime_animation", "ragdoll", "physics_hit_reaction"})
    print(f"script versions: {total} lines, {bad} differ from MurmurHash64A over full type and bodies")
    status |= bool(bad)
    return status


if __name__ == "__main__":
    sys.exit(main())
