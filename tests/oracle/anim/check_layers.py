#!/usr/bin/env python3
"""Data counts behind spec/render/clothing-layers.md (what is drawn where clothes overlap): the clothing item files' mask fields, the worn items by mesh kind,
the pairs of worn items whose cover overlaps, the default zombie outfit, and the share of a covered garment's picture that the cut removes.

    python3 tests/oracle/anim/check_layers.py

Reads the install (`media/clothing`, `media/scripts/generated/items`, `media/fileGuidTable.xml`, `media/textures`, the body-location Lua file as text, and the
location order of the oracle run `20261108T051828Z-0716f6` when its golden folder is present). Nothing is executed or written. The texel part needs PIL and numpy
and is skipped without them.
"""
import collections
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
DEFAULT_FOLDER = "media/textures/Body/Masks"
PROBE_RUN = ROOT / ".local" / "golden" / "explore" / "20261108T051828Z-0716f6" / "snapshots.jsonl"
PARTS = ["Head", "LeftArm", "LeftHand", "RightArm", "RightHand", "LeftLeg", "LeftFoot", "RightLeg", "RightFoot", "Dress", "Chest", "Waist", "Belt", "Crotch"]
HIDDEN_BY_JACKET = ("Chest", "Waist", "Belt", "LeftArm", "RightArm")


def read_clothing_files(media):
    files = {}
    for path in (media / "clothing" / "clothingItems").glob("*.xml"):
        text = path.read_text(errors="replace")
        one = lambda key: (re.findall(rf"<{key}>([^<]*)", text) or [None])[0]
        files[path.stem] = {
            "keys": set(re.findall(r"<(m_\w+|textureChoices)", text)),
            "male": (one("m_MaleModel") or "").strip(), "female": (one("m_FemaleModel") or "").strip(),
            "static": (one("m_Static") or "").strip().lower() == "true", "bone": (one("m_AttachBone") or "").strip(),
            "masks": [int(n) for n in re.findall(r"<m_Masks>(\d+)", text)],
            "folder": (one("m_MasksFolder") or DEFAULT_FOLDER).strip(), "has_folder": "<m_MasksFolder>" in text,
            "underlay": (one("m_UnderlayMasksFolder") or DEFAULT_FOLDER).strip(), "hat": (one("m_HatCategory") or "").strip(),
        }
    return files


def read_worn_items(media, files):
    """Script items with a BodyLocation or CanBeEquipped key whose ClothingItem names a file: {item: (location, file name)}."""
    worn = {}
    for path in (media / "scripts" / "generated" / "items").glob("*.txt"):
        for m in re.finditer(r"\n    item (\w+)\s*\{(.*?)\n    \}", path.read_text(errors="replace"), re.S):
            body = m.group(2)
            kv = {a: b.strip() for a, b in re.findall(r"\n\s+(\w+)\s*=\s*([^,\n]*),", body)}
            location = kv.get("BodyLocation") or kv.get("CanBeEquipped")
            if location and kv.get("ClothingItem") in files:
                worn[m.group(1)] = (location, kv["ClothingItem"])
    return worn


def has_mesh(f):
    return bool(f["male"] or f["female"])


def is_skinned(f):
    return has_mesh(f) and not f["static"] and not f["bone"]


def folder_kind(f):
    if f["folder"].lower() == "none":
        return "none"
    if "Clothes/Hat/Masks" in f["folder"]:
        return "hat"
    return "default" if not f["has_folder"] or f["folder"] == DEFAULT_FOLDER else "own"


def data_counts(media):
    files = read_clothing_files(media)
    worn = read_worn_items(media, files)
    keys = collections.Counter(k for f in files.values() for k in f["keys"])
    print(f"clothing files {len(files)}; files with m_Masks {sum(1 for f in files.values() if f['masks'])} ({sum(len(f['masks']) for f in files.values())} entries), "
          f"m_MasksFolder {keys['m_MasksFolder']}, m_UnderlayMasksFolder {keys['m_UnderlayMasksFolder']}, m_HatCategory {keys['m_HatCategory']}, m_Static {keys['m_Static']}, "
          f"m_AttachBone {keys['m_AttachBone']}")
    print("hat categories", dict(collections.Counter(f["hat"] for f in files.values() if f["hat"])))
    items = list(worn.values())
    print(f"worn items joined to a file {len(items)}; mesh {sum(has_mesh(files[c]) for _, c in items)} (skinned {sum(is_skinned(files[c]) for _, c in items)}, "
          f"static or bone {sum(has_mesh(files[c]) and not is_skinned(files[c]) for _, c in items)}), texture-only {sum(not has_mesh(files[c]) for _, c in items)}")
    print("own folder kind of mesh items", dict(collections.Counter(folder_kind(files[c]) for _, c in items if has_mesh(files[c]))),
          "of texture-only", dict(collections.Counter(folder_kind(files[c]) for _, c in items if not has_mesh(files[c]))))
    hiders = [files[c] for _, c in items if files[c]["masks"]]
    print(f"items with a mask list {len(hiders)}; underlay folder not the default {sum(f['underlay'] != DEFAULT_FOLDER for f in hiders)}; "
          f"mask folder different from the underlay folder {sum((f['folder'] if f['has_folder'] else DEFAULT_FOLDER) != f['underlay'] for f in hiders)}")
    print("items whose folder is none and which list masks", [(n, files[c]["masks"]) for n, (_, c) in worn.items() if folder_kind(files[c]) == "none" and files[c]["masks"]])
    print("mask part numbers used by worn items", dict(sorted(collections.Counter(p for f in hiders for p in set(f["masks"])).items())))
    return files, worn


def location_matrix(media):
    """The location order, exclusion and hide pairs of the Lua file, named by the ids of the oracle run's location list. None without the run."""
    if not PROBE_RUN.exists():
        return None
    ids = None
    for line in PROBE_RUN.read_text().splitlines():
        text = json.loads(line).get("text", "")
        if text.startswith("ids "):
            ids = text[4:].split(",")
    lua = (media / "lua" / "shared" / "NPCs" / "BodyLocations.lua").read_text(errors="replace")
    names = dict(zip(re.findall(r"^group:getOrCreateLocation\(ItemBodyLocation\.(\w+)\)", lua, re.M), ids))
    pairs = lambda call: re.findall(rf"^group:{call}\(ItemBodyLocation\.(\w+),\s*ItemBodyLocation\.(\w+)\)", lua, re.M)
    exclusive = {(names[a], names[b]) for a, b in pairs("setExclusive")} | {(names[b], names[a]) for a, b in pairs("setExclusive")}
    hide = {(names[a], names[b]) for a, b in pairs("setHideModel")}
    return {n: i for i, n in enumerate(ids)}, exclusive, hide


def overlap_pairs(files, worn, matrix):
    order, exclusive, hide = matrix
    by_location = collections.defaultdict(list)
    for name, (location, file) in worn.items():
        by_location[location].append(files[file])
    classes = collections.Counter()
    for a, items_a in by_location.items():
        for b, items_b in by_location.items():
            if order[a] >= order[b] or (a, b) in exclusive:
                continue
            for inner in items_a:
                for outer in items_b:
                    if not outer["masks"]:
                        continue
                    if (b, a) in hide:
                        classes["inner item model hidden by the outer item's location"] += 1
                    elif is_skinned(inner):
                        classes["inner skinned mesh, texture cut by the outer item's masks"] += 1
                    elif has_mesh(inner):
                        classes["inner static mesh"] += 1
                    else:
                        classes["inner texture-only layer"] += 1
    print("pairs (inner item, outer item with a mask list) the stock lets be worn together:", dict(classes))
    print(f"hidden locations {len({b for _, b in hide})}, hide pairs {len(hide)}, ordered exclusive pairs {len(exclusive)}")


def default_zombie(media, files, worn):
    guids = {m.group(2): m.group(1).split("/")[-1].replace(".xml", "")
             for m in re.finditer(r"<files>\s*<path>([^<]*)</path>\s*<guid>([^<]*)</guid>", (media / "fileGuidTable.xml").read_text(errors="replace"))}
    location_of = {file: location for _, (location, file) in worn.items()}
    text = (media / "clothing" / "clothing.xml").read_text(errors="replace")
    for tag in ("m_MaleOutfits", "m_FemaleOutfits"):
        for m in re.finditer(rf"<{tag}>(.*?)</{tag}>", text, re.S):
            if "<m_Name>Generic01<" not in m.group(1):
                continue
            print(f"outfit Generic01 ({tag}):")
            for entry in re.finditer(r"<m_items>(.*?)</m_items>", m.group(1), re.S):
                body = entry.group(1)
                probability = (re.search(r"<probability>([^<]*)", body) or [None, "1"])[1]
                names = [guids.get(g) for g in re.findall(r"<itemGUID>([^<]*)", body)]
                kinds = {n: ("mesh" if has_mesh(files[n]) else "texture") for n in names if n in files}
                print(f"  probability {probability}: {len(names)} choices, location {location_of.get(names[0])}, {sorted(set(kinds.values()))}, e.g. {names[0]}")


def covered_picture(media, files):
    try:
        import numpy as np
        from PIL import Image
    except ImportError:
        print("texel part skipped (no PIL or numpy)")
        return

    def alpha(path):
        current = media / "textures"
        for part in path.split("/"):
            hit = next((p for p in current.iterdir() if p.name.lower() in (part.lower(), part.lower() + ".png")), None)
            if hit is None:
                return None
            current = hit
        return np.array(Image.open(current).convert("RGBA"))[:, :, 3] / 255.0

    union = np.zeros((256, 256))
    for part in (p for p in PARTS if p not in HIDDEN_BY_JACKET):
        picture = alpha(f"Clothes/Jacket/Masks/{part}.png")
        if picture is not None:
            union = np.maximum(union, picture)
    for item in ("Jumper_VNeck", "Jumper_PoloNeck", "Trousers_Denim"):
        texture = alpha(files[item] and re.findall(r"<textureChoices>([^<]*)", (media / "clothing" / "clothingItems" / f"{item}.xml").read_text(errors="replace"))[0].replace("\\", "/"))
        opaque = texture > 0.5
        print(f"{item} under Jacket_WhiteTINT (parts hidden: {', '.join(HIDDEN_BY_JACKET)}; mask pictures of its underlay folder): opaque texels {int(opaque.sum())}, "
              f"kept {int((opaque & (union > 0.5)).sum())}, removed {int((opaque & (union <= 0.5)).sum())}")


def main():
    media = r.install_media()
    files, worn = data_counts(media)
    matrix = location_matrix(media)
    if matrix:
        overlap_pairs(files, worn, matrix)
    default_zombie(media, files, worn)
    covered_picture(media, files)


if __name__ == "__main__":
    main()
