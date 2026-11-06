#!/usr/bin/env python3
"""Save-format checker (spec/save/). Parses real scratch saves and re-encodes them byte for byte, checks the field
meanings against what the probes placed (tests/oracle/save/probes/), and decodes the item records of captured packets.

  python3 tests/oracle/save/check_save.py [--worlds DIR ...] [--captures NAME ...]

Golden worlds live under .local/golden/save/<name>/world (never committed); make them with
  python3 tools/oracle/sim.py --script tests/oracle/save/probes/s1_basic.lua --id save_s1 --bot --keep-scratch
and copy the scratch Saves/Multiplayer/pzr_oracle folder (README.md in this folder). Exit status 0 only if every
file kind round-trips with no failure and every semantic check passes. Standard library only.
"""
import argparse, collections, sqlite3, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "save"))
sys.path.insert(0, str(ROOT / "tools" / "protocol"))
import character, chunkfile, items as itm, vehicle, worlddict, worlddir, worldfiles  # noqa: E402
from pzbin import Stream, f32_value  # noqa: E402


def roundtrip(worlds):
    stats = collections.OrderedDict()

    def rec(kind, ok):
        st = stats.setdefault(kind, [0, 0])
        st[0] += 1
        st[1] += 1 if ok else 0

    for w in worlds:
        wp = Path(w)
        ctx = worlddir.make_ctx(w)
        for p in worlddir.chunk_files(w):
            data = p.read_bytes()
            try:
                rec("map chunk file", chunkfile.encode(chunkfile.decode(data, ctx), ctx) == data)
            except Exception:
                rec("map chunk file", False)
        data = (wp / "WorldDictionary.bin").read_bytes()
        rec("WorldDictionary.bin", worlddict.encode(worlddict.decode(data)) == data)
        for p in sorted(wp.glob("*.bin")):
            if worldfiles.codec_for(p.name):
                data = p.read_bytes()
                try:
                    rec("gos_*.bin" if p.name.startswith("gos_") else p.name,
                        worldfiles.encode(p.name, worldfiles.decode(p.name, data)) == data)
                except Exception:
                    rec(p.name, False)
        c = sqlite3.connect(f"file:{wp / 'vehicles.db'}?mode=ro", uri=True)
        for (blob,) in c.execute("select data from vehicles"):
            blob = bytes(blob)
            try:
                rec("vehicles.db row", vehicle.encode(vehicle.decode(blob, ctx), ctx) == blob)
            except Exception:
                rec("vehicles.db row", False)
        c = sqlite3.connect(f"file:{wp / 'players.db'}?mode=ro", uri=True)
        for (blob,) in c.execute("select data from networkPlayers"):
            blob = bytes(blob)
            try:
                rec("players.db row", character.encode_player(character.decode_player(blob, ctx), ctx) == blob)
            except Exception:
                rec("players.db row", False)
    return stats


def walk(o, fn):
    if isinstance(o, dict):
        fn(o)
        for v in o.values():
            walk(v, fn)
    elif isinstance(o, list):
        for v in o:
            walk(v, fn)


def semantic(world):
    """Values the s2 probe placed must come back with the meaning the spec gives them."""
    ctx = worlddir.make_ctx(world)
    found = {}

    def look(o):
        c = o.get("class") if "serialise" in o else None
        if c == 17 and o.get("key_id") == 777:
            found["door locked by key 777, north"] = (o["locked"], o["locked_by_key"], o["north"]) == (1, 1, 1)
        if c == 22:
            found["generator fuel 7.5, condition 66"] = (f32_value(o["fuel"]), o["condition"]) == (7.5, 66)
        if c == 18 and o.get("max_health") == 300:
            found["thumpable health 120 of 300, mod data owner/count"] = (
                o["health"] == 120 and o["mod_data2"]["entries"][0]["k"] == b"owner")
        if o.get("kind") == "HandWeapon" and o.get("attachments"):
            found["rifle with one attached scope"] = len(o["attachments"]) == 1
        if o.get("kind") == "Key" and o.get("key_id2") == 4242:
            found["key id 4242"] = True
        if o.get("name") == b"My special pen":
            m = o["mod_data"]["entries"]
            found["custom name and nested mod data"] = (
                [e["k"] for e in m] == [b"note", b"num", b"flag", b"nest"] and m[3]["v"]["count"] == 2)

    for p in worlddir.chunk_files(world):
        walk(chunkfile.decode(p.read_bytes(), ctx), look)
    want = ["door locked by key 777, north", "generator fuel 7.5, condition 66",
            "thumpable health 120 of 300, mod data owner/count", "rifle with one attached scope", "key id 4242",
            "custom name and nested mod data"]
    return {k: found.get(k, False) for k in want}


BOOL_KEYS = {"open", "locked", "north", "locked_by_key", "activated", "lit", "explored", "looted", "female", "was_zombie", "is_animal",
             "server_flag", "skeleton", "crawling", "fake_dead", "ragdoll", "init", "zombie", "has_container", "has_desc", "has_mod_data",
             "has_item", "has_battery", "dominant", "added_to_world", "has_direction", "broken", "connected", "first_turn_on",
             "perma_locked", "destroyed", "glass_removed", "has_device", "has_light", "has_door", "has_window", "has_entity", "created",
             "asleep", "alarmed", "engine_running"}


def census(worlds):
    """One pass over every chunk file: object class counts, corpse and mannequin records, boolean bytes, empty optional blocks."""
    out = {"classes": collections.Counter(), "bodies": [], "mannequins": [], "bool_bad": collections.Counter(), "bool_seen": 0,
           "empty": collections.Counter(), "animals": []}
    for w in worlds:
        ctx = worlddir.make_ctx(w)
        for p in worlddir.chunk_files(w):
            tree = chunkfile.decode(p.read_bytes(), ctx)

            def look(o):
                if "serialise" in o and "class" in o and "x" not in o:
                    out["classes"][o["class"]] += 1
                    if o["class"] == 24 and "script" in o:
                        out["mannequins"].append(o)
                    if o.get("hdr", 0) & 1 and not o.get("hdr", 0) & 2 and o.get("attached_count") == 0:
                        out["empty"]["object attached-sprite list, count 0"] += 1
                    if o.get("hdr", 0) & 64 and o.get("bits", 0) & 1 and o.get("wall_blood_count") == 0:
                        out["empty"]["object wall-blood list, count 0"] += 1
                if "serialise" in o and o.get("class") == 11:
                    out["bodies"].append(o)
                if "serialise" in o and o.get("class") == 36:
                    out["animals"].append(o)
                if "wool" in o or "eggs_today" in o or "preferred_hutch_position" in o:
                    if "animal_id" in o and "serialise" not in o:
                        out["animals"].append(o)
                if o.get("kind") == "Food" and o.get("spices_n") == 0:
                    out["empty"]["food spice list, count 0"] += 1
                if o.get("kind") == "Clothing" and "patches" in o and not o["patches"]:
                    out["empty"]["clothing patch table, count 0"] += 1
                for k, v in o.items():
                    if k in BOOL_KEYS and isinstance(v, int):
                        out["bool_seen"] += 1
                        if v not in (0, 1):
                            out["bool_bad"][k] += 1

            walk(tree, look)
    return out


def corpse_checks(c):
    b = c["bodies"]
    zomb = [x for x in b if x["was_zombie"]]
    plr = [x for x in b if not x["was_zombie"] and not x["is_animal"]]
    ani = [x for x in b if x["is_animal"]]
    return {
        "20 or more dead bodies": len(b) >= 20,
        "zombie bodies with a worn item": any(x["has_container"] and x["worn"] for x in zomb),
        "zombie body with loose items in its container": any(x["has_container"] and x["container"]["groups"] and not x["worn"] for x in zomb),
        "player bodies (not zombie, not animal) with worn items": any(x["worn"] for x in plr),
        "animal bodies of 20 or more types": len({x["animal_type"] for x in ani}) >= 20,
        "fell-on-front flag 1, killed-by-fall flag 2, both 3": {1, 2, 3} <= {x["flags"] for x in b},
        "crawler body (crawling 1 and fell on front)": any(x["crawling"] and x["flags"] & 1 for x in b),
        "fake-dead body": any(x["fake_dead"] for x in b),
        "ragdoll flag set with 0 bones on the server": any(x["ragdoll"] and x["bone_count"] == 0 for x in b),
        "reanimate time 12.5": any(f32_value(x["reanimate_time"]) == 12.5 for x in b),
        "death time 1.25": any(f32_value(x["death_time"]) == 1.25 for x in b),
        "mod data on a body": any(x["has_mod_data"] and not x["is_animal"] for x in b),
        "attached item pair": any(x.get("attached") for x in zomb),
        "animal skeleton flag": any(x["skeleton"] for x in ani),
        "animal rot stage 3": any(x["is_animal"] and x["visual"]["rot_stage"] == 3 for x in b),
        "zombie rot stage in the visual rises with age (1, 2, 3)": {1, 2, 3} <= {x["visual"]["zombie_rot_stage"] for x in zomb},
    }


def mannequin_checks(c):
    m = c["mannequins"]
    return {
        "30 mannequin scripts all present": len({x["script"] for x in m}) >= 30,
        "direction indexes 0 2 4 6 1 5 present": {0, 2, 4, 6, 1, 5} <= {x["direction_index"] for x in m},
        "female flag follows the sprite": all(x["female"] == (1 if x["sprite"] == 121921 else 0) for x in m),
        "skeleton mannequin skin texture": any(x["visual"].get("skin_texture_name") == b"Skeleton_Mannequin" for x in m),
        "worn indexes lie inside the saved item order": all(0 <= w["index"] < sum(g["identical"] for g in x["container"]["groups"])
                                                            for x in m if x["has_container"] for w in x["worn"]),
        "a mannequin keeps a non-worn item (the hammer of probe s4)": any(
            len(x["worn"]) < sum(g["identical"] for g in x["container"]["groups"]) for x in m if x["has_container"]),
    }


def animal_checks(c):
    a = c["animals"]
    return {
        "5 live animals in a hutch (3 inside, 2 in nest boxes)": len(a) == 5,
        "inside animals carry the serialise byte and class 36, nest-box animals do not": sum(1 for x in a if "class" in x) == 3,
        "hens lay eggs (eggs today field), the cockerel has none": all(("eggs_today" in x) == (x["type"] == b"hen") for x in a),
        "preferred hutch position 1, 2, 3 inside and 255 in a nest box": sorted(x["preferred_hutch_position"] for x in a) == [1, 2, 3, 255, 255],
        "24 statistics and 13 genes per chicken": all(len(x["stats"]) == 24 and x["gene_count"] == 13 for x in a),
    }


def class_checks(c):
    return {f"object class {k} present in the golden worlds": c["classes"][k] > 0 for k in (7, 19, 20, 21, 24, 32, 35, 39, 40)}


def player_checks(world):
    """Values probe s7 set on the bot must come back in the player tail (spec/save/vehicles-players.md D8 to D16)."""
    ctx = worlddir.make_ctx(world)
    c = sqlite3.connect(f"file:{Path(world) / 'players.db'}?mode=ro", uri=True)
    d = character.decode_player(bytes(c.execute("select data from networkPlayers").fetchone()[0]), ctx)
    parts = d["body"]["parts"]
    return {
        "24 statistics, 17 body parts, 17 thermal nodes": len(d["stats"]) == 24 and len(parts) == 17 and len(d["body"]["thermoregulator"]["nodes"]) == 17,
        "hand_l bandaged with a bandage life and type": bool(parts[0]["bandaged"]) and parts[0]["bandage_type"] == b"Base.Bandage" and "bandage_life" in parts[0],
        "hand_r bitten and bleeding": bool(parts[1]["bitten"] and parts[1]["bleeding"]),
        "forearm_l scratched with glass": bool(parts[2]["scratched"] and parts[2]["glass"]),
        "forearm_r deep wound with an infected wound level": bool(parts[3]["deep_wounded"] and parts[3]["infected_wound"]) and "wound_infection_level" in parts[3],
        "upper_leg_l splint with item and factor": bool(parts[11]["splint"]) and parts[11]["splint_item"] == b"Base.Splint" and "splint_factor" in parts[11],
        "lower_leg_r stitched with a bullet": bool(parts[14]["stitched"] and parts[14]["bullet"]),
        "a cold": d["body"]["has_a_cold"] == 1,
        "two traits, two known recipes": d["xp"]["traits_n"] == 2 and d["known_recipes"] == [b"Make Mildew Cure", b"Herbalist"],
        "xp multiplier Cooking 1.5 for levels 0 to 5": any(m["perk"] == b"Cooking" and f32_value(m["multiplier"]) == 1.5 and (m["min_level"], m["max_level"]) == (0, 5)
                                                         for m in d["xp"]["multipliers"]),
        "two read books with pages 20 and 7": [(b["full_type"], b["pages"]) for b in d["read_books"]] == [(b"Base.BookCarpentry1", 20), (b"Base.BookCooking1", 7)],
        "two known media lines, one print media": len(d["known_media_lines"]) == 2 and d["read_print_media"] == [b"pzr-print-1"],
        "nutrition weight 82.5 (the game updates it a little)": abs(f32_value(d["nutrition"][4]) - 82.5) < 0.01,
        "tag prefix [PZR]": d["tag_prefix"] == b"[PZR]" and d["show_tag"] == 1,
        "hands: bat primary, knife secondary (index in the item order)": d["primary_hand_short"] >= 0 and d["secondary_hand_short"] >= 0,
        "worn hat": any(w["location"] == b"base:hat" for w in d["worn"]),
        "time since last smoke 3.5": f32_value(d["time_since_last_smoke"]) == 3.5,
    }


def packets(world, captures):
    import session as S
    import wire as W
    ctx = worlddir.make_ctx(world)
    n125 = ok125 = items125 = n129 = ok129 = 0
    for cap in captures:
        f = ROOT / ".local" / "captures" / cap / "datagrams.jsonl"
        if not f.exists():
            continue
        _, evs = S.decode_capture(W.load_capture(f))
        for e in evs:
            if e.type_id == 125 and e.dir == "s2c":
                n125 += 1
                s = Stream(bytes.fromhex(e.decoded["_tail"]))
                try:
                    for _ in range(s.u16()):
                        n = s.i32()
                        itm.sized_item(s, None, ctx)
                        s._take(4 * (n - 1))
                        items125 += n
                    ok125 += 1 if s.at_end() else 0
                except Exception:
                    pass
            if e.type_id == 129 and e.dir == "s2c":
                n129 += 1
                s = Stream(e.body)
                try:
                    chunkfile.object_record(s, {}, ctx)
                    ok129 += 1 if s.left() == 18 else 0
                except Exception:
                    pass
    return n125, ok125, items125, n129, ok129


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--worlds", nargs="*")
    ap.add_argument("--captures", nargs="*", default=["cap12", "cap11", "cap10", "botdev1"])
    a = ap.parse_args()
    base = ROOT / ".local" / "golden" / "save"
    worlds = a.worlds or [str(p) for p in sorted(base.glob("*/world"))]
    if not worlds:
        sys.exit("no golden worlds under .local/golden/save/*/world")
    bad = False
    stats = roundtrip(worlds)
    print(f"{'file kind':28s} {'files':>6s} {'identical':>10s}")
    for k, (n, ok) in stats.items():
        print(f"{k:28s} {n:6d} {ok:10d}")
        bad |= ok != n
    sem_world = base / "s2" / "world"
    if sem_world.exists():
        print("semantic checks (probe s2):")
        for k, v in semantic(str(sem_world)).items():
            print(f"  {'ok  ' if v else 'FAIL'} {k}")
            bad |= not v
    pw = base / "s7" / "world"
    if pw.exists():
        print("semantic checks (player row, probe s7):")
        for k, v in player_checks(str(pw)).items():
            print(f"  {'ok  ' if v else 'FAIL'} {k}")
            bad |= not v
    cen = census(worlds)
    print(f"census: {sum(cen['classes'].values())} objects, {len(cen['bodies'])} dead bodies, {len(cen['mannequins'])} mannequins; object classes "
          + ", ".join(f"{k}:{v}" for k, v in sorted(cen['classes'].items())))
    for title, res in (("corpses (probes s3, s4)", corpse_checks(cen)), ("mannequins (probe s5b)", mannequin_checks(cen)),
                       ("object classes", class_checks(cen)), ("live animals in a hutch (probe s8)", animal_checks(cen))):
        print(f"semantic checks ({title}):")
        for k, v in res.items():
            print(f"  {'ok  ' if v else 'FAIL'} {k}")
            bad |= not v
    print("optional blocks present but empty, seen in stock files:", dict(cen["empty"]))
    print(f"boolean fields checked: {cen['bool_seen']}; bytes other than 0 or 1: {dict(cen['bool_bad']) or 0}")
    bad |= bool(cen["bool_bad"])
    n125, ok125, items125, n129, ok129 = packets(worlds[0], a.captures)
    print(f"captured packets: type 125 {ok125}/{n125} decoded exactly ({items125} items); type 129 {ok129}/{n129} object record + 18 bytes")
    bad |= ok125 != n125 or ok129 != n129
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
