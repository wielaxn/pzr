"""Item records (spec/save/item-records.md): the grouped item list of a container and one item with its size prefix."""
from pzbin import SaveFormatError, Stream
from lua_table import lua_table, entity_block

WORLD_VERSION = 251


class ItemCtx:
    """Resolves an item's registry id to its item kind (Plain, Food, Clothing, ...). Built from the world's
    item registry plus a full type -> kind table (tools/save/item_kinds.py)."""

    def __init__(self, id_to_full=None, full_to_kind=None):
        self.id_to_full = id_to_full or {}
        self.full_to_kind = full_to_kind or {}
        self.undecoded = {}      # kind -> count of items whose kind extras were kept as raw bytes
        self.items_seen = 0

    def kind_of(self, reg_id):
        full = self.id_to_full.get(reg_id)
        if full is None:
            raise SaveFormatError(f"item registry id {reg_id} not in the world dictionary")
        return self.full_to_kind.get(full, "?")


def visual(s, v):
    v["flags"] = s.u8(v.get("flags"))
    f = v["flags"]
    v["full_type"] = s.string(v.get("full_type"))
    v["alt_model"] = s.string(v.get("alt_model"))
    v["clothing_item"] = s.string(v.get("clothing_item"))
    if f & 1:
        v["tint"] = [s.u8((v.get("tint") or [None] * 3)[i]) for i in range(3)]
    if f & 2:
        v["base_texture"] = s.i8(v.get("base_texture"))
    if f & 4:
        v["texture_choice"] = s.i8(v.get("texture_choice"))
    if f & 8:
        v["hue"] = s.f32(v.get("hue"))
    if f & 16:
        v["decal"] = s.string(v.get("decal"))
    for k in ("blood", "dirt", "holes", "basic_patches", "denim_patches", "leather_patches"):
        n = v[k + "_n"] = s.u8(v.get(k + "_n"))
        v[k] = [s.i8((v.get(k) or [None] * n)[i]) for i in range(n)]


def _color4(s, d, k):
    d[k] = [s.u8((d.get(k) or [None] * 4)[i]) for i in range(4)]


def item_base(s, d, ctx):
    d["registry_id"] = s.i16(d.get("registry_id"))
    d["save_type"] = s.i8(d.get("save_type"))
    d["id"] = s.i32(d.get("id"))
    d["hdr"] = s.u8(d.get("hdr"))
    h = d["hdr"]
    if h & 1:
        d["uses"] = s.i32(d.get("uses"))
    if h & 4:
        d["condition"] = s.i8(d.get("condition"))
    if h & 8:
        visual(s, d.setdefault("visual", {}))
    if h & 16:
        _color4(s, d, "color")
    if h & 32:
        d["item_capacity"] = s.f32(d.get("item_capacity"))
    if h & 64:
        d["bits"] = s.u32(d.get("bits"))
        b = d["bits"]
        if b & 1:
            d["mod_data"] = lua_table(s, d.get("mod_data"))
        if b & 4:
            d["repaired"] = s.i16(d.get("repaired"))
        if b & 8:
            d["name"] = s.string(d.get("name"))
        if b & 16:
            n = d["byte_data_len"] = s.i32(d.get("byte_data_len"))
            d["byte_data"] = s.raw(n, d.get("byte_data"))
        if b & 32:
            n = d["extra_items_n"] = s.i32(d.get("extra_items_n"))
            d["extra_items"] = [s.i16((d.get("extra_items") or [None] * n)[i]) for i in range(max(n, 0))]
        if b & 128:
            d["custom_weight"] = s.f32(d.get("custom_weight"))
        if b & 256:
            d["key_id"] = s.i32(d.get("key_id"))
        if b & 1024:
            d["remote_id"] = s.i32(d.get("remote_id"))
            d["remote_range"] = s.i32(d.get("remote_range"))
        if b & 2048:
            d["rgb"] = [s.u8((d.get("rgb") or [None] * 3)[i]) for i in range(3)]
        if b & 4096:
            d["worker"] = s.string(d.get("worker"))
        if b & 8192:
            d["wet_cooldown"] = s.f32(d.get("wet_cooldown"))
        if b & 32768:
            d["stash_map"] = s.string(d.get("stash_map"))
        if b & 131072:
            d["ammo_count"] = s.i32(d.get("ammo_count"))
        if b & 262144:
            d["attached_slot"] = s.i32(d.get("attached_slot"))
        if b & 524288:
            d["attached_slot_type"] = s.string(d.get("attached_slot_type"))
        if b & 1048576:
            d["attached_to_model"] = s.string(d.get("attached_to_model"))
        if b & 2097152:
            d["max_capacity"] = s.i32(d.get("max_capacity"))
        if b & 4194304:
            d["recorded_media_index"] = s.i16(d.get("recorded_media_index"))
        if b & 16777216:
            d["world_scale"] = s.f32(d.get("world_scale"))
        if b & 67108864:
            d["entity"] = entity_block(s, d.get("entity") or {})
        if b & 134217728:
            raise SaveFormatError("item animal tracks block not specified")
        if b & 268435456:
            d["texture_name"] = s.string(d.get("texture_name"))
        if b & 536870912:
            d["model_index"] = s.i32(d.get("model_index"))
        if b & 1073741824:
            d["world_rot"] = [s.f32((d.get("world_rot") or [None] * 3)[i]) for i in range(3)]


def food_extra(s, d, ctx):
    d["age"] = s.f32(d.get("age"))
    d["last_aged"] = s.f32(d.get("last_aged"))
    d["fhdr"] = s.u8(d.get("fhdr"))
    h = d["fhdr"]
    if h & 1:
        d["nutrition"] = [s.f32((d.get("nutrition") or [None] * 4)[i]) for i in range(4)]
    for bit, k in ((2, "hung_change"), (4, "base_hunger"), (8, "unhappy_change"), (16, "boredom_change"), (32, "thirst_change")):
        if h & bit:
            d[k] = s.f32(d.get(k))
    if h & 64:
        d["fbits"] = s.u32(d.get("fbits"))
        b = d["fbits"]
        f32s = {1: "heat", 4: "cooking_time", 8192: "pain_reduction", 262144: "freezing_time", 1048576: "last_frozen_update",
                2097152: "rotten_time", 4194304: "compost_time", 16777216: "fatigue_change", 33554432: "end_change",
                268435456: "stress_change"}
        i32s = {2: "last_cook_minute", 2048: "off_age", 4096: "off_age_max", 16384: "flu_reduction", 32768: "food_sickness"}
        for bit in sorted(set(f32s) | set(i32s) | {128, 256, 512, 1024, 131072, 67108864, 134217728}):
            if not b & bit:
                continue
            if bit in f32s:
                d[f32s[bit]] = s.f32(d.get(f32s[bit]))
            elif bit in i32s:
                d[i32s[bit]] = s.i32(d.get(i32s[bit]))
            elif bit == 128:
                d["poison_detection"] = s.i8(d.get("poison_detection"))
            elif bit == 256:
                n = d["spices_n"] = s.i8(d.get("spices_n"))
                d["spices"] = [s.string((d.get("spices") or [None] * n)[i]) for i in range(n)]
            elif bit == 512:
                d["poison_power"] = s.i8(d.get("poison_power"))
            elif bit == 1024:
                d["chef"] = s.string(d.get("chef"))
            elif bit == 131072:
                d["use_for_poison"] = s.i16(d.get("use_for_poison"))
            elif bit == 67108864:
                d["milk_qty"] = s.i32(d.get("milk_qty"))
                d["milk_type"] = s.string(d.get("milk_type"))
            elif bit == 134217728:
                raise SaveFormatError("fertilized egg block not specified")


def clothing_extra(s, d, ctx):
    d["chdr"] = s.u8(d.get("chdr"))
    h = d["chdr"]
    if h & 1:
        d["sprite_name"] = s.string(d.get("sprite_name"))
    for bit, k in ((2, "dirtyness"), (4, "blood_level"), (8, "wetness"), (16, "last_wetness_update")):
        if h & bit:
            d[k] = s.f32(d.get(k))
    if h & 32:
        n = d["patch_n"] = s.i8(d.get("patch_n"))
        ps = d.setdefault("patches", [])
        for i in range(n):
            if s.reading:
                ps.append({})
            p = ps[i]
            p["part"] = s.i8(p.get("part"))
            for k in ("tailor", "fabric", "scratch", "bite", "hole"):
                p[k] = s.u8(p.get(k))
            p["condition_gain"] = s.i16(p.get("condition_gain"))


def weapon_extra(s, d, ctx):
    d["wbits"] = s.u32(d.get("wbits"))
    b = d["wbits"]
    f32 = {1: "max_range", 2: "min_range_ranged", 8: "min_damage", 16: "max_damage", 512: "min_angle", 4096: "cyclic_rate",
           131072: "max_angle", 262144: "blood_level", 8388608: "min_sight", 16777216: "max_sight"}
    i32 = {4: "clip_size", 32: "recoil_delay", 64: "aiming_time", 128: "reload_time", 256: "hit_chance", 65536: "explosion_timer"}
    for bit in sorted(set(f32) | set(i32) | {1024, 2048, 4194304}):
        if not b & bit:
            continue
        if bit in f32:
            d[f32[bit]] = s.f32(d.get(f32[bit]))
        elif bit in i32:
            d[i32[bit]] = s.i32(d.get(i32[bit]))
        elif bit == 1024:
            n = d["attachment_n"] = s.i8(d.get("attachment_n"))
            att = d.setdefault("attachments", [])
            for i in range(n):
                if s.reading:
                    att.append({})
                item_body(s, att[i], ctx, sized=False)
        elif bit == 2048:
            d["fire_mode"] = s.string(d.get("fire_mode"))
        elif bit == 4194304:
            d["weapon_sprite"] = s.string(d.get("weapon_sprite"))


def container_extra(s, d, ctx):
    d["container_id"] = s.i32(d.get("container_id"))
    d["weight_reduction"] = s.i32(d.get("weight_reduction"))
    container(s, d.setdefault("inner", {}), ctx)


def literature_extra(s, d, ctx):
    d["lbits"] = s.u16(d.get("lbits"))
    b = d["lbits"]
    kind = 0
    if b & 1:
        if b & 2:
            kind = 1
            d["pages"] = s.i16(d.get("pages"))
        elif b & 4:
            kind = 2
            d["pages"] = s.i32(d.get("pages"))
        else:
            d["pages"] = s.i8(d.get("pages"))
    if b & 8:
        fn = (s.i8, s.i16, s.i32)[kind]
        d["read_pages"] = fn(d.get("read_pages"))
    if b & 32:
        n = d["custom_pages_n"] = s.i32(d.get("custom_pages_n"))
        d["custom_pages"] = [s.string((d.get("custom_pages") or [None] * n)[i]) for i in range(max(n, 0))]
    if b & 64:
        d["locked_by"] = s.string(d.get("locked_by"))
    if b & 128:
        n = d["recipes_n"] = s.i16(d.get("recipes_n"))
        d["recipes"] = [s.string((d.get("recipes") or [None] * n)[i]) for i in range(n)]


def key_extra(s, d, ctx):
    d["key_id2"] = s.i32(d.get("key_id2"))
    d["number_of_key"] = s.i8(d.get("number_of_key"))


def moveable_extra(s, d, ctx):
    d["world_sprite"] = s.string(d.get("world_sprite"))
    d["is_light"] = s.u8(d.get("is_light"))
    if d["is_light"]:
        d["use_battery"] = s.u8(d.get("use_battery"))
        d["has_battery"] = s.u8(d.get("has_battery"))
        d["has_bulb"] = s.u8(d.get("has_bulb"))
        if d["has_bulb"]:
            d["bulb_item"] = s.string(d.get("bulb_item"))
        for k in ("power", "delta", "r", "g", "b"):
            d[k] = s.f32(d.get(k))


def alarm_extra(s, d, ctx):
    d["hour"] = s.i32(d.get("hour"))
    d["minutes"] = s.i32(d.get("minutes"))
    d["set"] = s.u8(d.get("set"))
    d["ring_since"] = s.f32(d.get("ring_since"))
    d["force_dont_ring"] = s.i32(d.get("force_dont_ring"))


def alarm_clothing_extra(s, d, ctx):
    clothing_extra(s, d, ctx)
    alarm_extra(s, d, ctx)


def device_data(s, d):
    """Radio-like device state shared by radios, televisions and the radio items."""
    d["has_device"] = s.u8(d.get("has_device"))
    if not d["has_device"]:
        return
    v = d.setdefault("device", {})
    v["name"] = s.string(v.get("name"))
    v["two_way"] = s.u8(v.get("two_way"))
    v["transmit_range"] = s.i32(v.get("transmit_range"))
    v["mic_range"] = s.i32(v.get("mic_range"))
    v["mic_muted"] = s.u8(v.get("mic_muted"))
    v["base_volume_range"] = s.f32(v.get("base_volume_range"))
    v["volume"] = s.f32(v.get("volume"))
    for k in ("portable", "television", "high_tier", "turned_on"):
        v[k] = s.u8(v.get(k))
    for k in ("channel", "min_channel", "max_channel"):
        v[k] = s.i32(v.get(k))
    v["battery_powered"] = s.u8(v.get("battery_powered"))
    v["has_battery"] = s.u8(v.get("has_battery"))
    v["power_delta"] = s.f32(v.get("power_delta"))
    v["use_delta"] = s.f32(v.get("use_delta"))
    v["headphone_type"] = s.i32(v.get("headphone_type"))
    v["has_presets"] = s.u8(v.get("has_presets"))
    if v["has_presets"]:
        v["max_presets"] = s.i32(v.get("max_presets"))
        n = v["preset_count"] = s.i32(v.get("preset_count"))
        ps = v.setdefault("presets", [])
        for i in range(n):
            if s.reading:
                ps.append({})
            ps[i]["name"] = s.string(ps[i].get("name"))
            ps[i]["frequency"] = s.i32(ps[i].get("frequency"))
    v["media_index"] = s.i16(v.get("media_index"))
    v["media_type"] = s.i8(v.get("media_type"))
    v["has_media_item"] = s.u8(v.get("has_media_item"))
    if v["has_media_item"]:
        v["media_item"] = s.string(v.get("media_item"))
    v["no_transmit"] = s.u8(v.get("no_transmit"))




def radio_extra(s, d, ctx):
    moveable_extra(s, d, ctx)
    device_data(s, d)


EXTRAS = {
    "Food": food_extra, "Clothing": clothing_extra, "HandWeapon": weapon_extra, "InventoryContainer": container_extra,
    "Literature": literature_extra, "Key": key_extra, "Moveable": moveable_extra, "Radio": radio_extra, "AlarmClock": alarm_extra,
    "AlarmClockClothing": alarm_clothing_extra,
    "ComboItem": None, "DrainableComboItem": None, "WeaponPart": None,
}


def item_body(s, d, ctx, sized=True):
    """The bytes inside the size prefix. Kinds with no specified extras keep them as `tail`."""
    item_base(s, d, ctx)
    kind = d["kind"] = ctx.kind_of(d["registry_id"]) if s.reading else d["kind"]
    ctx.items_seen += 1
    if kind in EXTRAS:
        if EXTRAS[kind]:
            EXTRAS[kind](s, d, ctx)
    elif not sized:
        raise SaveFormatError(f"unsized item of kind {kind} has unspecified extras")
    else:
        ctx.undecoded[kind] = ctx.undecoded.get(kind, 0) + 1
        d["tail"] = s.rest(d.get("tail"))
    # tail of an item decoded by the generic path (nothing may remain)
    if sized and s.reading and kind in EXTRAS and not s.at_end():
        d["tail"] = s.rest(None)
        ctx.undecoded[kind + "+"] = ctx.undecoded.get(kind + "+", 0) + 1


def sized_item(s, d, ctx):
    """i32 byte size, then the item. The size is derived on write."""
    d = d if d is not None else {}
    if s.reading:
        n = s.i32()
        body = Stream(bytes(s._take(n)))
        item_body(body, d, ctx)
        if not body.at_end():
            raise SaveFormatError("item body not fully consumed")
    else:
        sub = Stream()
        item_body(sub, d, ctx)
        data = sub.result()
        s.i32(len(data))
        s.raw(len(data), data)
    return d


def container(s, d, ctx):
    d["type"] = s.string(d.get("type"))
    d["explored"] = s.u8(d.get("explored"))
    d["group_count"] = s.u16(d.get("group_count"))
    gs = d.setdefault("groups", [])
    for i in range(d["group_count"]):
        if s.reading:
            gs.append({})
        g = gs[i]
        g["identical"] = s.i32(g.get("identical"))
        g["item"] = sized_item(s, g.get("item"), ctx)
        g["other_ids"] = [s.i32((g.get("other_ids") or [None] * (g["identical"] - 1))[j]) for j in range(max(g["identical"] - 1, 0))]
    d["looted"] = s.u8(d.get("looted"))
    d["capacity"] = s.i32(d.get("capacity"))
