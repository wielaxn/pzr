#!/usr/bin/env python3
"""Checks every rule of spec/data/misc-formats.md that can be tested against the stock install files.
usage: check_misc.py [--media DIR]   (default .local/oracle-install/media). Prints one line per check and a
total; exit status 1 when any check fails. Python 3 standard library only. Reads game files as data only.
"""
import os, re, sys, struct, xml.etree.ElementTree as ET
from pathlib import Path

MEDIA = Path(sys.argv[sys.argv.index("--media") + 1]) if "--media" in sys.argv else \
    Path(__file__).resolve().parents[3] / ".local/oracle-install/media"
fails = 0


def report(name, ok, detail=""):
    global fails
    print(("ok   " if ok else "FAIL ") + name + (": " + detail if detail else ""))
    if not ok:
        fails += 1


# ---------------------------------------------------------------- 1 bullet tracer effects
F001 = struct.unpack("<f", struct.pack("<f", 0.01))[0]  # the lower bound 0.01 is a 32-bit number
TRACER_KEYS = [  # name, min, max (section 1 of the spec)
    ("ProjectileRed", 0, 1), ("ProjectileGreen", 0, 1), ("ProjectileBlue", 0, 1), ("ProjectileAlpha", 0, 1),
    ("ProjectileLength", F001, 1), ("ProjectileStartThickness", F001, 5), ("ProjectileEndThickness", F001, 5),
    ("ProjectileFadeRate", 0, 1),
    ("ProjectileTrailRed", 0, 1), ("ProjectileTrailGreen", 0, 1), ("ProjectileTrailBlue", 0, 1),
    ("ProjectileTrailAlpha", 0, 1), ("ProjectileTrailLength", F001, 5), ("ProjectileTrailStartThickness", F001, 5),
    ("ProjectileTrailEndThickness", F001, 5),
    ("ProjectilePathRed", 0, 1), ("ProjectilePathGreen", 0, 1), ("ProjectilePathBlue", 0, 1),
    ("ProjectilePathAlpha", 0, 1), ("ProjectilePathStartThickness", F001, 5), ("ProjectilePathEndThickness", F001, 5),
    ("ProjectilePathFadeRate", 0, 2), ("ProjectilePathTime", 0, 10), ("ProjectileSpeed", 1, 4000)]


def check_tracers():
    files = sorted((MEDIA / "effects").glob("bullet_tracer_effect_*.txt"))
    report("tracer: file count", len(files) == 8, str(len(files)))
    bad = []
    for f in files:
        lines = f.read_text().splitlines()
        if lines[0] != "Version=1":
            bad.append((f.name, "version line"))
        body = [l for l in lines[1:] if l.strip()]
        keys = [l.split("=", 1)[0] for l in body if not l.startswith("#")]
        if keys != [k for k, _, _ in TRACER_KEYS]:
            bad.append((f.name, "keys or order"))
            continue
        for i, l in enumerate(body):
            if l.startswith("#"):
                nxt = body[i + 1]
                if l[2:] != nxt.split("=", 1)[1]:
                    bad.append((f.name, "comment text differs from value", nxt))
            else:
                k, v = l.split("=", 1)
                lo, hi = {n: (a, b) for n, a, b in TRACER_KEYS}[k]
                if not (lo <= float(v) <= hi):
                    bad.append((f.name, "range", k, v))
    report("tracer: keys, order, ranges, comment = value", not bad, str(bad[:3]))
    names = sorted(f.name[len("bullet_tracer_effect_"):-4] for f in files)
    report("tracer: ammo names", names == ["base_bullets_223", "base_bullets_308", "base_bullets_38", "base_bullets_44",
                                           "base_bullets_45", "base_bullets_556", "base_bullets_9mm", "base_shotgun_shells"], str(names))


# ---------------------------------------------------------------- 2 sprite padding
def check_padding():
    root = ET.parse(MEDIA / "SpritePaddingSettings.xml").getroot()
    ok = root.tag == "FloorShaperDeDiamondSettings" and [c.tag for c in root] == [
        "MaxZoomedInLevel", "IsoPadding", "FloorDeDiamond", "AttachedSprites"]
    for grp, keys in (("IsoPadding", ["borderThickness", "uvFraction"]),
                      ("FloorDeDiamond", ["borderThicknessUp", "borderThicknessDown", "borderThicknessLR", "uvFraction"]),
                      ("AttachedSprites", ["borderThicknessUp", "borderThicknessDown", "borderThicknessLR", "uvFraction"])):
        g = root.find(grp)
        ok &= [c.tag for c in g] == ["ZoomedIn", "NotZoomed", "ZoomedOut"]
        for z in g:
            ok &= [c.tag for c in z] == keys
            for c in z:
                float(c.text)
    report("sprite padding: element structure, all numbers parse", ok)


# ---------------------------------------------------------------- 3 workshop tags, items.xml, profanity lists
def check_small():
    tags = [l.strip() for l in (MEDIA / "WorkshopTags.txt").read_text().splitlines() if l.strip()]
    report("workshop tags: 31 distinct non-empty lines", len(tags) == 31 == len(set(tags)), str(len(tags)))
    root = ET.parse(MEDIA / "items/items.xml").getroot()
    items = list(root)
    ok = root.tag == "itemManager" and len(items) == 14 and all(
        [c.tag for c in i] == ["m_Model", "m_Texture", "m_TwoHanded", "m_WeaponType"] and i.tag == "m_Items"
        and i.find("m_TwoHanded").text in ("true", "false") for i in items)
    report("items.xml: itemManager with 14 m_Items of four fields", ok)
    d = MEDIA / "profanity"
    counts = {f.name: len(f.read_text().splitlines()) for f in (d / "locales").glob("*.txt")}
    report("profanity: list sizes", counts["blacklist_EN.txt"] == 347 and counts["blacklist_contains_EN.txt"] == 34
           and counts["whitelist_EN.txt"] == 8 and all(counts[f"{k}_{c}.txt"] == 1 for k in ("blacklist", "blacklist_contains", "whitelist")
                                                       for c in ("CHIN", "GER")), str(counts))
    words = (d / "Dictionary.txt").read_text().split("\n")
    report("profanity: dictionary is one lowercase word per line (60387 lines)", len(words) - 1 == 60387 and all(
        re.fullmatch(r"[a-z]+", w) for w in words[:-1] if w), "")
    rep = (d / "replacements.txt").read_text().splitlines()
    report("profanity: replacements are key=values lines", all(re.fullmatch(r".+=[^=]+", l) for l in rep), str(len(rep)))
    be = (d / "locales/blacklist_EN.txt").read_text().splitlines()
    report("profanity: black list lines are lower case words, no blanks", all(re.fullmatch(r"[a-z0-9 .*'-]+", l) for l in be))


# ---------------------------------------------------------------- 4 game controller database
def check_gamepad():
    lines = (MEDIA / "gamecontrollerdb.txt").read_text().splitlines()
    maps = [l for l in lines if l and not l.startswith("#")]
    pat = re.compile(r"^(?:[0-9a-f]{32}|xinput),[^,]*,(?:[^,:]+:[^,]*,)*$")
    platforms = {}
    bad = 0
    for m in maps:
        if not pat.match(m):
            bad += 1
        p = re.search(r",platform:([A-Za-z ]+),$", m)
        platforms[p.group(1) if p else None] = platforms.get(p.group(1) if p else None, 0) + 1
    report("gamecontrollerdb: all mapping lines are guid,name,key:value,... ", bad == 0, f"{len(maps)} lines {platforms}")


# ---------------------------------------------------------------- 5 fonts
UIFONTS = ["Small", "Medium", "Large", "Massive", "MainMenu1", "MainMenu2", "Cred1", "Cred2", "NewSmall", "NewMedium",
           "NewLarge", "Code", "CodeSmall", "CodeMedium", "CodeLarge", "MediumNew", "AutoNormSmall", "AutoNormMedium",
           "AutoNormLarge", "Dialogue", "Intro", "Handwritten", "DebugConsole", "Title", "SdfRegular", "SdfBold",
           "SdfItalic", "SdfBoldItalic", "SdfOldRegular", "SdfOldBold", "SdfOldItalic", "SdfOldBoldItalic",
           "SdfRobertoSans", "SdfCaveat"]


def read_fonts_file(path):
    text = re.sub(r"/\*.*?\*/", "", path.read_text(), flags=re.S)
    text = "".join(l.split("//")[0] for l in text.splitlines())
    version = re.match(r"\s*VERSION\s*=\s*(\d+)\s*,", text)
    blocks = re.findall(r"font\s+(\S+)\s*\{(.*?)\}", text, flags=re.S)
    out = {}
    for fid, body in blocks:
        d = {}
        for k, v in re.findall(r"(\w+)\s*=\s*([^,}]*)", body):
            d[k] = v.strip()
        out[fid] = d
    return int(version.group(1)) if version else None, out


def resolve(lang, size, name):
    rel = lambda p: (MEDIA / p).exists()
    cands = []
    if size:
        cands.append(f"fonts/{lang}/{size}/{name}")
    cands.append(f"fonts/{lang}/{name}")
    if lang != "EN":
        if size:
            cands.append(f"fonts/EN/{size}/{name}")
        cands.append(f"fonts/EN/{name}")
    cands.append(f"fonts/{name}")
    cands.append(name)
    for c in cands:
        if rel(c):
            return c
    return None


def check_fonts():
    langs = sorted(p.name for p in (MEDIA / "fonts").iterdir() if p.is_dir())
    report("fonts: language folders", langs == ["CH", "CN", "EN", "JP", "KO", "PL", "RU", "TH"], str(langs))
    bad, total, ids_all = [], 0, set()
    files = {l: (MEDIA / f"fonts/{l}/fonts.txt") for l in langs}
    files["EN-dyslexic"] = MEDIA / "fonts/EN/fontsDyslexic.txt"
    base_ver, base = read_fonts_file(MEDIA / "fonts/EN/fonts.txt")
    for l, f in files.items():
        v, fonts = read_fonts_file(f)
        if v != 1:
            bad.append((l, "version"))
        for fid, d in fonts.items():
            ids_all.add(fid)
            if fid not in UIFONTS or "fnt" not in d or not set(d) <= {"fnt", "img", "type"}:
                bad.append((l, fid, d))
            if d.get("type") not in (None, "sdf"):
                bad.append((l, fid, "type"))
    report("fonts: every fonts file has VERSION = 1, known font ids, keys fnt/img/type", not bad, str(bad[:3]))
    report("fonts: EN fonts.txt defines all %d UIFont values except the five set otherwise" % len(UIFONTS),
           set(UIFONTS) - set(base) == {"MediumNew", "AutoNormSmall", "AutoNormMedium", "AutoNormLarge", "DebugConsole"},
           str(sorted(set(UIFONTS) - set(base))))
    unresolved, missing_img = [], set()
    for l in langs:
        _, own = read_fonts_file(MEDIA / f"fonts/{l}/fonts.txt")
        merged = dict(base)
        merged.update(own)
        for fid, d in merged.items():
            for size in (None, "1x", "2x", "3x", "4x"):
                if resolve(l, size, d["fnt"]) is None:
                    unresolved.append((l, fid, size, d["fnt"]))
                if "img" in d and resolve(l, size, d["img"]) is None:
                    missing_img.add(d["img"])
    report("fonts: every .fnt file named resolves under the search order (all languages, all sizes)", not unresolved,
           f"{unresolved[:3]}; images named but found nowhere (tolerated): {sorted(missing_img)}")
    # .fnt grammar
    fnts = sorted(p for p in MEDIA.rglob("*.fnt") if "font" not in p.relative_to(MEDIA).parts[:1])  # media/font/ is unused
    bad = []
    nchars = 0
    for f in fnts:
        lines = f.read_text(errors="replace").splitlines()
        if not (lines[0].startswith("info") and lines[1].startswith("common")):
            bad.append((str(f), "head"))
            continue
        for l in lines[2:]:
            if l.startswith("page"):
                t = re.split(r"[ =]+", l.strip())
                if t[0] != "page" or t[1] != "id" or t[3] != "file":
                    bad.append((str(f), l[:40]))
            elif l.startswith("chars c") or l.startswith("kernings c"):
                pass
            elif l.startswith("char"):
                t = [x for x in re.split(r"[ =]+", l.strip()) if x]
                names = t[1::2]
                vals = t[2::2]
                if t[0] != "char" or names[:9] != ["id", "x", "y", "width", "height", "xoffset", "yoffset", "xadvance", "page"] or \
                        not all(re.fullmatch(r"-?\d+", v) for v in vals[:9]) or int(vals[0]) < 0:
                    bad.append((str(f), l[:50]))
                nchars += 1
            elif l.startswith("kerning"):
                t = [x for x in re.split(r"[ =]+", l.strip()) if x]
                if t[0] != "kerning" or t[1::2] != ["first", "second", "amount"]:
                    bad.append((str(f), l[:50]))
    report("fonts: every .fnt file follows the text grammar of the spec", not bad, f"{len(fnts)} files {nchars} chars {bad[:2]}")


# ---------------------------------------------------------------- 6 legacy text meshes and animations
def parse_text_mesh(path, static):
    """Reader written from the spec grammar; returns a summary tuple or raises."""
    raw = [l for l in path.read_text().split("\n")]
    lines = [l for l in raw if not l.startswith("#")]
    p = 0
    p += 2  # version, model name
    count = int(lines[p]); p += 1
    has_tangent = any("Tangent" in l for l in lines[p:p + 1 + 2 * count + 1])
    p += 1 + 2 * count  # stride size and (offset, type) pairs
    nv = int(lines[p]); p += 1
    per_vertex = 1 + 1 + (1 if has_tangent else 0) + 1 + (0 if static else 2)
    for _ in range(nv):
        for k in range(per_vertex):
            [float(x) for x in lines[p + k].split(",")]
        p += per_vertex
    nf = int(lines[p]); p += 1
    for _ in range(nf):
        [int(x) for x in lines[p].split(",")]; p += 1
    if static:
        return nv, nf, 0, 0
    nb = int(lines[p]); p += 1
    for _ in range(nb):
        int(lines[p]); int(lines[p + 1]); p += 3
    for _ in range(3):  # bind pose, inverse bind pose, skin offsets
        for _ in range(nb):
            int(lines[p])
            for r in range(1, 5):
                [float(x) for x in lines[p + r].split(",")]
            p += 5
    na = int(lines[p]); p += 1
    anims = 0
    while p < len(lines) and lines[p].strip():
        p += 1  # name
        float(lines[p]); p += 1
        nfr = int(lines[p]); p += 1
        for _ in range(nfr):
            int(lines[p]); p += 2
            float(lines[p]); p += 1
            assert len(lines[p].split(",")) == 3 and len(lines[p + 1].split(",")) == 4
            p += 2
        anims += 1
    assert anims == na, (anims, na)
    return nv, nf, nb, anims


def check_meshes():
    ok = bad = 0
    msgs = []
    for f in sorted((MEDIA / "models").glob("*.txt")):
        head = f.read_text().split("\n", 1)[0]
        try:
            parse_text_mesh(f, static=head == "# Project Zomboid Mesh")
            ok += 1
        except Exception as e:
            bad += 1; msgs.append((f.name, repr(e)))
    report("legacy text meshes (models/*.txt): all parse under the grammar", bad == 0, f"{ok} ok {msgs[:2]}")
    ok = bad = 0
    msgs = []
    files = list((MEDIA / "animsold").glob("*.txt")) + [MEDIA / "Bob_Sprint.txt"]
    for f in sorted(files):
        try:
            parse_text_mesh(f, static=False)
            ok += 1
        except Exception as e:
            bad += 1; msgs.append((f.name, repr(e)))
    report("old animations (animsold/*.txt, Bob_Sprint.txt): all parse as animated meshes", bad == 0, f"{ok} ok {msgs[:2]}")


# ---------------------------------------------------------------- 7 shaders
def check_shaders():
    d = MEDIA / "shaders"
    verts = {p.stem for p in d.glob("*.vert")}
    frags = {p.stem for p in d.glob("*.frag")}
    inc_ok, incs = True, 0
    for p in list(d.glob("*.vert")) + list(d.glob("*.frag")) + list((d / "util").glob("*.h")) + list(d.glob("*.h")):
        for l in p.read_text(errors="replace").splitlines():
            l = l.strip()
            if l.startswith("#include "):
                m = re.fullmatch(r'#include "([^"]+)"', l)
                if not m:
                    inc_ok = False
                    continue
                parent = os.path.relpath(p.parent, d)
                parent = "" if parent == "." else parent
                path = os.path.normpath(os.path.join(parent, m.group(1).strip().lower().replace("\\", "/"))) + ".h"
                incs += 1
                # includes are lower-cased by the loader, so the file must exist under the lower-cased name
                found = [q for q in d.rglob("*.h") if q.relative_to(d).as_posix().lower() == path.lower()]
                if len(found) != 1:
                    inc_ok = False
                    print("   include", p.name, m.group(1), "->", path, "found as", [str(f.relative_to(d)) for f in found])
    report("shaders: every #include is quoted, resolves, ignoring case, to exactly one existing .h", inc_ok, f"{incs} includes")
    versions = {}
    for p in list(d.glob("*.vert")) + list(d.glob("*.frag")):
        m = re.search(r"^\s*#version\s+(\d+)", p.read_text(errors="replace"), flags=re.M)
        versions[m.group(1) if m else None] = versions.get(m.group(1) if m else None, 0) + 1
    report("shaders: files and versions", True, f"{len(verts)} vert {len(frags)} frag versions {versions}")


# ---------------------------------------------------------------- 8 inventory of unread data
def check_inventory():
    n = lambda pat, base: len(list((MEDIA / base).rglob(pat)))
    report("inventory counts", True,
           f"sound ogg {n('*.ogg','sound')} wav {n('*.wav','sound')} sfk {n('*.sfk','sound')} bank {n('*.bank','sound/banks')}; "
           f"music ogg {n('*.ogg','music')}; videos bik {n('*.bik','videos')} bk2 {n('*.bk2','videos')}; "
           f"animsold {n('*.txt','animsold')}; models txt {n('*.txt','models')}; launcher files {len(list((MEDIA/'launcher').iterdir()))}")
    with open(MEDIA / "binary.dat", "rb") as f:
        count, = struct.unpack("<I", f.read(4))
        offs = struct.unpack("<%dQ" % count, f.read(8 * count))
        ok = count == 30 and offs[0] == 4 + 8 * count and list(offs) == sorted(offs)
        magic = []
        for o in offs:
            f.seek(o); magic.append(f.read(4))
    report("binary.dat: u32 count, u64 offsets, every entry starts OggS", ok and all(m == b"OggS" for m in magic), f"{count} entries")


if __name__ == "__main__":
    for fn in (check_tracers, check_padding, check_small, check_gamepad, check_fonts, check_meshes, check_shaders, check_inventory):
        try:
            fn()
        except Exception as e:  # a checker bug must not hide as a pass
            report(fn.__name__, False, repr(e))
    print("failures:", fails)
    sys.exit(1 if fails else 0)
