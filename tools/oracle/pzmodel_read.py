#!/usr/bin/env python3
"""Reader for the model and animation files of the user's install (spec/render/models-formats.md, animation-clips.md).

Reads (never writes) files below media/models_X, media/anims_X and media/models of the oracle install:

  * DirectX text files (.x, magic `xof 0303txt 0032`): frames (bone hierarchy and rest matrices), meshes (vertices, faces, normals,
    texture coordinates, skin weights per bone), animation ticks per second, animation sets with their tracks and keys.
  * FBX files (.fbx, binary 7.x or ASCII): a node tree, from which the scene settings, models, geometry, skin clusters, animation
    stacks and curves are summarised (binary: full parse with zlib; ASCII: counted by text search only).
  * glTF binary (.glb): the JSON chunk's counts.
  * PZ text models (media/models/*.txt, "Project Zomboid Animated Mesh"): header and counts.

    python3 tools/oracle/pzmodel_read.py FILE...          one JSON summary per file
    python3 tools/oracle/pzmodel_read.py --survey          every file of the three folders, totals and failures

Standard library only. Reads the install through .local/config.toml; the summaries are derived data and stay under .local/.
"""
import json
import re
import struct
import sys
import tomllib
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FBX_TICKS_PER_SECOND = 46186158000        # FBX "KTime" units per second (public FBX SDK documentation)


def install_media():
    cfg = tomllib.loads((ROOT / ".local" / "config.toml").read_text())
    return Path(cfg["install"]["oracle"]) / "media"


# ------------------------------------------------------------------------------------------------ DirectX text (.x)
TOKEN = re.compile(r'"[^"]*"|[{}]|[;,]|[^\s{};,"]+')


def x_tokens(text):
    text = re.sub(r"//[^\n]*|#[^\n]*", "", text)
    return TOKEN.findall(text)


def x_blocks(tokens, i=0, until_close=False):
    """Parses blocks into dicts {type, name, values, children, refs}. `values` are the numbers and strings that stand directly in the block."""
    out = []
    while i < len(tokens):
        t = tokens[i]
        if t == "}":
            return out, i + 1
        if t in (";", ","):
            i += 1
            continue
        # a block starts with a type word, an optional name, then {
        j = i
        words = []
        while j < len(tokens) and tokens[j] not in "{};,":
            words.append(tokens[j])
            j += 1
        if j < len(tokens) and tokens[j] == "{" and words and not words[0].startswith('"'):
            body, k = x_blocks(tokens, j + 1, True)
            block = {"type": words[0], "name": words[1] if len(words) > 1 else "", "values": [], "children": [], "refs": []}
            for item in body:
                if isinstance(item, dict):
                    block["children"].append(item)
                elif isinstance(item, tuple):
                    block["refs"].append(item[1])
                else:
                    block["values"].append(item)
            out.append(block)
            i = k
        elif j < len(tokens) and tokens[j] == "{" and not words:
            # a reference: { Name }
            k = j + 1
            ref = tokens[k]
            out.append(("ref", ref))
            i = k + 2 if tokens[k + 1] == "}" else k + 1
        else:
            for w in words:
                try:
                    out.append(float(w))
                except ValueError:
                    out.append(w.strip('"'))
            i = j
    return out, i


def x_walk(blocks, kind):
    for b in blocks:
        if b["type"] == kind:
            yield b
        yield from x_walk(b["children"], kind)


def read_x(path, keep_keys_of=()):
    """Reads a DirectX text file. `keep_keys_of`: bone names whose key times and values are kept in the result (`data`)."""
    text = Path(path).read_bytes().decode("latin1")
    if not text.startswith("xof 0303txt"):
        raise ValueError("not a DirectX text file: " + text[:16])
    body = text.split("\n", 1)[1]
    # skip the template declarations
    body = re.sub(r"template\s+\w+\s*\{.*?\n\}", "", body, flags=re.S)
    blocks, _ = x_blocks(x_tokens(body))
    out = {"frames": [], "meshes": [], "ticks_per_second": None, "animation_sets": []}

    def frames(bs, parent):
        for b in bs:
            if b["type"] == "Frame":
                m = None
                for c in b["children"]:
                    if c["type"] == "FrameTransformMatrix" and len(c["values"]) >= 16:
                        m = [float(v) for v in c["values"][:16]]
                out["frames"].append({"name": b["name"], "parent": parent, "matrix": m})
                frames(b["children"], b["name"])
    frames(blocks, None)
    for mesh in x_walk(blocks, "Mesh"):
        v = mesh["values"]
        nverts = int(v[0])
        rest = v[1 + 3 * nverts:]
        nfaces = int(rest[0])
        info = {"name": mesh["name"], "vertices": nverts, "faces": nfaces, "normals": 0, "uv_sets": 0, "bones": [], "max_weights_per_vertex": None}
        # faces are variable length; count triangles and quads
        k, tri, quad = 1, 0, 0
        for _ in range(nfaces):
            n = int(rest[k])
            tri += n == 3
            quad += n == 4
            k += 1 + n
        info["triangles"], info["quads"] = tri, quad
        xs = [float(a) for a in v[1:1 + 3 * nverts]]
        if xs:
            info["bounds"] = [[min(xs[i::3]) for i in range(3)], [max(xs[i::3]) for i in range(3)]]
        for c in mesh["children"]:
            if c["type"] == "MeshNormals":
                info["normals"] = int(c["values"][0])
            elif c["type"] == "MeshTextureCoords":
                info["uv_sets"] += 1
                info["uv_count"] = int(c["values"][0])
            elif c["type"] == "XSkinMeshHeader":
                info["max_weights_per_vertex"] = int(c["values"][0])
                info["skin_bone_count"] = int(c["values"][2])
            elif c["type"] == "SkinWeights":
                sv = c["values"]
                n = int(sv[1])
                info["bones"].append({"bone": sv[0], "n": n})
            elif c["type"] == "MeshMaterialList":
                info["materials"] = int(c["values"][0])
        if info["bones"]:
            per = {}
            for c in mesh["children"]:
                if c["type"] == "SkinWeights":
                    sv = c["values"]
                    n = int(sv[1])
                    for idx in sv[2:2 + n]:
                        per[int(idx)] = per.get(int(idx), 0) + 1
            info["max_influences"] = max(per.values()) if per else 0
            info["skinned_vertices"] = len(per)
        out["meshes"].append(info)
    for b in x_walk(blocks, "AnimTicksPerSecond"):
        out["ticks_per_second"] = int(b["values"][0])
    for aset in x_walk(blocks, "AnimationSet"):
        tracks, tmax = [], 0
        for a in aset["children"]:
            if a["type"] != "Animation":
                continue
            bone = a["refs"][0] if a["refs"] else None
            keys = {}
            for k in a["children"]:
                if k["type"] != "AnimationKey":
                    continue
                kv = k["values"]
                ktype, nkeys = int(kv[0]), int(kv[1])
                p, times, lens, data = 2, [], set(), []
                for _ in range(nkeys):
                    times.append(int(kv[p]))
                    nv = int(kv[p + 1])
                    lens.add(nv)
                    data.append((times[-1], [float(x) for x in kv[p + 2:p + 2 + nv]]))
                    p += 2 + nv
                keys[ktype] = {"count": nkeys, "first": times[0] if times else None, "last": times[-1] if times else None, "values": sorted(lens)}
                if bone in keep_keys_of:
                    keys[ktype]["data"] = data
                tmax = max(tmax, times[-1] if times else 0)
            tracks.append({"bone": bone, "keys": keys})
        out["animation_sets"].append({"name": aset["name"], "tracks": tracks, "last_tick": tmax})
    return out


# ------------------------------------------------------------------------------------------------ FBX
def fbx_nodes(data, pos, end, wide):
    nodes = []
    while pos < end:
        if wide:
            eo, np_, plen, nlen = struct.unpack_from("<QQQB", data, pos)
            head = 25
        else:
            eo, np_, plen, nlen = struct.unpack_from("<IIIB", data, pos)
            head = 13
        if eo == 0:
            break
        name = data[pos + head:pos + head + nlen].decode("latin1")
        p = pos + head + nlen
        props = []
        pend = p + plen
        for _ in range(np_):
            t = chr(data[p])
            p += 1
            if t in "YCFDIL":
                size = {"Y": 2, "C": 1, "F": 4, "D": 8, "I": 4, "L": 8}[t]
                fmt = {"Y": "<h", "C": "<B", "F": "<f", "D": "<d", "I": "<i", "L": "<q"}[t]
                props.append(struct.unpack_from(fmt, data, p)[0])
                p += size
            elif t in "SR":
                (ln,) = struct.unpack_from("<I", data, p)
                raw = data[p + 4:p + 4 + ln]
                props.append(raw.decode("latin1") if t == "S" else ("raw", ln))
                p += 4 + ln
            elif t in "fdilb":
                n, enc, clen = struct.unpack_from("<III", data, p)
                p += 12
                raw = data[p:p + clen]
                p += clen
                if enc == 1:
                    raw = zlib.decompress(raw)
                size = {"f": 4, "d": 8, "i": 4, "l": 8, "b": 1}[t]
                fmt = {"f": "f", "d": "d", "i": "i", "l": "q", "b": "B"}[t]
                props.append(("array", t, n, struct.unpack("<%d%s" % (n, fmt), raw[:n * size])))
            else:
                raise ValueError("unknown property type " + t)
        children = []
        if pend < eo:
            children, _ = fbx_nodes(data, pend, eo, wide), None
        nodes.append({"name": name, "props": props, "children": children})
        pos = eo
    return nodes


def read_fbx(path):
    data = Path(path).read_bytes()
    if data.startswith(b"Kaydara FBX Binary"):
        (version,) = struct.unpack_from("<I", data, 23)
        nodes = fbx_nodes(data, 27, len(data), version >= 7500)
        return fbx_summary(nodes, version)
    text = data.decode("latin1")
    out = {"ascii": True, "version": re.search(r"FBX (\d+\.\d+\.\d+)", text[:200]).group(1) if re.search(r"FBX (\d+\.\d+\.\d+)", text[:200]) else None}
    out["models"] = len(re.findall(r"^\s*Model:", text, flags=re.M))
    out["geometries"] = len(re.findall(r"^\s*Geometry:", text, flags=re.M))
    out["clusters"] = len(re.findall(r'Deformer: .*"Cluster"', text))
    out["anim_curves"] = len(re.findall(r"^\s*AnimationCurve:", text, flags=re.M))
    m = re.search(r"Vertices: \*(\d+)", text)
    out["vertex_values"] = int(m.group(1)) if m else None
    return out


def fbx_find(nodes, name):
    for n in nodes:
        if n["name"] == name:
            yield n
        yield from fbx_find(n["children"], name)


def fbx_summary(nodes, version):
    out = {"ascii": False, "version": version}
    settings = {}
    for gs in fbx_find(nodes, "GlobalSettings"):
        for p in fbx_find(gs["children"], "P"):
            if p["props"] and isinstance(p["props"][0], str) and p["props"][0] in ("UpAxis", "FrontAxis", "CoordAxis", "UnitScaleFactor", "TimeMode", "CustomFrameRate", "OriginalUnitScaleFactor"):
                settings[p["props"][0]] = p["props"][4] if len(p["props"]) > 4 else None
    out["settings"] = settings
    out["geometries"] = []
    for g in fbx_find(nodes, "Geometry"):
        v = next(fbx_find(g["children"], "Vertices"), None)
        pv = next(fbx_find(g["children"], "PolygonVertexIndex"), None)
        if v and pv:
            out["geometries"].append({"vertices": v["props"][0][2] // 3, "polygon_indices": pv["props"][0][2]})
    models = {}
    for m in fbx_find(nodes, "Model"):
        kind = m["props"][2] if len(m["props"]) > 2 else ""
        models[kind] = models.get(kind, 0) + 1
    out["models"] = models
    clusters = [c for d in fbx_find(nodes, "Deformer") if len(d["props"]) > 2 and d["props"][2] == "Cluster" for c in [d]]
    out["clusters"] = len(clusters)
    per = {}
    for c in clusters:
        ids = next(fbx_find(c["children"], "Indexes"), None)
        if ids:
            for i in ids["props"][0][3]:
                per[i] = per.get(i, 0) + 1
    out["max_influences"] = max(per.values()) if per else 0
    stacks = [a for a in fbx_find(nodes, "AnimationStack")]
    out["animation_stacks"] = [s["props"][1].split("\x00")[0] for s in stacks]
    out["anim_curves"] = sum(1 for _ in fbx_find(nodes, "AnimationCurve"))
    last = 0
    for c in fbx_find(nodes, "AnimationCurve"):
        kt = next(fbx_find(c["children"], "KeyTime"), None)
        if kt and kt["props"][0][3]:
            last = max(last, kt["props"][0][3][-1])
    out["last_key_seconds"] = last / FBX_TICKS_PER_SECOND
    return out


# ------------------------------------------------------------------------------------------------ glb and PZ text models
def read_glb(path):
    data = Path(path).read_bytes()
    magic, version, length = struct.unpack_from("<4sII", data, 0)
    if magic != b"glTF":
        raise ValueError("not glb")
    clen, ctype = struct.unpack_from("<II", data, 12)
    js = json.loads(data[20:20 + clen])
    return {"version": version, "meshes": len(js.get("meshes", [])), "nodes": len(js.get("nodes", [])), "skins": len(js.get("skins", [])),
            "animations": len(js.get("animations", [])), "materials": len(js.get("materials", [])), "images": len(js.get("images", []))}


def read_pz_text(path):
    lines = Path(path).read_text(errors="replace").splitlines()
    head = [l for l in lines[:12]]
    return {"head": head, "lines": len(lines)}


def read_any(path):
    ext = Path(path).suffix.lower()
    if ext == ".x":
        return read_x(path)
    if ext == ".fbx":
        return read_fbx(path)
    if ext == ".glb":
        return read_glb(path)
    if ext == ".txt":
        return read_pz_text(path)
    raise ValueError("unsupported " + ext)


def survey():
    media = install_media()
    totals, failures = {}, []
    for folder in ("models_X", "anims_X", "models"):
        for p in sorted((media / folder).rglob("*")):
            if not p.is_file() or p.suffix.lower() not in (".x", ".fbx", ".glb", ".txt"):
                continue
            key = (folder, p.suffix.lower())
            try:
                read_any(p)
                totals[key] = totals.get(key, 0) + 1
            except Exception as e:  # noqa: BLE001 - the survey reports every failure
                failures.append((str(p.relative_to(media)), repr(e)[:120]))
    for k, v in sorted(totals.items()):
        print(f"{k[0]:10s} {k[1]:5s} read ok: {v}")
    print(f"failures: {len(failures)}")
    for f in failures[:40]:
        print("  ", f)


if __name__ == "__main__":
    if sys.argv[1:] == ["--survey"]:
        survey()
    else:
        for a in sys.argv[1:]:
            print(json.dumps({a: read_any(a)}, default=str)[:4000])
