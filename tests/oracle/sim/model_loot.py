"""Model of container loot (spec/sim/loot-decay.md, part 1): the expected item counts of one fill of one container, from the
distribution tables (read from a local golden dump of the shipped tables, never committed) and the sandbox loot options.

The model is analytic: for each (room kind, container type) it returns, per item, the mean and the variance of the number of
copies of the item in one first fill. Capacity truncation (a container that is full stops the fill) is not modelled; the
expected weight of a fill is returned so the checker can flag pairs where it could matter."""
import glob, json, math
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[3]
F32 = np.float32

# Container types that never fall back to the room's "other" list (spec rule L3; measured per type by lo9, see the checker).
NO_OTHER = set("""barbecue barbecuepropane bin brazier campfire cashregister clothingdryer clothingdryerbasic clothingrack clothingwasher
coffeemaker coffin composter dishwasher doghouse dumpster fireplace freezer fridge icecream logs Mannequin medicine microwave
newspaper_dispatch newspaper_herald newspaper_knews newspaper_times plankstash postbox shelter stonefurnace stove SurvivorCrate
tent toaster trough vending_gt vending_pop vending_snack woodstove""".split())

DEFAULT_LOOT_OPTIONS = {"rolls_multiplier": 1.0, "zombie_loot_effect": 0, "no_zombies": True, "overtime": 1.0}


def latest_dump(name="loot_tables"):
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "sim" / name / "2026*")))
    return Path(runs[-1]) / "out.jsonl"


class Tables:
    def __init__(self, path=None):
        self.rooms, self.plists, self.items, self.tops = {}, {}, {}, {}
        for line in open(path or latest_dump()):
            d = json.loads(line)
            k = d["kind"]
            if k == "room":
                self.rooms.setdefault(d["name"], {"meta": d["meta"], "conts": {}})
            elif k == "dist":
                self.rooms.setdefault(d["room"], {"meta": {}, "conts": {}})["conts"][d["cont"]] = d["dist"]
            elif k == "plist":
                self.plists[d["name"]] = d["dist"]
            elif k == "item":
                self.items[d["name"]] = d
            elif k == "top":
                self.tops[d["name"]] = d["dist"]

    def load_typemap(self, path):
        """item name -> loot-type option, from the oracle run that gave every option its own value (probe lo10, phase 1)."""
        values, opts, rows = None, None, []
        for line in open(path):
            d = json.loads(line)
            if d["kind"] == "typeopts":
                opts, values = d["opts"], d["values"]
            elif d["kind"] == "typemap":
                rows += d["rows"]
        by_value = {round(v, 4): o for o, v in zip(opts, values)}
        self.item_type = {n: by_value.get(round(m, 4), "?%s" % round(m, 4)) for n, m in rows}
        self.type_options = opts

    def resolve(self, name):
        """(spawned full type, weight, loot modifier, more-when-no-zombies) of a table item name, or None when the item is dropped."""
        it = self.items.get(name)
        if it is None:
            return None
        if it.get("exists"):
            return (it.get("full") or name, it.get("weight", 0.0) * it.get("count", 1), it["mod"], bool(it.get("nozed")), it.get("spawnwith"), it.get("media"))
        if it.get("base_exists") and it.get("base_fluid"):
            return (it.get("base_full"), it.get("base_weight", 0.0) * it.get("base_count", 1), it["mod"], bool(it.get("base_nozed")), None, None)
        return None


def item_mod(tables, name, mod, opts):
    """The loot modifier of an item under option values given in opts["types"] (option name -> value) and the removal list."""
    if opts.get("removal") and (name in opts["removal"]):
        return 0.0
    if opts.get("types") and getattr(tables, "item_type", None):
        t = tables.item_type.get(name)
        if t in opts["types"]:
            return opts["types"][t]
    return mod


def spawn_count(chance, junk, mod, nozed, opts, zd=0.0):
    """Number of values r in [0, 10000) with r < chance in 32-bit arithmetic: the item's probability is that over 10000."""
    mult = F32(1.0)
    if junk:
        mult = F32(mult * F32(1.4))
    if nozed and opts["no_zombies"]:
        mult = F32(mult * F32(2.0))
    m = F32(1.0) if (junk and mod > 0) else F32(mod)
    if m == 0:
        return 0
    base = F32(F32(chance) * mult)
    val = F32(F32(F32(F32(base * F32(100.0)) * m) + F32(zd)) * F32(opts["overtime"]))
    if val <= 0:
        return 0
    return int(min(10000, math.ceil(float(val))))


def call_stats(tables, dist, junk, opts):
    """Per spawned type: (mean copies, variance, expected weight) of one rolled call of a plain list."""
    rolls = max(int(dist["rolls"] * opts["rolls_multiplier"]), 1)
    entries = []
    flat = dist.get("items", [])
    for i in range(0, len(flat) - 1, 2):
        r = tables.resolve(flat[i])
        if r is None:
            continue
        full, weight, mod, nozed, companion, media = r
        mod = item_mod(tables, flat[i], mod, opts)
        if opts.get("removal") and full in opts["removal"]:
            mod = 0.0
        zd = 0.0 if (junk or tables.items[flat[i]].get("ignoredens")) else opts.get("zd", 0.0)
        entries.append((full, weight, spawn_count(flat[i + 1], junk, mod, nozed, opts, zd) / 10000.0, companion, media))
    out = {}
    if dist.get("onlyOne"):
        survive = 1.0
        for _, _, p, _, _ in entries:
            survive *= 1 - p
        q = 1 - survive
        lead = 1.0
        for full, w, p, comp, media in entries:
            win = lead * p
            lead *= 1 - p
            share = win * ((1 - survive ** rolls) / q if q > 0 else rolls)
            m, v, ew = out.get(full, (0.0, 0.0, 0.0))
            out[full] = (m + share, v + share * (1 - share), ew + share * w)
        return out
    for full, w, p, comp, media in entries:
        m, v, ew = out.get(full, (0.0, 0.0, 0.0))
        out[full] = (m + rolls * p, v + rolls * p * (1 - p), ew + rolls * p * w)
        if comp:
            m, v, ew = out.get(comp, (0.0, 0.0, 0.0))
            out[comp] = (m + rolls * p, v + rolls * p * (1 - p), ew)
    return out


def add(total, part, weight=1.0):
    """Accumulate a mixture part: total[item] = [mean, second moment, expected weight]."""
    for k, (m, v, ew) in part.items():
        t = total.setdefault(k, [0.0, 0.0, 0.0])
        t[0] += weight * m
        t[1] += weight * (v + m * m)
        t[2] += weight * ew


def combine(parts):
    """Sum independent calls, each a dict item -> (mean, variance, weight)."""
    out = {}
    for part in parts:
        for k, (m, v, ew) in part.items():
            o = out.get(k, (0.0, 0.0, 0.0))
            out[k] = (o[0] + m, o[1] + v, o[2] + ew)
    return out


def proc_choice(tables, dist, square):
    """The probability of each procedural list for a first fill in a fresh room (or no room)."""
    forced, normal = {}, {}
    in_room = square["room"] is not None
    for e in dist["procList"]:
        name, mn, mx = e["name"], e["min"], e["max"]
        w = e.get("weightChance") or 0
        if w <= 0:
            w = 1
        tiles = e.get("forceForTiles")
        rooms_ = e.get("forceForRooms")
        zones = e.get("forceForZones")
        if tiles:
            if any(s in set(tiles.split(";")) for s in square["sprites"]):
                forced = {name: -1}
        elif e.get("forceForItems") and in_room:
            pass
        elif not zones:
            if rooms_ and in_room:
                if any(r in square["brooms"] for r in rooms_.split(";")):
                    forced = {name: -1}
        else:
            zs = set(zones.split(";"))
            for z in square["zones"]:
                zt, zn = z.split(":", 1)
                if (zt in zs or zn in zs) and (not in_room or mx > 0):
                    forced = {name: -1}
                    break
        if not (e.get("forceForItems") or tiles or rooms_ or zones):
            if in_room and mn == 1:
                forced[name] = w
            elif not in_room or 0 < mx:
                normal[name] = w
    pool = forced or normal
    if not pool:
        return {}
    total = sum(pool.values())
    if total == -1:
        return {n: 1.0 / len(pool) for n in pool}
    # the pick scans the names in the order of a default Java hash map and takes the first whose running sum reaches the draw
    # (a draw is a whole number from 0 to total - 1): the first name gains one point, the last loses one
    order = java_map_order(list(pool))
    out, running, prev = {}, 0, -1
    for n in order:
        running += pool[n]
        hi = min(running, total - 1)
        out[n] = max(0, hi - prev) / total
        prev = max(prev, hi)
    return out


def java_string_hash(s):
    h = 0
    for ch in s:
        h = (31 * h + ord(ch)) & 0xFFFFFFFF
    return h


def java_map_order(names):
    """Iteration order of a default java.util.HashMap after inserting the names in order (bucket index, then insertion order)."""
    cap = 16
    entries = []
    for n in names:
        if n in entries:
            continue
        entries.append(n)
        if len(entries) > cap * 3 // 4:
            cap *= 2

    def index(n):
        h = java_string_hash(n)
        return (h ^ (h >> 16)) & (cap - 1)
    return sorted(entries, key=lambda n: (index(n), entries.index(n)))


def dist_stats(tables, dist, square, opts, junk=False):
    """One roll of a container distribution (plain or procedural): dict item -> [mean, second moment, expected weight]."""
    if dist.get("procedural"):
        total = {}
        for lname, pr in proc_choice(tables, dist, square).items():
            lst = tables.plists.get(lname)
            if lst is None:
                continue
            calls = []
            if lst.get("junk") and lst["junk"].get("items"):
                calls.append(call_stats(tables, lst["junk"], True, opts))
            calls.append(call_stats(tables, lst, False, opts))
            add(total, combine(calls), pr)
        return total
    total = {}
    calls = []
    if dist.get("junk") and dist["junk"].get("items"):
        calls.append(call_stats(tables, dist["junk"], True, opts))
    calls.append(call_stats(tables, dist, False, opts))
    add(total, combine(calls))
    return total


def resolve_calls(tables, room, cont):
    """The distributions rolled for a container: a list of distributions in order (the room, container resolution of rule L1)."""
    allroom = tables.rooms.get("all", {"conts": {}})
    rd = tables.rooms.get(room) if room not in (None, "none") else None
    chosen_room = allroom
    if rd is not None:
        c = rd["conts"].get(cont)
        if c is None and "other" in rd["conts"] and cont not in NO_OTHER:
            c = rd["conts"]["other"]
        if c is None and "all" in rd["conts"]:
            c = rd["conts"]["all"]
        chosen_room = rd if c is not None else allroom
    dists = []
    if "all" in chosen_room["conts"]:
        dists.append(chosen_room["conts"]["all"])
    c2 = chosen_room["conts"].get(cont)
    if c2 is None and cont not in NO_OTHER:
        c2 = chosen_room["conts"].get("other")
    if c2 is not None:
        dists.append(c2)
    return dists


def expected(tables, room, cont, square, opts=None):
    """item -> (mean copies per fill, variance, expected weight per fill) for a first fill of a container of the type in the room kind."""
    opts = dict(DEFAULT_LOOT_OPTIONS, **(opts or {}))
    parts = []
    for d in resolve_calls(tables, room, cont):
        st = dist_stats(tables, d, square, opts)
        parts.append({k: (v[0], v[1] - v[0] * v[0], v[2]) for k, v in st.items()})
    out = combine(parts)
    return out


def expected_corpse(tables, outfit, ctype, square, opts=None):
    """Items of a corpse container: the outfit's own list, then the generic list of the sex (unless the outfit's list switches it off)."""
    opts = dict(DEFAULT_LOOT_OPTIONS, **(opts or {}))
    allc = tables.rooms["all"]["conts"]
    parts = []
    od = allc.get("Outfit_" + outfit)
    default = True if od is None else od.get("defaultInventoryLoot", True)
    for d in ([od] if od is not None else []) + ([allc[ctype]] if default and ctype in allc else []):
        st = dist_stats(tables, d, square, opts)
        parts.append({k: (v[0], v[1] - v[0] * v[0], v[2]) for k, v in st.items()})
    return combine(parts)
