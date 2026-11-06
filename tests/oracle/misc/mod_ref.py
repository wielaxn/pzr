#!/usr/bin/env python3
"""Reference reader of the mod rules in spec/data/mods-layout.md (written from the spec) and a checker that
compares it with the probe output of experiments M1/M2 (probes_mods.lua).

usage: mod_ref.py check MODS_DIR SNAPSHOTS.jsonl [--order a,b,c  (default: MODS_DIR/order.txt)] [--skip id,id] [--dup id=dir,...]  (--dup: the directory the OS listed first for a repeated id)
       MODS_DIR is the folder written by mods_gen.py (the mods as the game found them under mods/);
       --order is the Mods= list after pzr_oracle (the order mods_gen.py printed).
Python 3 standard library only.
"""
import json, re, sys
from pathlib import Path

GAME = (42, 22)
MIN_VERSION = 42000
INDIE_URLS = ("https://steamcommunity.com", "https://projectzomboid.com", "https://theindiestone.com", "https://pzwiki.net")


def version_int(name):
    parts = name.split(".")
    def num(s):
        m = re.fullmatch(r"[+-]?\d+", s)
        return int(s) if m else 0
    if len(parts) == 1:
        return num(parts[0]) * 1000
    return num(parts[0]) * 1000 + min(num(parts[1]), 999)


def version_dir_name(mod_dir):
    best, name = MIN_VERSION, "42.0"
    for n in sorted(p.name for p in mod_dir.iterdir()):  # ties: the last one the OS lists wins (order not defined)
        v = version_int(n)
        if best <= v <= GAME[0] * 1000 + GAME[1]:
            name, best = n, v
    return name


def parse_game_version(s):
    m = re.fullmatch(r"([0-9]+)\.([0-9]+)(.*)", s, flags=re.S)
    if not m:
        raise ValueError(s)
    major, minor = int(m.group(1)), int(m.group(2))
    if minor > 999:
        raise ValueError(s)
    return (major, minor, m.group(3))


def split_list(v):
    """Cut at commas like a text split: empty pieces at the end are dropped ("a," and "a,," give a; "," gives nothing),
    an empty value gives one empty piece, empty and blank pieces elsewhere stay (experiment M7, spec/mods/load-rules.md R1)."""
    pieces = v.replace("\\", "").split(",")
    while len(pieces) > 1 and pieces[-1] == "":
        pieces.pop()
    if pieces == [""] and "," in v:
        return []
    return pieces


def read_mod(mod_dir):
    """Returns the mod's fields, or None when the mod is invalid or has no mod.info in its chosen folders."""
    vdir = mod_dir / version_dir_name(mod_dir)
    cdir = mod_dir / "common"
    info = vdir / "mod.info"
    if not info.exists():
        info = cdir / "mod.info"
        if not info.exists():
            return None
    m = dict(dir=mod_dir.name, id="undefined_id", name="Unnamed Mod", desc="", author="", modversion="", url="", category="",
             icon="", posters=[], require=None, incompatible=None, after=None, before=None, packs=0, tiledefs=0,
             vmin=None, vmax=None, version_dir=vdir.name)
    for line in info.read_bytes().decode("utf-8", errors="replace").splitlines():
        if "name=" in line:
            v = line.replace("name=", "")
            if v.strip():
                m["name"] = v
        elif "poster=" in line:
            t = line.replace("poster=", "")
            if t.strip():
                m["posters"].append((vdir.name if (vdir / t).exists() else "common") + "/" + t)
        elif "description=" in line:
            m["desc"] += line.replace("description=", "")
        elif "require=" in line:
            m["require"] = split_list(line.replace("require=", ""))
        elif "incompatible=" in line:
            m["incompatible"] = split_list(line.replace("incompatible=", ""))
        elif "loadModAfter=" in line:
            m["after"] = split_list(line.replace("loadModAfter=", ""))
        elif "loadModBefore=" in line:
            m["before"] = split_list(line.replace("loadModBefore=", ""))
        elif line.startswith("id="):
            v = line.replace("id=", "").strip()
            if v:
                m["id"] = v
        elif "author=" in line:
            m["author"] = line.replace("author=", "")
        elif "modversion=" in line:
            m["modversion"] = line.replace("modversion=", "")
        elif "icon=" in line:
            t = line.replace("icon=", "")
            if t.strip():
                m["icon"] = (vdir.name if (vdir / t).exists() else "common") + "/" + t
        elif "category=" in line:
            m["category"] = line.replace("category=", "")
        elif "url=" in line:
            u = line.replace("url=", "")
            if any(u == b or u.startswith(b + "/") for b in INDIE_URLS):
                m["url"] = u
        elif "pack=" in line:
            p = line.replace("pack=", "").strip()
            if not p:
                return None
            i = p.find("type=")
            if i != -1 and p.find(" ") == -1:
                return None  # substring(0, -1) fails
            m["packs"] += 1
        elif "tiledef=" in line:
            ss = line.replace("tiledef=", "").strip().split()
            if len(ss) != 2 or not re.fullmatch(r"[+-]?\d+", ss[1]) or not 100 <= int(ss[1]) <= 8189:
                return None
            m["tiledefs"] += 1
        elif line.startswith("versionMax="):
            v = line.replace("versionMax=", "").strip()
            if v:
                try:
                    m["vmax"] = parse_game_version(v)
                except ValueError:
                    return None
        elif line.startswith("versionMin="):
            v = line.replace("versionMin=", "").strip()
            if v:
                try:
                    m["vmin"] = parse_game_version(v)
                except ValueError:
                    return None
    # translation file Mod.json: name and description, common folder first then version folder (EN only here)
    temp = {}
    for d in (cdir, vdir):
        f = d / "media/lua/shared/Translate/EN/Mod.json"
        if f.exists():
            try:
                j = json.loads(f.read_text())
            except ValueError:
                return None
            for k, v in j.items():
                if k not in temp or v != "":
                    temp[k] = v
    m["name"] = temp.get("name", m["name"])
    m["desc"] = temp.get("description", m["desc"])
    return m


def gv_int(v):
    return v[0] * 1000 + v[1]


def available_self(m):
    cur = GAME[0] * 1000 + GAME[1]
    if m["vmin"] and gv_int(m["vmin"]) > cur:
        return False
    if m["vmax"] and gv_int(m["vmax"]) < cur:
        return False
    return True


class World:
    def __init__(self, root, skip=(), dup=None):
        dup = dup or {}
        self.mods = {}  # id -> mod, first directory wins (the OS order is not defined: duplicates are skipped by the caller)
        self.by_dir = {}
        for d in sorted(p for p in Path(root).iterdir() if p.is_dir()):
            if d.name.lower() == "examplemod":
                continue
            ok = (d / "common/mod.info").exists() or (d / version_dir_name(d) / "mod.info").exists()
            if not ok:
                continue
            m = read_mod(d)
            self.by_dir[d.name] = m
            if m and m["id"] not in skip and (m["id"] not in self.mods or dup.get(m["id"]) == d.name):
                if m["id"] in dup and dup[m["id"]] != d.name:
                    continue
                self.mods[m["id"]] = m

    def available(self, m, seen=None):
        if seen is None:
            seen = [m["id"]]
            if not available_self(m):
                return False
        for r in m["require"] or []:
            r = r.strip()
            if r not in seen:
                seen.append(r)
                dep = self.mods.get(r)
                if dep is None or not available_self(dep) or not self.available(dep, seen):
                    return False
        return True

    def load_order(self, listed):
        ordered = []

        def load(mid):
            if mid == "" or mid.lower() == "examplemod" or mid in ordered:
                return True
            m = self.mods.get(mid)
            if m is None or not self.available(m):
                return False
            for r in m["require"] or []:
                if not load(r):  # not trimmed here
                    return False
            ordered.append(mid)
            return True
        for mid in listed:
            load(mid)
        return ordered


def lua_log(world, order, root, pass_name):
    """Markers left by the mods' Lua files of one pass (shared, then server), in execution order."""
    entries, owner = [], {}
    for mid in order:
        m = world.mods[mid]
        mod_dir = Path(root) / m["dir"]
        files = []
        for sub in ("common", m["version_dir"]):
            base = mod_dir / sub / "media/lua" / pass_name
            if base.is_dir():
                for f in base.rglob("*.lua"):
                    rel = f.relative_to(mod_dir / sub).as_posix().lower()
                    files.append(rel)
                    owner[rel] = f  # later folder, later mod wins
        entries += sorted(set(files), key=lambda s: s.lower())
    seen, out = set(), []
    for rel in entries:
        if rel in seen:
            continue
        seen.add(rel)
        out += re.findall(r'"([^"]+)"', owner[rel].read_text())
    return out


def check(root, snaps, order, skip, dup):
    world = World(root, skip, dup)
    rows = {}
    for line in Path(snaps).read_text().splitlines():
        r = json.loads(line)
        if r.get("kind") == "out":
            t = r["text"]
            if t.startswith("MOD "):
                d = t.split(" ", 2)[1]
                rows[d] = t
            elif t.startswith("ACTIVE "):
                rows["ACTIVE"] = t[7:]
            elif t.startswith("LOG "):
                rows["LOG"] = t[4:]
    bad = n = 0

    def get(t, key, end):
        m = re.search(re.escape(key) + r"\[(.*?)\]" + (re.escape(end) if end else ""), t, flags=re.S)
        return m.group(1) if m else None
    for d, m in world.by_dir.items():
        if m is None or d not in rows or d == "pzr_oracle" or m["id"] in skip:
            continue
        t = rows[d]
        n += 1
        exp = {
            "id": m["id"], "name": m["name"], "desc": m["desc"], "author": m["author"], "modversion": m["modversion"],
            "url": m["url"], "category": m["category"],
        }
        got = {"id": get(t, "id=", " name="), "name": get(t, "name=", " desc="), "desc": get(t, "desc=", " | author="),
               "author": get(t, "author=", " modversion="), "modversion": get(t, "modversion=", " url="),
               "url": get(t, "url=", " category="), "category": get(t, "category=", " icon=")}
        for k in exp:
            if exp[k] != got[k]:
                bad += 1; print("DIFF", d, k, repr(exp[k]), repr(got[k]))
        av = "available=" + ("true" if world.available(m) else "false")
        if av not in t:
            bad += 1; print("DIFF", d, av, t[-200:])
        for key, val in (("require", m["require"]), ("incompatible", m["incompatible"]), ("after", m["after"]), ("before", m["before"])):
            exp_s = "nil" if val is None else ",".join("[" + x + "]" for x in val)
            mm = re.search(r"\b" + key + r"=(\S*)", t)
            if mm and mm.group(1) != exp_s and key != "require":
                bad += 1; print("DIFF", d, key, exp_s, mm.group(1))
        for tag, val in (("packs=", str(m["packs"])), ("tiledefs=", str(m["tiledefs"]))):
            if tag + val not in t:
                bad += 1; print("DIFF", d, tag, val)
        if "versionDir=" + d + "/" + m["version_dir"] not in t:
            bad += 1; print("DIFF", d, "versionDir", m["version_dir"])
    exp_order = ["pzr_oracle"] + world.load_order(order)
    n += 1
    if rows.get("ACTIVE", "").split(",") != exp_order:
        bad += 1; print("DIFF ACTIVE\n game", rows.get("ACTIVE"), "\n ref ", ",".join(exp_order))
    log = lua_log(world, exp_order[1:], root, "shared") + lua_log(world, exp_order[1:], root, "server")
    n += 1
    if [x for x in rows.get("LOG", "").split(",") if x] != log:
        bad += 1; print("DIFF LOG\n game", rows.get("LOG"), "\n ref ", ",".join(log))
    print(f"{n} checks, {bad} differences")
    return bad


if __name__ == "__main__":
    a = sys.argv
    order = a[a.index("--order") + 1].split(",") if "--order" in a else \
        (Path(a[2]) / "order.txt").read_text().split(",") if (Path(a[2]) / "order.txt").exists() else []
    skip = set(a[a.index("--skip") + 1].split(",")) if "--skip" in a else set()
    dup = dict(x.split("=") for x in a[a.index("--dup") + 1].split(",")) if "--dup" in a else {}
    sys.exit(1 if check(a[2], a[3], order, skip, dup) else 0)
