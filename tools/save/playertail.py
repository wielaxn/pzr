"""The part of a player blob after the inventory (spec/save/player-tail.md): sleep fields, statistics, body damage, experience, hand items,
effects, cheats, literature tables and the player-only fields. Every list keeps its count; every boolean keeps its raw byte."""
from pzbin import SaveFormatError

STAT_COUNT = 24
BODY_PART_COUNT = 17
BONE_NODE_FLOATS = 9
EFFECT_FLOATS = ("depress_effect", "depress_first_take_time", "beta_effect", "beta_delta", "pain_effect", "pain_delta",
                 "sleeping_tablet_effect", "sleeping_tablet_delta")
CHEAT_FLAG_NAMES = ("unlimited_carry", "build", "health", "mechanics", "movables", "farming", "fishing", "brush_tool", "fast_move",
                    "timed_action_instant", "unlimited_endurance", "unlimited_ammo", "know_all_recipes", "sneaking", "death_drag_down")


def floats(s, d, key, n):
    d[key] = [s.f32((d.get(key) or [None] * n)[i]) for i in range(n)]


def counted(s, d, key, one):
    """i32 count then `count` records written by one(s, record_or_None) -> record."""
    n = d[key + "_n"] = s.i32(d.get(key + "_n"))
    if n < 0 or n > 1_000_000:
        raise SaveFormatError(f"{key} count {n}")
    items = d.setdefault(key, [])
    for i in range(n):
        if s.reading:
            items.append(None)
        items[i] = one(s, items[i])
    return items


def string_item(s, v):
    return s.string(v)


def body_part(s, p):
    for k in ("cut", "bitten", "scratched", "bandaged", "bleeding", "deep_wounded", "fake_infected", "infected"):
        p[k] = s.u8(p.get(k))
    p["health"] = s.f32(p.get("health"))
    if p["bandaged"]:
        p["bandage_life"] = s.f32(p.get("bandage_life"))
    p["infected_wound"] = s.u8(p.get("infected_wound"))
    if p["infected_wound"]:
        p["wound_infection_level"] = s.f32(p.get("wound_infection_level"))
    floats(s, p, "times", 7)                    # cut, bite, scratch, bleeding, alcohol, additional pain, deep wound
    p["glass"] = s.u8(p.get("glass"))
    p["get_bandage_xp"] = s.u8(p.get("get_bandage_xp"))
    p["stitched"] = s.u8(p.get("stitched"))
    p["stitch_time"] = s.f32(p.get("stitch_time"))
    p["get_stitch_xp"] = s.u8(p.get("get_stitch_xp"))
    p["get_splint_xp"] = s.u8(p.get("get_splint_xp"))
    p["fracture_time"] = s.f32(p.get("fracture_time"))
    p["splint"] = s.u8(p.get("splint"))
    if p["splint"]:
        p["splint_factor"] = s.f32(p.get("splint_factor"))
    p["bullet"] = s.u8(p.get("bullet"))
    p["burn_time"] = s.f32(p.get("burn_time"))
    p["need_burn_wash"] = s.u8(p.get("need_burn_wash"))
    p["last_time_burn_wash"] = s.f32(p.get("last_time_burn_wash"))
    p["splint_item"] = s.string(p.get("splint_item"))
    p["bandage_type"] = s.string(p.get("bandage_type"))
    floats(s, p, "tail_floats", 6)              # cut time again, wetness, stiffness, comfrey, garlic, plantain


def thermo_node(s, n):
    n["part_index"] = s.i32(n.get("part_index"))
    floats(s, n, "values", BONE_NODE_FLOATS)
    return n


def thermoregulator(s, t):
    floats(s, t, "values", 9)
    counted(s, t, "nodes", lambda s, v: thermo_node(s, v or {}))


def body_damage(s, d):
    parts = d.setdefault("parts", [])
    for i in range(BODY_PART_COUNT):
        if s.reading:
            parts.append({})
        body_part(s, parts[i])
    d["catch_a_cold"] = s.f32(d.get("catch_a_cold"))
    d["has_a_cold"] = s.u8(d.get("has_a_cold"))
    d["cold_strength"] = s.f32(d.get("cold_strength"))
    d["time_to_sneeze"] = s.i32(d.get("time_to_sneeze"))
    d["reduce_fake_infection"] = s.u8(d.get("reduce_fake_infection"))
    floats(s, d, "main_floats", 6)
    d["has_thermoregulator"] = s.u8(d.get("has_thermoregulator"))
    if d["has_thermoregulator"]:
        thermoregulator(s, d.setdefault("thermoregulator", {}))


def perk_float(s, v):
    v = v or {}
    v["perk"] = s.string(v.get("perk")); v["value"] = s.f32(v.get("value"))
    return v


def perk_int(s, v):
    v = v or {}
    v["perk"] = s.string(v.get("perk")); v["level"] = s.i32(v.get("level"))
    return v


def perk_multiplier(s, v):
    v = v or {}
    v["perk"] = s.string(v.get("perk")); v["multiplier"] = s.f32(v.get("multiplier"))
    v["min_level"] = s.i8(v.get("min_level")); v["max_level"] = s.i8(v.get("max_level"))
    return v


def experience(s, d):
    counted(s, d, "traits", string_item)
    d["total_xp"] = s.f32(d.get("total_xp"))
    d["level"] = s.i32(d.get("level"))
    d["last_level"] = s.i32(d.get("last_level"))
    counted(s, d, "xp_map", perk_float)
    counted(s, d, "perk_levels", perk_int)
    counted(s, d, "multipliers", perk_multiplier)


def name_float(s, v):
    v = v or {}
    v["k"] = s.string(v.get("k")); v["v"] = s.f32(v.get("v"))
    return v


def name_int(s, v):
    v = v or {}
    v["k"] = s.string(v.get("k")); v["v"] = s.i32(v.get("v"))
    return v


def name_long(s, v):
    v = v or {}
    v["k"] = s.string(v.get("k")); v["v"] = s.i64(v.get("v"))
    return v


def fitness(s, d):
    counted(s, d, "stiffness_inc", name_float)
    counted(s, d, "stiffness_timer", name_int)
    counted(s, d, "regularity", name_float)
    counted(s, d, "body_parts_to_stiffen", string_item)
    counted(s, d, "exercise_timer", name_long)


def read_book(s, v):
    v = v or {}
    v["full_type"] = s.string(v.get("full_type")); v["pages"] = s.i32(v.get("pages"))
    return v


def craft_entry(s, v):
    v = v or {}
    n = v["key_chars"] = s.i32(v.get("key_chars"))
    if n < 0 or n > 10000:
        raise SaveFormatError(f"craft history key length {n}")
    v["key"] = [s.u16((v.get("key") or [None] * n)[i]) for i in range(n)]      # UTF-16 code units, 2 bytes each
    v["count"] = s.i32(v.get("count"))
    v["last_time"] = s.f64(v.get("last_time"))
    return v


def worn_pair(s, v):
    v = v or {}
    v["location"] = s.string(v.get("location")); v["index"] = s.i16(v.get("index"))
    return v


def mechanics_item(s, v):
    v = v or {}
    v["item_id"] = s.i64(v.get("item_id")); v["time"] = s.i64(v.get("time"))
    return v


def short_ids(s, d, key):
    n = d[key + "_n"] = s.i16(d.get(key + "_n"))
    d[key] = [s.i16((d.get(key) or [None] * n)[i]) for i in range(n)]


def short_strings(s, d, key):
    n = d[key + "_n"] = s.i16(d.get(key + "_n"))
    d[key] = [s.string((d.get(key) or [None] * n)[i]) for i in range(n)]


def player_tail(s, d):
    """From the sleep fields to the end of the blob. `s` has just read the inventory."""
    d["asleep"] = s.u8(d.get("asleep"))
    d["force_wake_up_time"] = s.f32(d.get("force_wake_up_time"))
    floats(s, d, "stats", STAT_COUNT)
    body_damage(s, d.setdefault("body", {}))
    experience(s, d.setdefault("xp", {}))
    d["primary_hand_index"] = s.i32(d.get("primary_hand_index"))
    d["secondary_hand_index"] = s.i32(d.get("secondary_hand_index"))
    d["on_fire"] = s.u8(d.get("on_fire"))
    for k in EFFECT_FLOATS:
        d[k] = s.f32(d.get(k))
    counted(s, d, "read_books", read_book)
    d["reduce_infection_power"] = s.f32(d.get("reduce_infection_power"))
    counted(s, d, "known_recipes", string_item)
    d["last_hour_slept"] = s.i32(d.get("last_hour_slept"))
    for k in ("time_since_last_smoke", "beard_grow_timing", "hair_grow_timing"):
        d[k] = s.f32(d.get(k))
    d["cheat_flags"] = [s.u8((d.get("cheat_flags") or [None] * len(CHEAT_FLAG_NAMES))[i]) for i in range(len(CHEAT_FLAG_NAMES))]
    counted(s, d, "read_literature", name_int)
    counted(s, d, "read_print_media", string_item)
    d["last_animal_pet"] = s.i64(d.get("last_animal_pet"))
    n = d["cheats_n"] = s.i32(d.get("cheats_n"))
    d["cheats"] = [s.u8((d.get("cheats") or [None] * n)[i]) for i in range(n)]
    # the player-only part
    d["hours_survived"] = s.f64(d.get("hours_survived"))
    d["zombie_kills"] = s.i32(d.get("zombie_kills"))
    n = d["worn_n"] = s.u8(d.get("worn_n"))
    ws = d.setdefault("worn", [])
    for i in range(n):
        if s.reading:
            ws.append(None)
        ws[i] = worn_pair(s, ws[i])
    d["primary_hand_short"] = s.i16(d.get("primary_hand_short"))
    d["secondary_hand_short"] = s.i16(d.get("secondary_hand_short"))
    d["survivor_kills"] = s.i32(d.get("survivor_kills"))
    floats(s, d, "nutrition", 5)
    d["all_chat_muted"] = s.u8(d.get("all_chat_muted"))
    d["tag_prefix"] = s.string(d.get("tag_prefix"))
    floats(s, d, "tag_color", 3)
    d["display_name"] = s.string(d.get("display_name"))
    d["show_tag"] = s.u8(d.get("show_tag"))
    d["faction_pvp"] = s.u8(d.get("faction_pvp"))
    d["auto_drink"] = s.u8(d.get("auto_drink"))
    d["extra_info_flags"] = s.u8(d.get("extra_info_flags"))
    d["in_vehicle"] = s.u8(d.get("in_vehicle"))
    if d["in_vehicle"]:
        d["vehicle_x"] = s.f32(d.get("vehicle_x")); d["vehicle_y"] = s.f32(d.get("vehicle_y"))
        d["vehicle_seat"] = s.u8(d.get("vehicle_seat")); d["vehicle_engine_running"] = s.u8(d.get("vehicle_engine_running"))
    counted(s, d, "mechanics_items", mechanics_item)
    fitness(s, d.setdefault("fitness", {}))
    short_ids(s, d, "already_read_books")
    short_strings(s, d, "known_media_lines")
    d["voice_type"] = s.u8(d.get("voice_type"))
    counted(s, d, "craft_history", craft_entry)
