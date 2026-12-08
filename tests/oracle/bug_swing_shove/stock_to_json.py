#!/usr/bin/env python3
"""Turns the stock run's `mod_output.jsonl` of `stock_suite.lua` into `stock.json`, the record `report.py` reads (the same fields as ours.json).

    python3 tests/oracle/bug_swing_shove/stock_to_json.py RUN_DIR [--out stock.json]

RUN_DIR is a folder of `.local/motion/` (or a copy in `.local/golden/bug_swing_shove/`). Per trial: the steps with the updates they were asked and answered at, the rows (the update,
the place, the speed from the places, the animator's clip tracks grouped by layer with their weight, the state names, the variables), the events with their updates, the frame-time
multiplier's hitches (an update whose multiplier is not 0.5 within HITCH: the stock steps by the real frame time) and the pictures (`shots/NAME.png`, `NAME_bg.png`).
A track with a weight under MIN_WEIGHT is not listed. The stock's `n` is the Lua update counter; the trial's own update is `u` (0 at the trial's first logged update).
"""
import argparse
import json
import sys
from pathlib import Path

MIN_WEIGHT = 0.001
HITCH = 0.08
UPDATES_PER_SECOND = 60.0


def load_rows(run):
    path = Path(run) / "mod_output.jsonl"
    return [json.loads(line) for line in path.read_text().splitlines() if line.startswith("{")]


def layer_view(tracks):
    layers = {}
    for layer, _index, name, time, weight in tracks:
        if weight is not None and weight < MIN_WEIGHT:
            continue
        layers.setdefault(layer, []).append([name, round(time or 0.0, 3), round(weight or 0.0, 3)])
    return [{"state": f"layer{layer}", "nodes": [{"name": clip[0], "weight": clip[2], "leaving": False, "clips": [clip]} for clip in clips]} for layer, clips in sorted(layers.items())]


def reduce_row(row, previous):
    speed = 0.0
    if previous is not None:
        speed = ((row["x"] - previous["x"]) ** 2 + (row["y"] - previous["y"]) ** 2) ** 0.5 * UPDATES_PER_SECOND
    aim = row["mt"].get("isAiming")
    return {"n": row["u"], "abs": row["n"], "keys": "", "aim": bool(aim), "speed": round(speed, 3), "pos": [round(row["x"], 3), round(row["y"], 3)], "state": row.get("st"), "action": row.get("act"),
            "anim_state": row.get("an"), "melee_delay": row.get("md"), "tf": row.get("tf"), "vb": {k: v for k, v in row["vb"].items() if v}, "vs": row["vs"], "mt": row["mt"],
            "layers": layer_view(row["tr"])}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run")
    parser.add_argument("--out", default="")
    args = parser.parse_args()
    rows = load_rows(args.run)
    trials, order = {}, []
    for r in rows:
        kind, name = r.get("kind"), r.get("t")
        if kind not in ("bsstart", "bsrow", "bsev", "bsstep", "bsend"):
            continue
        if name not in trials:
            trials[name] = {"name": name, "steps": [], "rows": [], "events": [], "start": None, "hitches": 0}
            order.append(name)
        t = trials[name]
        if kind == "bsstart":
            t["start"] = r
        elif kind == "bsstep":
            t["steps"].append({"step": r["step"], "asked_update": r["asked"], "answered_update": r["answered"]})
        elif kind == "bsev":
            t["events"].append(f"{r['name']}@{r['u']}")
        elif kind == "bsrow":
            previous = t["rows"][-1] if t["rows"] else None
            reduced = reduce_row(r, {"x": previous["pos"][0], "y": previous["pos"][1]} if previous else None)
            if reduced["tf"] is not None and abs(reduced["tf"] - 0.5) > HITCH:
                t["hitches"] += 1
            t["rows"].append(reduced)
    out_trials = []
    for name in order:
        t = trials[name]
        item = t["start"].get("item") if t["start"] else None
        out_trials.append({"name": name, "item": item, "steps": t["steps"], "start_update": 0, "events": "#events " + " ".join(t["events"]), "hitches": t["hitches"],
                           "weapon_at_start": t["start"].get("weapon") if t["start"] else None, "hands_at_start": t["start"].get("hands") if t["start"] else None, "rows": t["rows"]})
    result = {"label": str(args.run), "trials": out_trials}
    out = Path(args.out) if args.out else Path(args.run) / "stock.json"
    out.write_text(json.dumps(result))
    print(f"{len(out_trials)} trials, {sum(len(t['rows']) for t in out_trials)} rows -> {out}; hitches per trial: " + ", ".join(f"{t['name']}={t['hitches']}" for t in out_trials if t["hitches"]))


if __name__ == "__main__":
    sys.exit(main())
