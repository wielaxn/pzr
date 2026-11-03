#!/usr/bin/env python3
"""Reference reader for vehicle scripts and vehicle templates, written from spec/data/vehicles.md (observations only).
Evidence tool for the spec writer; it is not the engine's parser. Python 3.11+, standard library only.

It recomputes, from the install's scripts, the values the scripts_dump scenario reads from the game (the "vehicle" and
"vehicle_template" lines), so that check_vehicles.py can compare them with a golden run.
"""
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import pzscript  # noqa: E402


def f32(x):
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return float("inf") if x > 0 else float("-inf")


def f7(x):
    return "%.7f" % x


class Block:
    def __init__(self):
        self.type = None
        self.id = None
        self.elements = []      # Value (str) or Block in reading order

    @property
    def values(self):
        return [e for e in self.elements if isinstance(e, str)]

    @property
    def children(self):
        return [e for e in self.elements if isinstance(e, Block)]


def read_block(s, start, block):
    """The generic block rule: a '{' opens a child whose header is the text since the last ',' '{' or '}'; a ','
    ends a value; a '}' ends the block."""
    i = start
    while i < len(s):
        c = s[i]
        if c == "{":
            child = Block()
            block.elements.append(child)
            words = s[start:i].strip().split()
            child.type = words[0] if words else ""
            child.id = words[1] if len(words) > 1 else None
            i = read_block(s, i + 1, child)
            start = i
            i += 1          # the character right after a closing brace is not looked at (a comma there is lost)
            continue
        if c == "}":
            return i + 1
        if c == ",":
            block.elements.append(s[start:i])
            start = i + 1
        i += 1
    return i


def parse(text):
    root = Block()
    read_block(text, 0, root)
    return root


def tokens(module_text):
    """Top level blocks of a module body as raw token texts."""
    out, depth, start = [], 0, 0
    for i, c in enumerate(module_text):
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                out.append(module_text[start:i + 1].strip())
                start = i + 1
    return out


def definitions(scripts_dir, more_dirs=()):
    """({vehicle name: [body, ...]}, {template name: body}) of module Base in load order, bodies as raw tokens.
    more_dirs are mod script folders: their files are read after all files of scripts_dir."""
    vehicles, templates = {}, {}
    files = pzscript.script_files(scripts_dir)
    for d in more_dirs:
        extra = pzscript.script_files(d)
        files = files + extra
    # files whose own name starts with template_ are read first (item-scripts "Files and order" rule 2)
    # (the two groups are each in path order; base game files before mod files)
    base_n = len(pzscript.script_files(scripts_dir))
    base, mods = files[:base_n], files[base_n:]
    tpl = lambda f: Path(f[1]).name.lower().startswith("template_")  # noqa: E731
    files = [f for f in base if tpl(f)] + [f for f in base if not tpl(f)] + \
            [f for f in mods if tpl(f)] + [f for f in mods if not tpl(f)]
    for _, path in files:
        text = pzscript.strip_comments(open(path, encoding="latin-1").read().replace("\r", ""))
        m = re.search(r"module\s+Base\s*\{", text)
        if not m:
            continue
        depth, i = 1, m.end()
        while depth and i < len(text):
            depth += {"{": 1, "}": -1}.get(text[i], 0)
            i += 1
        for tok in tokens(text[m.end():i - 1]):
            header = tok[:tok.index("{")].strip()
            kind = header.split()[0] if header.split() else ""
            if kind == "vehicle":
                vehicles.setdefault(header.replace("vehicle", "").strip(), []).append(tok)
            elif kind == "template":
                words = header.replace("template", "").split()
                if len(words) == 2 and words[0] == "vehicle":
                    templates[words[1]] = tok
    return vehicles, templates


def java_hash(text):
    h = 0
    data = text.encode("utf-16-le")
    for i in range(0, len(data), 2):
        h = (31 * h + int.from_bytes(data[i:i + 2], "little")) & 0xFFFFFFFF
    return h


def hash_order(names):
    size = 16
    while len(names) > 0.75 * size:
        size *= 2
    return sorted(names, key=lambda n: (java_hash(n) ^ (java_hash(n) >> 16)) & (size - 1))


class Failure(Exception):
    """A reading error: the whole script is removed."""


def split_first(s):
    """Top level entry rule: cut at every '=' and use the second piece; fewer than two pieces is an error."""
    pieces = s.split("=")
    while pieces and pieces[-1] == "":       # trailing empty pieces are dropped
        pieces.pop()
    if len(pieces) < 2:
        raise Failure("entry without a value: %r" % s)
    return pieces[0].strip(), pieces[1].strip()


def key_value(s):
    """Nested block entry rule: cut at the first '='; a missing '=' gives the whole text as key, empty value."""
    if "=" not in s:
        return s.strip(), ""
    k, v = s.split("=", 1)
    return k.strip(), v.strip()


def java_float(text):
    t = text.strip()
    if not t:
        raise Failure("empty number")
    t2 = t[:-1] if t[-1] in "fFdD" and not t.lower().startswith("0x") else t
    try:
        if t.lower().startswith(("0x", "+0x", "-0x")):
            return f32(float.fromhex(t))
        if re.fullmatch(r"[+-]?(NaN|Infinity)", t):
            return f32(float(t.replace("Infinity", "inf").replace("NaN", "nan")))
        if not re.fullmatch(r"[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?", t2):
            raise ValueError
        return f32(float(t2))
    except ValueError:
        raise Failure("bad float %r" % text)


def java_int(text):
    t = text.strip()
    if not re.fullmatch(r"[+-]?\d+", t):
        raise Failure("bad int %r" % text)
    v = int(t)
    if not -(2 ** 31) <= v < 2 ** 31:
        raise Failure("int out of range %r" % text)
    return v


def vec(text, n):
    parts = text.split(" ")
    if len(parts) < n:
        raise Failure("short vector %r" % text)
    return [java_float(p) for p in parts[:n]]


def blank_to_none(v):
    return None if v.strip() == "" else v


def parse_bool(v):
    return v.strip().lower() == "true"


class Anim:
    def __init__(self):
        self.id = None; self.anim = None; self.rate = 1.0; self.animate = True; self.loop = False
        self.reverse = False; self.offset = [0.0] * 3; self.angle = [0.0] * 3; self.sound = None


class Model:
    def __init__(self):
        self.id = None; self.file = None; self.scale = 1.0; self.offset = [0.0] * 3; self.rotate = [0.0] * 3
        self.parent = None; self.self_ = None; self.ignore_scale = False

    def copy(self):
        m = Model(); m.__dict__.update({k: (list(v) if isinstance(v, list) else v) for k, v in self.__dict__.items()})
        return m


class Part:
    def __init__(self):
        self.id = "Unknown"; self.parent = None; self.item_type = None; self.container = None; self.area = None
        self.mechanic_area = None; self.wheel = None; self.tables = None; self.lua = None; self.models = None
        self.set_all_models_visible = True; self.door = None; self.window = None; self.anims = None
        self.category = None; self.specific_item = True; self.mechanic_require_key = False
        self.repair_mechanic = False; self.has_lights_rear = False; self.durability = 0.0

    def copy(self):
        import copy
        return copy.deepcopy(self)


class Script:
    def __init__(self, templates):
        self.templates = templates
        self.models = []; self.attachments = []; self.areas = []; self.parts = []; self.wheels = []
        self.crawl_wheels = []; self.passengers = []; self.physics = []; self.skins = []
        self.mass = 800.0; self.com = [0.0] * 3; self.extents = [0.75, 0.5, 2.0]
        self.shadow_extents = [0.0, 0.0]; self.shadow_offset = [0.0, 0.0]
        self.had_shadow_extents = False; self.had_shadow_offset = False
        self.extents_offset = [0.5, 0.5]; self.chassis = [0.0] * 3
        self.suspension_travel = f32(500.0); self.suspension_rest = f32(0.6)
        self.values = {}                    # simple keys: name -> value
        self.sound_specified = set()
        self.lightbar = False
        self.enabled = True; self.debug_only = False
        self.max_speed = 20.0; self.special_key_ring = None; self.zombie_type = None
        self.mechanic_type = 0
        self.crawl = []

    # --- reading -----------------------------------------------------------------------------------------------
    def load(self, body):
        root = parse(body)
        block = root.children[0]
        for v in block.values:
            k, val = key_value(v)
            if not k or not val:
                continue
            if k.lower() == "enabled":
                self.enabled = val.lower() == "true"
            elif k.lower() == "debugonly":
                self.debug_only = val.lower() == "true"
        for e in block.elements:
            if isinstance(e, str):
                self.load_value(e)
            else:
                self.load_child(e)

    FLOAT_KEYS = {"mass": "mass", "engineForce": "engineForce", "engineIdleSpeed": "engineIdleSpeed",
                  "rollInfluence": "rollInfluence", "steeringIncrement": "steeringIncrement",
                  "steeringClamp": "steeringClamp", "suspensionStiffness": "suspensionStiffness",
                  "suspensionDamping": "suspensionDamping", "suspensionCompression": "suspensionCompression",
                  "wheelFriction": "wheelFriction", "stoppingMovementForce": "stoppingMovementForce",
                  "maxSpeed": "maxSpeed", "maxSpeedReverse": "maxSpeedReverse", "playerDamageProtection": "pdp",
                  "gearRatioR": "gr0", "gearRatio1": "gr1", "gearRatio2": "gr2", "gearRatio3": "gr3",
                  "gearRatio4": "gr4", "gearRatio5": "gr5", "gearRatio6": "gr6", "gearRatio7": "gr7",
                  "gearRatio8": "gr8"}
    INT_KEYS = {"gearRatioCount": "gearRatioCount", "frontEndDurability": "frontEnd", "rearEndDurability": "rearEnd",
                "storageCapacity": "storage", "engineLoudness": "engineLoudness", "engineQuality": "engineQuality",
                "seats": "seats", "engineRepairLevel": "engineRepairLevel", "specialLootChance": "specialLootChance",
                "specialKeyRingChance": "specialKeyRingChance"}
    BOOL_KEYS = {"textureMaskEnable": "textureMaskEnable", "isSmallVehicle": "isSmallVehicle", "hasSiren": "hasSiren",
                 "notKillCrops": "notKillCrops", "hasLighter": "hasLighter", "neverSpawnKey": "neverSpawnKey",
                 "useChassisPhysicsCollision": "useChassis"}
    TEXT_KEYS = {"engineRPMType": "engineRpmType", "carMechanicsOverlay": "carMechanicsOverlay",
                 "carModelName": "carModelName"}
    TEXTURE_KEYS = ("textureRust", "textureMask", "textureLights", "textureDamage1Overlay", "textureDamage1Shell",
                    "textureDamage2Overlay", "textureDamage2Shell", "textureShadow")

    def load_value(self, raw):
        k, v = split_first(raw)
        vals = self.values
        if k == "extents":
            self.extents = vec(v, 3)
        elif k == "shadowExtents":
            self.shadow_extents = vec(v, 2); self.had_shadow_extents = True
        elif k == "shadowOffset":
            self.shadow_offset = vec(v, 2); self.had_shadow_offset = True
        elif k == "physicsChassisShape":
            self.chassis = vec(v, 3)
        elif k == "extentsOffset":
            self.extents_offset = vec(v, 2)
        elif k == "centerOfMassOffset":
            self.com = vec(v, 3)
        elif k.lower() == "offroadefficiency":
            vals["offroadEfficiency"] = java_float(v)
        elif k.lower() == "animaltrailersize":
            vals["animalTrailerSize"] = java_float(v)
        elif k == "mass":
            self.mass = java_float(v)
        elif k in self.FLOAT_KEYS:
            vals[self.FLOAT_KEYS[k]] = java_float(v)
        elif k in self.INT_KEYS:
            vals[self.INT_KEYS[k]] = java_int(v)
        elif k in self.BOOL_KEYS:
            vals[self.BOOL_KEYS[k]] = parse_bool(v)
        elif k in self.TEXT_KEYS:
            vals[self.TEXT_KEYS[k]] = v
        elif k in self.TEXTURE_KEYS:
            vals[k] = blank_to_none(v)
        elif k == "maxSuspensionTravelCm":
            self.suspension_travel = java_float(v)
        elif k == "suspensionRestLength":
            self.suspension_rest = java_float(v)
        elif k == "mechanicType":
            self.mechanic_type = java_int(v)
        elif k == "forcedColor":
            h = v.split(" ")
            vals["forced"] = [java_float(h[0]), java_float(h[1]), java_float(h[2])]
        elif k == "zombieType":
            self.zombie_type = [x.strip() for x in v.split(";")]
        elif k == "specialKeyRing":
            self.special_key_ring = [x.strip() for x in v.split(";") if x.strip()]
        elif k == "template":
            self.load_template(v)
        elif k == "template!":
            t = self.templates.get(v)
            if t is not None:
                self.load(t)
        # every other key is ignored

    # --- nested blocks -----------------------------------------------------------------------------------------
    def load_child(self, c):
        t = c.type
        if t == "area":
            self.load_area(c)
        elif t == "attachment":
            self.load_attachment(c)
        elif t == "model":
            self.load_model(c, self.models)
        elif t == "part":
            if c.id is not None and "*" in c.id:
                pattern = c.id
                for p in list(self.parts):
                    if glob_match(pattern, p.id):
                        c.id = p.id
                        self.load_part(c)
            else:
                self.load_part(c)
        elif t == "passenger":
            if c.id is not None and "*" in c.id:
                pattern = c.id
                for p in list(self.passengers):
                    if glob_match(pattern, p["id"]):
                        c.id = p["id"]
                        self.load_passenger(c)
            else:
                self.load_passenger(c)
        elif t == "physics":
            shape = self.load_physics(c)
            if shape is not None and len(self.physics) < 10:
                self.physics.append(shape)
        elif t == "skin":
            skin = {}
            for v in c.values:
                k, val = key_value(v)
                if k == "texture" or k in self.TEXTURE_KEYS:
                    skin["texture" if k == "texture" else k] = blank_to_none(val)
            if skin.get("texture") and skin["texture"].strip():
                self.skins.append(skin)
        elif t == "wheel":
            self.load_wheel(c, False)
        elif t == "crawlThroughWheel":
            self.load_wheel(c, True)
        elif t == "lightbar":
            for v in c.values:
                k, val = key_value(v)
                if k == "leftCol" or k == "rightCol":
                    pieces = val.split(";")
                    [java_float(pieces[i]) for i in range(3)]
                self.lightbar = True
                if not any(p.id == "lightbar" for p in self.parts):
                    part = Part(); part.id = "lightbar"
                    self.parts.append(part)
        elif t == "sound":
            for v in c.values:
                k, val = key_value(v)
                self.sound_specified.add(k)

    def load_area(self, c):
        a = next((a for a in self.areas if a["id"] == c.id), None)
        if a is None:
            a = {"id": c.id, "x": 0.0, "y": 0.0, "w": 0.0, "h": 0.0}
            self.areas.append(a)
        for v in c.values:
            k, val = key_value(v)
            if k == "xywh":
                p = val.split(" ")
                a["x"], a["y"], a["w"], a["h"] = (java_float(p[i]) for i in range(4))

    def load_attachment(self, c):
        a = next((a for a in self.attachments if a["id"] == c.id), None)
        if a is None:
            a = {"id": c.id, "bone": None, "offset": [0.0] * 3, "rotate": [0.0] * 3, "scale": 1.0, "can": None,
                 "zoffset": 0.0, "update": True}
            self.attachments.append(a)
        for v in c.values:
            k, val = key_value(v)
            if k == "bone":
                a["bone"] = val
            elif k == "offset":
                a["offset"] = vec(val, 3)
            elif k == "rotate":
                a["rotate"] = vec(val, 3)
            elif k == "canAttach":
                a["can"] = val.split(";")
            elif k == "zoffset":
                a["zoffset"] = java_float(val)
            elif k == "updateconstraint":
                a["update"] = parse_bool(val)

    @staticmethod
    def find_model(models, mid):
        for m in models:
            if (not (m.id or "").strip() and not (mid or "").strip()) or (m.id is not None and m.id == mid):
                return m
        return None

    def load_model(self, c, models):
        m = self.find_model(models, c.id)
        if m is None:
            m = Model(); m.id = c.id; models.append(m)
        for v in c.values:
            k, val = key_value(v)
            if k == "file":
                m.file = val
            elif k == "offset":
                m.offset = vec(val, 3)
            elif k == "rotate":
                m.rotate = vec(val, 3)
            elif k == "scale":
                m.scale = java_float(val)
            elif k == "attachmentParent":
                m.parent = val or None
            elif k == "attachmentSelf":
                m.self_ = val or None
            elif k.lower() == "ignorevehiclescale":
                m.ignore_scale = parse_bool(val)
        return m

    def load_wheel(self, c, crawl):
        w = next((w for w in self.wheels if w["id"] == c.id), None)
        if w is None:
            w = {"id": c.id, "model": None, "front": False, "offset": [0.0] * 3, "radius": 0.5, "width": 0.4}
            (self.crawl_wheels if crawl else self.wheels).append(w)
        for v in c.values:
            k, val = key_value(v)
            if k == "model":
                w["model"] = val
            elif k == "front":
                w["front"] = parse_bool(val)
            elif k == "offset":
                w["offset"] = vec(val, 3)
            elif k == "radius":
                w["radius"] = java_float(val)
            elif k == "width":
                w["width"] = java_float(val)

    def load_passenger(self, c):
        p = next((p for p in self.passengers if p["id"] == c.id), None)
        if p is None:
            p = {"id": c.id, "anims": [], "switch": [], "positions": [], "area": None, "door": None, "door2": None,
                 "hasRoof": True, "showPassenger": False}
            self.passengers.append(p)
        for v in c.values:
            k, val = key_value(v)
            if k in ("area", "door", "door2"):
                p[k] = val
            elif k == "hasRoof":
                p["hasRoof"] = parse_bool(val)
            elif k == "showPassenger":
                p["showPassenger"] = parse_bool(val)
        for ch in c.children:
            if ch.type == "anim":
                self.load_anim(ch, p["anims"])
            elif ch.type == "position":
                self.load_position(ch, p["positions"])
            elif ch.type == "switchSeat":
                self.load_switch(ch, p)

    def load_anim(self, c, anims):
        a = next((a for a in anims if a.id == c.id), None)
        if a is None:
            a = Anim(); a.id = c.id; anims.append(a)
        for v in c.values:
            k, val = key_value(v)
            if k == "angle":
                a.angle = vec(val, 3)
            elif k == "anim":
                a.anim = val
            elif k == "animate":
                a.animate = parse_bool(val)
            elif k == "loop":
                a.loop = parse_bool(val)
            elif k == "reverse":
                a.reverse = parse_bool(val)
            elif k == "rate":
                a.rate = java_float(val)
            elif k == "offset":
                a.offset = vec(val, 3)
            elif k == "sound":
                a.sound = val

    def load_switch(self, c, p):
        s = next((s for s in p["switch"] if s["id"] == c.id), None)
        if not c.elements:
            if s is not None:
                p["switch"].remove(s)
            return
        if s is None:
            s = {"id": c.id, "anim": None, "rate": 1.0, "sound": None}
            p["switch"].append(s)
        for v in c.values:
            k, val = key_value(v)
            if k == "anim":
                s["anim"] = val
            elif k == "rate":
                s["rate"] = java_float(val)
            elif k == "sound":
                s["sound"] = val or None

    def load_position(self, c, positions):
        p = next((p for p in positions if p["id"] == c.id), None)
        if not c.elements:
            if p is not None:
                positions.remove(p)
            return
        if p is None:
            p = {"id": c.id, "offset": [0.0] * 3, "rotate": [0.0] * 3, "area": None}
            positions.append(p)
        for v in c.values:
            k, val = key_value(v)
            if k == "rotate":
                p["rotate"] = vec(val, 3)
            elif k == "offset":
                p["offset"] = vec(val, 3)
            elif k == "area":
                p["area"] = val or None

    def load_part(self, c):
        part = next((p for p in self.parts if p.id == c.id), None)
        if part is None:
            part = Part(); part.id = c.id; self.parts.append(part)
        for v in c.values:
            k, val = key_value(v)
            if k == "area":
                part.area = val or None
            if k == "mechanicArea":
                part.mechanic_area = val
            elif k == "itemType":
                part.item_type = val.split(";")
            elif k == "parent":
                part.parent = val or None
            elif k == "mechanicRequireKey":
                part.mechanic_require_key = parse_bool(val)
            elif k == "repairMechanic":
                part.repair_mechanic = parse_bool(val)
            elif k == "setAllModelsVisible":
                part.set_all_models_visible = parse_bool(val)
            elif k == "wheel":
                part.wheel = val
            elif k == "category":
                part.category = val
            elif k == "durability":
                part.durability = java_float(val)
            elif k == "specificItem":
                part.specific_item = parse_bool(val)
            elif k == "hasLightsRear":
                part.has_lights_rear = parse_bool(val)
        for ch in c.children:
            if ch.type == "anim":
                if part.anims is None:
                    part.anims = []
                self.load_anim(ch, part.anims)
            elif ch.type == "container":
                part.container = self.load_container(ch, part.container)
            elif ch.type == "door":
                part.door = True
            elif ch.type == "lua":
                lua = {}
                for v in ch.values:
                    if "=" not in v:
                        raise Failure("lua entry without '='")
                    k, val = key_value(v)
                    lua[k] = val
                part.lua = lua
            elif ch.type == "model":
                if part.models is None:
                    part.models = []
                self.load_model(ch, part.models)
            elif ch.type == "table":
                existing = (part.tables or {}).get(ch.id)
                table = self.load_table(ch, existing if isinstance(existing, dict) else None)
                if part.tables is None:
                    part.tables = {}
                part.tables[ch.id] = table
            elif ch.type == "window":
                w = {"openable": False}
                for v in ch.values:
                    k, val = key_value(v)
                    if k == "openable":
                        w["openable"] = parse_bool(val)
                part.window = w

    def load_container(self, c, existing):
        cont = existing or {"capacity": 0, "seat": -1, "seatId": None, "luaTest": None, "contentType": None,
                            "conditionAffectsCapacity": False, "soundMap": {}}
        for v in c.values:
            k, val = key_value(v)
            if k == "capacity":
                cont["capacity"] = java_int(val)
            elif k == "conditionAffectsCapacity":
                cont["conditionAffectsCapacity"] = parse_bool(val)
            elif k == "contentType":
                cont["contentType"] = val
            elif k == "seat":
                cont["seatId"] = val
            elif k == "soundMap":
                ss = re.split(r"\s+", val.strip()) if val.strip() else [""]
                if len(ss) == 2 and ss[0].strip():
                    cont["soundMap"][ss[0].strip()] = ss[1].strip()
            elif k == "test":
                cont["luaTest"] = val
        return cont

    @staticmethod
    def table_key(k):
        return float(k) if k.isdigit() and k != "" else k

    def load_table(self, c, existing):
        table = existing if existing is not None else {}
        for v in c.values:
            k, val = key_value(v)
            key = self.table_key(k)
            if val == "":
                table.pop(key, None)
            else:
                table[key] = val
        for ch in c.children:
            sub = table.get(self.table_key(ch.type))
            table[self.table_key(ch.type)] = self.load_table(ch, sub if isinstance(sub, dict) else None)
        return table

    def load_physics(self, c):
        types = {"box": 1, "sphere": 2, "mesh": 3}
        if c.id not in types:
            return None
        s = {"type": types[c.id], "offset": [0.0] * 3, "rotate": [0.0] * 3, "extents": [0.0] * 3, "radius": 0.0,
             "script": None}
        for v in c.values:
            k, val = key_value(v)
            kl = k.lower()
            if kl == "extents":
                s["extents"] = vec(val, 3)
            elif kl == "offset":
                s["offset"] = vec(val, 3)
            elif kl == "radius":
                s["radius"] = java_float(val)
            elif kl == "rotate":
                s["rotate"] = vec(val, 3)
            elif kl == "physicsshapescript":
                s["script"] = blank_to_none(val)
            elif kl == "scale":
                f = java_float(val)
                s["extents"] = [f, f, f]
        if s["type"] == 1 and min(s["extents"]) <= 0.0:
            return None
        if s["type"] == 2 and s["radius"] <= 0.0:
            return None
        if s["type"] == 3:
            if s["script"] is None:
                return None
            if s["extents"][0] <= 0.0:
                s["extents"] = [1.0] * 3
        return s

    # --- templates ---------------------------------------------------------------------------------------------
    def template_script(self, name):
        body = self.templates.get(name)
        if body is None:
            return None
        s = Script(self.templates)
        try:
            s.load(body)
        except (Failure, IndexError):
            pass            # the game logs the error and keeps what was read before it
        return s

    def load_template(self, text):
        if "/" in text:
            ss = text.split("/")
            if len(ss) == 0 or len(ss) > 3:
                return
            ss = [x.strip() for x in ss]
            if any(not x for x in ss):
                return
            script = self.template_script(ss[0])
            if script is None or len(ss) == 1:
                return
            kind = ss[1]
            if kind not in ("area", "part", "passenger", "wheel", "physics") or (kind != "physics" and len(ss) == 2) and kind != "physics":
                return
            if kind == "physics":
                if len(ss) == 2:
                    return
                self.copy_physics(script)
            elif kind == "area":
                self.copy_list("areas", script, ss[2], lambda a: dict(a))
            elif kind == "part":
                self.copy_list("parts", script, ss[2], lambda p: p.copy())
            elif kind == "passenger":
                self.copy_list("passengers", script, ss[2], copy_passenger)
            elif kind == "wheel":
                self.copy_list("wheels", script, ss[2], lambda w: dict(w))
        else:
            script = self.template_script(text.strip())
            if script is None:
                return
            for name, cp in (("areas", lambda a: dict(a)), ("parts", lambda p: p.copy()),
                             ("passengers", copy_passenger), ("wheels", lambda w: dict(w))):
                self.copy_list(name, script, "*", cp)
            self.copy_sound(script)
            self.copy_physics(script)

    @staticmethod
    def ident(x):
        return x.id if isinstance(x, Part) else x["id"]

    def copy_list(self, name, other, spec, cp):
        mine, theirs = getattr(self, name), getattr(other, name)
        if spec == "*":
            items = list(theirs)
        else:
            items = [x for x in theirs if self.ident(x) == spec][:1]
            if not items:
                return
        for item in items:
            idx = next((i for i, x in enumerate(mine) if self.ident(x) == self.ident(item)), -1)
            if idx == -1:
                mine.append(cp(item))
            else:
                mine[idx] = cp(item)

    def copy_physics(self, other):
        self.physics = [dict(s) for s in other.physics]
        self.values["useChassis"] = other.values.get("useChassis", True)

    def copy_sound(self, other):
        self.sound_specified |= other.sound_specified


def copy_passenger(p):
    """A copy keeps the positions' id, offset and rotation but not their area."""
    import copy
    q = copy.deepcopy(p)
    for pos in q["positions"]:
        pos["area"] = None
    return q


def glob_match(pattern, text):
    return re.fullmatch(pattern.replace("*", ".*"), text) is not None


def load_vehicle(bodies, templates):
    s = Script(templates)
    try:
        for body in bodies:
            s.load(body)
    except IndexError as e:             # a missing piece of a list or vector: the same as a reading error
        raise Failure("index error: %s" % e)
    return s


# --- Loaded(): scale and derived values -------------------------------------------------------------------------
def mul3(v, s):
    return [f32(x * s) for x in v]


def finish(s):
    scale = s.models[0].scale if s.models else 1.0
    s.scale = scale
    s.extents = mul3(s.extents, scale)
    s.suspension_travel = f32(s.suspension_travel * scale)
    s.suspension_rest = f32(s.suspension_rest * scale)
    s.com = mul3(s.com, scale)
    s.chassis = mul3(s.chassis, scale)
    if s.had_shadow_extents:
        s.shadow_extents = [f32(x * scale) for x in s.shadow_extents]
    else:
        s.shadow_extents = [s.extents[0], s.extents[2]]
    if s.had_shadow_offset:
        s.shadow_offset = [f32(x * scale) for x in s.shadow_offset]
    else:
        s.shadow_offset = [s.com[0], s.com[2]]
    for m in s.models:
        m.offset = mul3(m.offset, scale)
    for a in s.attachments:
        a["offset"] = mul3(a["offset"], scale)
    for p in s.physics:
        p["offset"] = mul3(p["offset"], scale)
        if p["type"] == 1 or p["type"] == 3:
            p["extents"] = mul3(p["extents"], scale)
        elif p["type"] == 2:
            p["radius"] = f32(p["radius"] * scale)
    for w in s.wheels:
        w["radius"] = f32(w["radius"] * scale)
        w["offset"] = mul3(w["offset"], scale)
    for a in s.areas:
        for k in "xywh":
            a[k] = f32(a[k] * scale)
    for p in s.passengers:
        for pos in p["positions"]:
            pos["offset"] = mul3(pos["offset"], scale)
        for sw in p["switch"]:
            sw["seat"] = next((i for i, q in enumerate(s.passengers) if q["id"] == sw["id"]), -1)
    for part in s.parts:
        if part.container and part.container["seatId"]:
            part.container["seat"] = next((i for i, q in enumerate(s.passengers) if q["id"] == part.container["seatId"]), -1)
        if part.specific_item and part.item_type is not None:
            part.item_type = [t + str(s.mechanic_type) for t in part.item_type]
    try:
        init_crawl(s)
    except TypeError:               # a wheel without an id: the game fails here and drops the script
        raise Failure("wheel without id")
    return s


def model_z(s):
    return s.models[0].offset[2] if s.models else 0.0


C03, C015, C099 = f32(0.3), f32(0.15), f32(0.99)


def init_crawl(s):
    crawl = []
    mz = model_z(s)

    def overlapping(z):
        for w in s.wheels:
            if "Left" in w["id"] and abs(f32(f32(mz + w["offset"][2]) - z)) < f32(f32(w["radius"] + C03) * C099):
                return True
        return False

    def add_for(w):
        front = f32(s.com[2] + f32(s.extents[2] / 2.0))
        rear = f32(s.com[2] - f32(s.extents[2] / 2.0))
        for i in range(10):
            z = f32(f32(f32(f32(mz + w["offset"][2]) + w["radius"]) + C03) + f32(C03 * i))
            if f32(z + C03) <= front and not overlapping(z):
                crawl.append(z)
            z = f32(f32(f32(f32(mz + w["offset"][2]) - w["radius"]) - C03) - f32(C03 * i))
            if f32(z - C03) >= rear and not overlapping(z):
                crawl.append(z)

    for w in s.wheels:
        if "Left" in w["id"]:
            add_for(w)
    for w in s.crawl_wheels:
        if "Left" in w["id"]:
            add_for(w)
    poly = f32(s.extents[2] + C03)
    for i in range(len(crawl)):
        v = f32(f32(f32(f32(s.extents[2] / 2.0) + C015) + crawl[i]) - s.com[2])
        crawl[i] = f32(v / poly)
    crawl.sort()
    i = 0
    while i < len(crawl):
        j = i + 1
        while j < len(crawl):
            if f32(f32(crawl[j] - crawl[i]) * poly) < C015:
                del crawl[j]
            else:
                j += 1
        i += 1
    s.crawl = crawl


def steering_clamp(s, speed):
    ms = s.values.get("maxSpeed", 20.0)
    sc = s.values.get("steeringClamp", 0.4)
    delta = f32(abs(speed) / ms)
    if delta > 1.0:
        delta = 1.0
    delta = f32(1.0 - delta)
    return f32(f32(f32(0.9 - sc) * delta) + sc)
