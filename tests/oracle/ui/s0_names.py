#!/usr/bin/env python3
"""Groups the engine names that the stock's start path calls and our host lacked (QUESTIONS ui.flow.names.001, `.local/ui/u6-missing-names.json`)
by what they serve, with the census calls per phase, for the table of spec/sim/live-start.md section "The engine names of the start path" (LS30 to LS40).

    python3 tests/oracle/ui/s0_names.py                 # the table: group, classes, names, calls while loading and in the first seconds
    python3 tests/oracle/ui/s0_names.py --group G3      # every name of one group with its census group (M method, S static, L library) and calls
    python3 tests/oracle/ui/s0_names.py --still-missing # only the names that the host's implemented list (.local/lua-api/implemented.txt, one Class.name a line) lacks;
                                                        # the list is written by `cargo run -p pz-lua-api --release --example s0_names_probe` (run it first)

Inputs: `.local/ui/u6-missing-names.json` (names by class and screen) and `.local/ui/census-full.tsv` (the stock's call counts per phase of the visit).
The group of a class is the first rule below that matches its name; edit RULES when a class moves. Standard library only.
"""
import argparse
import csv
import json
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PHASES = ("screen_spawn", "screen_occupation", "screen_appearance", "world_boot", "hud_idle")
# group id, title, who needs it for S0 (real = must answer as the stock does; inert = must exist and answer a neutral value; later = owned by a later step), class-name fragments
RULES = [
    ("G1", "Lua library and Java collection views", "real", ["math", "table", "string", "java.lang.String", "java.util.", "PZMath", "ArrayList", "HashMap", "HashSet", "Stack", "List"]),
    ("G2", "world set-up registration (zones, tiles, overlays, fences, basements, world generation, items picker)", "real",
     ["IsoWorld", "IsoMetaGrid", "WorldGen", "TileOverlays", "ContainerOverlays", "BentFences", "BrokenFences", "MapObjects", "IsoSpriteManager", "IsoSprite", "PropertyContainer",
      "Basements", "ItemPickerJava", "ScriptManager", "SandboxOptions", "ActiveMods", "ResourceLocation", "TemplateText", "KeyNamer"]),
    ("G3", "the local player and its character data", "real",
     ["IsoPlayer", "BodyDamage", "Nutrition", "Fitness", "Stats", "CharacterTraits", "CharacterTrait", "PerkFactory", "Perks", "BodyPartType", "Moodles", "CharacterProfession",
      "HairStyle", "BeardStyle", "VoiceStyle", "SurvivorDesc"]),
    ("G4", "items and containers", "real",
     ["ItemContainer", "InventoryContainer", "Clothing", "ComboItem", "Literature", "Food", "HandWeapon", "DrainableComboItem", "Key", "Moveable", "AlarmClock", "WeaponPart", "MapItem",
      "ItemVisual", "ClothingItem", "ItemBodyLocation", "zombie.scripting.objects.Item", "ItemCodeOnCreate"]),
    ("G5", "map objects, squares and global objects", "real",
     ["IsoObject", "IsoGridSquare", "IsoThumpable", "IsoFeedingTrough", "IsoTree", "IsoLightSwitch", "IsoCurtain", "IsoTelevision", "GlobalObject", "IsoCell"]),
    ("G6", "the clock, the climate and the weather", "real",
     ["GameTime", "ClimateManager", "ClimateColorInfo", "WeatherPeriod", "RainManager", "IsoPuddles", "Erosion", "ZomboidRadio.getRandomFrequency"]),
    ("G7", "the game window, the interface elements of the world screen and the speed control", "inert",
     ["UIManager", "Clock", "SpeedControls", "NewHealthPanel", "RadialMenu", "UI3DModel", "VehicleGauge", "SearchMode", "HaloTextHelper", "UIElement", "UITransition", "Core", "GameWindow",
      "SystemDisabler", "Keyboard", "Joypad", "CharacterJoypad", "MainScreenState", "LoadingQueueState", "Translator", "SurvivalGuideEntry", "VideoTexture", "UIWorldMapV3", "DummySoundManager",
      "Color", "ModData", "(global)"]),
    ("G8", "vehicles (deferred: no vehicle is made in this slice)", "later", ["Vehicle", "BaseVehicle"]),
    ("G9", "radio, television and recorded media (deferred)", "later", ["radio", "Radio", "Media", "DeviceData", "DynamicRadioChannel"]),
    ("G10", "randomized world clutter lists (deferred with the stories)", "later", ["RandomizedWorldBase", "DesignationZone"]),
]


def group_of(cls):
    for gid, _title, _need, frags in RULES:
        if any(f in cls for f in frags):
            return gid
    return "G?"


def load():
    names = json.load(open(ROOT / ".local/ui/u6-missing-names.json"))
    census = {}
    rows = list(csv.reader(open(ROOT / ".local/ui/census-full.tsv"), delimiter="\t"))
    head = rows[0]
    at = {n: head.index(n) for n in PHASES}
    for r in rows[1:]:
        census[(r[1], r[2])] = (r[0], {p: float(r[at[p]] or 0) for p in PHASES})
    return names, census


def census_of(census, cls, name):
    for (c, n), v in census.items():
        if n == name and (c == cls or c.endswith("." + cls) or cls.endswith("." + c) or c.split(".")[-1] == cls.split(".")[-1]):
            return v
    return ("?", {p: 0.0 for p in PHASES})


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--group")
    ap.add_argument("--still-missing", action="store_true")
    args = ap.parse_args()
    names, census = load()
    implemented = None
    if args.still_missing:
        path = ROOT / ".local/lua-api/implemented.txt"
        if not path.exists():
            print(f"missing {path}: one `Class.name` per line (the host's implemented list)")
            return 3
        implemented = set(path.read_text().split())
    seen = {}
    for section, classes in names.items():
        for cls, members in classes.items():
            for name in members:
                if implemented is not None and f"{cls}.{name}" in implemented:
                    continue
                seen[(cls, name)] = group_of(cls)
    by = defaultdict(list)
    for (cls, name), g in sorted(seen.items()):
        by[g].append((cls, name))
    if args.group:
        for cls, name in by.get(args.group, []):
            kind, calls = census_of(census, cls, name)
            print(f"{kind} {cls}.{name}  loading {calls['screen_appearance']:.1f}  first seconds {calls['world_boot'] + calls['hud_idle']:.1f}")
        return 0
    titles = {g[0]: (g[1], g[2]) for g in RULES}
    for g in sorted(by, key=lambda x: (x == "G?", int(x[1:]) if x[1:].isdigit() else 99)):
        classes = sorted({c for c, _ in by[g]})
        load_calls = sum(census_of(census, c, n)[1]["screen_appearance"] for c, n in by[g])
        first = sum(census_of(census, c, n)[1]["world_boot"] + census_of(census, c, n)[1]["hud_idle"] for c, n in by[g])
        title, need = titles.get(g, ("(no rule)", "?"))
        print(f"{g:4} {need:6} {len(by[g]):4} names {len(classes):3} classes  loading {load_calls:8.0f}  first seconds {first:8.0f}  {title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
