"""Live animal record (spec/save/animals.md): a hutch occupant (with the serialise byte and class id 36), a nest-box animal (without
them) and the hutch's counted animal block. The wool and egg fields depend on the animal's species (spec/save/animals.md A2)."""
from pzbin import SaveFormatError, Stream
from lua_table import lua_table
from corpse import animal_allele

ANIMAL_CLASS = 36
STAT_COUNT = 24
EGG_LAYERS = (b"hen", b"turkeyhen")
WOOL_BEARERS = (b"ewe", b"ram")


def floats(s, d, key, n):
    d[key] = [s.f32((d.get(key) or [None] * n)[i]) for i in range(n)]


def gene(s, g):
    g["id"] = s.i32(g.get("id"))
    g["name"] = s.string(g.get("name"))
    animal_allele(s, g.setdefault("allele1", {}))
    animal_allele(s, g.setdefault("allele2", {}))


def animal(s, d, with_header=True):
    if with_header:
        d["serialise"] = s.u8(d.get("serialise"))
        d["class"] = s.u8(d.get("class"))
        if d["class"] != ANIMAL_CLASS:
            raise SaveFormatError(f"animal record with class {d['class']}")
    d["zone_id"] = [s.i64((d.get("zone_id") or [None] * 2)[i]) for i in range(2)]
    for k in ("x", "y", "z"):
        d[k] = s.f32(d.get(k))
    d["direction"] = s.i32(d.get("direction"))
    floats(s, d, "stats", STAT_COUNT)
    d["type"] = s.string(d.get("type"))
    d["breed"] = s.string(d.get("breed"))
    d["custom_name"] = s.string(d.get("custom_name"))
    d["mod_data"] = lua_table(s, d.get("mod_data"))
    d["item_id"] = s.i32(d.get("item_id"))
    d["female"] = s.u8(d.get("female"))
    d["animal_id"] = s.i32(d.get("animal_id"))
    n = d["gene_count"] = s.i32(d.get("gene_count"))
    if n < 0 or n > 255:
        raise SaveFormatError(f"animal gene count {n}")
    genes = d.setdefault("genes", [])
    for i in range(n):
        if s.reading:
            genes.append({})
        gene(s, genes[i])
    d["attached_tree"] = s.u8(d.get("attached_tree"))
    if d["attached_tree"]:
        d["tree_x"] = s.i32(d.get("tree_x")); d["tree_y"] = s.i32(d.get("tree_y"))
    d["age"] = s.i32(d.get("age"))
    d["hours_survived"] = s.f64(d.get("hours_survived"))
    d["saved_at_ms"] = s.i64(d.get("saved_at_ms"))
    d["size"] = s.f32(d.get("size"))
    d["attach_back_to_mother"] = s.i32(d.get("attach_back_to_mother"))
    d["has_mother"] = s.u8(d.get("has_mother"))
    if d["has_mother"]:
        d["mother_id"] = s.i32(d.get("mother_id"))
    d["pregnant"] = s.u8(d.get("pregnant"))
    if d["pregnant"]:
        d["pregnant_time"] = s.i32(d.get("pregnant_time"))
    d["can_have_milk"] = s.u8(d.get("can_have_milk"))
    d["milk_quantity"] = s.f32(d.get("milk_quantity"))
    d["max_milk"] = s.f32(d.get("max_milk"))
    d["milk_removed"] = s.i32(d.get("milk_removed"))
    d["preferred_hutch_position"] = s.u8(d.get("preferred_hutch_position"))
    if d["type"] in WOOL_BEARERS:
        d["wool"] = s.f32(d.get("wool"))
    d["fertilized_time"] = s.i32(d.get("fertilized_time"))
    d["fertilized"] = s.u8(d.get("fertilized"))
    if d["type"] in EGG_LAYERS:
        d["eggs_today"] = s.i32(d.get("eggs_today"))
    d["stress"] = s.f32(d.get("stress"))
    n = d["acceptance_n"] = s.i32(d.get("acceptance_n"))
    acc = d.setdefault("acceptance", [])
    for i in range(n):
        if s.reading:
            acc.append({})
        acc[i]["player"] = s.i16(acc[i].get("player")); acc[i]["value"] = s.f32(acc[i].get("value"))
    d["weight"] = s.f32(d.get("weight"))
    d["last_pregnancy_time"] = s.i64(d.get("last_pregnancy_time"))
    d["last_milk_timer"] = s.i64(d.get("last_milk_timer"))
    d["last_impregnate_time"] = s.i32(d.get("last_impregnate_time"))
    d["health"] = s.f32(d.get("health"))
    d["virtual_id"] = s.f64(d.get("virtual_id"))
    d["migration_group"] = s.string(d.get("migration_group"))
    d["clutch_size"] = s.i32(d.get("clutch_size"))
    d["on_hook"] = s.u8(d.get("on_hook"))
    if d["on_hook"]:
        d["hook_pos"] = [s.i32((d.get("hook_pos") or [None] * 3)[i]) for i in range(3)]
    d["pet_timer"] = s.f32(d.get("pet_timer"))
    d["wild"] = s.u8(d.get("wild"))
    d["online_id"] = s.i16(d.get("online_id"))


def hutch_animals(s, d):
    """The hutch's animal block: i32 byte length, then u8 count and that many animal records with their serialise byte and class id."""
    if s.reading:
        d["animals_len"] = s.i32()
        sub = Stream(bytes(s._take(d["animals_len"])))
        body = sub
    else:
        s.i32(0)                       # patched below, when the length is known
        body = Stream()
    d["animal_count"] = body.u8(d.get("animal_count"))
    animals = d.setdefault("animals", [])
    for i in range(d["animal_count"]):
        if s.reading:
            animals.append({})
        animal(body, animals[i])
    if s.reading:
        if not sub.at_end():
            raise SaveFormatError("hutch animal block not fully consumed")
    else:
        data = body.result()
        d["animals_len"] = len(data)
        s.out[-4:] = len(data).to_bytes(4, "big")
        s.out += data


def vehicle_animals(s, d):
    """The vehicle's animal block: i32 byte length, then u8 has animals and, if 1, i32 count and that many animal records
    without the serialise byte and class id (source only: no vehicle with an animal was made)."""
    if s.reading:
        d["animals_len"] = s.i32()
        sub = Stream(bytes(s._take(d["animals_len"])))
        body = sub
    else:
        s.i32(0)
        body = Stream()
    d["has_animals"] = body.u8(d.get("has_animals"))
    if d["has_animals"]:
        n = d["animal_count"] = body.i32(d.get("animal_count"))
        if n < 0 or n > 1000:
            raise SaveFormatError(f"vehicle animal count {n}")
        animals = d.setdefault("animals", [])
        for i in range(n):
            if s.reading:
                animals.append({})
            animal(body, animals[i], with_header=False)
    if s.reading:
        if not sub.at_end():
            raise SaveFormatError("vehicle animal block not fully consumed")
    else:
        data = body.result()
        d["animals_len"] = len(data)
        s.out[-4:] = len(data).to_bytes(4, "big")
        s.out += data
