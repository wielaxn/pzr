"""Vehicle record (the blob of vehicles.db): spec/save/vehicles-db.md."""
from pzbin import SaveFormatError, Stream
import items as itm
import animal as animal_mod
from lua_table import lua_table, entity_block


def part(s, p, ctx):
    p["id"] = s.string(p.get("id"))
    p["created"] = s.u8(p.get("created"))
    p["last_updated"] = s.f32(p.get("last_updated"))
    p["has_item"] = s.u8(p.get("has_item"))
    if p["has_item"]:
        p["item"] = itm.sized_item(s, p.get("item"), ctx)
    p["has_container"] = s.u8(p.get("has_container"))
    if p["has_container"]:
        itm.container(s, p.setdefault("container", {}), ctx)
    p["has_mod_data"] = s.u8(p.get("has_mod_data"))
    if p["has_mod_data"]:
        p["mod_data"] = lua_table(s, p.get("mod_data"))
    itm.device_data(s, p)
    p["has_light"] = s.u8(p.get("has_light"))
    if p["has_light"]:
        p["light_active"] = s.u8(p.get("light_active"))
        for k in ("light_x", "light_y", "light_intensity", "light_dist"):
            p[k] = s.f32(p.get(k))
        p["light_focusing"] = s.i32(p.get("light_focusing"))
    p["has_door"] = s.u8(p.get("has_door"))
    if p["has_door"]:
        for k in ("door_open", "door_locked", "door_lock_broken"):
            p[k] = s.u8(p.get(k))
    p["has_window"] = s.u8(p.get("has_window"))
    if p["has_window"]:
        p["window_condition"] = s.i8(p.get("window_condition"))
        p["window_open"] = s.u8(p.get("window_open"))
    p["condition"] = s.i32(p.get("condition"))
    p["wheel_friction"] = s.f32(p.get("wheel_friction"))
    p["mechanic_skill"] = s.i32(p.get("mechanic_skill"))
    p["suspension_compression"] = s.f32(p.get("suspension_compression"))
    p["suspension_damping"] = s.f32(p.get("suspension_damping"))
    p["has_entity"] = s.u8(p.get("has_entity"))
    if p["has_entity"]:
        p["entity"] = entity_block(s, p.get("entity") or {})


def vehicle(s, d, ctx, version=251):
    """serialise byte, class byte (33), moving-object head, then the vehicle fields."""
    d["serialise"] = s.u8(d.get("serialise"))
    d["class"] = s.u8(d.get("class"))
    if d["class"] != 33:
        raise SaveFormatError("not a vehicle record")
    for k in ("offset_x", "offset_y", "x", "y", "z"):
        d[k] = s.f32(d.get(k))
    d["direction"] = s.i32(d.get("direction"))
    d["has_mod_data"] = s.u8(d.get("has_mod_data"))
    if d["has_mod_data"]:
        d["mod_data"] = lua_table(s, d.get("mod_data"))
    d["physics_z"] = s.f32(d.get("physics_z"))
    d["rot"] = [s.f32((d.get("rot") or [None] * 4)[i]) for i in range(4)]
    d["script"] = s.string(d.get("script"))
    d["skin"] = s.i32(d.get("skin"))
    d["engine_running"] = s.u8(d.get("engine_running"))
    for k in ("front_durability", "rear_durability", "cur_front_durability", "cur_rear_durability", "engine_loudness",
              "engine_quality", "key_id"):
        d[k] = s.i32(d.get(k))
    for k in ("key_spawned", "headlights", "created", "horn", "back_move", "lightbar_mode", "siren_mode"):
        d[k] = s.u8(d.get(k))
    d["part_count"] = s.i16(d.get("part_count"))
    ps = d.setdefault("parts", [])
    for i in range(d["part_count"]):
        if s.reading:
            ps.append({})
        part(s, ps[i], ctx)
    for k in ("key_on_door", "hotwired", "hotwired_broken", "keys_in_ignition"):
        d[k] = s.u8(d.get(k))
    for k in ("rust", "hue", "saturation", "value"):
        d[k] = s.f32(d.get(k))
    d["engine_power"] = s.i32(d.get("engine_power"))
    d["vehicle_id"] = s.i16(d.get("vehicle_id"))
    d["mechanical_id"] = s.i32(d.get("mechanical_id"))
    d["alarmed"] = s.u8(d.get("alarmed"))
    d["alarm_start"] = s.f64(d.get("alarm_start"))
    d["alarm_sound"] = s.string(d.get("alarm_sound"))
    d["siren_start"] = s.f64(d.get("siren_start"))
    d["has_key"] = s.u8(d.get("has_key"))
    if d["has_key"]:
        d["key"] = itm.sized_item(s, d.get("key"), ctx)
    d["blood_count"] = s.u8(d.get("blood_count"))
    bl = d.setdefault("blood", [])
    for i in range(d["blood_count"]):
        if s.reading:
            bl.append({})
        bl[i]["name"] = s.string(bl[i].get("name"))
        bl[i]["amount"] = s.i8(bl[i].get("amount"))
    d["towing"] = s.u8(d.get("towing"))
    if d["towing"]:
        d["towing_id"] = s.i32(d.get("towing_id"))
        d["tow_self"] = s.string(d.get("tow_self"))
        d["tow_other"] = s.string(d.get("tow_other"))
        d["row_constraint_z"] = s.f32(d.get("row_constraint_z"))
    d["towed_by_id"] = s.i32(d.get("towed_by_id"))
    d["regulator_speed"] = s.f32(d.get("regulator_speed"))
    for k in ("previously_entered", "previously_moved", "attempted_key_drop"):
        d[k] = s.u8(d.get(k))
    animal_mod.vehicle_animals(s, d)


def decode(data, ctx):
    s = Stream(data)
    d = {}
    vehicle(s, d, ctx)
    if not s.at_end():
        raise SaveFormatError(f"{s.left()} bytes left after the vehicle")
    return d


def encode(d, ctx):
    s = Stream()
    vehicle(s, d, ctx)
    return s.result()
