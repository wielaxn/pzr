#!/usr/bin/env python3
"""Comparison of the engine's map folder extras with the oracle (harness map_extras).

    python3 tools/parity/map_extras/compare.py [--engine FILE ...] [--show N] [--only zones,streets,spawn,...]
    python3 tools/parity/map_extras/compare.py --self-test

Sections (all exact, nothing deferred):
  zones    the plain zone list of the stock folder against experiment E23 (every zone's index, name, type, bounds,
           level, shape and point count; the zones found at four squares; the refused zone of the server log), and
           the counts of the zone tables against spec map-extras Z1, Z2, Z11.
  streets  the street file against a reference reading with ElementTree (names, widths, points).
  worldmap the in-game map's vector files against a reference reading (every cell's feature count, point count and
           a hash of its features), and the agreement of the binary form with the XML form (spec V3).
  chunkdata the collision summaries (spec map-files K1) against the reference reader, cell by cell.
  stamps, definitions, saves, worlds  basement stamp files, basements.lua, spawn locations, saved placement files and
           engine-placed worlds (spec B1 to B9, see below).
  spawn    spawn regions and points against experiment E47 (default region file and a custom one with every
           drop rule, run ids below).
Exit status 0: no difference. Python 3.11+, standard library only.
"""
import argparse
import json
import sys
import math
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import engine_out  # noqa: E402
GOLDEN = ROOT / ".local" / "golden" / "explore"
# One pz-world probe writes each file: the readers of the extras the first, the basement rules the second.
DEFAULT_ENGINE = [engine_out(ROOT) / "map_extras.jsonl", engine_out(ROOT) / "map_extras_basements.jsonl"]
CONFIG = ROOT / ".local" / "config.toml"
STOCK_FOLDER = "Muldraugh, KY"

# E23: server zone list and lookups on the stock map (tests/oracle/maps/e23_zones_probe.lua).
ZONES_RUN = "20261103T154816Z-9ec50b"
# E47: spawn regions with the default file, and with the custom file of tests/oracle/options/inputs.
SPAWN_DEFAULT_RUN = "20261103T203101Z-56b563"
SPAWN_CUSTOM_RUN = "20261103T203038Z-ee86bc"

# Spec map-extras Z1, Z2: the stock objects.lua entries by type and shape.
OBJECTS_BY_TYPE = {
    "ParkingStall": (9686, 0, 0), "Vegitation": (7215, 1927, 0), "Nav": (5116, 420, 265),
    "TownZone": (2607, 85, 0), "Forest": (1636, 814, 0), "FarmLand": (1062, 616, 0),
    "ZombiesType": (1524, 28, 0), "DeepForest": (762, 341, 0), "WaterFlow": (840, 0, 0),
    "Basement": (455, 0, 0), "WorldGen": (266, 131, 0), "Ranch": (344, 9, 0), "SpawnPoint": (332, 0, 0),
    "ZoneStory": (171, 0, 0), "Farm": (120, 51, 0), "Mannequin": (133, 0, 0), "Animal": (0, 0, 121),
    "RoomTone": (99, 0, 1), "WaterZone": (49, 0, 0), "TrailerPark": (41, 7, 0), "LootZone": (23, 0, 0),
    "": (17, 1, 1),
}
OBJECTS_TOTAL = (32498, 4430, 388)  # rectangles, polygons, polylines (Z1)
# Z11: regions.lua by type.
REGIONS_BY_TYPE = {"Region": 168, "BuildingName": 18, "Mannequin": 11, "NoGas": 2}
ROOMTONE_ENTRIES = 7701
ZONE_FIELDS = ("name", "type", "x", "y", "z", "w", "h", "geom", "points")


def read_jsonl(path):
    rows = []
    for text in Path(path).read_text().splitlines():
        if text.strip():
            rows.append(json.loads(text))
    return rows


def golden_run(run):
    return GOLDEN / run


def golden_out(run):
    """The probe lines of an explore run: parsed JSON for E23, the raw text for E47."""
    rows = []
    for raw in (golden_run(run) / "snapshots.jsonl").read_text().splitlines():
        row = json.loads(raw)
        if row.get("kind") == "out":
            rows.append(row["text"])
    return rows


def install_root():
    for line in CONFIG.read_text().splitlines():
        if line.startswith("oracle"):
            return Path(line.split("=", 1)[1].strip().strip('"'))
    raise SystemExit("no [install] oracle in .local/config.toml")


# ---------------------------------------------------------------------------------------------------- zones

def zones_differences(engine, run=ZONES_RUN, show=5):
    problems = []
    golden = [json.loads(t) for t in golden_out(run)]
    g_zones = [r for r in golden if r["kind"] == "zone"]
    g_meta = [r for r in golden if r["kind"] == "zmeta"]
    e_zones = [r for r in engine if r["kind"] == "zone"]
    e_meta = [r for r in engine if r["kind"] == "zmeta"]
    if g_meta != e_meta:
        problems.append(f"zone count: golden {g_meta}, engine {e_meta}")
    bad = []
    for i in range(max(len(g_zones), len(e_zones))):
        g = g_zones[i] if i < len(g_zones) else None
        e = e_zones[i] if i < len(e_zones) else None
        if g is None or e is None or any(g[f] != e[f] for f in ZONE_FIELDS) or g["i"] != e["i"]:
            bad.append((g, e))
    if bad:
        problems.append(f"{len(bad)} of {len(g_zones)} zones differ; first: " + "; ".join(
            f"golden {g} engine {e}" for g, e in bad[:show]))
    problems += lookup_differences(golden, engine)
    problems += refused_differences(run, engine)
    problems += table_differences(engine)
    return problems, len(g_zones)


def lookup_differences(golden, engine):
    problems = []
    g = {(r["x"], r["y"]): r["zones"] for r in golden if r["kind"] == "zat"}
    e = {(r["x"], r["y"]): r["zones"] for r in engine if r["kind"] == "zat"}
    if not g:
        problems.append("the golden has no zone lookups")
    if g != e:
        problems.append(f"zones at squares: golden {g}, engine {e}")
    return problems


def refused_differences(run, engine):
    marker = "not adding suspicious zone"
    log = (golden_run(run) / "server.log").read_text(errors="replace").splitlines()
    g = [line[line.index(marker):] for line in log if marker in line]
    e = [r["text"] for r in engine if r["kind"] == "refused"]
    return [] if g == e else [f"refused zones: golden {g}, engine {e}"]


def table_differences(engine):
    problems = []
    counts = {r["file"]: r["counts"] for r in engine if r["kind"] == "zone_types"}
    objects = counts.get("objects", {})
    expected = {}
    for kind, (rect, polygon, polyline) in OBJECTS_BY_TYPE.items():
        for shape, n in (("rect", rect), ("polygon", polygon), ("polyline", polyline)):
            if n:
                expected[f"{kind}|{shape}"] = n
    if objects != expected:
        diff = {k: (expected.get(k), objects.get(k)) for k in set(expected) | set(objects) if expected.get(k) != objects.get(k)}
        problems.append(f"objects.lua entries by type (spec, engine): {diff}")
    shapes = tuple(sum(n for k, n in objects.items() if k.endswith("|" + s)) for s in ("rect", "polygon", "polyline"))
    if shapes != OBJECTS_TOTAL:
        problems.append(f"objects.lua entries by shape: spec {OBJECTS_TOTAL}, engine {shapes}")
    regions = {k.split("|")[0]: n for k, n in counts.get("regions", {}).items()}
    if regions != REGIONS_BY_TYPE:
        problems.append(f"regions.lua entries: spec {REGIONS_BY_TYPE}, engine {regions}")
    meta = [r for r in engine if r["kind"] == "zone_files"]
    if not meta or meta[0]["roomtones"] != ROOMTONE_ENTRIES:
        problems.append(f"roomtones.lua entries: spec {ROOMTONE_ENTRIES}, engine {meta}")
    if [r for r in engine if r["kind"] == "zone_problem"]:
        problems.append("the engine could not read some zone entries: " + str([r for r in engine if r["kind"] == "zone_problem"][:3]))
    return problems


# -------------------------------------------------------------------------------------------------- streets

def reference_streets(path):
    root = ET.parse(path).getroot()
    out = []
    for street in root:
        points = [[float(p.get("x")), float(p.get("y"))] for p in street.find("points")]
        out.append((street.get("name"), int(street.get("width", "5")), points))
    return out


def streets_differences(engine, install=None):
    install = install or install_root()
    reference = reference_streets(install / "media" / "maps" / STOCK_FOLDER / "streets.xml")
    got = [(r["name"], r["width"], r["points"]) for r in engine if r["kind"] == "street"]
    if len(reference) != 1098:
        return [f"the stock street file holds {len(reference)} streets, the spec's survey says 1098"], len(got)
    if reference != got:
        first = next((i for i, (a, b) in enumerate(zip(reference, got)) if a != b), min(len(reference), len(got)))
        return [f"streets differ from the reference reading: {len(reference)} vs {len(got)}, first at {first}"], len(got)
    return [], len(got)


# ---------------------------------------------------------------------------------------------------- spawn

def spawn_lines(run):
    return [t for t in golden_out(run) if t.split("\t")[0] in ("region", "point")]


def spawn_differences(engine, show=5):
    problems = []
    checked = 0
    for case, run in (("default", SPAWN_DEFAULT_RUN), ("custom", SPAWN_CUSTOM_RUN)):
        golden = spawn_lines(run)
        got = [r["text"] for r in engine if r["kind"] == "spawn_line" and r["case"] == case]
        checked += len(golden)
        if golden != got:
            first = next((i for i, (a, b) in enumerate(zip(golden, got)) if a != b), min(len(golden), len(got)))
            problems.append(f"spawn {case}: {len(golden)} golden lines, {len(got)} engine lines, first difference at {first}: "
                            f"golden {golden[first:first + 1]} engine {got[first:first + 1]}")
    marker = '"'
    log = (golden_run(SPAWN_CUSTOM_RUN) / "server.log").read_text(errors="replace").splitlines()
    # The server reads the region file twice (the log repeats each line); the engine reads it once.
    expected = list(dict.fromkeys(line[line.index(marker):] for line in log if "spawn points may be broken" in line))
    got = [r["text"] for r in engine if r["kind"] == "spawn_problem" and r["case"] == "custom"]
    if expected != got:
        problems.append(f"missing point files logged: golden {expected}, engine {got}")
    return problems, checked


# ------------------------------------------------------------------------------------------------- basements

sys.path.insert(0, str(ROOT / "tools" / "oracle"))
SAVE_SIGMAS = 5.0
# Spec map-extras B1 to B6 and the 60 saved worlds: counts that hold in every saved world of the stock map.
STOCK_STAMPS = {"basement": 365, "access": 147}
LEGACY_STAMPS = 9  # B3
STOCK_DEFINITIONS = {"basement": 276, "access": 147}
STOCK_LOCATIONS = 455
WORLD_BASEMENTS = 431   # every one of the 60 saved worlds placed 431 basements
WORLD_PLACEMENTS = 785  # and 354 access stamps


def reference_stamps(install):
    import pzmap_pzby as pb
    media = install / "media"
    out = {}
    for table, folder in (("basement", "binmap"), ("access", "basement_access")):
        for path in sorted((media / folder).glob("*.pzby")):
            header, chunks, _size, trailing = pb.parse_file(str(path))
            mask_hist = {}
            tiled = refs = 0
            for attributes, tiles in chunks:
                for _count, value in attributes.values():
                    if value:
                        mask_hist[str(value)] = mask_hist.get(str(value), 0) + 1
                for ids in tiles.values():
                    tiled += 1
                    refs += len(ids)
            out[(table, path.stem)] = (header, trailing, mask_hist, tiled, refs)
    return out


def stamp_differences(engine, install=None):
    install = install or install_root()
    reference = reference_stamps(install)
    got = {(r["table"], r["name"]): r for r in engine if r["kind"] == "stamp"}
    problems = []
    legacy = 0
    for key, (header, trailing, masks, tiled, refs) in sorted(reference.items()):
        row = got.get(key)
        if header["legacy"]:
            legacy += 1
            if row is None or "error" not in row:
                problems.append(f"{key}: the older layout (B3) should be refused")
            continue
        if row is None or "error" in row:
            problems.append(f"{key}: not read: {row}")
            continue
        rooms = [[r["name"], r["level"], [list(x) for x in r["rects"]], [list(x) for x in r["objects"]]] for r in header["rooms"]]
        want = {"tiles": header["tiles"], "width_chunks": header["width_chunks"], "height_chunks": header["height_chunks"],
                "levels": header["levels"], "rooms": rooms, "buildings": header["buildings"], "tiled_squares": tiled,
                "tile_refs": refs, "masks": masks}
        for field, value in want.items():
            if row[field] != value:
                problems.append(f"{key}: {field} differs (reference {str(value)[:120]}, engine {str(row[field])[:120]})")
        if trailing:
            problems.append(f"{key}: the reference reader leaves {trailing} bytes")
    if set(got) != set(reference):
        problems.append(f"stamp files: reference {len(reference)}, engine {len(got)}")
    counts = {t: sum(1 for k, v in reference.items() if k[0] == t) for t in STOCK_STAMPS}
    if counts != STOCK_STAMPS or legacy != LEGACY_STAMPS:
        problems.append(f"stamp counts {counts} with {legacy} older layouts; the spec says {STOCK_STAMPS} (503 in all) and {LEGACY_STAMPS}")
    return problems, len(reference)


def reference_definitions(install):
    import pzmap_pzby as pb
    active, _commented = pb.lua_entries(str(install / "media" / "maps" / STOCK_FOLDER / "basements.lua"))
    out = {"basement": {}, "access": {}}
    for name, (section, width, height, stair_x, stair_y, direction) in active.items():
        table = "basement" if section == "procedural_basements" else "access"
        out[table][name] = (width, height, stair_x, stair_y, direction == "N")
    return out


def reference_locations(install):
    import pzmap_zones as pz
    objects = pz.load(str(install / "media" / "maps" / STOCK_FOLDER / "objects.lua"))["objects"]
    out = []
    for z in objects:
        if z.get("type") == "Basement":
            p = z["properties"]
            out.append((z["x"], z["y"], z["z"], z["width"], z["height"], z["x"] + p["StairX"], z["y"] + p["StairY"],
                        p["StairDirection"] == "N", p.get("Access")))
    return out


def definition_differences(engine, install=None):
    install = install or install_root()
    reference = reference_definitions(install)
    problems = []
    for table in ("basement", "access"):
        got = {r["name"]: (r["width"], r["height"], r["stair_x"], r["stair_y"], r["north"])
               for r in engine if r["kind"] == "definition" and r["table"] == table}
        if got != reference[table]:
            diff = {k: (reference[table].get(k), got.get(k)) for k in set(got) | set(reference[table]) if got.get(k) != reference[table].get(k)}
            problems.append(f"{table} definitions differ from the reference reading: {dict(list(diff.items())[:3])}")
        if len(got) != STOCK_DEFINITIONS[table]:
            problems.append(f"{table} definitions: {len(got)}, the spec says {STOCK_DEFINITIONS[table]}")
    want = reference_locations(install)
    got = [(r["x"], r["y"], r["z"], r["w"], r["h"], r["stair_x"], r["stair_y"], r["north"], r["access"])
           for r in engine if r["kind"] == "location"]
    if got != want:
        problems.append(f"spawn locations differ from the reference reading: {len(want)} vs {len(got)}")
    if len(want) != STOCK_LOCATIONS:
        problems.append(f"spawn locations: {len(want)}, the spec says {STOCK_LOCATIONS}")
    meta = [r for r in engine if r["kind"] == "definitions"]
    if not meta or meta[0]["spawn_location_tables"] != 1 or meta[0]["problems"]:
        problems.append(f"basements.lua registrations: {meta}")
    return problems, len(got) + sum(len(v) for v in reference.values())


def save_differences(engine):
    problems = []
    saves = [r for r in engine if r["kind"] == "save"]
    if len(saves) < 50:
        problems.append(f"only {len(saves)} saved worlds were checked")
    for r in saves:
        if "error" in r:
            problems.append(f"{r['file']}: {r['error']}")
            continue
        if not (r["roundtrip"] and r["buildings_equal"]):
            problems.append(f"{r['file']}: roundtrip {r['roundtrip']}, buildings equal to the stamps' {r['buildings_equal']}")
        for field in ("chosen_not_offered", "left_empty_with_choices", "wrong_access", "out_of_order"):
            if r[field]:
                problems.append(f"{r['file']}: {field} = {r[field]}")
        if r["placements"] not in (0, WORLD_PLACEMENTS) or r["placed"] not in (0, WORLD_BASEMENTS):
            problems.append(f"{r['file']}: {r['placements']} placements, {r['placed']} basements; every saved world has {WORLD_PLACEMENTS} and {WORLD_BASEMENTS}")
    draws = [r for r in engine if r["kind"] == "save_draws"]
    if not draws or draws[0]["samples"] < 1000:
        problems.append(f"too few draws to test: {draws}")
    else:
        for field in ("rank_z", "first_z"):
            if abs(draws[0][field]) > SAVE_SIGMAS:
                problems.append(f"saved draws are not uniform over the choices: {field} = {draws[0][field]} (limit {SAVE_SIGMAS})")
    return problems, len(saves)


def world_differences(engine):
    worlds = [r for r in engine if r["kind"] == "engine_world"]
    problems = []
    if len(worlds) < 10:
        problems.append("too few engine worlds")
    for r in worlds:
        for field in ("chosen_not_offered", "left_empty_with_choices", "wrong_access", "out_of_order"):
            if r[field]:
                problems.append(f"engine world {r['seed']}: {field} = {r[field]}")
        if (r["placements"], r["basements"]) != (WORLD_PLACEMENTS, WORLD_BASEMENTS):
            problems.append(f"engine world {r['seed']}: {r['placements']} placements and {r['basements']} basements; saved worlds have {WORLD_PLACEMENTS} and {WORLD_BASEMENTS}")
    return problems, len(worlds)


# ------------------------------------------------------------------------------------------------- world map

FNV_OFFSET = 0xcbf29ce484222325
FNV_PRIME = 0x100000001b3
WORLD_MAP_FILES = {"worldmap": (1622, 18189, 160440, 268, 11), "worldmap-forest": (3691, 123404, 3913473, 3, 1)}


def fnv(h, data):
    for b in data:
        h = ((h ^ b) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return h


def feature_text(feature):
    gtype, rings, props = feature
    return "%s|%s|%s" % (gtype, ";".join(" ".join("%d,%d" % p for p in ring) for ring in rings),
                         ",".join("%s=%s" % kv for kv in props.items()))


def worldmap_differences(engine, install=None, check_xml=True):
    import pzmap_worldmap as wm
    import subprocess
    install = install or install_root()
    folder = install / "media" / "maps" / STOCK_FOLDER
    problems = []
    compared = 0
    for stem, (cells, features, points, strings, keys) in WORLD_MAP_FILES.items():
        header, ref_cells = wm.read_binary(str(folder / (stem + ".xml.bin")))
        summary = [r for r in engine if r["kind"] == "worldmap" and r["file"] == stem]
        got = {(r["x"], r["y"]): r for r in engine if r["kind"] == "worldmap_cell" and r["file"] == stem}
        if len(summary) != 1:
            problems.append(f"{stem}: no summary line")
            continue
        r = summary[0]
        if (r["cells"], r["features"], r["points"], r["strings"], r["keys"]) != (cells, features, points, strings, keys) or r["trailing"]:
            problems.append(f"{stem}: counts {r} differ from the spec's survey {(cells, features, points, strings, keys)}")
        want = {}
        for cx, cy, fs in ref_cells:
            h = FNV_OFFSET
            for f in fs:
                h = fnv(h, feature_text(f).encode())
                h = fnv(h, b"\n")
            want[(cx, cy)] = (len(fs), sum(len(ring) for f in fs for ring in f[1]), "%016x" % h)
        have = {k: (v["features"], v["points"], v["hash"]) for k, v in got.items()}
        compared += len(want)
        if want != have:
            bad = [k for k in set(want) | set(have) if want.get(k) != have.get(k)]
            problems.append(f"{stem}: {len(bad)} cells differ from the reference reading, first {sorted(bad)[:3]}")
        if check_xml:
            done = subprocess.run([sys.executable, str(ROOT / "tools" / "oracle" / "pzmap_worldmap.py"), str(folder), stem],
                                  capture_output=True, text=True, timeout=300)
            if done.returncode != 0 or "AGREE" not in done.stdout.splitlines()[-1:]:
                problems.append(f"{stem}: the binary and the XML form do not agree (spec V3): {done.stdout[-300:]}")
    return problems, compared


# ------------------------------------------------------------------------------------------------- chunkdata

# Spec map-files K1: chunks of each kind over the 4065 stock files.
COLLISION_KIND_TOTALS = [3744045, 1, 113239, 139106, 453, 165716]


def collision_differences(engine, install=None):
    import pzmap_chunkdata as cd
    install = install or install_root()
    folder = install / "media" / "maps" / STOCK_FOLDER
    got = {(r["x"], r["y"]): r for r in engine if r["kind"] == "collision"}
    problems = []
    totals = [0] * 6
    bad = []
    names = sorted(f.name for f in folder.glob("chunkdata_*.bin"))
    for name in names:
        x, y = (int(v) for v in name[len("chunkdata_"):-len(".bin")].split("_"))
        version, kinds, squares, trailing = cd.parse((folder / name).read_bytes())
        h = FNV_OFFSET
        for sq in squares:
            h = fnv(h, sq)
        want = (version, [kinds.count(k) for k in range(6)], "%016x" % h, trailing)
        row = got.get((x, y))
        have = (row["version"], row["kinds"], row["mixed_hash"], row["trailing"]) if row and "error" not in row else None
        if want != have:
            bad.append((name, want, have))
        totals = [a + b for a, b in zip(totals, want[1])]
    if bad:
        problems.append(f"{len(bad)} collision summaries differ from the reference reading, first {bad[:2]}")
    if len(got) != len(names):
        problems.append(f"collision summaries: reference {len(names)}, engine {len(got)}")
    if totals != COLLISION_KIND_TOTALS:
        problems.append(f"chunk kinds over all files: {totals}, the spec's survey says {COLLISION_KIND_TOTALS}")
    return problems, len(names)


SECTIONS = ("zones", "streets", "spawn", "stamps", "definitions", "saves", "worlds", "worldmap", "chunkdata")


def run_sections(engine, only, show):
    failed = False
    for section in SECTIONS:
        if only and section not in only:
            continue
        if section == "zones":
            problems, n = zones_differences(engine, show=show)
        elif section == "streets":
            problems, n = streets_differences(engine)
        elif section == "spawn":
            problems, n = spawn_differences(engine, show)
        elif section == "stamps":
            problems, n = stamp_differences(engine)
        elif section == "definitions":
            problems, n = definition_differences(engine)
        elif section == "saves":
            problems, n = save_differences(engine)
        elif section == "worlds":
            problems, n = world_differences(engine)
        elif section == "worldmap":
            problems, n = worldmap_differences(engine)
        else:
            problems, n = collision_differences(engine)
        print(f"{section}: {n} compared, {len(problems)} differences")
        for p in problems:
            print("  " + p[:1200])
        failed |= bool(problems)
    return failed


def self_test():
    engine = [json.loads(t) for t in golden_out(ZONES_RUN)]
    engine = [r for r in (json.loads(t) for t in golden_out(ZONES_RUN)) if r["kind"] in ("zone", "zmeta", "zat")]
    engine += [{"kind": "refused", "text": "not adding suspicious zone \"\" \"Nav\" 8343,12316,0 2244x18"}]
    problems = lookup_differences([json.loads(t) for t in golden_out(ZONES_RUN)], engine) + refused_differences(ZONES_RUN, engine)
    assert not problems, problems
    damaged = [dict(r) for r in engine]
    for r in damaged:
        if r["kind"] == "zone" and r["i"] == 3000:
            r["w"] += 1
    p, n = zones_differences(damaged)
    assert any("1 of 5341 zones differ" in x for x in p), p
    assert n == 5341
    assert reference_streets(install_root() / "media/maps" / STOCK_FOLDER / "streets.xml")
    ref = [(n_, w, pts) for n_, w, pts in reference_streets(install_root() / "media/maps" / STOCK_FOLDER / "streets.xml")]
    rows = [{"kind": "street", "name": n_, "width": w, "points": pts} for n_, w, pts in ref]
    assert streets_differences(rows)[0] == []
    rows[5]["points"][0][0] += 1
    assert streets_differences(rows)[0]
    default = spawn_lines(SPAWN_DEFAULT_RUN)
    rows = [{"kind": "spawn_line", "case": "default", "text": t} for t in default]
    assert spawn_differences(rows)[0][0].startswith("spawn custom")
    good_save = {"kind": "save", "file": "a.bin", "placements": 785, "buildings": 665, "roundtrip": True, "placed": 431,
                 "chosen_not_offered": 0, "left_empty_with_choices": 0, "wrong_access": 0, "out_of_order": 0, "buildings_equal": True}
    draws = {"kind": "save_draws", "samples": 5000, "rank_z": 0.3, "first_z": -1.0}
    saves = [dict(good_save, file=f"{i}.bin") for i in range(60)] + [draws]
    assert save_differences(saves)[0] == []
    assert save_differences(saves[:-1] + [dict(draws, rank_z=6.0)])[0], "a biased draw is found"
    assert save_differences([dict(saves[0], chosen_not_offered=1)] + saves[1:])[0], "an illegal choice is found"
    assert save_differences([dict(saves[0], roundtrip=False)] + saves[1:])[0], "a file that does not write back is found"
    worlds = [{"kind": "engine_world", "seed": i, "placements": 785, "basements": 431, "chosen_not_offered": 0,
               "left_empty_with_choices": 0, "wrong_access": 0, "out_of_order": 0} for i in range(20)]
    assert world_differences(worlds)[0] == []
    assert world_differences([dict(worlds[0], basements=430)] + worlds[1:])[0]
    reference = reference_stamps(install_root())
    key, (header, _trailing, masks, tiled, refs) = next((k, v) for k, v in sorted(reference.items()) if not v[0]["legacy"])
    row = {"kind": "stamp", "table": key[0], "name": key[1], "tiles": header["tiles"], "width_chunks": header["width_chunks"],
           "height_chunks": header["height_chunks"], "levels": header["levels"], "buildings": header["buildings"],
           "rooms": [[r["name"], r["level"], [list(x) for x in r["rects"]], [list(x) for x in r["objects"]]] for r in header["rooms"]],
           "tiled_squares": tiled, "tile_refs": refs, "masks": masks}
    one = {k: v for k, v in reference.items() if k == key}
    assert not [p for p in stamp_differences([row], None)[0] if p.startswith(str(key))], "one stamp equal to its reference"
    assert [p for p in stamp_differences([dict(row, levels=row["levels"] + 1)], None)[0] if "levels differs" in p]
    del one
    rows = [{"kind": "worldmap", "file": "worldmap", "cells": 1622, "features": 18189, "points": 160440, "strings": 268, "keys": 11, "trailing": 0}]
    assert worldmap_differences(rows, check_xml=False)[0], "missing cells and the forest file are found"
    assert collision_differences([], install_root())[0], "missing collision lines are found"
    print("self-test OK: identical zones, lookups, refusals, streets, spawn lines, stamps, saved worlds and engine worlds pass; a "
          "changed width, a changed street point, a missing custom case, a changed level count, a biased draw, an illegal choice, a "
          "file that does not write back and a wrong world count are found")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--engine", type=Path, nargs="+", default=DEFAULT_ENGINE)
    ap.add_argument("--show", type=int, default=5)
    ap.add_argument("--only", default="")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    missing = [path for path in args.engine if not path.exists()]
    if missing:
        print(f"engine output {', '.join(map(str, missing))} not found (run the probes first)")
        return 1
    engine = [row for path in args.engine for row in read_jsonl(path)]
    only = {s for s in args.only.split(",") if s}
    failed = run_sections(engine, only, args.show)
    print("FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
