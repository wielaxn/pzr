#!/usr/bin/env python3
"""Static census of the map calls in the shipped Lua (spec/ui/map-api.md, spec/ui/map-lua-census.tsv).

  python3 tests/oracle/map/census.py > spec/ui/map-lua-census.tsv

Counts, per screen, the call sites `receiver:name(` / `receiver.name(` in the install's Lua where the receiver is one of the map objects (a name containing
mapAPI, styleAPI, symbolsAPI, streetsAPI, markersAPI, WorldMapVisited, WorldMapSettings, MapSymbolDefinitions, or a variable named layer, symbol, street, marker,
mapObj, mapItem, visited, settings) and `name` is a method of a map class in the generated surface list (.local/lua-api/surface.txt).
"""
import collections
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SURFACE = ROOT / ".local" / "lua-api" / "surface.txt"
LUA = ROOT / ".local" / "oracle-install" / "media" / "lua"
SKIP = {"equals", "getClass", "hashCode", "notifyAll", "toString", "wait", "notify"}
RECEIVER = re.compile(r"(mapAPI|streetsAPI|styleAPI|symbolsAPI|markersAPI|WorldMapVisited|WorldMapSettings|MapSymbolDefinitions|WorldMapClient|getAPIv[123]\(\)|"
                      r"getSymbolsAPIv?2?\(\)|getStyleAPI\(\)|getStreetsAPI\(\)|getMarkersAPI\(\)|layer|symbol|street|marker|mapObj|mapItem|visited|settings)"
                      r"\s*[:.]\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(")
SCREENS = {
    "world map": ["client/ISUI/Maps/ISWorldMap.lua", "client/ISUI/Maps/ISWorldMapKey.lua", "client/ISUI/Maps/ISWorldMapSharing.lua"],
    "minimap": ["client/ISUI/Maps/ISMiniMap.lua"],
    "style definitions": ["client/ISUI/Maps/ISMapDefinitions.lua"],
    "map item": ["client/ISUI/Maps/ISMap.lua", "client/ISUI/Maps/ISTextBoxMap.lua", "client/ISUI/Maps/ISMapSymbolDialog.lua", "client/ISUI/Maps/ISMapSymbolZoomPanel.lua"],
    "symbols UI": ["client/ISUI/Maps/ISWorldMapSymbols.lua"],
}


def map_methods():
    names = collections.defaultdict(set)
    for line in SURFACE.read_text().splitlines():
        p = line.split("\t")
        if p[0] == "class" and (p[1].startswith("zombie.worldMap") or p[1] == "zombie.inventory.types.MapItem"):
            for m in p[5].split(","):
                if m and m not in SKIP:
                    names[m].add(p[1].split(".")[-1])
    return names


def main():
    names = map_methods()
    per_file = collections.defaultdict(collections.Counter)
    for dp, _, fns in os.walk(LUA):
        for f in fns:
            if f.endswith(".lua"):
                rel = os.path.relpath(os.path.join(dp, f), LUA)
                for m in RECEIVER.finditer(Path(dp, f).read_text(errors="replace")):
                    if m.group(2) in names:
                        per_file[rel][m.group(2)] += 1
    used = set(sum(SCREENS.values(), []))
    screens = {k: collections.Counter() for k in SCREENS}
    screens["map editor (debug)"] = collections.Counter()
    for sc, files in SCREENS.items():
        for f in files:
            screens[sc].update(per_file.get(f, {}))
    for rel, c in per_file.items():
        if rel not in used and "/Maps/Editor/" in rel:
            screens["map editor (debug)"].update(c)
    print("screen\tname\tclasses\tsites")
    for sc, c in screens.items():
        for n, k in sorted(c.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"{sc}\t{n}\t{'/'.join(sorted(names[n])[:3])}\t{k}")


if __name__ == "__main__":
    sys.exit(main())
