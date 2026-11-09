#!/usr/bin/env python3
"""Runs the whole map oracle battery in one client session (one hold of the client lock).

  python3 tests/oracle/map/run_all.py [--run-id ID] [--only data|screens]      (needs .local/golden/maps/probes.json; see probes.py)

Data experiments first (inventory, base zoom, clamping, projection numbers, knowledge grid, walking, zoom animation, transition), then the screenshot
batteries (colours and thresholds, text, panes, fog, minimap, brightness), then the experiments that write files (symbols, settings).
"""
import argparse
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import make_runs as mr  # noqa: E402

DATA = ["inventory", "basezoom", "clamp", "proj:zooms=12,13.5,15,18", "visited", "walk", "zoomanim", "transition"]
TAIL = ["worldscreens:iso=0;hide=0;nopaper=1;nosymbols=1;nostreets=1;nobounds=1;players=0;prefix=br;settle=60;bright=0.5;points=10640,9400,16",
        "symbols", "settings", "trace"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run-id", default="mapAll")
    ap.add_argument("--only", choices=("data", "screens", "redo", "edges"))
    ap.add_argument("--timeout", type=int, default=4200)
    args = ap.parse_args()
    probes = json.load(open(ROOT / ".local" / "golden" / "maps" / "probes.json"))
    runs = []
    if args.only == "edges":
        runs += [r for r in mr.colors(probes) if r.split(":")[1].split("prefix=")[1].split(";")[0] in ("ed", "edi")]
        argv = ["python3", str(ROOT / "tools" / "oracle" / "map_screens.py"), "--accept-tos", "--run-id", args.run_id, "--timeout", str(args.timeout)]
        for r in runs:
            argv += ["--run", r]
        os.chdir(ROOT)
        os.execv(sys.executable, argv)
    if args.only == "redo":      # the batteries that ran on a reused stock panel with leftovers of earlier ones (paper, edges, text, streets)
        items = mr.colors(probes)
        runs += [r for r in items if r.split(":")[1].split("prefix=")[1].split(";")[0] in ("pp", "ed", "edi")] + mr.text_and_streets()[:3] + mr.panes()[:2]
        argv = ["python3", str(ROOT / "tools" / "oracle" / "map_screens.py"), "--accept-tos", "--run-id", args.run_id, "--timeout", str(args.timeout)]
        for r in runs:
            argv += ["--run", r]
        os.chdir(ROOT)
        os.execv(sys.executable, argv)
    if args.only != "screens":
        runs += DATA + TAIL[1:]
    if args.only != "data":
        runs += mr.colors(probes) + mr.text_and_streets() + mr.panes() + mr.fog() + mr.minimap() + TAIL[:1]
    argv = ["python3", str(ROOT / "tools" / "oracle" / "map_screens.py"), "--accept-tos", "--run-id", args.run_id, "--timeout", str(args.timeout),
            "--sandbox", "Map={AllowMiniMap=true,AllowWorldMap=true,MapNeedsLight=false}"]
    for r in runs:
        argv += ["--run", r]
    os.chdir(ROOT)
    os.execv(sys.executable, argv)


if __name__ == "__main__":
    main()
