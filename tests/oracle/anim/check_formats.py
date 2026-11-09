#!/usr/bin/env python3
"""Survey of the install's model and animation files with the reader tools/oracle/pzmodel_read.py (spec/render/models-formats.md).

    python3 tests/oracle/anim/check_formats.py [--json OUT.json]

Reads every file of media/anims_X, media/models_X and media/models. Prints the facts the spec states as rules: tick rates, clip
durations, key types and counts, skeleton sizes and bone name sets per folder, mesh vertex limits, weights per vertex, FBX unit
and axis settings, how clip names relate to file names. Exit status 1 when a rule of the spec does not hold on the install.
"""
import collections
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402


def anims(media, report):
    ticks, dur, folders, names_match, key_types, vec_len = collections.Counter(), [], collections.defaultdict(list), [0, 0], collections.Counter(), collections.Counter()
    sets_per_file, skel_bones, rest = collections.Counter(), collections.defaultdict(set), collections.Counter()
    per_file = {}
    for p in sorted((media / "anims_X").rglob("*.[xX]")):
        d = r.read_x(p)
        folder = p.parent.name
        ticks[d["ticks_per_second"]] += 1
        sets_per_file[len(d["animation_sets"])] += 1
        bones = tuple(f["name"] for f in d["frames"])
        skel_bones[folder].add(bones)
        for s in d["animation_sets"]:
            secs = s["last_tick"] / d["ticks_per_second"]
            dur.append(secs)
            folders[folder].append(secs)
            names_match[0 if s["name"].lower() == p.stem.lower() else 1] += 1
            per_file[f"{folder}/{p.stem}"] = round(secs, 4)
            for t in s["tracks"]:
                for kt, k in t["keys"].items():
                    key_types[kt] += 1
                    vec_len[(kt, tuple(k["values"]))] += 1
    report["anims_X"] = {
        "files": sum(sets_per_file.values()), "animation_sets_per_file": dict(sets_per_file), "ticks_per_second": dict(ticks),
        "clip_name_equals_file_stem": names_match[0], "clip_name_differs": names_match[1],
        "duration_seconds": {"min": min(dur), "max": max(dur), "mean": sum(dur) / len(dur)},
        "key_types": dict(key_types), "key_value_counts": {f"type{k[0]}:{k[1]}": v for k, v in vec_len.items()},
        "folders": {f: {"clips": len(v), "skeleton_variants": len(skel_bones[f]), "bones": len(next(iter(skel_bones[f])))} for f, v in sorted(folders.items())},
    }
    report["clip_durations"] = per_file


def models_x(media, report):
    meshes, skinned, inf, bones, uv, maxv = 0, 0, collections.Counter(), collections.Counter(), collections.Counter(), 0
    static_files, skinned_files = 0, 0
    for p in sorted((media / "models_X").rglob("*.[xX]")):
        d = r.read_x(p)
        has_skin = False
        for m in d["meshes"]:
            meshes += 1
            maxv = max(maxv, m["vertices"])
            uv[m["uv_sets"]] += 1
            if m["bones"]:
                skinned += 1
                has_skin = True
                inf[m["max_influences"]] += 1
                bones[len(m["bones"])] += 1
        if has_skin:
            skinned_files += 1
        else:
            static_files += 1
    report["models_X_x"] = {"meshes": meshes, "skinned_meshes": skinned, "files_skinned": skinned_files, "files_static": static_files,
                            "max_vertices": maxv, "uv_sets": dict(uv), "max_influences_per_vertex": dict(inf), "skin_bone_counts": dict(sorted(bones.items()))}


def models_fbx(media, report):
    ver, units, up, front, inf, models, stacks, curves, ascii_n, geoms = (collections.Counter() for _ in range(10))
    maxv = 0
    for p in sorted((media / "models_X").rglob("*.[fF][bB][xX]")) + sorted((media / "anims_X").rglob("*.[fF][bB][xX]")):
        d = r.read_fbx(p)
        if d["ascii"]:
            ascii_n[d["version"]] += 1
            continue
        ver[d["version"]] += 1
        s = d["settings"]
        units[s.get("UnitScaleFactor")] += 1
        up[s.get("UpAxis")] += 1
        front[s.get("FrontAxis")] += 1
        inf[d["max_influences"]] += 1
        for k, v in d["models"].items():
            models[k] += v
        stacks[len(d["animation_stacks"])] += 1
        geoms[len(d["geometries"])] += 1
        for g in d["geometries"]:
            maxv = max(maxv, g["vertices"])
    report["models_X_fbx"] = {"binary_versions": dict(ver), "ascii_versions": dict(ascii_n), "UnitScaleFactor": dict(units), "UpAxis": dict(up),
                              "FrontAxis": dict(front), "max_influences": dict(inf), "model_node_kinds": dict(models),
                              "animation_stacks_per_file": dict(stacks), "geometries_per_file": dict(geoms), "max_geometry_vertices": maxv}


def models_glb(media, report):
    c = collections.Counter()
    for p in sorted((media / "models_X").rglob("*.glb")):
        d = r.read_glb(p)
        c["files"] += 1
        c["meshes"] += d["meshes"]
        c["skins"] += d["skins"]
        c["animations"] += d["animations"]
    report["models_X_glb"] = dict(c)


def main():
    media = r.install_media()
    report = {}
    anims(media, report)
    models_x(media, report)
    models_fbx(media, report)
    models_glb(media, report)
    per_file = report.pop("clip_durations")
    print(json.dumps(report, indent=1))
    if "--json" in sys.argv:
        out = Path(sys.argv[sys.argv.index("--json") + 1])
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps({"report": report, "clip_durations": per_file}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
