#!/usr/bin/env python3
"""Lists the item and inventory members the interface Lua of the first slice calls (static scan of the install's Lua
files for the inventory pane, the loot pane, the hotbar, the equip, wear, transfer, drop, eat, read and open actions and
the clothing code), joined with the signature crawl and the run-time call census.

Inputs (all under .local, gitignored): the install's media/lua, .local/lua-api/surface.txt, .local/golden/api_signatures,
.local/ui/census-full.tsv.  Output: spec/sim/inventory-engine-surface.tsv (names and signatures only: class D).

    python3 tests/oracle/items/surface.py            # write the table
    python3 tests/oracle/items/surface.py --summary  # counts per class only
"""
import collections, csv, glob, json, os, re, sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
LUA = os.path.join(REPO, ".local", "oracle-install", "media", "lua")
OUT = os.path.join(REPO, "spec", "sim", "inventory-engine-surface.tsv")

SCANNED = [
    "client/ISUI/ISInventoryPane.lua", "client/ISUI/ISInventoryPage.lua", "client/ISUI/ISInventoryItem.lua",
    "client/ISUI/ISInventoryPaneContextMenu.lua", "client/ISUI/ISToolTipInv.lua", "client/ISUI/ISEquippedItem.lua",
    "client/ISUI/ISMouseDrag.lua", "client/ISUI/InventoryWindow/**/*.lua", "client/ISUI/LootWindow/**/*.lua",
    "client/Hotbar/*.lua", "client/XpSystem/ISUI/ISClothingInsPanel.lua", "client/XpSystem/ISUI/ISCharacterProtection.lua",
    "client/TimedActions/ISInventoryTransferAction.lua", "client/TimedActions/ISGrabItemAction.lua",
    "client/TimedActions/ISOpenContainerTimedAction.lua", "client/TimedActions/ISTimedActionQueue.lua",
    "client/TimedActions/ISDetachItemHotbar.lua",
    "shared/TimedActions/ISBaseTimedAction.lua", "shared/TimedActions/ISWearClothing.lua",
    "shared/TimedActions/ISUnequipAction.lua", "shared/TimedActions/ISEquipWeaponAction.lua",
    "shared/TimedActions/ISEatFoodAction.lua", "shared/TimedActions/ISDropWorldItemAction.lua",
    "shared/TimedActions/ISReadABook.lua", "shared/TimedActions/ISAttachItemHotbar.lua",
    "shared/TimedActions/ISConsolidateDrainable.lua", "shared/TimedActions/ISTransferAction.lua",
    "shared/TimedActions/ISClothingExtraAction.lua", "shared/TimedActions/ISDrinkFluidAction.lua",
    "shared/TimedActions/ISTakePillAction.lua", "shared/TimedActions/ISDropCorpseAction.lua",
    "shared/luautils.lua", "shared/ISBaseObject.lua",
]

ITEM_FAMILY = {
    "InventoryItem": "zombie.inventory.InventoryItem", "ComboItem": "zombie.inventory.types.ComboItem",
    "Food": "zombie.inventory.types.Food", "DrainableComboItem": "zombie.inventory.types.DrainableComboItem",
    "HandWeapon": "zombie.inventory.types.HandWeapon", "Clothing": "zombie.inventory.types.Clothing",
    "InventoryContainer": "zombie.inventory.types.InventoryContainer", "Literature": "zombie.inventory.types.Literature",
    "Key": "zombie.inventory.types.Key", "KeyRing": "zombie.inventory.types.KeyRing",
    "Moveable": "zombie.inventory.types.Moveable", "Radio": "zombie.inventory.types.Radio",
    "WeaponPart": "zombie.inventory.types.WeaponPart", "MapItem": "zombie.inventory.types.MapItem",
    "AlarmClock": "zombie.inventory.types.AlarmClock", "AnimalInventoryItem": "zombie.inventory.types.AnimalInventoryItem",
}
OTHER = {
    "ItemContainer": "zombie.inventory.ItemContainer", "WornItems": "zombie.characters.WornItems.WornItems",
    "BodyLocationGroup": "zombie.characters.WornItems.BodyLocationGroup",
    "AttachedItems": "zombie.characters.AttachedItems.AttachedItems",
    "IsoPlayer": "zombie.characters.IsoPlayer", "IsoGameCharacter": "zombie.characters.IsoGameCharacter",
    "IsoGridSquare": "zombie.iso.IsoGridSquare",
}
CHAR_WORDS = re.compile(r"Hand|Worn|Equip|Attached|Inventory|Clothing|Weight|Carry|Encumber|Item|Container|Drop|Wear|Weapon|Heavy|Hotbar|Capacity|Corpse|Favorite", re.I)
SQUARE_WORDS = re.compile(r"Item|Weight|Floor|WorldObject|Container", re.I)


def load_surface():
    cls = {}
    for line in open(os.path.join(REPO, ".local", "lua-api", "surface.txt")):
        p = line.rstrip("\n").split("\t")
        if p[0] == "class":
            cls[p[1]] = set(p[-1].split(","))
    return cls


def load_signatures():
    sig = collections.defaultdict(dict)
    files = sorted(glob.glob(os.path.join(REPO, ".local", "golden", "api_signatures", "2026*", "snapshots.jsonl")))
    for line in open(files[-1]):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("kind") != "signatures":
            continue
        for m in d["methods"]:
            s = m["sig"]
            if not s.startswith("public "):
                continue
            head = s.split("(")[0].split()
            name = head[-1].rsplit(".", 1)[-1]
            ret = head[-2].rsplit(".", 1)[-1] if len(head) >= 2 and head[-2] != "static" else "?"
            sig[d["class"]].setdefault(name, []).append((tuple(m["p"]), ret, "static" in s.split("(")[0].split()))
    return sig


JAVA_ROOT = os.path.join(os.path.dirname(REPO), "pzr-reference", "pz", "out")
JAVA_FILES = {
    "zombie.inventory.InventoryItem": "zombie/inventory/InventoryItem.java",
    "zombie.characters.IsoGameCharacter": "zombie/characters/IsoGameCharacter.java",
    "zombie.characters.IsoPlayer": "zombie/characters/IsoPlayer.java",
    "zombie.iso.IsoGridSquare": "zombie/iso/IsoGridSquare.java",
}


def java_signatures(full):
    """Public member signatures read from the decompiled class (a name list for the Lua-visible interface; used only where the reflection crawl has no entry)."""
    path = JAVA_FILES.get(full)
    out = collections.defaultdict(list)
    if not path or not os.path.exists(os.path.join(JAVA_ROOT, path)):
        return out
    pat = re.compile(r"^\s+public (static )?(?:final )?(?:<[^>]+> )?([A-Za-z_][\w.<>\[\], ?]*?) (\w+)\(([^)]*)\)")
    for line in open(os.path.join(JAVA_ROOT, path), errors="replace"):
        m = pat.match(line)
        if m:
            params = tuple(re.sub(r"<.*?>", "", a.strip().rsplit(" ", 1)[0]) for a in m.group(4).split(",") if a.strip())
            out[m.group(3)].append((params, re.sub(r"<.*?>", "", m.group(2)), bool(m.group(1))))
    return out


def scan_lua():
    files = []
    for pat in SCANNED:
        files += glob.glob(os.path.join(LUA, pat), recursive=True)
    names = collections.defaultdict(collections.Counter)
    for f in sorted(set(files)):
        text = re.sub(r"--\[\[.*?\]\]", "", open(f, errors="replace").read(), flags=re.S)
        text = re.sub(r"--[^\n]*", "", text)
        for m in re.finditer(r"[:.]([A-Za-z_]\w*)\s*\(", text):
            names[m.group(1)][os.path.relpath(f, LUA)] += 1
    return names, sorted(set(files))


def base_class_folder():
    """The folder of the base class set: named after the pinned build and its commit (`b42_22_0_e013dbb529`), found by that shape."""
    src = os.path.join(REPO, "crates", "plugins", "runtime", "lua_classes", "src")
    src = os.path.join(src, "versions")
    found = [d for d in os.listdir(src) if re.fullmatch(r"b\d+_\d+_\d+_[0-9a-f]+", d)]
    assert len(found) == 1, f"expected one base class folder in {src}, found {found}"
    return os.path.join(src, found[0])


def ours():
    """Members the hand-written classes of the engine implement today, by class file (crates/plugins/runtime/lua_classes)."""
    root = os.path.join(base_class_folder(), "zombie")
    out = collections.defaultdict(set)
    for path in glob.glob(os.path.join(root, "**", "*.rs"), recursive=True):
        short = os.path.basename(path)[:-3]
        for m in re.finditer(r'\.(?:method|static_fn)\(\s*"(\w+)"', open(path).read()):
            out[short].add(m.group(1))
    # The members of every item that the InventoryItem class adds from helper files (support/item_*_members.rs).
    for path in glob.glob(os.path.join(root, "..", "..", "support", "item_*_members.rs")):
        for m in re.finditer(r'\.(?:method|static_fn)\(\s*"(\w+)"', open(path).read()):
            out["InventoryItem"].add(m.group(1))
    # The members of every container that the ItemContainer class adds from helper files (support/container_*_members.rs).
    for path in glob.glob(os.path.join(root, "..", "..", "support", "container_*_members.rs")):
        for m in re.finditer(r'\.(?:method|static_fn)\(\s*"(\w+)"', open(path).read()):
            out["ItemContainer"].add(m.group(1))
    return out


def area_of(path):
    """Which part of the interface Lua a scanned file belongs to."""
    if "LootWindow" in path:
        return "loot"
    if "Hotbar" in path:
        return "hotbar"
    if "TimedActions" in path or "ISBaseObject" in path:
        return "actions"
    if "Clothing" in path or "CharacterProtection" in path:
        return "clothing"
    if "luautils" in path:
        return "utils"
    return "pane"


def census_counts():
    seen = {}
    phases = ["inventory_open", "inventory_hover_tooltip", "inventory_context_menu", "world_context_menu", "inventory_drag", "equipment", "hud_idle", "walk"]
    path = os.path.join(REPO, ".local", "ui", "census-full.tsv")
    if not os.path.exists(path):
        return seen
    for r in csv.DictReader(open(path), delimiter="\t"):
        if any(float(r.get(p) or 0) > 0 for p in phases):
            seen[(r["class"], r["name"])] = int(float(r["total"]))
            if r["class"].startswith("zombie.inventory.types."):
                seen[("family", r["name"])] = seen.get(("family", r["name"]), 0) + int(float(r["total"]))
    return seen


def main():
    summary = "--summary" in sys.argv
    surf, sigs = load_surface(), load_signatures()
    names, files = scan_lua()
    census = census_counts()
    java_cache = {}
    mine = ours()
    rows = []
    for short, full in {**ITEM_FAMILY, **OTHER}.items():
        members = surf.get(full, set())
        for name in sorted(members):
            if name not in names:
                continue
            if short in ("IsoPlayer", "IsoGameCharacter") and not CHAR_WORDS.search(name):
                continue
            if short == "IsoGridSquare" and not SQUARE_WORDS.search(name):
                continue
            if short == "IsoPlayer" and name in surf.get(OTHER["IsoGameCharacter"], set()):
                continue
            if short in ITEM_FAMILY and short != "InventoryItem" and name in surf.get(ITEM_FAMILY["InventoryItem"], set()):
                continue
            ss = sigs.get(full, {}).get(name) or sigs.get(ITEM_FAMILY["InventoryItem"], {}).get(name) or []
            if not ss:
                for other in ITEM_FAMILY.values():
                    if name in sigs.get(other, {}):
                        ss = sigs[other][name]
                        break
            if not ss:
                if full not in java_cache:
                    java_cache[full] = java_signatures(full)
                ss = java_cache[full].get(name, [])
                if not ss and short in ITEM_FAMILY:
                    if "InventoryItem" not in java_cache:
                        java_cache["InventoryItem"] = java_signatures(ITEM_FAMILY["InventoryItem"])
                    ss = java_cache["InventoryItem"].get(name, [])
            sigtxt = " | ".join("(" + ",".join(p) + ")" + ret for p, ret, _ in ss) or "?"
            static = "S" if ss and ss[0][2] else "M"
            callers = names[name]
            areas = ",".join(sorted({area_of(f) for f in callers}))
            census_n = census.get((full, name)) or (census.get(("zombie.characters.IsoPlayer", name)) if short == "IsoGameCharacter" else 0) or (census.get(("family", name)) if short in ITEM_FAMILY else 0) or 0
            have = "yes" if name in mine.get(short, set()) or (short in ITEM_FAMILY and name in mine.get("InventoryItem", set())) else "no"
            rows.append((short, name, static, sigtxt, sum(callers.values()), len(callers), census_n, have, areas))
    if summary:
        c = collections.Counter(r[0] for r in rows)
        h = collections.Counter(r[0] for r in rows if r[7] == "yes")
        n = collections.Counter(r[0] for r in rows if r[6] > 0)
        for k, v in c.most_common():
            print(v, k, "implemented", h[k], "seen at run time", n[k])
        print(len(rows), "members;", len(files), "Lua files scanned")
        return
    with open(OUT, "w") as out:
        out.write("class\tmember\tkind\tsignature (params)return\tcalls in scanned Lua\tfiles\tcalls at run time (census, inventory phases)\timplemented in our classes\tused by (area of the interface Lua)\n")
        for r in sorted(rows):
            out.write("\t".join(str(x) for x in r) + "\n")
    print("wrote", OUT, len(rows), "rows")


main()
