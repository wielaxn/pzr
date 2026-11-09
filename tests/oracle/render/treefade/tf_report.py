#!/usr/bin/env python3
"""Reads the trace of tf_trace.lua (mod_output.jsonl of a client_motion run, or the scratch file pzr_motion_out.txt) and prints, for each tag
and tree, how the fade state moved: first and last value, frames to settle, and the step per frame against 0.045 times the frame multiplier.

    tf_report.py FILE [--tag PREFIX] [--rows]      --rows prints every frame of the matched tags
"""
import argparse
import json
from collections import defaultdict

STEP = 0.045    # per frame, times the 30-frame multiplier (spec tree-fade.md T1)


def load(path):
    rows = []
    for line in open(path):
        line = line.strip()
        if line.startswith("{"):
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError:
                pass
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("file")
    ap.add_argument("--tag", default="")
    ap.add_argument("--rows", action="store_true")
    a = ap.parse_args()
    by_tag = defaultdict(list)
    for r in load(a.file):
        if r.get("kind") == "tf" and r["tag"].startswith(a.tag):
            by_tag[r["tag"]].append(r)
    for tag, frames in by_tag.items():
        print(f"== {tag}: {len(frames)} frames, rooms {frames[0].get('rooms')} inroom {frames[0]['inroom']} aim {frames[0]['aim']} tf {frames[0]['tf']:.4f}-{frames[-1]['tf']:.4f}")
        names = [row[0] for row in frames[0]["rows"]]
        for ni, name in enumerate(names):
            fade = [f["rows"][ni][1] for f in frames if ni < len(f["rows"])]
            cut = [f["rows"][ni][2] for f in frames if ni < len(f["rows"])]
            flag = [f["rows"][ni][3] for f in frames if ni < len(f["rows"])]
            steps = []
            for i in range(1, len(fade)):
                d = fade[i] - fade[i - 1]
                if abs(d) > 1e-6:
                    steps.append(d / (STEP * frames[i]["tf"]))
            print(f"  {name:10s} fade {fade[0]:.4f} -> {fade[-1]:.4f}  cut {cut[0]:.4f} -> {cut[-1]:.4f}  flag {flag[0]}->{flag[-1]}  "
                  f"fade steps/(0.045 tf): n={len(steps)} " + (f"min {min(steps):+.3f} max {max(steps):+.3f}" if steps else ""))
        if a.rows:
            for f in frames:
                print("   ", f["rf"], f"tf {f['tf']:.4f} p ({f['px']:.2f},{f['py']:.2f})", [[round(v, 4) if isinstance(v, float) else v for v in row] for row in f["rows"]])


if __name__ == "__main__":
    main()
