#!/usr/bin/env python3
"""Turns a client noise run into the golden summary the checker reads: .local/golden/noise/<kind>/<run-id>/{summary.json, mod_output.jsonl}.
Usage: golden.py KIND RUN_DIR [--force]   KIND is steps (steps.lua), attract (attract.lua or attract_rooms.lua), react (react.lua) or actions (actions.lua);
RUN_DIR is .local/motion/<label>-<run-id>. A run that is not valid is refused unless --force (its reason is then written into the summary)."""
import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import noise_lib as nl

ROOT = Path(__file__).resolve().parents[3]


def steps_summary(path):
    out = {}
    for gait, g in nl.steps(path).items():
        n = sum(g["pairs"].values())
        out[gait] = {"reps": g["reps"], "seconds_moving": round(g["secs"], 2), "tiles": round(g["tiles"], 2), "sounds": n, "elsewhere": g["far"],
                     "pairs": [[r, v, c] for (r, v), c in sorted(g["pairs"].items())],
                     "gap_median": nl.median(g["gaps"])}
    return out


def attract_summary(path):
    return [{"tag": r["tag"], "opt": r["opt"], "R": r["R"], "V": r["V"], "sx": r["sx"], "sy": r["sy"], "sz": r["sz"], "zx": r["zx"], "zy": r["zy"], "zz": r["zz"],
             "d": round(r["d"], 5), "att": r["att"], "mult": r["mult"], "place": nl.space_class(r), "space": nl.space_name(r)} for r in nl.attract(path)]


def react_summary(path):
    return {tag: {"event": {k: t["event"][k] for k in ("opt", "what", "zombies", "sx", "sy")}, "zombies": t["zombies"]} for tag, t in nl.reaction(path).items()}


def actions_summary(path):
    return nl.actions(path)


KINDS = {"steps": steps_summary, "attract": attract_summary, "react": react_summary, "actions": actions_summary}

if __name__ == "__main__":
    kind, run = sys.argv[1], Path(sys.argv[2])
    result = json.loads((run / "result.json").read_text())
    if not result.get("valid") and "--force" not in sys.argv:
        raise SystemExit(f"run {run} is not valid: {result.get('lua_errors_detail')} {result.get('script_errors')} (use --force and say why in the spec)")
    out = ROOT / ".local" / "golden" / "noise" / kind / run.name
    out.mkdir(parents=True, exist_ok=True)
    summary = KINDS[kind](str(run / "mod_output.jsonl"))
    (out / "summary.json").write_text(json.dumps({"run": run.name, "valid": result.get("valid"), "finished": result.get("finished"), "summary": summary}, indent=1))
    shutil.copy(run / "result.json", out / "result.json")
    print(out)
