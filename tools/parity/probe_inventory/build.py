#!/usr/bin/env python3
"""Probe inventory (SW1 of docs/plans/lua-sweeps.md): one row per oracle probe or script, read from the tree. Deterministic: it reads files and
folder names only (no clock, no mtime, no network, no game, no cargo).

    python3 tools/parity/probe_inventory/build.py              # writes docs/parity/probe-inventory.tsv and probe-inventory-goldens.tsv, prints the counts
    python3 tools/parity/probe_inventory/build.py --check      # the same without writing; exit 1 when the committed TSV differs

Inputs: tests/oracle, tools/oracle_mod, tools/oracle, tools/parity (harness folders), crates (text only), docs and spec (text only, for
the "cited" match), and under .local (gitignored): golden/, lua-api/surface.txt, lua-api/implemented.txt. A missing .local input leaves
its columns `unknown` and says so in the summary. Heuristics are listed in probe-inventory.md; a column that could not be decided says `unknown`.
"""
import argparse
import collections
import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden"
OUT_TSV = ROOT / "docs" / "parity" / "probe-inventory.tsv"
OUT_GOLDEN_TSV = ROOT / "docs" / "parity" / "probe-inventory-goldens.tsv"

LUA_ROOTS = ["tests/oracle", "tools/oracle_mod", "tools/oracle"]
PY_ROOTS = ["tests/oracle", "tools/oracle"]
RUN_ID = re.compile(r"2026\d{4}T\d{6}Z-[0-9a-f]{6}")
COLUMNS = ["path", "area", "kind", "golden", "run_id", "checker", "our_runner", "needs", "engine_names_count", "golden_quality",
           "runnable_today", "note", "golden_match", "missing_names_count", "missing_names", "stock_host", "golden_valid_runs"]

# The stock-side tool scripts of tools/oracle_mod and the golden family each one writes (read from tools/oracle/run.py and the mod's file names).
MOD_FILE_FAMILIES = {
    "PzrItemsDump.lua": ["items_dump", "items_dump_inst"], "PzrRecipesDump.lua": ["recipes_dump"], "PzrFluidsDump.lua": ["fluids_dump"],
    "PzrApiDump.lua": ["api_dump", "api_signatures", "lua_globals", "lua_values"], "PzrMapDump.lua": ["map_dump", "map_dump_basements", "map_basements"],
    "PzrRegionDump.lua": ["world_region"], "PzrScriptsDump.lua": ["scripts_dump"], "PzrTilesDump.lua": ["tiles_dump"], "PzrLuaVm.lua": ["luavm"],
    "PzrSim.lua": ["sim"], "PzrOracle.lua": ["smoke"], "PzrOrder.lua": ["luavm"], "PzrOrderSeen.lua": ["luavm"], "PzrRate.lua": [], "PzrBench.lua": [],
    "PzrScreens.lua": ["screens"], "PzrScreensServer.lua": ["screens"], "PzrMotion.lua": ["motion", "player_motion"], "PzrMaps.lua": ["maps"],
    "PzrRatesServer.lua": [], "PzrRatesClient.lua": [], "PzrBoot.lua": [], "PzrUi.lua": [], "PzrAutoJoin.lua": ["multiplayer"],
}
# Golden families an area may have written, for the match by name (probe stem equals a golden entry's name).
AREA_FAMILIES = {
    "motion": ["motion", "player_motion"], "player_motion": ["player_motion"], "lua_vm": ["luavm"], "bridge": ["bridge"], "camera": ["camera", "frames"],
    "render": ["render", "frames"], "audio": ["audio"], "anim": ["anim"], "player": ["player", "player_motion"], "erosion": ["erosion"],
    "map": ["map_dump", "maps"], "maps": ["maps", "map_dump"], "noise": ["noise"], "physics": ["physics"], "save": ["save"], "zombies": ["zombies"],
    "traversal": ["traversal"], "world_interaction": ["world_interaction"], "ownership": ["ownership"], "appearance": ["makeup"], "mods": ["mods_load"],
    "lua_speed": ["lua_speed"], "census": ["census"], "multiplayer": ["multiplayer"], "tiles": ["tiles_dump"], "fluids": ["fluids_dump"],
    "item_scripts": ["scripts_dump"], "script_kinds": ["scripts_dump"], "craft_recipes": ["recipes_dump"], "entities": ["scripts_dump"],
}
# Helper tables that the stock-side drivers hand to the probes (the sim driver's `ctx`, the client mods' `P` and `Pz`): calls on them are not engine names.
DRIVER_TABLES = {"ctx", "P", "Pz"}
LUA_WORDS = set("and break do else elseif end false for function if in local nil not or repeat return then true until while".split())
LUA_LIBS = set("math string table os io coroutine debug package select type tostring tonumber pairs ipairs pcall xpcall error assert print "
               "setmetatable getmetatable rawget rawset rawequal next unpack require loadstring load dofile".split())
CLIENT_SIGNALS = re.compile(r"\b(getCore|UIManager|getPlayerData|getTextManager|getMouseX|getMouseY|isKeyDown|getSoundManager|Events\.OnRenderTick|"
                            r"ISUIElement|ISPanel|ISButton|MainScreen|getPlayerLoot|getPlayerInventory|getFileOutput|getTexture|getOptionScreen)\b")
PLAYER_SIGNALS = re.compile(r"\b(getPlayer|newp|getSpecificPlayer|IsoPlayer|getPlayerByOnlineID|ctx\.bot|getBodyDamage|getCurrentState|getPerkLevel|setPerkLevelDebug)\b")
WORLD_SIGNALS = re.compile(r"\b(getCell|getSquare|getGridSquare|getWorld|IsoGridSquare|addZombie|createHorde|getMetaGrid|spawn\w*|IsoWorld|getClimateManager|getVehicle\w*|addVehicle)\b")
CLIENT_TOOLS = ("ui_oracle.py", "screens.py", "client_motion.py", "player_motion_stock.py", "map_screens.py", "client_rates.py", "run_client")
PROBE_LIB_NAMES = re.compile(r"(^|_)(lib|prelude|alib|vlib|camlib|navlib)\.lua$|^lib\.lua$|^prelude\.lua$")


def rel(p):
    return str(Path(p).relative_to(ROOT))


def read(p):
    try:
        return Path(p).read_text(errors="replace")
    except OSError:
        return ""


def walk(roots, suffix):
    out = []
    for r in roots:
        for dp, dn, fn in os.walk(ROOT / r):
            dn[:] = sorted(d for d in dn if d != "__pycache__")
            for f in sorted(fn):
                if f.endswith(suffix):
                    out.append(rel(os.path.join(dp, f)))
    return sorted(set(out))


# ---------------------------------------------------------------------------------------------------------------- goldens

class Run:
    def __init__(self, path, meta):
        self.path = path
        self.meta = meta
        self.discarded = "discarded" in Path(path).parts
        self.valid = (not self.discarded) and meta.get("valid", True) is not False
        self.run_id = (RUN_ID.findall(Path(path).name) or [Path(path).name])[0] if RUN_ID.search(Path(path).name) else Path(path).name
        names = {c.get("check") for c in meta.get("checks", []) if isinstance(c, dict)}
        self.names = names
        self.has_output = any(f.is_file() and f.stat().st_size > 0 and f.name not in ("meta.json", "server.log", "client.log")
                              for f in Path(path).iterdir())

    def quality_flags(self, family):
        flags = []
        if family == "screens" and "no_lua_errors_from_our_mods" not in self.names:
            flags.append("pre-fix screens run (our mod threw Lua errors; red ERROR box in shots)")
        if family == "sim" and "resources" not in self.meta:
            flags.append("older sim tool (no resources block)")
        if not self.has_output:
            flags.append("no output file")
        return flags


def find_runs(base, depth=3):
    """Runs under a golden folder: every folder with a meta.json (a `discarded` folder counts as discarded)."""
    runs = []
    base = Path(base)
    if not base.is_dir():
        return runs
    for dp, dn, fn in os.walk(base):
        d = len(Path(dp).relative_to(base).parts)
        dn.sort()
        if "meta.json" in fn:
            try:
                meta = json.loads(read(Path(dp) / "meta.json"))
            except ValueError:
                meta = {"valid": False}
            if isinstance(meta, dict):
                runs.append(Run(dp, meta))
        if d >= depth:
            dn[:] = []
    runs.sort(key=lambda r: r.path)
    return runs


class GoldenIndex:
    def __init__(self):
        self.families = {}
        if GOLDEN.is_dir():
            for fam in sorted(os.listdir(GOLDEN)):
                p = GOLDEN / fam
                if p.is_dir():
                    self.families[fam] = p
        self.runs_cache = {}
        self.describe_cache = {}
        self.entries = {}

    def runs(self, fam, gid=None):
        key = (fam, gid)
        if key not in self.runs_cache:
            self.runs_cache[key] = find_runs(self.families[fam] / gid if gid else self.families[fam]) if fam in self.families else []
        return self.runs_cache[key]

    def exists(self, fam, gid=None):
        return fam in self.families and (gid is None or (self.families[fam] / gid).exists())

    def entry_names(self, fam):
        """Names of golden entries at depth 1 and 2 of a family, normalized for the match by name -> relative path under the family."""
        if fam in self.entries:
            return self.entries[fam]
        found = collections.defaultdict(list)
        base = self.families.get(fam)
        if base:
            for a in sorted(os.listdir(base)):
                if a == "discarded":
                    continue
                found[norm(a)].append(a)
                if (base / a).is_dir():
                    for b in sorted(os.listdir(base / a)):
                        if b != "discarded":
                            found[norm(b)].append(a + "/" + b)
        self.entries[fam] = found
        return found

    def describe(self, fam, gid):
        """(golden path text, run id text, quality text, valid run count) for one golden folder or a family-level reference."""
        if (fam, gid) in self.describe_cache:
            return self.describe_cache[(fam, gid)]
        self.describe_cache[(fam, gid)] = self._describe(fam, gid)
        return self.describe_cache[(fam, gid)]

    def _describe(self, fam, gid):
        runs = self.runs(fam, gid)
        path = f".local/golden/{fam}" + (f"/{gid}" if gid else "")
        if not self.exists(fam, gid):
            return path, "", "missing", 0
        valid = [r for r in runs if r.valid]
        dis = [r for r in runs if r.discarded]
        if gid and (self.families[fam] / gid).is_file():
            return path, "", "a single file (no run folder: run id and validity unknown)", 1
        if not gid and fam in ("explore", "sim", "screens"):
            return path, "", "family only: the run that belongs to the probe is not recorded", -1
        if not runs:
            n = sum(1 for _ in (self.families[fam] / gid if gid else self.families[fam]).rglob("*") if _.is_file())
            return path, "", f"no run folders (loose files: {n}; run id and validity unknown)", 1 if n else 0
        latest = valid[-1] if valid else None
        bits = [f"{len(valid)} valid", f"{len(dis)} discarded"]
        if latest:
            bits += latest.quality_flags(fam)
        else:
            bits.append("no valid run")
        return path, (latest.run_id if latest else ""), "; ".join(bits), len(valid)


def norm(name):
    n = name.lower()
    for suf in (".probe.lua", ".jsonl", ".json", ".txt", ".tsv", ".log", ".lua", ".bin"):
        if n.endswith(suf):
            n = n[: -len(suf)]
    n = RUN_ID.sub("", n).strip("-_.")
    return n


# ----------------------------------------------------------------------------------------------------------------- texts

def text_files():
    out = []
    for r in ("docs", "spec", "tools", "tests"):
        for dp, dn, fn in os.walk(ROOT / r):
            dn[:] = sorted(d for d in dn if d not in ("__pycache__", ".git", "references"))
            for f in sorted(fn):
                if f.endswith((".md", ".py", ".sh", ".toml", ".tsv", ".txt", ".json", ".lua")) and f != "probe-inventory.tsv" \
                        and not dp.endswith("parity/probe_inventory") and "probe-inventory" not in f:
                    out.append(os.path.join(dp, f))
    return sorted(out)


def our_side_files():
    """Text of the files that make up our side: crates sources, harness scripts and scenarios (not READMEs)."""
    out = []
    for dp, dn, fn in os.walk(ROOT / "crates"):
        dn[:] = sorted(d for d in dn if d not in ("target", ".git"))
        for f in sorted(fn):
            if f.endswith((".rs", ".toml")):
                out.append(os.path.join(dp, f))
    for dp, dn, fn in os.walk(ROOT / "tools" / "parity"):
        dn[:] = sorted(d for d in dn if d != "__pycache__")
        for f in sorted(fn):
            if f.endswith((".py", ".toml", ".sh", ".rs")):
                out.append(os.path.join(dp, f))
    return sorted(out)


# ------------------------------------------------------------------------------------------------------------ engine names

class Surface:
    def __init__(self):
        self.ok = False
        self.java_functions = set()
        self.members = set()
        self.classes = set()
        self.implemented = set()
        self.implemented_classes = set()
        path = ROOT / ".local" / "lua-api" / "surface.txt"
        if path.is_file():
            self.ok = True
            for line in path.read_text(errors="replace").splitlines():
                p = line.split("\t")
                if p[0] == "function" and len(p) >= 3 and p[2] == "java":
                    self.java_functions.add(p[1])
                elif p[0] == "class" and len(p) >= 6:
                    self.classes.add(p[4])
                    self.members.update(m for m in p[-1].split(",") if m)
                elif p[0] == "table" and len(p) >= 3:
                    self.classes.add(p[1])
                elif p[0] == "constant" and len(p) >= 3:
                    self.members.add(p[2])
        self.load_implemented()

    def load_implemented(self):
        pat = re.compile(r"\.(?:method|static_fn|constant|flag)\(\s*\"([A-Za-z_0-9]+)\"")
        cls = re.compile(r"ClassBuilder::new\(\s*[\w&]+\s*,\s*\"(\w+)\"|LONG_NAME: &str = \"[\w.]*?(\w+)\"")
        for dp, dn, fn in os.walk(ROOT / "crates"):
            dn[:] = sorted(d for d in dn if d not in ("target", ".git"))
            for f in sorted(fn):
                if f.endswith(".rs"):
                    t = read(os.path.join(dp, f))
                    self.implemented.update(pat.findall(t))
                    if "plugins/runtime/lua_classes/src" in dp.replace(os.sep, "/"):
                        # names registered through a helper (`channel(class, "getR", ..)`) appear only as string literals
                        self.implemented.update(re.findall(r"\"([A-Za-z_][A-Za-z0-9_]+)\"", t))
                    for a, b in cls.findall(t):
                        self.implemented_classes.add(a or b)
                    if re.search(r"/lua_classes/src/versions/b\d+_\d+_\d+_[0-9a-f]+/", dp.replace(os.sep, "/") + "/") and f != "mod.rs":
                        self.implemented_classes.update(f[:-3].split("_"))
        imp = ROOT / ".local" / "lua-api" / "implemented.txt"
        if imp.is_file():
            for line in imp.read_text().splitlines():
                name = line.strip().rsplit(".", 1)[-1]
                if name:
                    self.implemented.add(name)

    def names_of(self, src, extra_local=frozenset(), extra_tables=frozenset()):
        """Engine names a Lua text calls: (set of names, set of names not implemented). Bare-name match: a name counts as implemented when any
        hand-written class or global has it, so the missing count is a lower bound."""
        if not self.ok:
            return None, None
        code = strip_lua(src)
        local = set(re.findall(r"function\s+(?:[\w.]*[.:])?(\w+)\s*\(", code)) | set(re.findall(r"\b(\w+)\s*=\s*function\b", code))
        local |= set(extra_local)
        tables = set(re.findall(r"\b(\w+)\s*=\s*\{", code)) | set(extra_tables) | DRIVER_TABLES
        used = set()
        for m in re.finditer(r"(?<![\w.:])([A-Za-z_]\w*)\s*\(", code):
            n = m.group(1)
            if n not in LUA_WORDS and n not in LUA_LIBS and n not in local and n in self.java_functions:
                used.add(n)
        for m in re.finditer(r"(?:\b([A-Za-z_]\w*)\s*)?[:.]([A-Za-z_]\w*)\s*\(", code):
            recv, n = m.group(1), m.group(2)
            if recv in tables:
                continue  # a call on a table the probe or its library defines
            if n not in local and n in self.members:
                used.add(n)
        for m in re.finditer(r"(?<![\w.:])([A-Z]\w*)\s*[.:]", code):
            n = m.group(1)
            if n in self.classes and n not in local:
                used.add(n)
        implemented = self.implemented | self.implemented_classes
        return used, {n for n in used if n not in implemented}


def strip_lua(src):
    src = re.sub(r"--\[(=*)\[.*?\]\1\]", " ", src, flags=re.S)
    src = re.sub(r"\[(=*)\[.*?\]\1\]", '""', src, flags=re.S)
    out = []
    for line in src.splitlines():
        line = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
        line = re.sub(r"'(?:[^'\\]|\\.)*'", "''", line)
        line = re.sub(r"--.*$", "", line)
        out.append(line)
    return "\n".join(out)


def header_of(src):
    lines = []
    for ln in src.splitlines()[:12]:
        s = ln.strip()
        if s.startswith("#!"):
            continue
        if s.startswith("--"):
            lines.append(s.lstrip("-").strip())
        elif s == "" and not lines:
            continue
        else:
            break
    return " ".join(lines)[:170]


# ------------------------------------------------------------------------------------------------------------ the match

def sim_meta_index(gi):
    """Lua path -> list of (sim id, run) from the `script` field of every sim run's meta.json."""
    idx = collections.defaultdict(list)
    base = gi.families.get("sim")
    if not base:
        return idx
    for sid in sorted(os.listdir(base)):
        for run in gi.runs("sim", sid):
            scripts = run.meta.get("script") or []
            if isinstance(scripts, str):
                scripts = [scripts]
            for s in scripts:
                if isinstance(s, str) and s.endswith(".lua"):
                    idx[s].append((sid, run))
    return idx


RECORD_ROOTS = [".local/ui", ".local/motion"]
SCRATCH_ROOTS = {"lua_vm": ".local/lua_vm", "combat_wave": ".local/combat"}


def lua_strings(node, out):
    if isinstance(node, str):
        for tok in re.findall(r"[A-Za-z0-9_./\-]+\.lua", node):
            out.add(tok)
    elif isinstance(node, dict):
        for v in node.values():
            lua_strings(v, out)
    elif isinstance(node, list):
        for v in node:
            lua_strings(v, out)


def record_index():
    """Lua path -> list of run records (path, run id, valid, errors) of the client oracle runs under .local/ui and .local/motion whose
    result.json names the script (these folders hold the working runs of the client probes; the curated golden, when there is one, is under golden/)."""
    idx = collections.defaultdict(list)
    for root in RECORD_ROOTS:
        base = ROOT / root
        if not base.is_dir():
            continue
        for d in sorted(os.listdir(base)):
            for name in ("result.json", "meta.json"):
                f = base / d / name
                if not f.is_file():
                    continue
                try:
                    meta = json.loads(read(f))
                except ValueError:
                    continue
                strings = set()
                lua_strings(meta.get("args", meta) if isinstance(meta, dict) else meta, strings)
                valid = isinstance(meta, dict) and str(meta.get("valid")).lower() == "true"
                errors = json.dumps(meta.get("script_errors", [])) if isinstance(meta, dict) else ""
                clean_run = isinstance(meta, dict) and str(meta.get("finished")).lower() == "true" and str(meta.get("lua_errors_ours", "0")) == "0"
                rid = (RUN_ID.findall(d) or [d])[0]
                for s in strings:
                    # a batch run is flagged invalid when any of its scripts errored; for a script that is not named in the errors the run still counts, marked `batch`
                    state = "valid" if valid else ("batch" if clean_run and os.path.basename(s) not in errors else "invalid")
                    idx[s].append((f"{root}/{d}", rid, state))
    return idx


def scratch_outputs(area, stem):
    root = SCRATCH_ROOTS.get(area)
    if not root or not (ROOT / root).is_dir():
        return []
    return sorted(n for n in os.listdir(ROOT / root) if n.startswith(stem + ".") and n.endswith((".txt", ".jsonl", ".json")))


def scratch_copy_index(gi, luas, meta_idx):
    """Probes that a sim run played from a scratch copy (the joined file `.local/scratch/NAME.lua` that the run helpers make): the meta's script is the
    copy, so the match is by content. Returns probe path -> (list of (sim id, run), how) with how `content` (whole text found) or `content, edited`
    (at least 90 percent of the probe's lines found: the probe was changed after the run, so the golden may be stale)."""
    copies = collections.defaultdict(list)
    base = gi.families.get("sim")
    if not base:
        return {}
    for sid in sorted(os.listdir(base)):
        for run in gi.runs("sim", sid):
            scripts = run.meta.get("script") or []
            if isinstance(scripts, str):
                scripts = [scripts]
            for s in scripts:
                if isinstance(s, str) and s.startswith(".local/") and s.endswith(".lua") and (ROOT / s).is_file():
                    copies[s].append((sid, run))
    found = {}
    for s in sorted(copies):
        body = read(ROOT / s)
        body_lines = {ln.strip() for ln in body.splitlines() if ln.strip()}
        for p in luas:
            if p in meta_idx or not p.startswith("tests/oracle/"):
                continue
            text = read(ROOT / p)
            if len(text.strip()) < 120:
                continue
            if text.strip() in body:
                how = "content"
            else:
                lines = [ln.strip() for ln in text.splitlines() if ln.strip()]
                if len(lines) < 8 or sum(1 for ln in lines if ln in body_lines) < 0.9 * len(lines):
                    continue
                how = "content, edited since"
            found.setdefault(p, ([], how))[0].extend(copies[s])
    return found


GOLD_PATH = re.compile(r"golden/([A-Za-z0-9_]+)(?:/([A-Za-z0-9_.\-]+))?")
GOLD_JOIN = re.compile(r"[\"']golden[\"']\s*[,/]\s*[\"'](\w+)[\"'](?:\s*[,/]\s*[\"']([\w.\-]+)[\"'])?|GOLDEN\w*\s*/\s*[\"'](\w+)[\"'](?:\s*/\s*[\"']([\w.\-]+)[\"'])?")


def golden_refs(text, gi):
    """(family, id or None) pairs a text names that exist under .local/golden."""
    refs = set()
    for m in GOLD_PATH.finditer(text):
        fam, gid = m.group(1), m.group(2)
        if gid == "discarded":
            gid = None
        if fam in gi.families:
            refs.add((fam, gid.rstrip(".,)`'\"") if gid and (gi.families[fam] / gid.rstrip(".,)`'\"")).exists() else None))
    for m in GOLD_JOIN.finditer(text):
        fam = m.group(1) or m.group(3)
        gid = m.group(2) or m.group(4)
        if fam in gi.families:
            refs.add((fam, gid if gid and (gi.families[fam] / gid).exists() else None))
    if "golden" in text and "sim" in gi.families:
        sim_ids = gi.sim_ids if hasattr(gi, "sim_ids") else set()
        for m in re.finditer(r"[\"'`/]([A-Za-z0-9_\-]{4,})[\"'`/]", text):
            if m.group(1) in sim_ids:
                refs.add(("sim", m.group(1)))
    return refs


def cite_index(gi, probes_by_base, texts):
    """basename of a probe -> set of ('g', family, id) and ('r', run id path) co-cited on one line of a doc, spec or script."""
    runidx = collections.defaultdict(list)
    for fam in gi.families:
        for dp, dn, fn in os.walk(gi.families[fam]):
            d = len(Path(dp).relative_to(gi.families[fam]).parts)
            dn.sort()
            if d >= 3:
                dn[:] = []
            for n in sorted(dn + fn):
                for m in RUN_ID.findall(n):
                    runidx[m].append((fam, str(Path(dp).relative_to(gi.families[fam] / "."))))
    hits = collections.defaultdict(set)
    lua_token = re.compile(r"[A-Za-z0-9_\-]+\.lua")
    for f in texts:
        for ln in read(f).splitlines():
            has_base = sorted({b for b in lua_token.findall(ln) if b in probes_by_base})
            if not has_base:
                continue
            gs = [(m.group(1), m.group(2)) for m in GOLD_PATH.finditer(ln) if m.group(1) in gi.families]
            rs = [r for r in RUN_ID.findall(ln) if r in runidx]
            if not gs and not rs:
                continue
            found = set()
            for fam, gid in gs:
                gid = gid.rstrip(".,)`'\"") if gid and gid != "discarded" else None
                gid = gid if gid and (gi.families[fam] / gid).exists() else None
                found.add((fam, gid))
            for r in rs:
                for fam, rp in runidx[r]:
                    found.add((fam, rp if rp not in (".", "") else None))
            if len(has_base) > 3 or (len(has_base) > 1 and len(found) > 1):
                continue  # a line that names several probes and several goldens does not say which belongs to which
            for b in has_base:
                hits[b] |= found
    return hits


# ------------------------------------------------------------------------------------------------------------ python tools

PY_READS_GOLDEN = re.compile(r"golden|snapshots\.jsonl|out\.jsonl")
PY_OURS = re.compile(r"--ours\b|--engine\b|engine_out|\.local/engine|item_probe|probe_host|cargo run|cargo test")
PY_RUNS_STOCK = re.compile(r"tools/oracle/(run|sim|ui_oracle|screens|measure)\.py|resource_guard|run_client|Popen|subprocess|start-server|\bxvfb|Xvfb")
PY_VERDICT = re.compile(r"sys\.exit\(|raise SystemExit|\bFAIL\b|\bPASS\b|assert |return 1\b|exit\(1\)")
PY_GENERATES = re.compile(r"\.write_text\(|open\([^)]*[\"']w[\"']|csv\.writer|json\.dump\(|\.write\(")
PY_DATA_NAMES = re.compile(r"(report|table|show|dump|make|gen|census|list|derive|extract|build|summar|surface|names|tune|fit|plot|probe_item|pzmap|pzscript|pzpack|pztile|pzxml|pzmodel)")


def classify_py(path, text, refs):
    name = os.path.basename(path)
    reads = bool(refs) or bool(PY_READS_GOLDEN.search(text))
    ours = bool(PY_OURS.search(text))
    runs = bool(PY_RUNS_STOCK.search(text))
    verdict = bool(PY_VERDICT.search(text))
    generates = bool(PY_GENERATES.search(text))
    if reads and ours and verdict:
        return "harness", "reads the golden and our output and gives a verdict"
    if reads and ours:
        return "harness", "reads the golden and our output (no clear verdict)"
    if runs and not (reads and verdict):
        return "capture or runner tool", "starts the stock or a client" if runs else ""
    if reads and (name.startswith("check") or verdict) and not PY_DATA_NAMES.search(name):
        return "rule checker", "reads the golden against a model or spec rule"
    if reads and name.startswith("check"):
        return "rule checker", "reads the golden against a rule"
    if reads:
        return "data tool", "reads goldens, prints or writes tables"
    if name.startswith("check") or name.startswith("test_"):
        return "rule checker", "reads data or specs, no golden"
    if generates or PY_DATA_NAMES.search(name):
        return "data tool", "prints or generates data"
    return "data tool", "no golden, no stock run"


def py_needs(text):
    needs = []
    if re.search(r"run_client|client_window|ui_oracle|screens\.py|client_motion|Xvfb", text):
        needs.append("client")
    if re.search(r"sim\.py|run\.py|start-server|resource_guard", text):
        needs.append("server")
    return "+".join(needs) or "-"


# ------------------------------------------------------------------------------------------------------------------ rows

def clean(s):
    return re.sub(r"[\t\r\n]+", " ", str(s)).strip()


def short_list(items, n=3):
    items = sorted(set(items))
    if len(items) <= n:
        return "; ".join(items)
    return "; ".join(items[:n]) + f"; +{len(items) - n}"


def build():
    gi = GoldenIndex()
    gi.sim_ids = set(os.listdir(GOLDEN / "sim")) if (GOLDEN / "sim").is_dir() else set()
    surf = Surface()
    luas = walk(LUA_ROOTS, ".lua")
    pys = walk(PY_ROOTS, ".py")
    meta_idx = sim_meta_index(gi)
    rec_idx = record_index()
    texts = text_files()
    copy_idx = scratch_copy_index(gi, luas, meta_idx)
    lua_by_base = collections.defaultdict(list)
    for p in luas:
        lua_by_base[os.path.basename(p)].append(p)
    cites = cite_index(gi, lua_by_base, texts)
    our_files = our_side_files()
    our_text = {f: read(f) for f in our_files}

    # checker table: py path -> (kind, refs)
    py_info = {}
    for p in pys:
        t = read(ROOT / p)
        refs = golden_refs(t, gi)
        kind, why = classify_py(p, t, refs)
        py_info[p] = (kind, why, refs, t)
    checkers_of = collections.defaultdict(set)
    for p, (kind, why, refs, t) in py_info.items():
        if os.path.basename(p).startswith(("check", "compare")) or kind in ("rule checker", "harness"):
            for fam, gid in refs:
                checkers_of[(fam, gid)].add(p)
                if gid is None:
                    checkers_of[(fam, None)].add(p)

    # harness folders
    harnesses = harness_rows(gi)

    def checker_names(fam, gid):
        if gid is None and fam in ("sim", "explore", "screens"):
            return []
        got = set(checkers_of.get((fam, gid), set()))
        if gid is not None and fam not in ("sim", "explore", "screens"):
            got |= {c for c in checkers_of.get((fam, None), set())}
        return sorted(got)

    ref_tokens = collections.defaultdict(set)
    lua_ref = re.compile(r"[A-Za-z0-9_./\-]+\.lua")
    for f, tx in our_text.items():
        if f.endswith(".rs"):
            tx = "\n".join(ln for ln in tx.splitlines() if not ln.lstrip().startswith("//"))
        for tok in set(lua_ref.findall(tx)):
            ref_tokens[tok].add(f)
    by_suffix = collections.defaultdict(set)
    for tok, fs in ref_tokens.items():
        by_suffix[tok.rsplit("/", 1)[-1]] |= fs

    tool_tokens = collections.defaultdict(set)
    tool_by_base = collections.defaultdict(set)
    for tf in walk(["tools/oracle", "tests/oracle"], ".py") + walk(["tools/oracle", "tests/oracle"], ".sh"):
        for tok in set(lua_ref.findall(read(ROOT / tf))):
            tool_tokens[tok].add(ROOT / tf)
            tool_by_base[tok.rsplit("/", 1)[-1]].add(ROOT / tf)

    def our_runner(path):
        base = os.path.basename(path)
        files = set(ref_tokens.get(path, set()))
        if len(lua_by_base[base]) == 1 and base != "lib.lua":
            files |= by_suffix.get(base, set())
        labels = {runner_label(rel(f)) for f in files}
        if path.startswith("tests/oracle/items/") and not path.endswith("engine_driver.lua"):
            labels.add("example:lua/item_probe")  # its --file option runs any file of this folder
        return sorted(labels)

    dir_cache = {}

    def dir_defs(d):
        """Names that any Lua file of the same folder defines as a function or a table field: a helper of the probes, not an engine name."""
        if d not in dir_cache:
            names, tables = set(), set()
            for f in sorted(os.listdir(ROOT / d)):
                if f.endswith(".lua"):
                    code = strip_lua(read(ROOT / d / f))
                    names |= set(re.findall(r"function\s+(?:[\w.]*[.:])?(\w+)\s*\(", code)) | set(re.findall(r"\b(\w+)\s*=\s*function\b", code))
                    tables |= set(re.findall(r"\b(\w+)\s*=\s*\{", code))
            dir_cache[d] = (frozenset(names), frozenset(tables))
        return dir_cache[d]

    def libs_for(path):
        d = Path(path).parent
        found = []
        for cand in (d, d.parent):
            if cand.parts and cand.parts[:2] == ("tests", "oracle") and len(cand.parts) >= 3:
                for f in sorted(os.listdir(ROOT / cand)):
                    if PROBE_LIB_NAMES.search(f) and f.endswith(".lua"):
                        lp = str(cand / f)
                        if lp != path:
                            found.append(lp)
        return found[:2]

    rows = []
    stats = collections.Counter()
    for p in luas:
        src = read(ROOT / p)
        parts = Path(p).parts
        area = parts[2] if parts[0] == "tests" else ("oracle_mod/" + parts[2] if parts[0] == "tools" and parts[1] == "oracle_mod" else "tools/oracle")
        name = os.path.basename(p)
        hdr = header_of(src)
        # golden
        golden, run_id, quality, gmatch, host, bot = "", "", "", "unknown", "unknown", False
        record_pick = None
        undetermined = False
        fam_ids = []
        is_helper = bool(PROBE_LIB_NAMES.search(name)) or name in ("engine_driver.lua", "engine_runner.lua", "lib.lua")
        script_refs = sorted({rel(f) for f in (tool_tokens.get(p, set()) | tool_by_base.get(name, set() if len(lua_by_base[name]) > 1 else set()))})
        if p in meta_idx:
            runs = meta_idx[p]
            ids = sorted({sid for sid, _ in runs})
            fam_ids = [("sim", i) for i in ids]
            gmatch = "meta"
            host = "sim.py"
            bot = any(r.meta.get("bot") for _, r in runs)
        elif p in copy_idx:
            runs, how = copy_idx[p]
            fam_ids = [("sim", i) for i in sorted({sid for sid, _ in runs})]
            gmatch = "scratch copy: " + how
            host = "sim.py"
            bot = any(r.meta.get("bot") for _, r in runs)
        elif is_helper and parts[0] == "tests":
            gmatch = "none (library)"
        elif parts[0] == "tools" and parts[1] == "oracle_mod":
            fams = MOD_FILE_FAMILIES.get(name)
            if fams is not None:
                fam_ids = [(f, None) for f in fams if f in gi.families]
                gmatch = "tool" if fam_ids else "none"
                host = "oracle mod"
            else:
                gmatch = "none"
                host = "oracle mod"
        else:
            cited = sorted(cites.get(name, set()), key=lambda x: (x[0], x[1] or "")) if len(lua_by_base[name]) == 1 else []
            stem = norm(name)
            by_name = []
            for fam in AREA_FAMILIES.get(area, [area]):
                for rp in gi.entry_names(fam).get(stem, []):
                    by_name.append((fam, rp))
            if by_name:
                fam_ids = by_name[:3]
                gmatch = "name"
            elif cited and len(cited) <= 3:
                fam_ids = cited
                gmatch = "cited"
            elif cited:
                gmatch = f"cited but ambiguous ({len(cited)} goldens)"
            records = rec_idx.get(p, [])
            if records and gmatch not in ("name",):
                valid_runs = [r for r in records if r[2] in ("valid", "batch")]
                last = (valid_runs or records)[-1]
                record_text = (f".local/{last[0].split('/')[1]}/" + last[0].split("/")[-1] + (f" (+{len(records) - 1} runs)" if len(records) > 1 else ""))
                fam_ids = []
                gmatch = "run record"
                host = "client oracle (" + last[0].split("/")[1] + ")"
                batch_n = sum(1 for r in records if r[2] == "batch")
                record_quality = f"{len(valid_runs)} valid of {len(records)} runs" + (f" ({batch_n} in a batch run flagged invalid by another script's error)" if batch_n else "") + ("" if valid_runs else "; no valid run")
                record_pick = (record_text, last[1], record_quality, len(valid_runs))
            scratch = scratch_outputs(area, norm(name)) if not fam_ids and not records else []
            if scratch:
                gmatch = "scratch output"
                host = "explore (run.py)"
                record_pick = (f"{SCRATCH_ROOTS[area]}/{scratch[0]} (+{len(scratch) - 1} files)", "", "scratch output of the probe, not a curated golden", 1)
        if fam_ids:
            descs = [gi.describe(f, g) for f, g in fam_ids]
            golden = short_list([d[0] for d in descs])
            ids_with_run = [d for d in descs if d[1]]
            run_id = ids_with_run[-1][1] if ids_with_run else ""
            quality = short_list([f"{d[0].replace('.local/golden/', '')}: {d[2]}" for d in descs], 2)
            valid_total = sum(max(d[3], 0) for d in descs)
            undetermined = all(d[3] < 0 for d in descs)
        elif record_pick:
            golden, run_id, quality, valid_total = record_pick
        else:
            valid_total = 0
        chk = []
        for f, g in fam_ids:
            chk += checker_names(f, g)
        # kind
        runners = our_runner(p) if parts[0] == "tests" else []
        runners = [r for r in runners if not r.startswith("harness:probe_inventory")]
        if parts[0] == "tools":
            kind = "capture or runner tool"
            why = "stock-side scenario mod or marker file"
        elif is_helper:
            kind = "capture or runner tool"
            why = "shared library or driver of the probes" + (" (our side)" if name.startswith("engine_") else "")
        elif runners and (fam_ids or record_pick) and valid_total:
            kind = "harness"
            why = "has our side and a golden"
        else:
            kind = "capture or runner tool"
            why = "probe: records the stock only"
        # needs
        needs = needs_of(p, src, bot, gi, host)
        client_tool = [s for s in script_refs if re.search("|".join(re.escape(c) for c in CLIENT_TOOLS), read(ROOT / s))]
        if client_tool and "client" not in needs.split("+"):
            needs = "client+" + needs if needs != "server" else "client"
        if host == "unknown" and script_refs:
            texts_ = " ".join(read(ROOT / s) for s in script_refs)
            host = "client oracle tool" if client_tool else "sim.py" if "sim.py" in texts_ else "run.py" if "run.py" in texts_ else "unknown"
        names, missing = surf.names_of(src + "".join(read(ROOT / lp) for lp in libs_for(p)) if parts[0] == "tests" else src,
                                       *(dir_defs(str(Path(p).parent)) if parts[0] == "tests" else (frozenset(), frozenset())))
        if names is None:
            names_n, missing_n, missing_s = "unknown", "unknown", ""
        else:
            names_n, missing_n, missing_s = len(names), len(missing), ",".join(sorted(missing))
        # runnable
        if kind == "capture or runner tool" and is_helper:
            runnable = "no golden" if not valid_total else "yes" if runners else "after names"
            if is_helper:
                runnable = "n/a (library)" if not name.startswith("engine_") else "yes"
        elif parts[0] == "tools":
            runnable = "n/a (stock tool)"
        elif not (fam_ids or record_pick) or not valid_total:
            runnable = "no golden"
        elif names is None:
            runnable = "unknown"
        elif runners:
            runnable = "yes" if missing_n == 0 else "after names"
        elif "client" in needs.split("+"):
            runnable = "needs client"
        else:
            runnable = "after names"
        note = clean(hdr or "no header comment")
        if not runners and parts[0] == "tests" and not is_helper:
            note += " | no runner on our side"
        stats[(area, kind)] += 1
        rows.append(dict(path=p, area=area, kind=kind, golden=golden or ("unknown" if gmatch == "unknown" else "none"), run_id=run_id,
                         checker=short_list(chk), our_runner=short_list(runners), needs=needs, engine_names_count=names_n,
                         golden_quality=quality or ("unknown" if not (fam_ids or record_pick) else ""), runnable_today=runnable, note=note,
                         golden_match=gmatch, missing_names_count=missing_n, missing_names=missing_s, stock_host=host,
                         golden_valid_runs=("unknown" if undetermined else valid_total) if (fam_ids or record_pick) else ""))

    for p in pys:
        kind, why, refs, t = py_info[p]
        parts = Path(p).parts
        area = parts[2] if parts[0] == "tests" and len(parts) > 3 else ("tests/oracle" if parts[0] == "tests" else "tools/oracle")
        refs_l = sorted(refs, key=lambda x: (x[0], x[1] or ""))
        golden = short_list([f".local/golden/{f}" + (f"/{g}" if g else "") for f, g in refs_l])
        run_id, quality = "", ""
        if refs_l:
            d = gi.describe(*refs_l[0])
            run_id, quality = d[1], d[0].replace(".local/golden/", "") + ": " + d[2]
        else:
            roots = sorted(set(re.findall(r"\.local/(ui|motion|rates|combat|lua_vm|nav|object_collision|scratch)\b", t)))
            if roots:
                golden = short_list([f".local/{r} (working runs, not a curated golden)" for r in roots])
                quality = "working runs under .local; validity per run in result.json"
        ours = sorted(set(re.findall(r"--ours|--engine|item_probe|cargo run -p [\w-]+|\.local/engine\S*", t)))[:3]
        rows.append(dict(path=p, area=area, kind=kind, golden=golden or "none", run_id=run_id, checker="", our_runner=short_list(ours),
                         needs=py_needs(t), engine_names_count="", golden_quality=quality or "n/a",
                         runnable_today=("yes" if kind == "harness" and ours else "n/a (script)"), note=clean(doc_of(t) or why),
                         golden_match="read" if refs_l else "none", missing_names_count="", missing_names="", stock_host="", golden_valid_runs=""))
    rows += harnesses
    rows.sort(key=lambda r: r["path"])
    return rows, gi, surf


def runner_label(r):
    if r.endswith("sim_probe/probe_files.rs"):
        return "example:lua/item_probe"
    if "/examples/" in r:
        crate = re.sub(r".*/crates/", "", "/" + r).split("/examples/")[0].split("/")[-1]
        return f"example:{crate}/{os.path.basename(r)[:-3]}"
    if r.startswith("tools/parity/"):
        return "harness:" + r.split("/")[2]
    if "/tests/" in r:
        return "test:" + re.sub(r"^crates/", "", r)
    return "crate:" + re.sub(r"^crates/", "", r)


def doc_of(text):
    import ast
    try:
        doc = ast.get_docstring(ast.parse(text))
    except (SyntaxError, ValueError):
        doc = None
    if doc:
        return " ".join(doc.split("\n\n")[0].split())[:170]
    for ln in text.splitlines()[:6]:
        if ln.startswith("# "):
            return ln[2:].strip()[:170]
    return ""


def needs_of(path, src, bot, gi, host):
    parts = Path(path).parts
    code = strip_lua(src)
    needs = []
    if "client_mods" in parts or parts[2:3] == ("ui",) or CLIENT_SIGNALS.search(code):
        needs.append("client")
    if bot or PLAYER_SIGNALS.search(code):
        needs.append("player")
    if WORLD_SIGNALS.search(code):
        needs.append("world")
    return "+".join(needs) or "server"


def harness_rows(gi):
    import tomllib
    rows = []
    base = ROOT / "tools" / "parity"
    for d in sorted(os.listdir(base)):
        p = base / d
        if not p.is_dir() or d in ("__pycache__", "probe_inventory"):
            continue
        sc = p / "scenario.toml"
        meta = {}
        if sc.is_file():
            try:
                meta = tomllib.loads(sc.read_text())
            except Exception:
                meta = {}
        oracle = meta.get("oracle", {}) or {}
        runner = meta.get("runner", {}) or {}
        gdir = oracle.get("golden_dir", "")
        refs = golden_refs(read(sc), gi) if sc.is_file() else set()
        if gdir:
            m = GOLD_PATH.search(gdir)
            if m:
                refs.add((m.group(1), None))
        refs_l = sorted(refs, key=lambda x: (x[0], x[1] or ""))
        golden = short_list([f".local/golden/{f}" + (f"/{g}" if g else "") for f, g in refs_l]) or "none"
        quality = "n/a"
        run_id = ""
        if refs_l:
            dsc = gi.describe(*refs_l[0])
            run_id, quality = dsc[1], dsc[0].replace(".local/golden/", "") + ": " + dsc[2]
        compare = runner.get("compare", "")
        probes = runner.get("probes", [])
        ours = short_list([re.sub(r"\{engine_out\}", "OUT", s)[:60] for s in probes], 2)
        readme = read(p / "README.md")
        title = ""
        for ln in readme.splitlines():
            if ln.strip():
                title = ln.lstrip("# ").strip()
                break
        status = "registered" if sc.is_file() else "no scenario.toml (not in the runner)"
        has_golden = bool(oracle) or any(c.startswith(".local/golden") for c in runner.get("inputs", []))
        rows.append(dict(path=f"tools/parity/{d}/", area="parity_harness", kind="harness",
                         golden=golden if golden != "none" else ("case-file goldens (see inputs)" if has_golden else "none"),
                         run_id=run_id, checker=clean(compare)[:80], our_runner=ours or "none",
                         needs="client" if "client" in d or d.startswith(("ui_", "render", "camera", "player_motion", "locomotion")) else "-",
                         engine_names_count="", golden_quality=quality, runnable_today="yes" if probes else "n/a",
                         note=clean(f"{status}; tier={meta.get('harness', {}).get('tier', '?')}; {title}")[:170], golden_match="scenario.toml" if refs_l else "none",
                         missing_names_count="", missing_names="", stock_host=oracle.get("scenario", ""), golden_valid_runs=""))
    return rows


def golden_rows(gi, inv_rows):
    rows = []
    for fam in sorted(gi.families):
        base = gi.families[fam]
        runs = gi.runs(fam)
        valid = [r for r in runs if r.valid]
        dis = [r for r in runs if r.discarded]
        files = sum(1 for _ in base.rglob("*") if _.is_file())
        flags = collections.Counter()
        for r in valid:
            for f in r.quality_flags(fam):
                flags[f] += 1
        key = f".local/golden/{fam}"
        probes_n = sum(1 for r in inv_rows if r["path"].endswith(".lua") and any(g == key or g.startswith(key + "/") for g in r["golden"].split("; ")))
        readers = sum(1 for r in inv_rows if r["path"].endswith(".py") and any(g == key or g.startswith(key + "/") for g in r["golden"].split("; ")))
        rows.append([fam, len(runs), len(valid), len(dis), files, "; ".join(f"{n} x {f}" for f, n in sorted(flags.items())) or ("loose files only" if not runs else ""), probes_n, readers])
    return rows


def write_tsv(path, header, rows):
    lines = ["\t".join(header)] + ["\t".join(clean(c) for c in r) for r in rows]
    return "\n".join(lines) + "\n"


OUT_MD = ROOT / "docs" / "parity" / "probe-inventory.md"
MD_BEGIN, MD_END = "<!-- counts:begin (written by build.py) -->", "<!-- counts:end -->"
KINDS = ["harness", "rule checker", "capture or runner tool", "data tool"]


def table(header, body):
    return "\n".join(["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"] + ["| " + " | ".join(str(c) for c in r) + " |" for r in body])


def is_probe(r):
    return r["path"].endswith(".lua") and r["path"].startswith("tests/oracle/") and not r["runnable_today"].startswith("n/a")


def report(rows, gi, surf):
    out = []
    lua = [r for r in rows if r["path"].endswith(".lua")]
    py = [r for r in rows if r["path"].endswith(".py")]
    har = [r for r in rows if r["path"].startswith("tools/parity/")]
    probes = [r for r in lua if is_probe(r)]
    out.append(f"Rows: {len(rows)} = {len(lua)} Lua files + {len(py)} Python scripts + {len(har)} harness folders. "
               f"Of the Lua files, {len(probes)} are probes under tests/oracle, {sum(1 for r in lua if r['runnable_today'].startswith('n/a (lib'))} are shared libraries or drivers, "
               f"{sum(1 for r in lua if r['runnable_today'] == 'n/a (stock tool)')} are stock-side tool files (tools/oracle_mod).\n")
    out.append("### By class\n")
    out.append(table(["kind", "Lua", "Python", "harness folders", "all"],
                     [[k, sum(1 for r in lua if r["kind"] == k), sum(1 for r in py if r["kind"] == k), sum(1 for r in har if r["kind"] == k),
                       sum(1 for r in rows if r["kind"] == k)] for k in KINDS]))
    out.append("\n### By area\n")
    areas = sorted({r["area"] for r in rows}, key=lambda a: (-sum(1 for r in rows if r["area"] == a), a))
    out.append(table(["area", "Lua", "Python", "harness", "rule checker", "capture or runner", "data tool", "probes runnable today", "after names", "needs client", "no golden"],
                     [[a, sum(1 for r in lua if r["area"] == a), sum(1 for r in py if r["area"] == a),
                       sum(1 for r in rows if r["area"] == a and r["kind"] == "harness"),
                       sum(1 for r in rows if r["area"] == a and r["kind"] == "rule checker"),
                       sum(1 for r in rows if r["area"] == a and r["kind"] == "capture or runner tool"),
                       sum(1 for r in rows if r["area"] == a and r["kind"] == "data tool"),
                       sum(1 for r in probes if r["area"] == a and r["runnable_today"] == "yes"),
                       sum(1 for r in probes if r["area"] == a and r["runnable_today"] == "after names"),
                       sum(1 for r in probes if r["area"] == a and r["runnable_today"] == "needs client"),
                       sum(1 for r in probes if r["area"] == a and r["runnable_today"] == "no golden")] for a in areas]))
    out.append("\n### Probes under tests/oracle: can they run on our side today\n")
    cnt = collections.Counter(r["runnable_today"] for r in probes)
    out.append(table(["runnable_today", "probes"], [[k, cnt[k]] for k in ("yes", "after names", "needs client", "no golden", "unknown") if cnt.get(k)]))
    out.append("\n### How the golden of a probe was found\n")
    gm = collections.Counter(r["golden_match"].split(" (")[0] for r in probes)
    explain = {"meta": "the sim run's meta.json names the probe file", "scratch copy: content": "the run played a joined scratch copy that holds the probe's whole text",
               "scratch copy: content, edited since": "same, but only 90 percent of the probe's lines are in the copy: the probe changed after the run",
               "run record": "result.json of a client run under .local/ui or .local/motion names the script", "name": "probe name equals a golden entry's name",
               "cited": "a doc, spec or script line names the probe with one golden or run id (no other probe or golden on the line)",
               "scratch output": "output files `.local/<tool>/<stem>.*` of the probe (not a curated golden)", "unknown": "no match found: ask the author or re-run",
               "cited but ambiguous": "cited with more than three goldens: not used", "none (library)": "a shared library or driver", "none": "stock-side tool or no golden family"}
    out.append(table(["match", "probes", "meaning"], [[k, v, explain.get(k, "")] for k, v in sorted(gm.items(), key=lambda x: -x[1])]))
    # missing names
    blocked = [r for r in probes if r["runnable_today"] == "after names" and r["missing_names"]]
    per = collections.Counter()
    for r in blocked:
        for n in r["missing_names"].split(","):
            per[n] += 1
    allp = collections.Counter()
    for r in probes:
        for n in (r["missing_names"] or "").split(","):
            if n:
                allp[n] += 1
    out.append("\n### The 30 engine names that block most probes\n")
    out.append("Names are bare (the class is not resolved), counted over the %d probes that have a golden, are not client-only and are not yet runnable; the second count is over all %d probes.\n" % (len(blocked), len(probes)))
    out.append(table(["name", "probes blocked", "all probes using it"], [[n, c, allp[n]] for n, c in sorted(per.items(), key=lambda x: (-x[1], x[0]))[:30]]))
    # stale
    out.append("\n### Goldens that need a re-capture\n")
    stale = collections.defaultdict(list)
    for r in probes:
        q = r["golden_quality"]
        if "pre-fix screens" in q:
            stale["pre-fix screens runs"].append(r["path"])
        if r["golden_valid_runs"] == 0 or r["golden_valid_runs"] == "0":
            stale["golden matched but no valid run (only discarded or invalid runs)"].append(r["path"])
        if r["golden_match"] == "scratch copy: content, edited since":
            stale["probe edited since the run (90 percent of its lines are in the played copy)"].append(r["path"])
        if "older sim tool" in q:
            stale["older sim tool"].append(r["path"])
    out.append(table(["reason", "probes"], [[k, len(v)] for k, v in sorted(stale.items())]))
    # checkers
    feed = collections.Counter()
    for r in probes:
        for c in (r["checker"] or "").split("; "):
            if c and not c.startswith("+"):
                feed[c] += 1
    rc = {r["path"]: r for r in py}
    out.append("\n### Rule checkers by the probes whose goldens they read (they become harnesses when our side feeds them)\n")
    body = [[c, rc[c]["kind"] if c in rc else "?", n, sum(1 for r in probes if c in (r["checker"] or "") and r["runnable_today"] in ("yes", "after names"))]
            for c, n in sorted(feed.items(), key=lambda x: (-x[1], x[0]))[:25]]
    out.append(table(["checker", "class", "probes whose golden it reads", "of them with a runner or only names missing"], body))
    # sw2 list
    wired = [r for r in probes if r["our_runner"]]
    cand = [r for r in probes if not r["our_runner"] and r["runnable_today"] == "after names" and r["golden_match"] in ("meta", "scratch copy: content", "name")
            and "client" not in r["needs"].split("+") and r["engine_names_count"] not in ("", "unknown") and r["checker"]]
    cand.sort(key=lambda r: (int(r["missing_names_count"]), int(r["engine_names_count"]), r["path"]))
    out.append("\n### Probes that already have a runner on our side\n")
    out.append(f"{len(wired)} probes are named by a file of our side (an example, a test, a harness folder or the probe host's file list); of them "
               f"{sum(1 for r in wired if r['runnable_today'] == 'yes')} miss no engine name by the bare-name scan.\n")
    out.append("\n### First probes to wire for SW2 (no runner yet, an exact golden with a valid run, a checker that reads it, server side only; fewest missing names first)\n")
    out.append(table(["probe", "golden", "run id", "checker", "names", "missing"],
                     [[r["path"], r["golden"][:46], r["run_id"], r["checker"][:46], r["engine_names_count"], r["missing_names_count"]] for r in cand[:20]]))
    return "\n".join(out) + "\n"


def write_md(text):
    md = OUT_MD.read_text() if OUT_MD.is_file() else f"{MD_BEGIN}\n{MD_END}\n"
    if MD_BEGIN not in md or MD_END not in md:
        return False
    head, rest = md.split(MD_BEGIN, 1)
    tail = rest.split(MD_END, 1)[1]
    OUT_MD.write_text(head + MD_BEGIN + "\n" + text + MD_END + tail)
    return True


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="exit 1 when the committed TSV differs")
    ap.add_argument("--summary", action="store_true", help="print the counts as well")
    args = ap.parse_args()
    rows, gi, surf = build()
    tsv = write_tsv(OUT_TSV, COLUMNS, [[r[c] for c in COLUMNS] for r in rows])
    grows = golden_rows(gi, rows)
    gtsv = write_tsv(OUT_GOLDEN_TSV, ["family", "run_folders", "valid", "discarded", "files", "quality_flags", "lua_probes_matched", "python_readers"], grows)
    if not surf.ok:
        print("note: .local/lua-api/surface.txt missing: engine name columns are `unknown`", file=sys.stderr)
    if not GOLDEN.is_dir():
        print("note: .local/golden missing: goldens are `unknown`", file=sys.stderr)
    if args.check:
        same = OUT_TSV.is_file() and OUT_TSV.read_text() == tsv and OUT_GOLDEN_TSV.is_file() and OUT_GOLDEN_TSV.read_text() == gtsv \
            and OUT_MD.is_file() and report(rows, gi, surf) in OUT_MD.read_text()
        print("probe inventory: up to date" if same else "probe inventory: differs; run build.py")
        return 0 if same else 1
    OUT_TSV.write_text(tsv)
    OUT_GOLDEN_TSV.write_text(gtsv)
    print(f"wrote {rel(OUT_TSV)} ({len(rows)} rows) and {rel(OUT_GOLDEN_TSV)} ({len(grows)} rows)")
    text = report(rows, gi, surf)
    print("counts section of probe-inventory.md " + ("updated" if write_md(text) else "NOT updated (markers missing)"))
    if args.summary:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
