#!/usr/bin/env python3
"""Counts of the install's character-model assets that the specs of spec/render/models-*.md state (materials MM1, MM4 to MM6; assembly MA3).

    python3 tests/oracle/anim/check_assets.py

Reads media/clothing/clothingItems, media/textures/Body, BloodTextures, HoleTextures, patches, media/hairStyles, the shaders folder and the body-location
Lua file (counted as text, nothing executed). Exit status 1 when a file the specs name is missing.
"""
import collections
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "oracle"))
import pzmodel_read as r  # noqa: E402


def main():
    media = r.install_media()
    bad = 0
    body = media / "textures" / "Body"
    want = [f"MaleBody0{i}" for i in range(1, 6)] + [f"FemaleBody0{i}" for i in range(1, 6)] + [f"MaleBody0{i}a" for i in range(1, 6)]
    for sex in "MF":
        for i in range(1, 5):
            want += [f"{sex}_ZedBody0{i}_level{l}" for l in (1, 2, 3)]
    want += ["SkeletonBurned", "Skeleton", "SkeletonMuscle"]
    missing = [n for n in want if not (body / f"{n}.png").exists()]
    print(f"body skins wanted {len(want)} missing {missing}")
    bad += bool(missing)
    masks = sorted(p.stem for p in (body / "Masks").glob("*.png"))
    print(f"body masks ({len(masks)}): {' '.join(masks)}")
    blood = sorted(p.stem for p in (media / "textures" / "BloodTextures").glob("BloodMask*.png"))
    holes = sorted(p.stem for p in (media / "textures" / "HoleTextures").glob("*.png"))
    patches = sorted(p.stem for p in (media / "textures" / "patches").glob("*.png"))
    print(f"blood masks {len(blood)} hole masks {len(holes)} patch masks {len(patches)}")
    bad += len(blood) != 18 or len(holes) < 18
    tags, attach, static, masks_used, folders = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter()
    n = 0
    for p in (media / "clothing" / "clothingItems").glob("*.xml"):
        t = p.read_text(errors="replace")
        n += 1
        for m in re.finditer(r"<(m_\w+|textureChoices)", t):
            tags[m.group(1)] += 1
        for m in re.finditer(r"<m_AttachBone>([^<]*)", t):
            attach[m.group(1)] += 1
        for m in re.finditer(r"<m_Static>([^<]*)", t):
            static[m.group(1)] += 1
        for m in re.finditer(r"<m_Masks>(\d+)", t):
            masks_used[int(m.group(1))] += 1
        for m in re.finditer(r"<m_MasksFolder>([^<]*)", t):
            folders[m.group(1)] += 1
    print(f"clothing items {n}; static {dict(static)}; attach bones {dict(attach.most_common(12))}")
    print(f"m_Masks values used {dict(sorted(masks_used.items()))} (all within 0..15: {max(masks_used) <= 15})")
    print(f"mask folders {dict(folders.most_common(6))}")
    bl = (media / "lua" / "shared" / "NPCs" / "BodyLocations.lua").read_text(errors="replace")
    print("body locations", len(re.findall(r"getOrCreateLocation", bl)), "hide pairs", len(re.findall(r"^group:setHideModel", bl, flags=re.M)),
          "alt pairs", len(re.findall(r"^group:setAltModel", bl, flags=re.M)), "exclusive pairs", len(re.findall(r"setExclusive", bl)))
    sh = sorted(p.name for p in (media / "shaders").glob("*.vert")) + sorted(p.name for p in (media / "shaders").glob("*.frag"))
    for name in ("basicEffect.vert", "basicEffect.frag", "basicEffect_static.vert", "vehicle.frag", "vehiclewheel.frag", "animalEffect.frag", "outline.frag",
                 "overlayMask.frag", "dirtMask.frag", "bodyMask.frag", "hueChange.frag"):
        bad += name not in sh
    print(f"shader files {len(sh)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
