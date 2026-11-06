"""Lua table ("mod data") records: i32 entry count, then key and value, each a type byte and a payload.
Types: 0 string, 1 f64, 2 nested table, 3 boolean. Keys are strings or numbers only. Order is kept as stored."""
from pzbin import SaveFormatError


def _value(s, e, kind_key, val_key):
    t = e[kind_key] = s.u8(e.get(kind_key))
    if t == 0:
        e[val_key] = s.string(e.get(val_key))
    elif t == 1:
        e[val_key] = s.f64(e.get(val_key))
    elif t == 3:
        e[val_key] = s.u8(e.get(val_key))
    elif t == 2:
        e[val_key] = lua_table(s, e.get(val_key))
    else:
        raise SaveFormatError(f"lua table value type {t}")


def lua_table(s, t):
    t = t if t is not None else {}
    t["count"] = s.i32(t.get("count"))
    ents = t.setdefault("entries", [])
    for i in range(t["count"]):
        if s.reading:
            ents.append({})
        e = ents[i]
        _value(s, e, "kt", "k")
        _value(s, e, "vt", "v")
    return t


def lua_table_opt(s, t):
    return lua_table(s, t)


def entity_block(s, d):
    """Component data of an object or item: u8 component count, then per component a length-prefixed block
    (i32 length, u16 component type id, the component's own bytes). Component bytes are kept as is."""
    d["count"] = s.u8(d.get("count"))
    cs = d.setdefault("components", [])
    for i in range(d["count"]):
        if s.reading:
            cs.append({})
        c = cs[i]
        c["length"] = s.i32(c.get("length"))
        if s.reading:
            c["type"] = s.u16()
            c["data"] = s.raw(c["length"] - 2)
        else:
            s.u16(c["type"])
            s.raw(len(c["data"]), c["data"])
    return d
