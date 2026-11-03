#!/usr/bin/env python3
"""Recompute the entity component values of the install's entity scripts with the rules of spec/data/entity-components.md
and compare them with a golden scripts_dump run (kind entity). Stdlib only; written from the spec.

    python3 tests/oracle/entities/check_entities.py [--golden RUN_DIR]
"""
import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import blockreader as br  # noqa: E402
import skinmodel as sm  # noqa: E402

ROOT = br.ROOT
CFG = tomllib.loads((ROOT / ".local/config.toml").read_text())
MEDIA = Path(CFG["install"]["oracle"]) / "media"
FACE_IDS = {"n": 0, "w": 1, "s": 2, "e": 3, "n_open": 4, "w_open": 5, "single": 0}
failed = total = 0


def expect(label, got, want):
    global failed, total
    total += 1
    if got != want:
        failed += 1
        if failed <= 30:
            print(f"FAIL {label}: got {got!r}, want {want!r}")


def newest(kind):
    return sorted(p for p in (ROOT / ".local/golden" / kind).glob("2*") if (p / "snapshots.jsonl").exists())[-1]


def tolerant_int(text, default):
    try:
        v = int(text.strip())
    except ValueError:
        return default
    return v if -2**31 <= v < 2**31 else default


def bool_word(v):
    return v.strip().lower() == "true"


# ---- SpriteConfig -----------------------------------------------------------------------------------------------

def read_layer_rows(block):
    rows = []
    for k, v in block.kv():
        if k.lower() == "row":
            rows.append(v.split())
    return rows


def read_face(block):
    layers = []
    direct = read_layer_rows(block)
    if direct:
        layers.append(direct)
    else:
        for ch in block.children:
            if ch.type.lower() == "layer":
                layers.append(read_layer_rows(ch))
    return layers


def sprite_config(block):
    c = {"faces": [None] * 6, "single": False, "tiles": [], "dup": False, "health": -1, "skill": 20, "thumpable": True,
         "light": 0, "break": "BreakObject", "prev": [], "bonus": 0, "corner": None, "prop": False, "pole": False,
         "frame": False, "window": False, "wall": False, "pad": False, "oncreate": None, "onisvalid": None,
         "taoiv": None, "lsitem": None, "lsfuel": None, "lstag": None, "debug": None}
    for ch in block.children:
        if ch.type.lower() == "face" and not c["single"]:
            fid = FACE_IDS.get(ch.id.lower(), -1)
            if fid == -1:
                continue
            layers = read_face(ch)
            c["faces"][fid] = {"name": ch.id.lower(), "layers": layers}
            if ch.id.lower() == "single":
                c["single"] = True
        # the entries are read once per child block (a block with no children reads none of them)
        for k, v in block.kv():
            kl = k.lower()
            if kl == "health":
                c["health"] = tolerant_int(v, -1)
            elif kl == "isprop":
                c["prop"] = bool_word(v)
            elif kl == "skillbasehealth":
                c["skill"] = tolerant_int(v, 0)
            elif kl == "lightradius":
                c["light"] = tolerant_int(v, 10)
            elif kl == "lightsourceitem":
                if "tags" in v:
                    c["lstag"] = [p.strip() for p in v.replace("tags[", "").replace("]", "").split(";")]
                else:
                    c["lsitem"] = v
            elif kl == "lightsourcefuel":
                c["lsfuel"] = v
            elif kl == "debugitem":
                c["debug"] = v
            elif kl == "oncreate":
                c["oncreate"] = v
            elif kl == "onisvalid":
                c["onisvalid"] = v
            elif kl == "timedactiononisvalid":
                c["taoiv"] = v
            elif kl == "isthumpable":
                c["thumpable"] = bool_word(v)
            elif kl == "breaksound":
                c["break"] = v
            elif kl == "corner":
                c["corner"] = v
            elif kl == "dontneedframe":
                c["frame"] = bool_word(v)
            elif kl == "needwindowframe":
                c["window"] = bool_word(v)
            elif kl == "ispole":
                c["pole"] = bool_word(v)
            elif kl == "needtobeagainstwall":
                c["wall"] = bool_word(v)
            elif kl == "canbepadlocked":
                c["pad"] = bool_word(v)
            elif kl == "previousstage":
                c["prev"] += v.split(";")
            elif kl == "bonushealth":
                c["bonus"] = tolerant_int(v, 0)
    # checks
    if c["single"]:
        for i in range(6):
            if c["faces"][i] is not None and FACE_IDS.get(c["faces"][i]["name"], -1) != 0:
                c["faces"][i] = None   # a single face config drops every other face
    faces = c["faces"]
    nfaces = 0
    multi = False
    for f in faces:
        if f is None:
            continue
        nfaces += 1
        f["h"] = max([len(layer) for layer in f["layers"]] or [0])
        f["w"] = max([len(r) for layer in f["layers"] for r in layer] or [0])
        for layer in f["layers"]:
            for row in layer:
                for tile in row:
                    if tile.lower() in ("true", "false"):
                        continue
                    if tile in c["tiles"]:
                        c["dup"] = True
                    else:
                        c["tiles"].append(tile)
        if nfaces > 1 or f["h"] > 1 or f["w"] > 1:
            multi = True
    c["multi"] = multi
    c["valid"] = nfaces > 0 and not c["dup"]
    return c


def check_sprite(label, got, want_block):
    c = sprite_config(want_block)
    p = got["props"]
    expect(label + " valid", p["isValid"], f"b:{str(c['valid']).lower()}")
    expect(label + " single", p["isSingleFace"], f"b:{str(c['single']).lower()}")
    expect(label + " multi", p["isMultiTile"], f"b:{str(c['multi']).lower()}")
    expect(label + " tiles", p.get("getAllTileNames", []), ["s:" + t for t in c["tiles"]])
    expect(label + " health", p["getHealth"], f"n:{c['health']}")
    expect(label + " skillBase", p["getSkillBaseHealth"], f"n:{c['skill']}")
    expect(label + " thumpable", p["getIsThumpable"], f"b:{str(c['thumpable']).lower()}")
    expect(label + " light", p["getLightRadius"], f"n:{c['light']}")
    expect(label + " break", p["getBreakSound"], "s:" + c["break"])
    expect(label + " prev", p["getPreviousStages"], ["s:" + x for x in c["prev"]])
    expect(label + " bonus", p["getBonusHealth"], f"n:{c['bonus']}")
    for key, name in (("getCornerSprite", "corner"), ("getOnCreate", "oncreate"), ("getOnIsValid", "onisvalid"),
                      ("getTimedActionOnIsValid", "taoiv"), ("getLightsourceItem", "lsitem"), ("getLightsourceFuel", "lsfuel"),
                      ("getDebugItem", "debug")):
        expect(f"{label} {key}", p.get(key), None if c[name] is None else "s:" + c[name])
    for key, name in (("isProp", "prop"), ("isPole", "pole"), ("getDontNeedFrame", "frame"), ("getNeedWindowFrame", "window"),
                      ("getNeedToBeAgainstWall", "wall"), ("getCanBePadlocked", "pad")):
        expect(f"{label} {key}", p[key], f"b:{str(c[name]).lower()}")
    for i in range(6):
        gf, wf = got["faces"][i], c["faces"][i]
        if wf is None:
            expect(f"{label} face {i}", gf, None)
            continue
        expect(f"{label} face {i} name", gf["name"], wf["name"])
        expect(f"{label} face {i} size", (gf["width"], gf["height"], gf["zLayers"]), (wf["w"], wf["h"], len(wf["layers"])))
        want_layers = []
        for layer in wf["layers"]:
            want_layers.append([" ".join("-blocks" if t.lower() == "true" else "-free" if t.lower() == "false" else t for t in row) for row in layer])
        expect(f"{label} face {i} layers", gf["layers"], want_layers)


def format_query(q):
    q = q.strip()
    if "-" in q:
        white, black = (q.split("-")[0], q.split("-")[1]) if not q.startswith("-") else ("", q[1:])
    else:
        white, black = q, None
    out = ";".join(sorted(t.strip().lower() for t in white.split(";"))) if white else ""
    if black is not None:
        out += "-" + ";".join(sorted(t.strip().lower() for t in black.split(";")))
    return out


def main():
    global failed
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden")
    args = ap.parse_args()
    golden = Path(args.golden) if args.golden else newest("scripts_dump")
    rows = {}
    for line in (golden / "snapshots.jsonl").read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "entity":
            rows[d["name"]] = d
    blocks = {}
    import pzscript
    for rel, full in pzscript.script_files(MEDIA / "scripts"):
        text = open(full, encoding="utf-8", errors="replace").read()
        for module, b in br.top_blocks(text, "entity"):
            blocks.setdefault(b.id, []).append(b)
    expect("entity names", sorted(rows), sorted(blocks))
    kinds = {}
    for name, defs in blocks.items():
        got = rows[name]
        comps = []   # (type, [Block...]) in order of first appearance
        for b in defs:
            for ch in b.children:
                if ch.type.lower() != "component":
                    continue
                for entry in comps:
                    if entry[0] == ch.id:
                        entry[1].append(ch)
                        break
                else:
                    comps.append((ch.id, [ch]))
        want_types = [("CraftRecipeComponent" if t == "CraftRecipe" else t) for t, _ in comps]
        got_types = [c["type"] for c in got["extra"]["components"]]
        expect(name + " component order", got_types, want_types)
        for (ctype, blks), gc in zip(comps, got["extra"]["components"]):
            kinds[ctype] = kinds.get(ctype, 0) + 1
            label = f"{name}.{ctype}"
            p = gc["props"]
            blk = blks[-1]
            kv = {k.lower(): v for k, v in blk.kv() if k and v}
            if ctype == "UiConfig":
                expect(label + " skin", p.get("getXuiSkinName"), "s:" + kv["xuiskin"] if "xuiskin" in kv else None)
                expect(label + " style", p.get("getEntityStyle"), "s:" + kv["entitystyle"] if "entitystyle" in kv else None)
                expect(label + " enabled", p["isUiEnabled"], "b:" + ("true" if kv.get("uienabled", "true").lower() == "true" else "false"))
            elif ctype == "SpriteConfig":
                check_sprite(label, gc, blk)
            elif ctype == "CraftBench":
                expect(label + " query", p.get("getRecipeTagQuery"), "s:" + format_query(kv["recipes"]))
            elif ctype == "DryingCraftLogic" or ctype == "CraftLogic":
                expect(label + " query", p.get("getRecipeTagQuery"), "s:" + format_query(kv["recipes"]) if "recipes" in kv else None)
                expect(label + " start", p["getStartMode"], "o:" + kv.get("startmode", "Manual"))
                expect(label + " in", p.get("getInputsGroupName"), "s:" + kv["inputgroup"] if "inputgroup" in kv else None)
                expect(label + " out", p.get("getOutputsGroupName"), "s:" + kv["outputgroup"] if "outputgroup" in kv else None)
                expect(label + " anim", p.get("getActionAnim"), "s:" + kv["actionanim"] if "actionanim" in kv else None)
            elif ctype == "WallCoveringConfig":
                expect(label + " type", p["getTypeString"], "s:" + kv["type"])
                if "sign" in kv:
                    expect(label + " sign", p["getSignIndex"], "n:" + kv["sign"])
            elif ctype == "ContextMenuConfig":
                entries = [c for blk2 in blks for c in blk2.children if c.type.lower() == "contextentry"]
                got_entries = gc["entries"]
                expect(label + " entry count", len(got_entries), len(entries))
                for ge, we in zip(got_entries, entries):
                    ekv = {k.lower(): v for k, v in we.kv()}
                    for key, name2 in (("getMenu", "menu"), ("getIcon", "icon"), ("getTimedAction", "timedaction"),
                                       ("getOpenWindow", "openwindow"), ("getCustomSubmenu", "customsubmenu"),
                                       ("getCustomFunction", "customfunction"), ("getExtraParam", "extraparam")):
                        expect(f"{label} {key}", ge.get(key), "s:" + ekv[name2] if name2 in ekv else None)
                    expect(label + " time", ge["getTime"], "n:" + str(int(ekv.get("time", "5"))))
                    expect(label + " allowDistance", ge["getAllowDistance"], "b:" + ("true" if ekv.get("allowdistance", "").lower() == "true" else "false"))
    print("component kinds checked:", kinds)
    print(f"{total} expectations, {failed} differences")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
