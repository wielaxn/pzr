#!/usr/bin/env python3
"""Reads the output of tf_trace_cull2.lua (the game's draw margins for trees, spec tree-fade.md TF2): per series the places at which a tree object
made new has a crown value above 0 after 60 frames, i.e. was drawn.

    check_tree_cull_trace.py [RUN_DIR]

For every series prints the screen place of each tree's square corner against the player (u = 64 (dx - dy), v = 32 (dx + dy), units) and Y or . for
drawn or not, with the camera's offsets of the series.
"""
import glob
import json
import sys


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else sorted(glob.glob(".local/motion/tfcull2-*"))[-1]
    rows = [json.loads(line) for line in open(f"{path}/mod_output.jsonl") if line.startswith("{")]
    for r in rows:
        if r.get("kind") != "cull2":
            continue
        cam = r["cam"]
        px, py = cam["px"], cam["py"]
        print(f"== {r['tag']}  player ({px:.2f}, {py:.2f})  camera offsets {cam['offx']} {cam['offy']}  pan {cam['rcx']} {cam['rcy']}")
        cells = []
        for name, x, y, crown, flag in r["rows"]:
            u = 64 * ((x - y) - (px - py))
            v = 32 * ((x + y) - (px + py))
            cells.append((u if name.startswith("h") else v, name, x, y, crown))
        cells.sort()
        print("   " + " ".join(f"{c[0]:+.0f}:{'Y' if (c[4] or 0) > 0 else '.'}" for c in cells))


if __name__ == "__main__":
    main()
