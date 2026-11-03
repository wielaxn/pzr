"""A model of the UI skin scripts written from spec/data/xui-skins.md (rules S1 to S20): reads the install's xuiSkin
blocks, builds each skin the way the spec says, and offers the lookups. Used by check_skins.py. Stdlib only."""
import json
import re
from collections import OrderedDict
from pathlib import Path

import blockreader as br

ROOT = br.ROOT
SCRIPTS = Path(json.loads(json.dumps(0)) or 0) if False else None  # placeholder, set by load()


def java_hash(text):
    h = 0
    data = text.encode("utf-16-le")
    for i in range(0, len(data), 2):
        h = (31 * h + int.from_bytes(data[i:i + 2], "little")) & 0xFFFFFFFF
    return h


def java_hashmap_order(keys):
    """Keys in the iteration order of a java.util.HashMap filled with them in the given order (no removals)."""
    n = len(keys)
    t = 16
    while n > 0.75 * t:
        t *= 2
    return sorted(keys, key=lambda k: ((java_hash(k) ^ (java_hash(k) >> 16)) & (t - 1)))


class EntityUi:
    FIELDS = ("window", "style", "can_open", "open", "display", "desc", "build_desc", "icon")

    def __init__(self):
        for f in self.FIELDS:
            setattr(self, f, None)
        self.clear = False
        self.components = {}

    def copy(self):
        c = EntityUi()
        for f in self.FIELDS:
            setattr(c, f, getattr(self, f))
        c.components = {k: dict(v) for k, v in self.components.items()}
        return c


class SkinScript:
    def __init__(self, name):
        self.name = name
        self.imports = []
        self.default = EntityUi()
        self.entities = OrderedDict()
        self.styles = OrderedDict()   # class -> {"default": {key: val}, "blocks": {alias: {key: val}}}
        self.colors = OrderedDict()
        self.errors = []


def trim_quotes(v):
    if len(v) >= 2 and v[0] == '"' and v[-1] == '"':
        return v[1:-1]
    return v


def parse_color(val):
    r = g = b = a = None
    parts = val.split(":")
    vals = [0.0, 0.0, 0.0, 1.0]  # a new colour is black and opaque (E32)
    if len(parts) > 1 and parts[0].strip().lower() == "rgb":
        for i in range(1, len(parts)):
            if i <= 4:
                vals[i - 1] = float(parts[i].strip()) / 255.0
    else:
        for i in range(len(parts)):
            if i <= 3:
                vals[i] = float(parts[i].strip())
    return tuple(vals)


def load_body(script, block, recipe_names):
    """One definition (body) of a skin."""
    for ch in block.children:
        t = ch.type.lower()
        if t == "imports":
            for v in ch.values:
                s = v.strip()
                if s:
                    script.imports.append(s)
        elif t == "entity":
            load_entity(script, ch, recipe_names)
        elif t == "colors":
            for k, v in ch.kv():
                if k and v:
                    script.colors[k] = parse_color(v)
        else:
            load_style_block(script, ch)


def load_entity(script, block, recipe_names):
    if not block.id.strip():
        ui = script.default
    else:
        if block.id.lower() == "default":
            raise ValueError("default protected")
        ui = script.entities.setdefault(block.id, EntityUi())
    for k, v in block.kv():
        if not k or not v:
            continue
        kl = k.lower()
        if kl == "luawindowclass":
            ui.window = v
        elif kl == "xuistyle":
            ui.style = v
        elif kl == "luacanopenwindow":
            ui.can_open = v
        elif kl == "luaopenwindow":
            ui.open = v
        elif kl == "displayname":
            plain = v.replace(" ", "")
            translated = recipe_names.get(plain)
            if translated and translated.lower() != plain.lower():
                v = translated
            ui.display = v
        elif kl == "description":
            ui.desc = v
        elif kl == "builddescription":
            ui.build_desc = v
        elif kl == "icon":
            ui.icon = v
        elif kl == "clearcomponents":
            ui.clear = v.lower() == "true"
    for ch in block.children:
        if ch.type.lower() == "components":
            load_components(ui, ch)


def load_components(ui, block):
    for k, v in block.kv():
        if k and v:
            panel, style = v, None
            if ":" in v:
                s = v.split(":")
                panel, style = s[0], s[1]
            info = ui.components.setdefault(k, {})
            info["panel"] = panel
            if style is not None:
                info["style"] = style
    for ch in block.children:
        info = ui.components.setdefault(ch.type, {})
        for k, v in ch.kv():
            if not k or not v:
                continue
            kl = k.lower()
            if kl == "luapanelclass":
                info["panel"] = v
            elif kl == "xuistyle":
                info["style"] = v
            elif kl == "displayname":
                info["display"] = v
            elif kl == "icon":
                info["icon"] = v
            elif kl == "listorderz":
                info["order"] = int(v)
            elif kl == "enabled":
                info["enabled"] = v.lower() == "true"


def load_style_block(script, block):
    entry = script.styles.setdefault(block.type, {"default": {}, "blocks": OrderedDict()})
    if not block.id.strip():
        target = entry["default"]
    else:
        if block.id.lower() == "default" or "." in block.id:
            raise ValueError("bad style name")
        target = entry["blocks"].setdefault(block.id, {})
    for k, v in block.kv():
        if k:
            v = trim_quotes(v)
            target[k] = v if v and v.lower() not in ("nil", "null") else None


class Skin:
    """The built skin (the spec's S-rules for merging imports)."""

    def __init__(self, scripts, name):
        self.name = name
        s = scripts[name]
        self.colors = {}
        self.default = EntityUi()
        self.entities = {}
        self.styles = {}   # class -> {"default": ordered [(key, val)], "blocks": {alias: ordered [(key,val)]}}
        imps = [scripts[i] for i in s.imports]
        for i in imps:
            self.colors.update(i.colors)
        self.colors.update(s.colors)
        for src in imps + [s]:
            self._load_entity_ui(self.default, src.default)
            self._load_default_styles(src)
        for src in imps + [s]:
            for alias, eu in java_hashmap_items(src.entities):
                st = self.entities.get(alias)
                if st is None:
                    st = self.default.copy()
                    self.entities[alias] = st
                self._load_entity_ui(st, eu)
            self._load_styles(src)

    @staticmethod
    def _load_entity_ui(style, eu):
        for f in EntityUi.FIELDS:
            if getattr(eu, f) is not None:
                setattr(style, f, getattr(eu, f))
        if eu.clear:
            style.components = {}
        for ct, info in eu.components.items():
            cur = style.components.setdefault(ct, {"enabled": True, "order": 0})
            for k, v in info.items():
                cur[k] = v

    def _style_entry(self, cls):
        return self.styles.setdefault(cls, {"default": None, "blocks": OrderedDict()})

    def _load_default_styles(self, src):
        for cls, ent in java_hashmap_items(src.styles):
            e = self._style_entry(cls)
            if e["default"] is None:
                e["default"] = OrderedDict()
            for k, v in java_hashmap_items(ent["default"]):
                e["default"][k] = v

    def _load_styles(self, src):
        for cls, ent in java_hashmap_items(src.styles):
            e = self._style_entry(cls)
            for alias, vals in java_hashmap_items(ent["blocks"]):
                cur = e["blocks"].get(alias)
                if cur is None:
                    cur = OrderedDict(e["default"] or {})
                    e["blocks"][alias] = cur
                for k, v in java_hashmap_items(vals):
                    cur[k] = v


def java_hashmap_items(d):
    return [(k, d[k]) for k in java_hashmap_order(list(d.keys()))]


def recipe_name_table(media):
    path = media / "lua" / "shared" / "Translate" / "EN" / "Recipes.json"
    return {k: v for k, v in json.loads(path.read_text(encoding="utf-8")).items() if v}


def skin_files(scripts_dir):
    """(relative path, text) of every .txt under entities/ and xui/ in the load order of the file walk."""
    out = []
    for rel, full in pzscript.script_files(scripts_dir):
        out.append((rel, full))
    return out


import pzscript  # noqa: E402,F401  (after the function definitions for readability of the model)


def load_skins(scripts_dir, recipe_names, mod_dirs=()):
    """The skin scripts of the install, then of the given mod script directories (loaded after the install), in file
    order; a skin outside module Base is not a skin."""
    scripts = OrderedDict()
    sources = [(rel, full) for rel, full in pzscript.script_files(scripts_dir)
               if rel.startswith("entities/") or rel.startswith("xui/")]
    for mod in mod_dirs:
        sources += pzscript.script_files(mod)
    for rel, full in sources:
        text = open(full, encoding="utf-8", errors="replace").read()
        for module, block in br.top_blocks(text, "xuiSkin"):
            if module != "Base":
                continue
            name = block.id
            sc = scripts.setdefault(name, SkinScript(name))
            load_body(sc, block, recipe_names)
    return scripts
