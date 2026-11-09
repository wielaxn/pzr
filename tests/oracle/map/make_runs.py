#!/usr/bin/env python3
"""Prints the `tools/oracle/map_screens.py --run ...` arguments of the map screenshot batches (the probe points come from probes.json).

  python3 tests/oracle/map/probes.py > .local/golden/maps/probes.json
  python3 tests/oracle/map/make_runs.py colors .local/golden/maps/probes.json        -> arguments for a colour/threshold run
"""
import json
import sys

ZOOMS_COLOR = [12, 13, 13.5, 15, 18]
RAMP_EXTRA = {"forest": [14.75], "road-trail": [12.5], "road-tertiary": [12.25]}      # inside a colour ramp of the stock style (building layers: 13.25)
ROADS = {"road-primary": (12596, 1050), "road-secondary": (10525, 10950), "road-trail": (13350, 1205.5), "road-tertiary": (3056.5, 10050)}
ZOOMS_ROAD = [12, 12.5, 13, 14, 15]
TOWNS = {"Muldraugh": (10754, 9926), "Rosewood": (8159, 11661), "Louisville": (13077, 2238)}
ZOOMS_TEXT = [12, 13, 13.25, 13.5, 16]
EDGES = [(-64000, -64000, 12), (64256, 64256, 12), (64256, 64256, 14), (-64000, -64000, 15), (0, 64256, 13), (19968, 16128, 12)]      # the world's bounds in this build: cells -250..250
STREET = (10675, 9395)


def pts(items):
    return "/".join(f"{x},{y},{z}" for x, y, z in items)


def colors(probes):
    runs = []
    for iso, prefix in ((0, "c0"), (1, "c1")):
        items = []
        for name, p in probes.items():
            zs = ZOOMS_COLOR + RAMP_EXTRA.get(name, [13.25] if name.startswith("building") else []) if iso == 0 else [15]
            items += [(p["x"], p["y"], z) for z in zs]
        runs.append(f"worldscreens:iso={iso};hide=0;nopaper=1;nosymbols=1;nostreets=1;nobounds=1;players=0;prefix={prefix};settle=60;points={pts(items)}")
    items = [(x, y, z) for x, y in ROADS.values() for z in ZOOMS_ROAD]
    runs.append(f"worldscreens:iso=0;hide=0;nopaper=1;nosymbols=1;nostreets=1;nobounds=1;players=0;prefix=rd;settle=60;points={pts(items)}")
    items = [(probes[n]["x"], probes[n]["y"], z) for n in ("building-Residential", "road-primary", "water") for z in (14, 15, 16)]
    runs.append(f"worldscreens:iso=0;hide=0;nopaper=0;nosymbols=1;nostreets=1;nobounds=1;players=0;prefix=pp;settle=60;points={pts(items)}")
    runs.append(f"worldscreens:iso=0;hide=0;nopaper=1;nosymbols=1;nostreets=1;nobounds=0;players=0;prefix=ed;settle=60;points={pts(EDGES)}")
    runs.append(f"worldscreens:iso=1;hide=0;nopaper=1;nosymbols=1;nostreets=1;nobounds=0;players=0;prefix=edi;settle=60;points={pts(EDGES[:3])}")
    return runs


def text_and_streets():
    runs = []
    items = [(x, y, z) for x, y in TOWNS.values() for z in ZOOMS_TEXT]
    runs.append(f"worldscreens:iso=0;hide=0;nopaper=1;nostreets=1;nobounds=1;players=0;prefix=tn;settle=60;points={pts(items)}")
    items = [(STREET[0], STREET[1], z) for z in (13, 13.25, 13.5, 15, 17)]
    runs.append(f"worldscreens:iso=0;hide=0;nopaper=1;nosymbols=1;nobounds=1;players=0;prefix=st;settle=60;points={pts(items)}")
    runs.append(f"worldscreens:iso=1;hide=0;nopaper=1;nosymbols=1;nobounds=1;players=0;prefix=sti;settle=60;points={pts([(STREET[0], STREET[1], z) for z in (13.5, 15, 17)])}")
    runs.append(f"panescreens:w=1280;h=720;iso=0;hide=0;nopaper=1;nosymbols=1;prefix=hv;hover=640,360;points={pts([(STREET[0], STREET[1], 15), (STREET[0], STREET[1], 17)])}")
    return runs


def panes():
    runs = []
    runs.append("panescreens:iso=0;nopaper=1;bool=PlaceNames=0;nostreets=1;usersyms=1;prefix=us;marker=10640,9400,20,1,0,0,1,0;points=" + pts([(10640, 9400, z) for z in (15, 16, 16.4, 17)]))
    runs.append("panescreens:iso=1;nopaper=1;bool=PlaceNames=0;nostreets=1;usersyms=1;prefix=usi;points=" + pts([(10640, 9400, z) for z in (15, 17)]))
    runs.append("panescreens:w=640;h=480;iso=0;nopaper=1;nosymbols=1;nostreets=1;prefix=sm;points=" + pts([(10640, 9400, z) for z in (15, 18)]))
    runs.append("panescreens:w=1920;h=1080;iso=0;nopaper=1;nosymbols=1;nostreets=1;prefix=big;points=" + pts([(10640, 9400, z) for z in (15, 18)]))
    return runs


def fog():
    return [f"fogscreens:zoom={z};plain=1" for z in (12, 13, 13.5, 14, 15, 16)] + ["fogscreens:zoom=15;plain=0", "fogscreens:zoom=17;plain=1"]


def minimap():
    return ["minimap:zooms=19,15,12;iso=1", "minimap:zooms=19;iso=0"]


if __name__ == "__main__":
    kind = sys.argv[1]
    if kind == "colors":
        probes = json.load(open(sys.argv[2]))
        runs = colors(probes)
    elif kind == "text":
        runs = text_and_streets()
    elif kind == "panes":
        runs = panes()
    elif kind == "fog":
        runs = fog()
    elif kind == "minimap":
        runs = minimap()
    else:
        raise SystemExit("kind: colors|text|panes|fog|minimap")
    for r in runs:
        print("--run")
        print(r)
