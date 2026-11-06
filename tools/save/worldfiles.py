"""Small world-level files with a fully specified layout: global_mod_data.bin, gos_*.bin (global object systems),
id_manager_data.bin, and the chunk-less plain-header files. Spec: spec/save/world-files.md."""
from pzbin import SaveFormatError, Stream
from lua_table import lua_table


def global_mod_data(s, d):
    d["version"] = s.i32(d.get("version"))
    n = d["count"] = s.i32(d.get("count"))
    es = d.setdefault("entries", [])
    for i in range(n):
        if s.reading:
            es.append({})
        e = es[i]
        e["block_len"] = s.i32(e.get("block_len", 0))
        start = s.mark()
        e["tag"] = s.string(e.get("tag"))
        e["table"] = lua_table(s, e.get("table"))
        if s.reading:
            if s.mark() - start != e["block_len"]:
                raise SaveFormatError("global mod data block length mismatch")
        else:
            s.patch_i32(start - 4, s.mark() - start)


def global_object_system(s, d):
    d["magic"] = s.raw(4, d.get("magic"))
    if d["magic"] != b"GLOS":
        raise SaveFormatError("not a global object system file")
    d["version"] = s.i32(d.get("version"))
    d["has_table"] = s.u8(d.get("has_table"))
    if d["has_table"]:
        d["table"] = lua_table(s, d.get("table"))
    n = d["count"] = s.i32(d.get("count"))
    os_ = d.setdefault("objects", [])
    for i in range(n):
        if s.reading:
            os_.append({})
        o = os_[i]
        o["x"] = s.i32(o.get("x"))
        o["y"] = s.i32(o.get("y"))
        o["z"] = s.i8(o.get("z"))
        o["has_table"] = s.u8(o.get("has_table"))
        if o["has_table"]:
            o["table"] = lua_table(s, o.get("table"))


def id_manager(s, d):
    d["version"] = s.i32(d.get("version"))
    n = d["count"] = s.u8(d.get("count"))
    es = d.setdefault("types", [])
    for i in range(n):
        if s.reading:
            es.append({})
        es[i]["type"] = s.u8(es[i].get("type"))
        es[i]["last_id"] = s.i64(es[i].get("last_id"))


KINDS = {"global_mod_data.bin": global_mod_data, "id_manager_data.bin": id_manager}


def codec_for(name):
    if name in KINDS:
        return KINDS[name]
    if name.startswith("gos_") and name.endswith(".bin"):
        return global_object_system
    return None


def decode(name, data):
    fn = codec_for(name)
    s = Stream(data)
    d = {}
    fn(s, d)
    if not s.at_end():
        raise SaveFormatError(f"{s.left()} bytes left")
    return d


def encode(name, d):
    s = Stream()
    codec_for(name)(s, d)
    return s.result()
