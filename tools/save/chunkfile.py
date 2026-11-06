"""Map chunk file reader/writer for the pinned build (save version 251). Format: spec/save/chunk-files.md.

`decode(bytes, ctx)` returns a tree of dicts and lists; `encode(tree, ctx)` returns the same bytes. Every field the
format stores is kept, flags included, so a decoded file re-encodes byte for byte. `ctx` supplies the item registry
(item id -> item kind) that the item extras depend on (see items.py).
"""
import zlib

from pzbin import SaveFormatError, Stream
import items as itm
from lua_table import lua_table, entity_block
from character import human_visual
from corpse import corpse, corpse_container
import animal as animal_mod

SAVE_VERSION = 251
SQUARES_PER_SIDE = 8


# ---------------------------------------------------------------- small shared pieces
def flag_group(s, d, name, nbits=8):
    """A flag byte (u8), flag short (u16) or integer: the header of an optional-field block."""
    fn = {8: s.u8, 16: s.u16, 32: s.u32, 64: s.i64}[nbits]
    d[name] = fn(d.get(name))
    return d[name]


def f_float(s, d, k):
    d[k] = s.f32(d.get(k))


def rgb_bytes(s, d, k, n=3):
    d[k] = [s.u8((d.get(k) or [None] * n)[i]) for i in range(n)]


def bool_sprite(s, d, k):
    """u8 present flag then an i32 sprite id."""
    d[k + "_present"] = s.u8(d.get(k + "_present"))
    if d[k + "_present"]:
        d[k] = s.i32(d.get(k))


# ---------------------------------------------------------------- erosion
def square_erosion(s, d):
    e = d.setdefault("erosion", {})
    e["flags"] = s.u8(e.get("flags"))
    f = e["flags"]
    if f & 1:
        e["noise"] = s.u8(e.get("noise"))
        e["soil"] = s.u8(e.get("soil"))
        e["magic"] = s.u8(e.get("magic"))
        if f & 4:
            n = 1
        elif f & 8:
            n = 2
        elif f & 16:
            n = 3
        elif f & 32:
            n = 4
        elif f & 64:
            n = e["count"] = s.u8(e.get("count"))
        else:
            n = 0
        regs = e.setdefault("regions", [None] * n if not s.reading else [])
        for i in range(n):
            if s.reading:
                regs.append({})
            erosion_region(s, regs[i])


def erosion_region(s, r):
    r["region"] = s.u8(r.get("region"))
    r["category"] = s.u8(r.get("category"))
    r["season"] = s.u8(r.get("season"))
    r["flags"] = s.u8(r.get("flags"))
    if r["flags"] & 128:
        r["stage"] = s.u8(r.get("stage"))
    key = (r["region"], r["category"])
    if key == (0, 0) or key == (0, 1):          # trees, bushes
        r["game_object"] = s.u8(r.get("game_object"))
        r["max_stage"] = s.u8(r.get("max_stage"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
    elif key == (0, 2):                         # plants
        r["game_object"] = s.u8(r.get("game_object"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
    elif key == (0, 3):                         # generic ground cover
        r["game_object"] = s.u8(r.get("game_object"))
        r["max_stage"] = s.u8(r.get("max_stage"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
        r["not_grass"] = s.u8(r.get("not_grass"))
    elif key == (1, 0):                         # street cracks
        r["game_object"] = s.u8(r.get("game_object"))
        r["max_stage"] = s.u8(r.get("max_stage"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
        r["cur_id"] = s.i32(r.get("cur_id"))
        r["has_grass"] = s.u8(r.get("has_grass"))
    elif key == (2, 0):                         # wall vines
        r["game_object"] = s.u8(r.get("game_object"))
        r["max_stage"] = s.u8(r.get("max_stage"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
        r["cur_id"] = s.i32(r.get("cur_id"))
        r["has_top"] = s.u8(r.get("has_top"))
        if r["has_top"]:
            r["top_game_object"] = s.u8(r.get("top_game_object"))
            r["top_spawn_time"] = s.i16(r.get("top_spawn_time"))
            r["top_cur_id"] = s.i32(r.get("top_cur_id"))
    elif key == (2, 1):                         # wall cracks
        r["game_object"] = s.u8(r.get("game_object"))
        r["spawn_time"] = s.i16(r.get("spawn_time"))
        r["cur_id"] = s.i32(r.get("cur_id"))
        r["alpha"] = s.f32(r.get("alpha"))
        r["has_top"] = s.u8(r.get("has_top"))
        if r["has_top"]:
            r["top_game_object"] = s.u8(r.get("top_game_object"))
            r["top_spawn_time"] = s.i16(r.get("top_spawn_time"))
            r["top_cur_id"] = s.i32(r.get("top_cur_id"))
            r["top_alpha"] = s.f32(r.get("top_alpha"))
    elif key == (3, 0):                         # flower bed
        r["game_object"] = s.u8(r.get("game_object"))
    else:
        raise SaveFormatError(f"unknown erosion category {key}")


def chunk_erosion(s, d):
    """Chunk-level erosion state (also used by the whole-chunk record)."""
    e = d.setdefault("chunk_erosion", {})
    e["init"] = s.u8(e.get("init"))
    if e["init"]:
        e["tick_stamp"] = s.i32(e.get("tick_stamp"))
        e["epoch"] = s.i32(e.get("epoch"))
        e["moisture"] = s.f32(e.get("moisture"))
        e["minerals"] = s.f32(e.get("minerals"))
        e["soil"] = s.u8(e.get("soil"))


# ---------------------------------------------------------------- objects
def blood_splat_wall(s, d):
    d["world_age"] = s.f32(d.get("world_age"))
    d["sprite"] = s.i32(d.get("sprite"))


def base_object_body(s, d, ctx):
    """Everything an ordinary object stores after its class byte: sprite id, flag byte, optional blocks."""
    d["sprite"] = s.i32(d.get("sprite"))
    d["hdr"] = s.u8(d.get("hdr"))
    h = d["hdr"]
    if h & 1:
        if h & 2:
            n = 1
        else:
            n = d["attached_count"] = s.u8(d.get("attached_count"))
        att = d.setdefault("attached", [])
        for i in range(n):
            if s.reading:
                att.append({})
            a = att[i]
            a["sprite"] = s.i32(a.get("sprite"))
            a["flags"] = s.u8(a.get("flags"))
            if a["flags"] & 2:
                for k in ("off_x", "off_y", "off_z"):
                    a[k] = s.f32(a.get(k))
                rgb_bytes(s, a, "tint")
            if a["flags"] & 16:
                a["alpha"] = s.f32(a.get("alpha"))
    if h & 4:
        d["name_flags"] = s.u8(d.get("name_flags"))
        nf = d["name_flags"]
        if nf & 4:
            d["name_id"] = s.i8(d.get("name_id"))
        elif nf & 8:
            d["name"] = s.string(d.get("name"))
        if nf & 16:
            d["sprite_name_id"] = s.i32(d.get("sprite_name_id"))
        elif nf & 32:
            d["sprite_name"] = s.string(d.get("sprite_name"))
    if h & 8:
        rgb_bytes(s, d, "custom_color")
    if h & 64:
        d["bits"] = s.u16(d.get("bits"))
        b = d["bits"]
        if b & 1:
            d["wall_blood_count"] = s.u8(d.get("wall_blood_count"))
            wb = d.setdefault("wall_blood", [])
            for i in range(d["wall_blood_count"]):
                if s.reading:
                    wb.append({})
                blood_splat_wall(s, wb[i])
        if b & 2:
            d["container_count"] = s.u8(d.get("container_count"))
            cs = d.setdefault("containers", [])
            for i in range(d["container_count"]):
                if s.reading:
                    cs.append({})
                itm.container(s, cs[i], ctx)
        if b & 4:
            d["mod_data"] = lua_table(s, d.get("mod_data"))
        if b & 16:
            d["key_id"] = s.i32(d.get("key_id"))
        if b & 64:
            d["sheet_rope_health"] = s.f32(d.get("sheet_rope_health"))
        if b & 128:
            d["render_y_offset"] = s.f32(d.get("render_y_offset"))
        if b & 256:
            if b & 512:
                d["overlay_sprite_name"] = s.string(d.get("overlay_sprite_name"))
            else:
                d["overlay_sprite_id"] = s.i32(d.get("overlay_sprite_id"))
        if b & 1024:
            rgb_bytes(s, d, "overlay_color", 4)
        if b & 4096:
            d["entity"] = entity_block(s, d.get("entity") or {})
        if b & 8192:
            d["sprite_model_name"] = s.string(d.get("sprite_model_name"))


def bit_flags_long(s, d, key="long_bits"):
    d[key] = s.i64(d.get(key))
    return d[key] & 0xFFFFFFFFFFFFFFFF


def thumpable_extra(s, d, ctx):
    b = bit_flags_long(s, d)
    if b == 0:
        return
    if b & 8:
        d["max_health"] = s.i32(d.get("max_health"))
    if b & 16:
        d["health"] = s.i32(d.get("health"))
    if b & 32:
        d["closed_sprite"] = s.i32(d.get("closed_sprite"))
    if b & 64:
        d["open_sprite"] = s.i32(d.get("open_sprite"))
    if b & 128:
        d["thump_damage"] = s.i32(d.get("thump_damage"))
    if b & (1 << 20):
        d["cross_speed"] = s.f32(d.get("cross_speed"))
    if b & (1 << 21):
        d["lua_table"] = lua_table(s, d.get("lua_table"))
    if b & (1 << 22):
        d["mod_data2"] = lua_table(s, d.get("mod_data2"))
    if b & (1 << 26):
        d["light_life"] = s.i32(d.get("light_life"))
    if b & (1 << 27):
        d["light_radius"] = s.i32(d.get("light_radius"))
    if b & (1 << 28):
        d["light_x"] = s.i32(d.get("light_x"))
    if b & (1 << 29):
        d["light_y"] = s.i32(d.get("light_y"))
    if b & (1 << 30):
        d["light_fuel_item"] = s.i16(d.get("light_fuel_item"))
    if b & (1 << 31):
        d["life_delta"] = s.f32(d.get("life_delta"))
    if b & (1 << 32):
        d["life_left"] = s.f32(d.get("life_left"))
    if b & (1 << 33):
        d["key_id2"] = s.i32(d.get("key_id2"))
    if b & (1 << 37):
        d["locked_by_code"] = s.i32(d.get("locked_by_code"))
    if b & (1 << 38):
        d["thump_sound"] = s.string(d.get("thump_sound"))
    if b & (1 << 39):
        d["last_update_hours"] = s.f32(d.get("last_update_hours"))
    if b & (1 << 42):
        d["build_materials"] = lua_table(s, d.get("build_materials"))


def wave_signal_extra(s, d, ctx):
    itm.device_data(s, d)


def feeding_trough_extra(s, d, ctx):
    n = d["food_type_count"] = s.i32(d.get("food_type_count"))
    ft = d.setdefault("food_types", [])
    for i in range(n):
        if s.reading:
            ft.append({})
        ft[i]["name"] = s.string(ft[i].get("name"))
        ft[i]["amount"] = s.f32(ft[i].get("amount"))
    d["water"] = s.f32(d.get("water"))
    d["linked"] = s.u8(d.get("linked"))
    if d["linked"]:
        d["linked_x"] = s.i32(d.get("linked_x"))
        d["linked_y"] = s.i32(d.get("linked_y"))
    d["north"] = s.u8(d.get("north"))


def door_extra(s, d, ctx):
    for k in ("open", "locked", "north"):
        d[k] = s.u8(d.get(k))
    d["health"] = s.i32(d.get("health"))
    d["max_health"] = s.i32(d.get("max_health"))
    d["closed_sprite"] = s.i32(d.get("closed_sprite"))
    d["open_sprite"] = s.i32(d.get("open_sprite"))
    d["key_id"] = s.i32(d.get("key_id"))
    d["locked_by_key"] = s.u8(d.get("locked_by_key"))
    d["curtain"] = s.u8(d.get("curtain"))


def window_extra(s, d, ctx):
    d["open"] = s.u8(d.get("open"))
    d["north"] = s.u8(d.get("north"))
    d["health"] = s.i32(d.get("health"))
    for k in ("locked", "perma_locked", "destroyed", "glass_removed"):
        d[k] = s.u8(d.get(k))
    for k in ("open_sprite", "closed_sprite", "smashed_sprite", "glass_removed_sprite"):
        bool_sprite(s, d, k)
    d["max_health"] = s.i32(d.get("max_health"))


def curtain_extra(s, d, ctx):
    d["open"] = s.u8(d.get("open"))
    d["north"] = s.u8(d.get("north"))
    d["health"] = s.i32(d.get("health"))
    d["barricade_strength"] = s.i32(d.get("barricade_strength"))
    d["other_sprite"] = s.i32(d.get("other_sprite"))


def tree_extra(s, d, ctx):
    d["log_yield"] = s.i8(d.get("log_yield"))
    d["damage_tenths"] = s.i8(d.get("damage_tenths"))


def lightswitch_extra(s, d, ctx):
    d["light_room"] = s.u8(d.get("light_room"))
    d["room_id"] = s.i64(d.get("room_id"))
    d["activated"] = s.u8(d.get("activated"))
    d["can_be_modified"] = s.u8(d.get("can_be_modified"))
    if d["can_be_modified"]:
        d["use_battery"] = s.u8(d.get("use_battery"))
        d["has_battery"] = s.u8(d.get("has_battery"))
        d["has_bulb"] = s.u8(d.get("has_bulb"))
        if d["has_bulb"]:
            d["bulb_item"] = s.string(d.get("bulb_item"))
        for k in ("power", "delta", "r", "g", "b"):
            d[k] = s.f32(d.get(k))
    d["last_minute_stamp"] = s.i64(d.get("last_minute_stamp"))
    d["bulb_burn_minutes"] = s.i32(d.get("bulb_burn_minutes"))


def window_frame_extra(s, d, ctx):
    d["north"] = s.u8(d.get("north"))


def stove_extra(s, d, ctx):
    d["activated"] = s.u8(d.get("activated"))
    d["seconds_timer"] = s.i32(d.get("seconds_timer"))
    d["max_temperature"] = s.f32(d.get("max_temperature"))
    d["first_turn_on"] = s.u8(d.get("first_turn_on"))
    d["broken"] = s.u8(d.get("broken"))


def fireplace_extra(s, d, ctx):
    d["fuel_minutes"] = s.i32(d.get("fuel_minutes"))
    d["lit"] = s.u8(d.get("lit"))
    d["last_update"] = s.f32(d.get("last_update"))
    d["minutes_since_out"] = s.i32(d.get("minutes_since_out"))


def barbecue_extra(s, d, ctx):
    d["has_propane"] = s.u8(d.get("has_propane"))
    fireplace_extra(s, d, ctx)
    bool_sprite(s, d, "normal_sprite")
    bool_sprite(s, d, "no_tank_sprite")


def generator_extra(s, d, ctx):
    d["connected"] = s.u8(d.get("connected"))
    d["activated"] = s.u8(d.get("activated"))
    d["fuel"] = s.f32(d.get("fuel"))
    d["condition"] = s.i32(d.get("condition"))
    d["last_hour"] = s.i32(d.get("last_hour"))


def compost_extra(s, d, ctx):
    d["compost"] = s.f32(d.get("compost"))
    d["last_updated"] = s.f32(d.get("last_updated"))
    d["health"] = s.i32(d.get("health"))
    d["max_health"] = s.i32(d.get("max_health"))


def washer_logic(s, d, ctx):
    d["activated"] = s.u8(d.get("activated"))
    d["last_update"] = s.f32(d.get("last_update"))


def dryer_logic(s, d, ctx):
    d["activated"] = s.u8(d.get("activated"))


def dryer_extra(s, d, ctx):
    dryer_logic(s, d.setdefault("dryer", {}), ctx)


def washer_extra(s, d, ctx):
    washer_logic(s, d.setdefault("washer", {}), ctx)


def combo_washer_extra(s, d, ctx):
    d["logic"] = s.u8(d.get("logic"))
    washer_logic(s, d.setdefault("washer", {}), ctx)
    dryer_logic(s, d.setdefault("dryer", {}), ctx)


def stacked_washer_extra(s, d, ctx):
    washer_logic(s, d.setdefault("washer", {}), ctx)
    dryer_logic(s, d.setdefault("dryer", {}), ctx)


def fire_extra(s, d, ctx):
    for k in ("life", "spread_delay", "life_stage", "life_stage_timer", "life_stage_duration", "energy",
              "flame_particles", "spread_timer", "age"):
        d[k] = s.i32(d.get(k))
    d["perm"] = s.u8(d.get("perm"))
    d["light_radius"] = s.u8(d.get("light_radius"))
    d["smoke"] = s.u8(d.get("smoke"))
    d["saved_time"] = s.i64(d.get("saved_time"))


def trap_extra(s, d, ctx):
    for k in ("sensor_range", "fire_chance", "fire_energy", "fire_range", "explosion_power", "explosion_range",
              "explosion_duration"):
        d[k] = s.i32(d.get(k))
    d["explosion_start"] = s.f32(d.get("explosion_start"))
    d["smoke_range"] = s.i32(d.get("smoke_range"))
    d["noise_range"] = s.i32(d.get("noise_range"))
    d["noise_duration"] = s.i32(d.get("noise_duration"))
    d["noise_start"] = s.f32(d.get("noise_start"))
    d["extra_damage"] = s.f32(d.get("extra_damage"))
    d["remote_id"] = s.i32(d.get("remote_id"))
    d["timer"] = s.i32(d.get("timer"))
    d["countdown_sound"] = s.string(d.get("countdown_sound"))
    d["explosion_sound"] = s.string(d.get("explosion_sound"))
    d["has_item"] = s.u8(d.get("has_item"))
    if d["has_item"]:
        d["item"] = itm.sized_item(s, d.get("item"), ctx)


def charger_extra(s, d, ctx):
    d["has_item"] = s.u8(d.get("has_item"))
    if d["has_item"]:
        d["item"] = itm.sized_item(s, d.get("item"), ctx)
    d["has_battery"] = s.u8(d.get("has_battery"))
    if d["has_battery"]:
        d["battery"] = itm.sized_item(s, d.get("battery"), ctx)
    d["activated"] = s.u8(d.get("activated"))
    d["last_update"] = s.f32(d.get("last_update"))
    d["charge_rate"] = s.f32(d.get("charge_rate"))


def hutch_extra(s, d, ctx):
    d["linked"] = [s.i32((d.get("linked") or [None] * 3)[i]) for i in range(3)]
    if d["linked"][0] > 0 and d["linked"][1] > 0:
        return                                  # the second half of a two-square hutch stores nothing more
    d["sprite_name"] = s.string(d.get("sprite_name"))
    d["open"] = s.u8(d.get("open"))
    d["egg_door_open"] = s.u8(d.get("egg_door_open"))
    d["saved_pos"] = [s.i32((d.get("saved_pos") or [None] * 3)[i]) for i in range(3)]
    animal_mod.hutch_animals(s, d)
    d["hutch_dirt"] = s.f32(d.get("hutch_dirt"))
    d["nest_dirt"] = s.f32(d.get("nest_dirt"))
    d["nest_count"] = s.u8(d.get("nest_count"))
    nb = d.setdefault("nests", [])
    for i in range(d["nest_count"]):
        if s.reading:
            nb.append({})
        e = nb[i]
        e["egg_count"] = s.u8(e.get("egg_count"))
        eggs = e.setdefault("eggs", [])
        for j in range(e["egg_count"]):
            if s.reading:
                eggs.append(None)
            eggs[j] = itm.sized_item(s, eggs[j], ctx)
        e["has_animal"] = s.u8(e.get("has_animal"))
        if e["has_animal"]:
            animal_mod.animal(s, e.setdefault("animal", {}), with_header=False)


def mannequin_extra(s, d, ctx):
    d["direction_index"] = s.u8(d.get("direction_index"))
    d["init"] = s.u8(d.get("init"))
    d["female"] = s.u8(d.get("female"))
    d["zombie"] = s.u8(d.get("zombie"))
    d["skeleton"] = s.u8(d.get("skeleton"))
    d["script"] = s.string(d.get("script"))
    d["pose"] = s.string(d.get("pose"))
    human_visual(s, d.setdefault("visual", {}))
    d["has_container"] = s.u8(d.get("has_container"))
    if d["has_container"]:
        corpse_container(s, d, ctx, with_attached=False)


def animal_track_extra(s, d, ctx):
    d["animal_type"] = s.string(d.get("animal_type"))
    d["track_type"] = s.string(d.get("track_type"))
    d["track_x"] = s.i32(d.get("track_x"))
    d["track_y"] = s.i32(d.get("track_y"))
    d["has_direction"] = s.u8(d.get("has_direction"))
    if d["has_direction"]:
        d["track_direction"] = s.i32(d.get("track_direction"))
    d["added_time"] = s.i64(d.get("added_time"))
    d["added_to_world"] = s.u8(d.get("added_to_world"))


def noop(s, d, ctx):
    pass


# class id -> (name, extras function). Name = the object name the Lua API reports.
KINDS = {
    0: ("IsoObject", noop),
    7: ("Jukebox", noop),
    8: ("Curtain", curtain_extra),
    9: ("Radio", wave_signal_extra),
    10: ("Television", wave_signal_extra),
    12: ("Barbecue", barbecue_extra),
    13: ("ClothingDryer", dryer_extra),
    14: ("ClothingWasher", washer_extra),
    15: ("Fireplace", fireplace_extra),
    16: ("Stove", stove_extra),
    17: ("Door", door_extra),
    18: ("Thumpable", thumpable_extra),
    19: ("IsoTrap", trap_extra),
    20: ("IsoBrokenGlass", noop),
    21: ("IsoCarBatteryCharger", charger_extra),
    22: ("IsoGenerator", generator_extra),
    23: ("IsoCompost", compost_extra),
    24: ("Mannequin", mannequin_extra),
    26: ("Window", window_extra),
    28: ("Tree", tree_extra),
    29: ("LightSwitch", lightswitch_extra),
    32: ("Fire", fire_extra),
    34: ("CombinationWasherDryer", combo_washer_extra),
    35: ("StackedWasherDryer", stacked_washer_extra),
    37: ("FeedingTrough", feeding_trough_extra),
    38: ("IsoHutch", hutch_extra),
    39: ("IsoAnimalTrack", animal_track_extra),
    40: ("ButcherHook", noop),
    41: ("IsoWindowFrame", window_frame_extra),
}


def world_item(s, d, ctx):
    for k in ("x_off", "y_off", "z_off", "off_x", "off_y"):
        d[k] = s.f32(d.get(k))
    d["item"] = itm.sized_item(s, d.get("item"), ctx)
    d["drop_time"] = s.f64(d.get("drop_time"))
    d["bits"] = s.u8(d.get("bits"))
    if d["bits"] & 2:
        d["entity"] = entity_block(s, d.get("entity") or {})


def barricade(s, d, ctx):
    d["direction"] = s.u8(d.get("direction"))
    d["plank_count"] = s.u8(d.get("plank_count"))
    d["planks"] = [s.i16((d.get("planks") or [None] * d["plank_count"])[i]) for i in range(d["plank_count"])]
    d["metal_health"] = s.i16(d.get("metal_health"))
    d["metal_bar_health"] = s.i16(d.get("metal_bar_health"))


def object_record(s, d, ctx):
    """One object of a square: the serialise byte, class id, then the class-specific body."""
    d["serialise"] = s.u8(d.get("serialise"))
    if not d["serialise"]:
        raise SaveFormatError("object with serialise = 0")
    d["class"] = s.u8(d.get("class"))
    cid = d["class"]
    if cid == 6:
        world_item(s, d, ctx)
        return
    if cid == 27:
        barricade(s, d, ctx)
        return
    if cid not in KINDS:
        raise SaveFormatError(f"object class {cid} not specified")
    name, extra = KINDS[cid]
    if extra is None:
        raise SaveFormatError(f"object class {cid} ({name}) not yet specified")
    base_object_body(s, d, ctx)
    extra(s, d, ctx)


# ---------------------------------------------------------------- squares
def square_record(s, d, ctx):
    square_erosion(s, d)
    d["hdr"] = s.u8(d.get("hdr"))
    h = d["hdr"]
    if h & 1:
        if h & 2:
            n = 2
        elif h & 4:
            n = 3
        elif h & 8:
            n = d["object_count"] = s.u16(d.get("object_count"))
        else:
            n = 1
        objs = d.setdefault("objects", [])
        for i in range(n):
            if s.reading:
                objs.append({})
            o = objs[i]
            o["flags"] = s.u8(o.get("flags"))
            object_record(s, o, ctx)
    if h & 64:
        d["bits"] = s.u8(d.get("bits"))
        b = d["bits"]
        if b & 1:
            d["body_count"] = s.u16(d.get("body_count"))
            bodies = d.setdefault("bodies", [])
            for i in range(d["body_count"]):
                if s.reading:
                    bodies.append({})
                corpse(s, bodies[i], ctx)
        if b & 2:
            d["mod_data"] = lua_table(s, d.get("mod_data"))
        if b & 8:
            d["trap_x"] = s.i32(d.get("trap_x"))
            d["trap_y"] = s.i32(d.get("trap_y"))
            d["trap_z"] = s.i32(d.get("trap_z"))
    d["seen"] = s.u8(d.get("seen"))


# ---------------------------------------------------------------- the chunk
def decode(data, ctx, check_crc=True):
    s = Stream(data)
    return chunk(s, {}, ctx, check_crc)


def encode(tree, ctx):
    s = Stream()
    chunk(s, tree, ctx, True)
    return s.result()


def chunk(s, d, ctx, check_crc):
    d["debug"] = s.u8(d.get("debug"))
    d["version"] = s.i32(d.get("version"))
    if s.reading and d["version"] != SAVE_VERSION:
        raise SaveFormatError(f"save version {d['version']} not supported by this reader (251 only)")
    len_at = s.mark()
    d["length"] = s.i32(d.get("length", 0))
    d["crc"] = s.i64(d.get("crc", 0))
    body_start = s.mark()
    if s.reading:
        if d["length"] != len(s.data):
            raise SaveFormatError(f"length field {d['length']} != file size {len(s.data)}")
        if check_crc and (zlib.crc32(s.data[17:]) & 0xFFFFFFFF) != d["crc"]:
            raise SaveFormatError("crc mismatch")
    d["blending_done_full"] = s.u8(d.get("blending_done_full"))
    d["blending_modified"] = s.u8(d.get("blending_modified"))
    d["blending_done_partial"] = s.u8(d.get("blending_done_partial"))
    if d["blending_modified"] != 0x0F and d["blending_done_partial"]:
        d["blending_depth"] = [s.i8((d.get("blending_depth") or [None] * 4)[i]) for i in range(4)]
    d["attachments_done_full"] = s.u8(d.get("attachments_done_full"))
    d["attachments_state"] = s.u8(d.get("attachments_state"))
    d["attachments_partial_count"] = s.i16(d.get("attachments_partial_count"))
    ap = d.setdefault("attachments_partial", [])
    for i in range(d["attachments_partial_count"]):
        if s.reading:
            ap.append([])
        ap[i] = [s.i32((ap[i] or [None] * 3)[j]) for j in range(3)]
    d["max_level"] = s.i32(d.get("max_level"))
    d["min_level"] = s.i32(d.get("min_level"))
    d["floor_blood_count"] = s.i32(d.get("floor_blood_count"))
    fb = d.setdefault("floor_blood", [])
    for i in range(d["floor_blood_count"]):
        if s.reading:
            fb.append({})
        f = fb[i]
        f["x"] = s.u8(f.get("x")); f["y"] = s.u8(f.get("y")); f["z"] = s.u8(f.get("z"))
        f["type"] = s.i8(f.get("type")); f["world_age"] = s.f32(f.get("world_age")); f["index"] = s.i8(f.get("index"))
    sq = d.setdefault("squares", {})
    for x in range(SQUARES_PER_SIDE):
        for y in range(SQUARES_PER_SIDE):
            key = f"{x},{y}"
            col = sq.setdefault(key, {})
            col["mask"] = s.i64(col.get("mask"))
            for z in range(d["min_level"], d["max_level"] + 1):
                if col["mask"] & (1 << (z + 32)):
                    if s.reading:
                        col.setdefault("z", {})[z] = {}
                    square_record(s, col["z"][z], ctx)
    chunk_erosion(s, d)
    d["generator_count"] = s.i16(d.get("generator_count"))
    gens = d.setdefault("generators", [])
    for i in range(d["generator_count"]):
        if s.reading:
            gens.append([])
        gens[i] = [s.i32((gens[i] or [None] * 3)[0]), s.i32((gens[i] or [None] * 3)[1]), s.i8((gens[i] or [None] * 3)[2])]
    d["vehicle_count"] = s.i16(d.get("vehicle_count"))
    if d["vehicle_count"]:
        raise SaveFormatError("vehicles inside chunk files not specified (the server keeps them in vehicles.db)")
    d["loot_respawn_hour"] = s.i32(d.get("loot_respawn_hour"))
    d["spawned_room_count"] = s.i16(d.get("spawned_room_count"))
    d["spawned_rooms"] = [s.i64((d.get("spawned_rooms") or [None] * d["spawned_room_count"])[i])
                          for i in range(d["spawned_room_count"])]
    if s.reading:
        if not s.at_end():
            raise SaveFormatError(f"{s.left()} bytes left after the chunk")
    else:
        total = len(s.out)
        import struct
        s.out[5:9] = struct.pack(">i", total)
        s.out[9:17] = struct.pack(">q", zlib.crc32(bytes(s.out[17:])) & 0xFFFFFFFF)
        d["length"] = total
    return d
