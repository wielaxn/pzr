#!/usr/bin/env python3
"""Recompute the UI skins of the install with the model of spec/data/xui-skins.md and compare them with a golden
scripts_dump run (kind xui_skin) and with the entity recipe display names of a golden recipes_dump run.

    python3 tests/oracle/entities/check_skins.py [--golden RUN_DIR] [--recipes RUN_DIR]
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import blockreader as br  # noqa: E402
import skinmodel as sm  # noqa: E402

ROOT = br.ROOT
CFG = tomllib.loads((ROOT / ".local/config.toml").read_text())
MEDIA = Path(CFG["install"]["oracle"]) / "media"
PREFIX_TABLES = {"EC_": "Entity.json"}


def dump_lines(golden):
    """The dump lines of a scripts_dump run or of an explore run made with probes/scripts.lua (lines wrapped in 'out')."""
    for line in (Path(golden) / "snapshots.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "out" and d.get("text", "").startswith("{"):
            d = json.loads(d["text"])
        yield d


def newest(kind):
    runs = sorted(p for p in (ROOT / ".local/golden" / kind).glob("2*") if (p / "snapshots.jsonl").exists())
    return runs[-1]


def translator():
    base = MEDIA / "lua/shared/Translate/EN"
    tables = {name: json.loads((base / name).read_text(encoding="utf-8")) for name in
              ("Entity.json", "IG_UI.json", "UI.json", "Tooltip.json", "ContextMenu.json")}

    def get_text(key):
        if key is None:
            return None
        for prefix, table in PREFIX_TABLES.items():
            if key.startswith(prefix):
                v = tables[table].get(key)
                return v.replace("<br>", "\n").replace("<BR>", "\n") if v else key
        return key
    return get_text


failed = 0
total = 0


def expect(label, got, want):
    global failed, total
    total += 1
    if got != want:
        failed += 1
        if failed <= 25:
            print(f"FAIL {label}: got {got!r}, want {want!r}")


def jtext(v):
    return "nil" if v is None else str(v)


def check_skin_lines(golden, scripts, subset=False):
    get_text = translator()
    skins = {}
    for d in dump_lines(golden):
        if d.get("kind") == "xui_skin" and "entityStyles" in d.get("extra", {}):
            skins[d["name"]] = d
    expect("skin names", sorted(skins), sorted(scripts)) if not subset else None
    for name, d in skins.items():
        skin = sm.Skin(scripts, name)
        ex = d["extra"]
        # entity styles
        want_aliases = sorted(a for a in ex["entityStyles"] if a)
        if not subset:
            expect(f"{name} aliases", sorted(skin.entities), want_aliases)
        else:
            expect(f"{name} aliases of the golden that the skin has", [a for a in skin.entities if a not in ex["entityStyles"]], [])
        for alias, got in ex["entityStyles"].items():
            st = skin.default if alias == "" else skin.entities.get(alias, skin.default)
            label = f"{name}[{alias}]"
            expect(label + " window", got["window"], jtext(st.window))
            expect(label + " style", got["style"], jtext(st.style))
            expect(label + " displayName", got["displayName"], jtext(get_text(st.display)))
            expect(label + " description", got["description"], jtext(get_text(st.desc)))
            expect(label + " buildDescription", got["buildDescription"], jtext(get_text(st.build_desc)))
            # the Lua function named by the style exists only if the shipped Lua defines it (none of the stock or invented
            # names do): the accessor gives nil
            expect(label + " canOpen", got["canOpen"], "false")
            expect(label + " open", got["open"], "false")
            expect(label + " components", sorted(got["components"]), sorted(st.components))
            for ct, c in got["components"].items():
                m = st.components.get(ct, {})
                expect(f"{label} {ct}", (c["panel"], c["style"], c["enabled"], c["order"], c["displayName"]),
                       (jtext(m.get("panel")), jtext(m.get("style")), m.get("enabled", True), m.get("order", 0),
                        jtext(get_text(m.get("display")))))
        # colours
        for cname, text in ex["colors"].items():
            want = skin.colors.get(cname)
            got = None if text == "nil" else tuple(float(x) for x in text.split())
            expect(f"{name} colour {cname}", got, tuple(round(x, 4) for x in want) if want else None)
    return skins


def var_types():
    """key -> type name from the xuiConfig script (blocks of bare words)."""
    text = (MEDIA / "scripts/xui/xui_config.txt").read_text()
    types = {}
    for module, block in br.top_blocks(text, "xuiConfig"):
        for ch in block.children:
            for v in ch.values:
                if v.strip():
                    types[v.strip()] = ch.type
    return types


def java_double(x):
    return repr(float(x))


def java_float_text(x):
    import struct
    f = struct.unpack("f", struct.pack("f", x))[0]
    for digits in range(1, 10):
        t = f"{f:.{digits}g}"
        if struct.unpack("f", struct.pack("f", float(t)))[0] == f:
            return t
    return repr(f)


def expected_var(types, skin, key, val):
    """(type, valueString) the spec's rules give, or None when the value needs a system colour table."""
    t = types[key]
    if val is None:
        return t, "1.0, 1.0, 1.0, 1.0" if t == "Color" else "null"
    if t == "Boolean":
        return t, "true" if val.lower() == "true" else "false"
    if t == "Double":
        return t, java_double(float(val))
    if t == "FontType":
        return t, val.split(".", 1)[1] if val.startswith("UIFont.") else val
    if t == "StringList":
        return t, "[" + ", ".join(p.strip() for p in val.split(":")) + "]"
    if t == "Color":
        c = skin.colors.get(val)
        if c is None and ":" in val:
            c = sm.parse_color(val)
        if c is None:
            return t, None
        return t, ", ".join(java_float_text(x) for x in c)
    return t, val


def compare_values(a, b):
    if a == b:
        return True
    try:
        return abs(float(a) - float(b)) < 1e-6
    except ValueError:
        pass
    if ", " in a and ", " in b:
        try:
            return all(abs(float(x) - float(y)) < 1e-6 for x, y in zip(a.split(", "), b.split(", ")))
        except ValueError:
            return False
    return False


def check_styles(golden, scripts, subset=False):
    global total
    types = var_types()
    skipped = 0
    for d in dump_lines(golden):
        if d.get("kind") != "xui_skin" or "styles" not in d.get("extra", {}):
            continue
        name = d["name"]
        skin = sm.Skin(scripts, name)
        for key, got in d["extra"]["styles"].items():
            cls, _, alias = key.partition(" ")
            ent = skin.styles.get(cls)
            want_vars = None
            if ent is not None:
                want_vars = ent["default"] if not alias else ent["blocks"].get(alias)
            expect(f"{name} style {key} exists", want_vars is not None, True)
            if want_vars is None:
                continue
            expect(f"{name} style {key} var order", list(got), list(want_vars))
            for k, text in got.items():
                if k not in want_vars:
                    continue
                gt, gset, gval = text.split("|", 2)
                want = expected_var(types, skin, k, want_vars[k])
                if want[1] is None:
                    skipped += 1
                    continue
                total += 1
                ok = gt == want[0] and gset == "true" and compare_values(gval, want[1])
                if not ok:
                    global failed
                    failed += 1
                    if failed <= 25:
                        print(f"FAIL {name} {key}.{k}: got {text!r}, want {want!r}")
    print("variables skipped (system colour names):", skipped)


def check_recipe_names(recipes_golden, scripts, golden_entities):
    """getTranslationName of every entity recipe against the rule of spec/data/xui-skins.md (S18)."""
    get_text = translator()
    recipe_names = sm.recipe_name_table(MEDIA)
    ents = {}
    for line in (golden_entities / "snapshots.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "entity":
            ents[d["name"]] = d
    n = 0
    for line in (recipes_golden / "snapshots.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") != "recipe" or d.get("source") != "entity":
            continue
        n += 1
        ent = ents.get(d["name"])
        ui = next((c for c in ent["extra"]["components"] if c["type"] == "UiConfig"), None) if ent else None
        if ui is None:
            want = recipe_names.get(d["name"], d["name"])
        else:
            skin_name = ui["props"].get("getXuiSkinName", "s:").split(":", 1)[1] or None
            alias = ui["props"].get("getEntityStyle", "s:").split(":", 1)[1] or None
            skin = sm.Skin(scripts, skin_name if skin_name in scripts else "default")
            st = skin.default if alias is None else skin.entities.get(alias, skin.default)
            want = get_text(st.display) if st.display is not None else get_text(None)
            if want is None:
                want = recipe_names.get("Entity_DisplayName_Default")
        expect(f"recipe name {d['name']}", d["props"].get("getTranslationName"), "s:" + want if want is not None else None)
    print("entity recipes checked:", n)


def main():
    global failed
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden")
    ap.add_argument("--recipes")
    args = ap.parse_args()
    golden = Path(args.golden) if args.golden else newest("scripts_dump")
    recipes = sm.recipe_name_table(MEDIA)
    scripts = sm.load_skins(MEDIA / "scripts", recipes)
    print("skin scripts:", {n: (len(s.imports), len(s.entities), len(s.styles), len(s.colors)) for n, s in scripts.items()})
    check_skin_lines(golden, scripts)
    check_styles(golden, scripts)
    rg = Path(args.recipes) if args.recipes else newest("recipes_dump")
    check_recipe_names(rg, scripts, golden)
    print(f"{total} expectations, {failed} differences")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
