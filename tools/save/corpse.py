"""Dead body record of a square's body list (spec/save/corpses.md): the moving-object head (class id 11), the body fields,
the survivor description, the visual, the container with worn and attached item indices, the death state and the optional
ragdoll bones. Animal corpses add the animal fields and genetics."""
from pzbin import SaveFormatError
import items as itm
from lua_table import lua_table
from character import survivor_desc, human_visual

CORPSE_CLASS = 11
BONE_FLOATS = 10


def animal_allele(s, a):
    a["name"] = s.string(a.get("name"))
    a["current"] = s.f32(a.get("current"))
    a["true_ratio"] = s.f32(a.get("true_ratio"))
    a["dominant"] = s.u8(a.get("dominant"))
    a["disorder"] = s.string(a.get("disorder"))


def animal_genetics(s, d):
    n = d["gene_count"] = s.u8(d.get("gene_count"))
    genes = d.setdefault("genes", [])
    for i in range(n):
        if s.reading:
            genes.append({})
        g = genes[i]
        g["id"] = s.i32(g.get("id"))
        g["name"] = s.string(g.get("name"))
        animal_allele(s, g.setdefault("allele1", {}))
        animal_allele(s, g.setdefault("allele2", {}))
    n = d["disorder_count"] = s.u8(d.get("disorder_count"))
    d["disorders"] = [s.string((d.get("disorders") or [None] * n)[i]) for i in range(n)]


def animal_visual(s, d):
    d["skin_texture"] = s.string(d.get("skin_texture"))
    d["rot_stage"] = s.i8(d.get("rot_stage"))


def worn_pairs(s, d, key, count_key):
    n = d[count_key] = s.u8(d.get(count_key))
    ps = d.setdefault(key, [])
    for i in range(n):
        if s.reading:
            ps.append({})
        ps[i]["location"] = s.string(ps[i].get("location"))
        ps[i]["index"] = s.i16(ps[i].get("index"))


def corpse_container(s, d, ctx, with_attached=True):
    """Container id, container record, worn (location, index) pairs and, for a corpse (not a mannequin), attached pairs."""
    d["container_id"] = s.i32(d.get("container_id"))
    itm.container(s, d.setdefault("container", {}), ctx)
    worn_pairs(s, d, "worn", "worn_count")
    if with_attached:
        worn_pairs(s, d, "attached", "attached_count")


def ragdoll_bones(s, d):
    n = d["bone_count"] = s.i32(d.get("bone_count"))
    if n < 0 or n > 256:
        raise SaveFormatError(f"corpse bone count {n}")
    bones = d.setdefault("bones", [])
    for i in range(n):
        if s.reading:
            bones.append({})
        b = bones[i]
        b["index"] = s.i32(b.get("index"))
        b["floats"] = [s.f32((b.get("floats") or [None] * BONE_FLOATS)[j]) for j in range(BONE_FLOATS)]


def corpse(s, d, ctx):
    d["serialise"] = s.u8(d.get("serialise"))
    d["class"] = s.u8(d.get("class"))
    if d["class"] != CORPSE_CLASS:
        raise SaveFormatError(f"object class {d['class']} in a square's body list (only 11, a dead body, is written)")
    for k in ("offset_x", "offset_y", "x", "y", "z"):
        d[k] = s.f32(d.get(k))
    d["direction"] = s.i32(d.get("direction"))
    d["has_mod_data"] = s.u8(d.get("has_mod_data"))
    if d["has_mod_data"]:
        d["mod_data"] = lua_table(s, d.get("mod_data"))
    d["female"] = s.u8(d.get("female"))
    d["was_zombie"] = s.u8(d.get("was_zombie"))
    d["is_animal"] = s.u8(d.get("is_animal"))
    if d["is_animal"]:
        d["animal_type"] = s.string(d.get("animal_type"))
        d["animal_size"] = s.f32(d.get("animal_size"))
        animal_genetics(s, d.setdefault("genetics", {}))
        d["custom_name"] = s.string(d.get("custom_name"))
        d["corpse_item"] = s.string(d.get("corpse_item"))
        d["weight"] = s.f32(d.get("weight"))
        d["inv_icon"] = s.string(d.get("inv_icon"))
        d["shadow"] = [s.f32((d.get("shadow") or [None] * 3)[i]) for i in range(3)]
    d["object_id"] = s.i16(d.get("object_id"))
    d["object_id_type"] = s.u8(d.get("object_id_type"))
    d["server_flag"] = s.u8(d.get("server_flag"))
    d["persistent_outfit_id"] = s.i32(d.get("persistent_outfit_id"))
    d["has_desc"] = s.u8(d.get("has_desc"))
    if d["has_desc"]:
        survivor_desc(s, d.setdefault("desc", {}))
    d["visual_kind"] = s.u8(d.get("visual_kind"))
    if d["visual_kind"] == 0:
        human_visual(s, d.setdefault("visual", {}))
    elif d["visual_kind"] == 1:
        animal_visual(s, d.setdefault("visual", {}))
    else:
        raise SaveFormatError(f"corpse visual kind {d['visual_kind']}")
    d["has_container"] = s.u8(d.get("has_container"))
    if d["has_container"]:
        corpse_container(s, d, ctx)
    d["death_time"] = s.f32(d.get("death_time"))
    d["reanimate_time"] = s.f32(d.get("reanimate_time"))
    d["flags"] = s.u8(d.get("flags"))
    d["skeleton"] = s.u8(d.get("skeleton"))
    d["angle"] = s.f32(d.get("angle"))
    d["zombie_rot_stage"] = s.u8(d.get("zombie_rot_stage"))
    d["animal_rot_stage"] = s.u8(d.get("animal_rot_stage"))
    d["rotten_texture"] = s.string(d.get("rotten_texture"))
    d["skeleton_icon"] = s.string(d.get("skeleton_icon"))
    d["crawling"] = s.u8(d.get("crawling"))
    d["fake_dead"] = s.u8(d.get("fake_dead"))
    d["ragdoll"] = s.u8(d.get("ragdoll"))
    if d["ragdoll"]:
        ragdoll_bones(s, d)
