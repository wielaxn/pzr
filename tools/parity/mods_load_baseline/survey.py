#!/usr/bin/env python3
"""Static survey of the installed Steam Workshop items (HB-06, step 6.4). Read-only on the Workshop folder.

usage: survey.py [--workshop DIR] [--out DIR]

Writes <out>/survey.tsv (one row per mod folder) and <out>/items.tsv (one row per Workshop item) and prints totals.
The version folder is chosen with the rule of spec/data/mods-layout.md V1 (reference reader tests/oracle/misc/mod_ref.py);
the oracle run (tools/oracle/mods_load.py) reports the game's own choice and compare.py checks the two agree.
Standard library only.
"""
import argparse, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tests" / "oracle" / "misc"))
import mod_ref  # noqa: E402

DEFAULT_WORKSHOP = Path.home() / ".steam/steam/steamapps/workshop/content/108600"
DEFAULT_OUT = ROOT / ".local/golden/mods_load"
MODEL_SUFFIXES = {".fbx", ".x", ".obj", ".dae", ".glb", ".gltf"}
JAVA_SUFFIXES = {".class", ".jar"}
SOUND_SUFFIXES = {".ogg", ".wav", ".bank", ".mp3"}
COLUMNS = ["item", "folder", "mod_info_where", "id", "name", "require", "version_dirs", "chosen", "game_picks_note",
           "has_common", "root_mod_info", "vmin", "vmax", "lua_shared", "lua_client", "lua_server", "lua_other",
           "lua_unused_builds", "shaders", "models", "java", "maps", "scripts", "sounds", "textures", "tiles_packs",
           "total_files", "total_bytes"]


def lua_counts(base):
    out = {"shared": 0, "client": 0, "server": 0, "other": 0}
    lua = base / "media" / "lua"
    if not lua.is_dir():
        return out
    for f in lua.rglob("*"):
        if f.is_file() and f.suffix.lower() == ".lua":
            part = f.relative_to(lua).parts[0].lower()
            out[part if part in out else "other"] += 1
    return out


def feature_flags(base, flags):
    media = base / "media"
    for f in base.rglob("*"):
        if not f.is_file():
            continue
        rel = f.relative_to(base).as_posix().lower()
        suffix = f.suffix.lower()
        flags["total_files"] += 1
        flags["total_bytes"] += f.stat().st_size
        if rel.startswith("media/shaders/"):
            flags["shaders"] += 1
        if suffix in MODEL_SUFFIXES:
            flags["models"] += 1
        if suffix in JAVA_SUFFIXES:
            flags["java"] += 1
        if rel.startswith("media/maps/"):
            flags["maps"] += 1
        if rel.startswith("media/scripts/"):
            flags["scripts"] += 1
        if suffix in SOUND_SUFFIXES:
            flags["sounds"] += 1
        if rel.startswith("media/textures/") or rel.startswith("media/ui/"):
            flags["textures"] += 1
        if suffix in (".pack", ".tiles"):
            flags["tiles_packs"] += 1


def survey_mod(item, mod_dir):
    entries = sorted(p.name for p in mod_dir.iterdir())
    chosen = mod_ref.version_dir_name(mod_dir)
    build_dirs = [e for e in entries if (mod_dir / e).is_dir() and e != "common" and mod_mod_number(e) > 0]
    info_where = "none"
    for sub in (chosen, "common"):
        if (mod_dir / sub / "mod.info").exists():
            info_where = sub if sub != "common" else "common"
            break
    m = mod_ref.read_mod(mod_dir) if info_where != "none" else None
    row = {c: 0 for c in COLUMNS}
    row.update(id="", name="", require="", vmin="", vmax="", game_picks_note="")
    row.update(item=item, folder=mod_dir.name, mod_info_where=info_where, chosen=chosen,
               version_dirs=",".join(e for e in entries if (mod_dir / e).is_dir()),
               has_common=int((mod_dir / "common").is_dir()), root_mod_info=int((mod_dir / "mod.info").exists()))
    if m:
        row.update(id=m["id"], name=m["name"], require="|".join(m["require"] or []),
                   vmin=".".join(map(str, m["vmin"][:2])) if m["vmin"] else "", vmax=".".join(map(str, m["vmax"][:2])) if m["vmax"] else "")
    elif info_where != "none":
        row["id"] = "INVALID"
    shared = client = server = other = 0
    for sub in ("common", chosen):
        if (mod_dir / sub).is_dir():
            c = lua_counts(mod_dir / sub)
            shared += c["shared"]; client += c["client"]; server += c["server"]; other += c["other"]
            feature_flags(mod_dir / sub, row)
    unused = 0
    for e in entries:
        if (mod_dir / e).is_dir() and e not in ("common", chosen):
            unused += sum(lua_counts(mod_dir / e).values())
    row.update(lua_shared=shared, lua_client=client, lua_server=server, lua_other=other, lua_unused_builds=unused)
    row["game_picks_note"] = "no-numeric-folder" if not any(mod_ref.version_int(e) >= 42000 for e in entries) else ""
    return row


def mod_mod_number(name):
    return mod_ref.version_int(name)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--workshop", type=Path, default=DEFAULT_WORKSHOP)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    rows, items = [], []
    for item in sorted(p for p in args.workshop.iterdir() if p.is_dir()):
        mods_dir = item / "mods"
        folders = sorted(p for p in mods_dir.iterdir() if p.is_dir()) if mods_dir.is_dir() else []
        items.append({"item": item.name, "mod_folders": len(folders), "has_mods_dir": int(mods_dir.is_dir()),
                      "other_top": ",".join(sorted(p.name for p in item.iterdir() if p.name != "mods"))})
        for d in folders:
            rows.append(survey_mod(item.name, d))
    with (args.out / "survey.tsv").open("w") as f:
        f.write("\t".join(COLUMNS) + "\n")
        for r in rows:
            f.write("\t".join(str(r[c]).replace("\t", " ").replace("\n", " ") for c in COLUMNS) + "\n")
    with (args.out / "items.tsv").open("w") as f:
        f.write("item\tmod_folders\thas_mods_dir\tother_top\n")
        for i in items:
            f.write(f"{i['item']}\t{i['mod_folders']}\t{i['has_mods_dir']}\t{i['other_top']}\n")
    print(f"items {len(items)}, mod folders {len(rows)} -> {args.out}")


if __name__ == "__main__":
    main()
