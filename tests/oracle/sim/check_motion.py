#!/usr/bin/env python3
"""Checks spec/sim/client-rates.md against the client motion oracle: tests/oracle/sim/model_motion.py against the golden summaries
(.local/golden/motion/<name>/<run>/summary.json, made by tests/oracle/motion/golden.py from a client run) for the cases of tests/sim/cases/motion/.
Usage: check_motion.py [case-file-name ...]   Golden: tools/oracle/client_motion.py runs of tests/oracle/motion/*.lua."""
import glob, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import model_motion

ROOT = Path(__file__).resolve().parents[3]
CASES = ROOT / "tests" / "sim" / "cases" / "motion"
GOLDEN = ROOT / ".local" / "golden" / "motion"


def run_key(run_dir):
    """Valid runs first, then the newest start: an exploration run never outranks a clean one."""
    result = json.loads((Path(run_dir) / "result.json").read_text())
    return (bool(result.get("valid")), result.get("started_utc", ""))


def latest_summary(name):
    runs = sorted(glob.glob(str(GOLDEN / name / "*")), key=run_key)
    if not runs:
        raise SystemExit(f"no golden run for {name}: run tools/oracle/client_motion.py and tests/oracle/motion/golden.py {name} RUN_DIR")
    summary = json.loads((Path(runs[-1]) / "summary.json").read_text())
    return (summary["tags"], Path(runs[-1]).name, summary.get("turns", {}), summary.get("stretches", {}), summary.get("sight", {}),
            summary.get("stairs", {}))


def inputs_with_read_variables(case, summary):
    """A case marked "variables": "read" uses the speed variables the oracle reported at that stretch (a long run of sprints drains the endurance
    and lowers them), not the stock values."""
    if case.get("injury") == "read" and summary and "vars" in summary:
        return dict(case["input"], injury=summary["vars"].get("WalkInjury", 0.0))
    if case.get("variables") != "read" or not summary or "vars" not in summary:
        return case["input"]
    return dict(case["input"], walk_var=summary["vars"]["WalkSpeed"], run_var=summary["vars"]["RunSpeed"])


def check_turn(case, summary, turns):
    """A turn case: the model's seconds against the turn the oracle measured under the tag (angle read from the oracle)."""
    t = turns.get(case["tag"])
    if not t:
        return f"no measured turn for {case['tag']}"
    model = model_motion.MODELS[case["model"]](dict(case["input"], angle=t["angle"]))
    if abs(model - t["seconds"]) > case["rtol"] * t["seconds"] + case.get("atol", 0):
        return f"model {model:.3f} s oracle {t['seconds']:.3f} s for a turn of {t['angle']:.0f} degrees (tag {case['tag']})"
    return None


def first_run(stretch, state):
    """The first run of `state` in a stretch: (updates, seconds, dx, dy, dz) or None."""
    for name, updates, seconds, dx, dy, dz in stretch["runs"]:
        if name == state:
            return updates, seconds, dx, dy, dz
    return None


def check_stop(case, stretch):
    """A stop case: the distance between the player's centre and the obstacle's edge when the stretch ended, against the model's."""
    if not stretch:
        return f"no stretch for {case['tag']}"
    axis = 0 if case["axis"] == "x" else 1
    measured = abs(stretch["end"][axis] - case["edge"])
    model = model_motion.MODELS[case["model"]](case["input"])
    if abs(model - measured) > case["atol"]:
        return f"model {model:.3f} tiles, oracle {measured:.3f} tiles from the edge (tag {case['tag']})"
    return None


def check_climb(case, stretch):
    """A climb or fall case: the updates the named state lasted in the stretch, against the model's (within `atol` updates)."""
    run = first_run(stretch, case["state"]) if stretch else None
    if run is None:
        return f"no {case['state']} in {case['tag']}"
    model = model_motion.MODELS[case["model"]](case["input"])
    if abs(model - run[0]) > case["atol"]:
        return f"model {model:.0f} updates, oracle {run[0]} updates in {case['state']} (tag {case['tag']})"
    return None


def check_stairs(case, speeds):
    """A stairs case: tiles per second along the stairway in the stretch, against the model's within rtol."""
    measured = speeds.get(case["tag"])
    if measured is None:
        return f"no stairs speed for {case['tag']}"
    model = model_motion.MODELS[case["model"]](case["input"])
    if abs(model - measured) > case["rtol"] * measured:
        return f"model {model:.3f} oracle {measured:.3f} tiles per second (tag {case['tag']})"
    return None


def check_sight(case, cells):
    """A sight case: the share of zombies that noticed the player over the matching cells (sight option, stance, offsets, distances) must lie in the model's
    [low, high] interval for those cells (the model says whether the offset is inside the cone and the distance inside the range)."""
    hit = n = 0
    for off in case["offsets"]:
        for d in case["distances"]:
            h, m = cells.get(f"{case['sight']}|{case['stance']}|{off}|{d}", (0, 0))
            hit, n = hit + h, n + m
    if n < case["min_zombies"]:
        return f"only {n} zombies in the cells of {case['id']}"
    low, high = model_motion.MODELS[case["model"]](case["input"])
    share = hit / n
    if not low <= share <= high:
        return f"model {low:.2f} to {high:.2f}, oracle {hit} of {n} = {share:.2f}"
    return None


STRETCH_CHECKS = {"stop_distance": check_stop, "climb_updates": check_climb}


def main(names):
    names = names or sorted(p.stem for p in CASES.glob("*.jsonl"))
    bad = total = 0
    for name in names:
        cases = [json.loads(l) for l in (CASES / f"{name}.jsonl").read_text().splitlines() if l.strip()]
        for golden in sorted({c["golden"] for c in cases}):
            tags, run, turns, stretches, sight, stairs = latest_summary(golden)
            mine = [c for c in cases if c["golden"] == golden]
            diffs = 0
            for c in mine:
                if c["model"] == "stairs_speed":
                    total += 1
                    problem = check_stairs(c, stairs)
                    if problem:
                        bad += 1
                        diffs += 1
                        print(f"  {c['id']}: {problem}")
                    continue
                if c["model"] == "sight_share":
                    total += 1
                    problem = check_sight(c, sight)
                    if problem:
                        bad += 1
                        diffs += 1
                        print(f"  {c['id']}: {problem}")
                    continue
                if c["model"] in STRETCH_CHECKS:
                    total += 1
                    problem = STRETCH_CHECKS[c["model"]](c, stretches.get(c["tag"]))
                    if problem:
                        bad += 1
                        diffs += 1
                        print(f"  {c['id']}: {problem}")
                    continue
                if c["model"] == "turn_time":
                    total += 1
                    problem = check_turn(c, tags.get(c["tag"]), turns)
                    if problem:
                        bad += 1
                        diffs += 1
                        print(f"  {c['id']}: {problem}")
                    continue
                s = tags.get(c["tag"])
                model = model_motion.MODELS[c["model"]](inputs_with_read_variables(c, s))
                total += 1
                if c["model"] == "allowed_animation":
                    moving = [a for a in (s or {}).get("anim", []) if a != "idle"]
                    if model not in moving or len(moving) != 1:
                        bad += 1
                        diffs += 1
                        print(f"  {c['id']}: model plays {model}, oracle {moving}")
                    continue
                if not s or "speed" not in s:
                    bad += 1
                    diffs += 1
                    print(f"  {c['id']}: no steady oracle motion for {c['tag']}")
                elif abs(model - s["speed"]) > c["rtol"] * s["speed"]:
                    bad += 1
                    diffs += 1
                    print(f"  {c['id']}: model {model:.4f} oracle {s['speed']:.4f} (tag {c['tag']})")
            print(f"{name} against golden {golden}/{run}: {len(mine)} cases, {diffs} differ")
    print(f"{total} cases, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
