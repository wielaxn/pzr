#!/usr/bin/env python3
"""Checks spec/sim/skills-traits.md against the oracle: model_skills.py against the golden runs of tests/sim/cases/skills (perkmods, traitmods,
traitcap, levels, perkboost, mult), the event and creation tables (probe output) and the earlier xp cases.
Golden: python3 tools/oracle/sim.py --cases tests/sim/cases/skills/<name>.jsonl --id skills_<name> --bot"""
import sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import simcheck
import model_skills

import glob, json
from pathlib import Path


def check_events():
    """Probe s4c (events of experience changes) against the model: prints the count of agreeing rows."""
    run = sorted(glob.glob(str(simcheck.GOLDEN / "skills_s4c" / "2026*")))[-1]
    rows = [json.loads(l) for l in open(run + "/out.jsonl")]
    ok = bad = 0
    for r in rows:
        if r.get("kind") != "events":
            continue
        rid = r["id"]
        if rid.startswith("start"):
            start, amount = rid.split(".")[0][5:], rid.split("then")[1]
            events, xp, level = model_skills.event_table(int(start), float(amount))
            same = events == r["events"] and abs(xp - r["xp"]) < 1e-3 and level == r["level"]
        elif rid == "calls":
            same = model_skills.event_calls() == r["events"]
        else:
            boosted = model_skills.event_boosted()
            same = r["events"] == {"boosted": boosted[0], "up to max": boosted[1], "add at max": boosted[2]}[rid]
        ok += same
        bad += not same
        if not same:
            print("   events differ:", rid, r["events"])
    print(f"events (probe s4c): {ok + bad} rows, {bad} differ")
    return 1 if bad else 0


def check_creation():
    """Probe s2 sweeps (skills_cr_<label>): what the server holds for a bot created with the traits of create_sets.json."""
    sets = json.load(open(Path(__file__).resolve().parents[1] / "skills" / "create_sets.json"))
    ok = bad = 0
    for label, traits in sets.items():
        runs = sorted(glob.glob(str(simcheck.GOLDEN / f"skills_cr_{label}" / "2026*")))
        if not runs or not Path(runs[-1], "out.jsonl").exists():
            continue
        row = next(json.loads(l) for l in open(runs[-1] + "/out.jsonl") if json.loads(l).get("kind") == "bot")
        final, levels, boost_map = model_skills.created_character(traits)
        got_traits = sorted(t for t in row["traits"].split(",") if t)
        got_levels = {}
        for item in row["perks"].split():
            name, rest = item.split("=")
            level, xp = rest.split("/")
            if int(level) or float(xp):
                got_levels[name] = (int(level), float(xp))
        want_levels = {k: (v, float(model_skills.BIG[v] if k in ("Fitness", "Strength") else model_skills.STANDARD[v])) for k, v in levels.items() if v > 0}
        got_boost = dict((k, int(v)) for k, v in (e.split("=") for e in row["boost"].strip("{}").split(", ") if e))
        same = got_traits == sorted(final) and got_levels == want_levels and got_boost == boost_map
        ok += same
        bad += not same
        if not same:
            print(f"   creation differs: {label}: oracle {got_traits} {got_levels} {got_boost}\n      model  {sorted(final)} {want_levels} {boost_map}")
    print(f"creation (probe s2 sweeps): {ok + bad} trait sets, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    rc = check_events() | check_creation()
    for name in ("perkmods", "traitmods", "climbpen", "traitcap", "exercise", "levels", "perkboost", "mult"):
        try:
            rc |= simcheck.main(model_skills.run_skills_model, "skills", [name])
        except SystemExit as e:           # no golden run yet for this family
            print(f"{name}: {e}")
            rc |= 1
    sys.exit(rc)
