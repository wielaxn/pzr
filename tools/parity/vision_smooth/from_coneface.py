#!/usr/bin/env python3
"""Turns a stretch of an old face-probe run (tests/oracle/motion/cone_face.lua, `cs` rows: the can-see and could-see flags of the 19 by 19 squares round a standing player at
every update) into the rows of this harness, so that analyse.py can be run on stock data that exists already (a check of the analysis against vision.md V37).

    python3 tools/parity/vision_smooth/from_coneface.py .local/motion/<coneface run> aimseq_stand --step 1 --out DIR --name turn180_aim_r9

--step N: the Nth pointer step (`pt` event) of the case, 0 the first; the rows from 40 updates before it to 120 after it are written; the header carries `cmd`, the update
of the step, which analyse.py then uses as the command. Python 3.11+, standard library only."""
import argparse
import json
from pathlib import Path

BEFORE, AFTER = 40, 120


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("run", type=Path)
    ap.add_argument("tag")
    ap.add_argument("--step", type=int, default=1)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--name", required=True)
    args = ap.parse_args()
    cs, pts = [], []
    for line in (args.run / "mod_output.jsonl").read_text().splitlines():
        r = json.loads(line)
        if r.get("tag") != args.tag:
            continue
        if r.get("ev") == "cs":
            cs.append(r)
        elif r.get("ev") == "pt":
            pts.append(r)
    step = pts[args.step]["n"]
    sel = [r for r in cs if step - BEFORE <= r["n"] <= step + AFTER]
    bx, by = sel[0]["bx"], sel[0]["by"]
    half = 9
    rows = [{"kind": "vsh", "scn": args.name, "box": [bx - half, by - half, bx + half, by + half, 0], "n0": sel[0]["n"], "cmd": step - sel[0]["n"]}]
    for i, r in enumerate(sel):
        box = ""
        for s, c in zip(r["see"], r["could"]):
            if s == "x":
                box += "-----"
                continue
            flags = (1 if s == "1" else 0) + (2 if c == "1" else 0)
            box += f"{flags:x}uuff"
        rows.append({"kind": "vs", "scn": args.name, "su": i, "n": r["n"], "x": r["x"], "y": r["y"], "lx": r.get("lx"), "ly": r.get("ly"), "tf": 0.5, "ox": 0.0, "oy": 0.0, "box": box})
    rows.append({"kind": "vse", "scn": args.name, "hitches": 0})
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / f"{args.name}.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows))
    print(f"{args.name}: {len(sel)} updates, command at update {rows[0]['cmd']}")


if __name__ == "__main__":
    main()
