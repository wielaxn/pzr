#!/usr/bin/env python3
"""Turns a valid client motion run into the golden summary the checker reads: .local/golden/motion/<name>/<run-id>/{summary.json, mod_output.jsonl}.
Usage: golden.py NAME RUN_DIR   (RUN_DIR is .local/motion/<label>-<run-id>; the run must be `valid` unless --force)"""
import json, shutil, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import summarize, turn_report, terrain2_report


def sight_cells(path):
    """Zombies that noticed the player / zombies made, per sight option, stance, offset (degrees between the zombie's facing and the player) and distance, speed options pooled."""
    cells = {}
    for line in open(path):
        if "sight3" not in line:
            continue
        e = json.loads(line)
        if e.get("ev") != "sight3" or e.get("blocked"):
            continue
        key = f"{e['sight']}|{e['stance']}|{e['off']}|{e['d']}"
        hit, n = cells.get(key, (0, 0))
        cells[key] = (hit + (1 if e.get("how") else 0), n + 1)
    return {k: list(v) for k, v in cells.items()}


ROOT = Path(__file__).resolve().parents[3]
name, run = sys.argv[1], Path(sys.argv[2])
result = json.loads((run / "result.json").read_text())
if not result.get("valid") and "--force" not in sys.argv:
    raise SystemExit(f"run {run} is not valid: {result.get('lua_errors_detail')} (use --force for an exploration run)")
out = ROOT / ".local" / "golden" / "motion" / name / run.name
out.mkdir(parents=True, exist_ok=True)
rows = summarize.load(str(run / "mod_output.jsonl"))
summary = {tag: summarize.summarise(tag, rs) for tag, rs in rows.items()}
(out / "summary.json").write_text(json.dumps({"run": run.name, "valid": result.get("valid"), "tags": summary,
                                              "turns": turn_report.turns(str(run / "mod_output.jsonl")),
                                              "stretches": terrain2_report.stretches(str(run / "mod_output.jsonl")),
                                              "sight": sight_cells(str(run / "mod_output.jsonl")),
                                              "stairs": terrain2_report.stair_speeds(terrain2_report.load(str(run / "mod_output.jsonl"))[0])}, indent=1))
shutil.copy(run / "mod_output.jsonl", out / "mod_output.jsonl")
shutil.copy(run / "result.json", out / "result.json")
print(out, len(summary), "tags")
