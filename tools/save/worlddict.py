"""WorldDictionary.bin: the save's own registry of item types, entities, object names and sprite names (spec/save/world-dictionary.md)."""
from pzbin import SaveFormatError, Stream


def _idx(s, d, k, width_is_short):
    d[k] = s.i16(d.get(k)) if width_is_short else s.i8(d.get(k))


def info(s, d, mod_n, module_n):
    d["id"] = s.i16(d.get("id"))
    _idx(s, d, "module", module_n > 127)
    d["name"] = s.string(d.get("name"))
    d["bits"] = s.u8(d.get("bits"))
    b = d["bits"]
    if b & 1:
        _idx(s, d, "mod", mod_n > 127)
    if b & 16:
        if b & 32:
            n = d["override_n"] = s.u8(d.get("override_n"))
        else:
            n = 1
        d["overrides"] = [(_idx_v(s, (d.get("overrides") or [None] * n)[i], mod_n > 127)) for i in range(n)]


def _idx_v(s, v, wide):
    return s.i16(v) if wide else s.i8(v)


def register(s, d, scripts):
    d["name"] = s.string(d.get("name"))
    d["block_len"] = s.i32(d.get("block_len", 0))
    start = s.mark()
    d["next_id"] = s.i16(d.get("next_id"))
    n = d["count"] = s.i32(d.get("count"))
    es = d.setdefault("entries", [])
    for i in range(n):
        if s.reading:
            es.append({})
        e = es[i]
        e["hdr"] = s.u8(e.get("hdr"))
        e["id"] = s.i16(e.get("id"))
        if scripts:
            e["version"] = s.i64(e.get("version"))
        e["text"] = s.string(e.get("text"))
    if s.reading:
        if s.mark() - start != d["block_len"]:
            raise SaveFormatError("register block length mismatch")
    else:
        s.patch_i32(start - 4, s.mark() - start)


def world_dictionary(s, d):
    d["version"] = s.i32(d.get("version"))
    d["next_info_id"] = s.i16(d.get("next_info_id"))
    d["next_object_name_id"] = s.i8(d.get("next_object_name_id"))
    d["next_sprite_name_id"] = s.i32(d.get("next_sprite_name_id"))
    n = d["mod_count"] = s.i32(d.get("mod_count"))
    d["mods"] = [s.string((d.get("mods") or [None] * n)[i]) for i in range(n)]
    m = d["module_count"] = s.i32(d.get("module_count"))
    d["modules"] = [s.string((d.get("modules") or [None] * m)[i]) for i in range(m)]
    for key in ("items", "entities"):
        c = d[key + "_count"] = s.i32(d.get(key + "_count"))
        lst = d.setdefault(key, [])
        for i in range(c):
            if s.reading:
                lst.append({})
            info(s, lst[i], n, m)
    c = d["object_name_count"] = s.i32(d.get("object_name_count"))
    on = d.setdefault("object_names", [])
    for i in range(c):
        if s.reading:
            on.append({})
        on[i]["id"] = s.i8(on[i].get("id"))
        on[i]["name"] = s.string(on[i].get("name"))
    c = d["sprite_name_count"] = s.i32(d.get("sprite_name_count"))
    sn = d.setdefault("sprite_names", [])
    for i in range(c):
        if s.reading:
            sn.append({})
        sn[i]["id"] = s.i32(sn[i].get("id"))
        sn[i]["name"] = s.string(sn[i].get("name"))
    for key, scripts in (("string_registers", False), ("script_registers", True)):
        c = d[key + "_count"] = s.i32(d.get(key + "_count"))
        rs = d.setdefault(key, [])
        for i in range(c):
            if s.reading:
                rs.append({})
            register(s, rs[i], scripts)


def decode(data):
    s = Stream(data)
    d = {}
    world_dictionary(s, d)
    if not s.at_end():
        raise SaveFormatError(f"{s.left()} bytes left in the dictionary")
    return d


def encode(d):
    s = Stream()
    world_dictionary(s, d)
    return s.result()
