#!/usr/bin/env python3
"""Recompute the vehicle and vehicle template values of spec/data/vehicles.md from the install's scripts and compare
them with a golden scripts_dump run. Evidence tool for the spec writer (vehicle_reader.py is the reference reader).

    python3 tests/oracle/script_kinds/check_vehicles.py [--golden RUN_DIR] [--scripts DIR]

Prints the number of lines checked and the number of differing values per field.
"""
import argparse
import collections
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import vehicle_reader as vr  # noqa: E402
from vehicle_reader import f7, f32  # noqa: E402

ROOT = HERE.parents[2]
SPEEDS = (0, 10, 20, 45, 90, 200)


def v3(v):
    return " ".join(f7(x) for x in v)


def nil(x):
    return "nil" if x is None else str(x)


def model_text(m):
    return "|".join([nil(m.id), nil(m.file), f7(m.scale), v3(m.offset), v3(m.rotate), nil(m.parent), nil(m.self_)])


def b(x):
    return "true" if x else "false"


def table_text(t):
    keys = sorted(t, key=lambda k: (0, k) if isinstance(k, float) else (1, k))
    # Lua sorts by type name first: "number" < "string"
    out = []
    for k in keys:
        v = t[k]
        key = ("n:%s" % lua_number(k)) if isinstance(k, float) else "s:%s" % k
        val = "{%s}" % table_text(v) if isinstance(v, dict) else "string:%s" % v
        out.append("%s=%s" % (key, val))
    return ";".join(out)


def lua_number(x):
    return str(int(x)) if x == int(x) else repr(x)


def script_values(s, resolved_key_ring):
    vals = s.values
    out = {}
    out["extents"] = v3(s.extents)
    out["centerOfMassOffset"] = v3(s.com)
    out["physicsChassisShape"] = v3(s.chassis)
    out["shadowExtents"] = " ".join(f7(x) for x in s.shadow_extents)
    out["shadowOffset"] = " ".join(f7(x) for x in s.shadow_offset)
    out["extentsOffset"] = " ".join(f7(x) for x in s.extents_offset)
    out["modelOffset"] = v3(s.models[0].offset) if s.models else "nil"
    out["models"] = [model_text(m) for m in s.models]
    out["attachments"] = ["|".join([nil(a["id"]), nil(a["bone"]), v3(a["offset"]), v3(a["rotate"]), f7(a["scale"]),
                                    ";".join(a["can"]) if a["can"] is not None else "nil", f7(a["zoffset"]),
                                    b(a["update"])]) for a in s.attachments]
    out["areas"] = ["|".join([a["id"], f7(a["x"]), f7(a["y"]), f7(a["w"]), f7(a["h"])]) for a in s.areas]
    out["wheels"] = ["%s|%s" % (w["id"], v3(w["offset"])) for w in s.wheels]
    out["passengers"] = ["%s|%s" % (p["id"], ";".join(",".join([nil(q["id"]), v3(q["offset"]), v3(q["rotate"]),
                                                              nil(q["area"])]) for q in p["positions"]))
                         for p in s.passengers]
    names = {1: "box", 2: "sphere", 3: "mesh"}
    out["physics"] = ["|".join([names[p["type"]], v3(p["offset"]), v3(p["extents"]), v3(p["rotate"]), f7(p["radius"]),
                                nil(p["script"])]) for p in s.physics]
    out["crawlOffsets"] = [f32(x) for x in s.crawl]
    out["steeringClamp"] = [f7(vr.steering_clamp(s, sp)) for sp in SPEEDS]
    out["flags"] = ["notKillCrops=" + b(vals.get("notKillCrops", False)), "neverSpawnKey=" + b(vals.get("neverSpawnKey", False)),
                    "useChassisPhysicsCollision=" + b(vals.get("useChassis", True))]
    out["zombieType"] = s.zombie_type if s.zombie_type is not None else ["nil"]
    out["specialKeyRing"] = resolved_key_ring if s.special_key_ring is not None else ["nil"]
    out["partsScript"] = ["|".join([nil(p.id), nil(p.mechanic_area), f7(p.durability), b(p.mechanic_require_key),
                                    b(p.repair_mechanic), str(len(p.models or []))]) for p in s.parts]
    return out


def part_values(s, p, idx, wheel_ids):
    parent = next((q for q in s.parts if q.id == p.parent), None) if p.parent else None
    if p.item_type is None:
        item = "nil"
    else:
        item = ";".join(p.item_type)
    out = {"id": nil(p.id), "area": nil(p.area), "category": nil(p.category), "mechanicArea": nil(p.mechanic_area),
           "itemType": item, "specificItem": b(p.specific_item), "parent": parent.id if parent else "nil",
           "childCount": str(sum(1 for q in s.parts if q.parent == p.id)),
           "setAllModelsVisible": b(p.set_all_models_visible),
           "wheelIndex": str(wheel_ids.index(p.wheel)) if p.wheel in wheel_ids else "-1",
           "durability": f7(p.durability), "mechanicRequireKey": b(p.mechanic_require_key),
           "repairMechanic": b(p.repair_mechanic), "trunk": b(p.id is not None and "truckbed" in p.id.lower()),
           "seat": b(bool(p.container and p.container["seatId"] and p.container["seat"] > -1)),
           "door": b(bool(p.door)), "window": b(p.window["openable"]) if p.window else "nil"}
    if p.container:
        c = p.container
        sm = c["soundMap"]
        out["container"] = "|".join([str(c["capacity"]), nil(c["contentType"]), str(c["seat"]), nil(sm.get("ContainerOpen")),
                                     nil(sm.get("ContainerClose")), nil(sm.get("ContainerPut")), nil(sm.get("ContainerTake"))])
    out["models"] = [model_text(m) for m in (p.models or [])]
    return out


def compare(label, name, want, got, problems, show):
    if want != got:
        problems[label] += 1
        if problems[label] <= show:
            print("  %s %s:\n    expected %r\n    golden   %r" % (label, name, want, got))


BASE_ITEMS = set()


def resolve_item(text):
    """A short item name finds the item in module Base, else the text '???.' in front (spec vehicles K-rule)."""
    if "." in text:
        return text
    return ("Base." if text in BASE_ITEMS else "???.") + text


def check_one(name, s, g, problems, show):
    ex = g["extra"]
    keyring = [resolve_item(t) for t in (s.special_key_ring or [])]
    want = script_values(s, keyring)
    for k, v in want.items():
        got = ex.get(k)
        if k == "crawlOffsets":      # shortest texts of 32-bit numbers: compare as 32-bit values
            got = [f32(float(t)) for t in got]
        compare(k, name, v, got, problems, show)
    wheel_ids = [w["id"] for w in s.wheels]
    parts = ex["parts"]
    compare("part count", name, len(s.parts), len(parts), problems, show)
    for idx, (p, gp) in enumerate(zip(s.parts, parts)):
        pv = part_values(s, p, idx, wheel_ids)
        for k, v in pv.items():
            if p.id is None and k in ("id", "childCount"):
                continue            # a part without a name has no id to show and no children
            compare("part." + k, name + "/" + nil(p.id), v, gp.get(k), problems, show)
        tables = ["%s={%s}" % (k, table_text(v)) for k, v in sorted((p.tables or {}).items())]
        compare("part.tables", name + "/" + nil(p.id), tables, gp.get("tables"), problems, show)
        funcs = ["%s=%s" % (k, v) for k, v in sorted((p.lua or {}).items())]
        compare("part.functions", name + "/" + nil(p.id), funcs, gp.get("functions"), problems, show)
        compare("part.anims", name + "/" + nil(p.id), sorted(a.id for a in (p.anims or [])), gp.get("anims"), problems, show)
    skins = [sk["texture"] for sk in s.skins]
    compare("skins", name, skins, ex["skins"], problems, show)
    pr = g["props"]
    v = s.values
    scalar = {"getMass": s.mass, "getEngineForce": v.get("engineForce", 3000.0), "getEngineIdleSpeed": v.get("engineIdleSpeed", 750.0),
              "getSteeringIncrement": v.get("steeringIncrement", 0.04), "getSuspensionStiffness": v.get("suspensionStiffness", 20.0),
              "getSuspensionDamping": v.get("suspensionDamping", 2.3), "getSuspensionCompression": v.get("suspensionCompression", 4.4),
              "getSuspensionRestLength": s.suspension_rest, "getSuspensionTravel": s.suspension_travel,
              "getRollInfluence": v.get("rollInfluence", 0.1), "getWheelFriction": v.get("wheelFriction", 800.0),
              "getPlayerDamageProtection": v.get("pdp", 0.0), "getOffroadEfficiency": v.get("offroadEfficiency", 1.0),
              "getAnimalTrailerSize": v.get("animalTrailerSize", 0.0), "getModelScale": s.scale}
    for k, x in scalar.items():
        compare(k, name, float(f32(x)), float(pr[k][2:]), problems, show)
    ints = {"getEngineLoudness": v.get("engineLoudness", 100), "getEngineQuality": v.get("engineQuality", 100),
            "getSeats": v.get("seats", 2), "getMechanicType": s.mechanic_type, "getEngineRepairLevel": v.get("engineRepairLevel", 0),
            "getFrontEndHealth": v.get("frontEnd", 100), "getRearEndHealth": v.get("rearEnd", 100),
            "getStorageCapacity": v.get("storage", 100), "getSpecialLootChance": v.get("specialLootChance", 8),
            "getGearRatioCount": v.get("gearRatioCount", 4), "getPartCount": len(s.parts), "getAreaCount": len(s.areas),
            "getWheelCount": len(s.wheels), "getPassengerCount": len(s.passengers), "getModelCount": len(s.models),
            "getAttachmentCount": len(s.attachments), "getPhysicsShapeCount": len(s.physics),
            "getSkinCount": len(s.skins), "getCrawlThroughWheel": len(s.crawl_wheels)}
    for k, x in ints.items():
        compare(k, name, float(x), float(pr[k][2:]), problems, show)
    compare("getSpecialKeyRingChance", name, float(v.get("specialKeyRingChance", 0) if s.special_key_ring else 0),
            float(pr["getSpecialKeyRingChance"][2:]), problems, show)
    for key, getter in (("carMechanicsOverlay", "getCarMechanicsOverlay"), ("carModelName", "getCarModelName")):
        compare(getter, name, ("s:" + v[key]) if key in v else None, pr.get(getter), problems, show)
    compare("getEngineRPMType", name, "s:" + v.get("engineRpmType", "jeep"), pr["getEngineRPMType"], problems, show)
    compare("getHasSiren", name, "b:" + b(v.get("hasSiren", False)), pr["getHasSiren"], problems, show)
    compare("hasLighter", name, "b:" + b(v.get("hasLighter", True)), pr["hasLighter"], problems, show)
    forced = v.get("forced", [-1.0, -1.0, -1.0])
    compare("forced", name, forced, [float(pr["getForcedHue"][2:]), float(pr["getForcedSat"][2:]), float(pr["getForcedVal"][2:])], problems, show)


def explore_lines(run_dir):
    out = {}
    for text in (Path(run_dir) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(text)
        if row.get("kind") == "out" and row["text"].startswith("{"):
            line = json.loads(row["text"])
            out[line["name"]] = line
    return out


def experiment(args):
    """Experiment mode: recompute the invented vehicles and templates (names starting with the prefix) from the
    stock scripts plus the mod's, compare with explore runs; a script that fails to read, or is disabled, must be
    absent from the game's list."""
    vehicles, templates = vr.definitions(args.scripts, [args.mod])
    problems = collections.Counter()
    gold = explore_lines(args.vehicle_run)
    checked = absent = 0
    loaded = []
    for name in vehicles:
        try:
            t = vr.load_vehicle(vehicles[name], templates)
            if t.enabled and not t.debug_only:
                vr.finish(t)
                loaded.append(name)
        except vr.Failure:
            pass
    positions = {n: i for i, n in enumerate(vr.hash_order(loaded), 1)}
    for name in sorted(n for n in vehicles if n.startswith(args.prefix)):
        try:
            s = vr.load_vehicle(vehicles[name], templates)
            present = s.enabled and not s.debug_only
            if present:
                vr.finish(s)
        except vr.Failure as e:
            present = False
        if not present:
            absent += 1
            compare("should be absent", name, name in gold, False, problems, args.show)
            continue
        g = gold.get(name)
        if g is None:
            problems["missing line"] += 1
            print("  missing line", name)
            continue
        checked += 1
        compare("order", name, positions.get(name), g["order"], problems, args.show)
        check_one(name, s, g, problems, args.show)
    extra = [n for n in gold if n not in vehicles]
    print("experiment vehicles: %d compared, %d expected absent, unexpected lines %s, differences: %s"
          % (checked, absent, extra, dict(problems) or 0))
    tproblems = collections.Counter()
    if args.template_run:
        tgold = explore_lines(args.template_run)
        names = sorted(n for n in templates if n.startswith(args.prefix))
        for name in names:
            g = tgold.get(name)
            if g is None:
                tproblems["missing line"] += 1
                print("  missing template line", name)
                continue
            s = vr.Script(templates)
            try:
                s.load(templates[name])
            except (vr.Failure, IndexError):
                pass
            s.scale = 1.0
            s.crawl = []
            for k, v in script_values(s, list(s.special_key_ring or [])).items():
                if k != "crawlOffsets":
                    compare(k, name, v, g["extra"].get(k), tproblems, args.show)
        print("experiment templates: %d compared, extra lines %s, differences: %s"
              % (len(names), [n for n in tgold if n not in templates], dict(tproblems) or 0))
    return int(bool(problems or tproblems))


def load_base_items():
    dump = sorted((ROOT / ".local/golden/items_dump").glob("2*"))[-1] / "snapshots.jsonl"
    for line in open(dump):
        x = json.loads(line)
        if x.get("kind") == "item" and x["full"].startswith("Base."):
            BASE_ITEMS.add(x["full"][5:])


def main():
    load_base_items()
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", type=Path, default=None)
    ap.add_argument("--scripts", type=Path, default=ROOT / ".local" / "oracle-install" / "media" / "scripts")
    ap.add_argument("--show", type=int, default=2)
    ap.add_argument("--mod", type=Path, default=None, help="experiment mode: the mod's scripts folder")
    ap.add_argument("--vehicle-run", type=Path, default=None, help="experiment mode: explore run with vehicle lines")
    ap.add_argument("--template-run", type=Path, default=None, help="experiment mode: explore run with template lines")
    ap.add_argument("--prefix", default="Zz")
    args = ap.parse_args()
    if args.mod:
        return experiment(args)
    gdir = args.golden or sorted(p for p in (ROOT / ".local/golden/scripts_dump").glob("2*") if (p / "snapshots.jsonl").exists())[-1]
    rows = [json.loads(line) for line in open(gdir / "snapshots.jsonl")]
    gold = {k: {x["name"]: x for x in rows if x.get("kind") == k} for k in ("vehicle", "vehicle_template")}
    vehicles, templates = vr.definitions(args.scripts)
    problems = collections.Counter()
    show = args.show

    order = vr.hash_order(list(vehicles))
    for i, name in enumerate(order, 1):
        g = gold["vehicle"].get(name)
        if g is None:
            problems["missing line"] += 1
            continue
        s = vr.load_vehicle(vehicles[name], templates)
        vr.finish(s)
        compare("order", name, i, g["order"], problems, show)
        check_one(name, s, g, problems, show)
    print("vehicles: %d scripts, %d golden lines, differences: %s" % (len(vehicles), len(gold["vehicle"]), dict(problems) or 0))

    tproblems = collections.Counter()
    torder = vr.hash_order(list(templates))
    for i, name in enumerate(torder, 1):
        g = gold["vehicle_template"].get(name)
        if g is None:
            tproblems["missing line"] += 1
            continue
        s = vr.Script(templates)
        s.load(templates[name])
        s.scale = 1.0
        # a template's script is not finished: no scale, no part item type change, no crawl offsets
        vr.init_crawl(s) if False else None
        s.crawl = []
        want = script_values(s, list(s.special_key_ring or []))
        ex = g["extra"]
        compare("order", name, i, g["order"], tproblems, show)
        for k, v in want.items():
            if k == "crawlOffsets":
                continue
            compare(k, name, v, ex.get(k), tproblems, show)
    print("templates: %d scripts, %d golden lines, differences: %s" % (len(templates), len(gold["vehicle_template"]), dict(tproblems) or 0))
    return int(bool(problems or tproblems))


if __name__ == "__main__":
    sys.exit(main())
