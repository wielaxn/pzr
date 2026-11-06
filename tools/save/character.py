"""Character records shared by players, corpses and mannequins: description, visual. Player blob head: spec/save/players-db.md."""
from pzbin import SaveFormatError, Stream
import items as itm
import playertail
from lua_table import lua_table


def rgb(s, d, k):
    d[k] = [s.u8((d.get(k) or [None] * 3)[i]) for i in range(3)]


def survivor_desc(s, d):
    d["id"] = s.i32(d.get("id"))
    for k in ("forename", "surname", "torso"):
        d[k] = s.string(d.get(k))
    d["gender"] = s.i32(d.get("gender"))
    d["profession"] = s.string(d.get("profession"))
    d["has_extra"] = s.i32(d.get("has_extra"))
    if d["has_extra"]:
        n = d["extra_count"] = s.i32(d.get("extra_count"))
        d["extra"] = [s.string((d.get("extra") or [None] * n)[i]) for i in range(n)]
    n = d["boost_count"] = s.i32(d.get("boost_count"))
    bs = d.setdefault("boosts", [])
    for i in range(n):
        if s.reading:
            bs.append({})
        bs[i]["perk"] = s.string(bs[i].get("perk"))
        bs[i]["level"] = s.i32(bs[i].get("level"))
    d["voice_prefix"] = s.string(d.get("voice_prefix"))
    d["voice_pitch"] = s.f32(d.get("voice_pitch"))
    d["voice_type"] = s.i32(d.get("voice_type"))


def human_visual(s, d):
    d["flags1"] = s.u8(d.get("flags1"))
    f = d["flags1"]
    if f & 4:
        rgb(s, d, "hair_color")
    if f & 2:
        rgb(s, d, "beard_color")
    if f & 8:
        rgb(s, d, "skin_color")
    d["body_hair"] = s.i8(d.get("body_hair"))
    d["skin_texture"] = s.i8(d.get("skin_texture"))
    d["zombie_rot_stage"] = s.i8(d.get("zombie_rot_stage"))
    if f & 64:
        d["skin_texture_name"] = s.string(d.get("skin_texture_name"))
    if f & 16:
        d["beard_model"] = s.string(d.get("beard_model"))
    if f & 32:
        d["hair_model"] = s.string(d.get("hair_model"))
    for k in ("blood", "dirt", "holes"):
        n = d[k + "_n"] = s.u8(d.get(k + "_n"))
        d[k] = [s.i8((d.get(k) or [None] * n)[i]) for i in range(n)]
    n = d["body_visual_n"] = s.u8(d.get("body_visual_n"))
    bv = d.setdefault("body_visuals", [])
    for i in range(n):
        if s.reading:
            bv.append({})
        itm.visual(s, bv[i])
    d["non_attached_hair"] = s.string(d.get("non_attached_hair"))
    d["flags2"] = s.u8(d.get("flags2"))
    if d["flags2"] & 4:
        rgb(s, d, "natural_hair_color")
    if d["flags2"] & 2:
        rgb(s, d, "natural_beard_color")


def player_head(s, d, ctx, tail_mode="decoded"):
    """Everything of a player blob up to and including the inventory and the sleep fields; the rest is kept as `tail`."""
    d["serialise"] = s.u8(d.get("serialise"))
    d["class"] = s.u8(d.get("class"))
    for k in ("offset_x", "offset_y", "x", "y", "z"):
        d[k] = s.f32(d.get(k))
    d["direction"] = s.i32(d.get("direction"))
    d["has_mod_data"] = s.u8(d.get("has_mod_data"))
    if d["has_mod_data"]:
        d["mod_data"] = lua_table(s, d.get("mod_data"))
    d["has_desc"] = s.u8(d.get("has_desc"))
    if d["has_desc"]:
        survivor_desc(s, d.setdefault("desc", {}))
    human_visual(s, d.setdefault("visual", {}))
    itm.container(s, d.setdefault("inventory", {}), ctx)
    if tail_mode == "raw":
        d["asleep"] = s.u8(d.get("asleep"))
        d["force_wake_up_time"] = s.f32(d.get("force_wake_up_time"))
        d["tail"] = s.rest(d.get("tail"))
    else:
        playertail.player_tail(s, d)


def decode_player(data, ctx, tail_mode="decoded"):
    s = Stream(data)
    d = {}
    player_head(s, d, ctx, tail_mode)
    return d


def encode_player(d, ctx, tail_mode="decoded"):
    s = Stream()
    player_head(s, d, ctx, tail_mode)
    return s.result()
