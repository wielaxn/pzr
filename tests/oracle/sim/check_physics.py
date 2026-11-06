#!/usr/bin/env python3
"""Checks spec/sim/physics.md against the client physics oracle: tests/oracle/sim/model_physics.py against the golden summaries
(.local/golden/physics/<name>/<run>/summary.json, made by tests/oracle/physics/golden.py from a client run of tests/oracle/physics/suite1.lua) for the
cases of tests/sim/cases/physics/ (made by tests/oracle/physics/make_cases.py).
Usage: check_physics.py [case-file-name ...]   Prints one line per case file with "N of M agree" and each difference."""
import glob, json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import model_physics

ROOT = Path(__file__).resolve().parents[3]
CASES = ROOT / "tests" / "sim" / "cases" / "physics"
GOLDEN = ROOT / ".local" / "golden" / "physics"


def latest_summary(name):
    runs = sorted(glob.glob(str(GOLDEN / name / "*" / "summary.json")))
    if not runs:
        raise SystemExit(f"no golden run for {name}: run tests/oracle/physics/suite1.lua with tools/oracle/client_motion.py and tests/oracle/physics/golden.py {name} RUN_DIR")
    return json.loads(Path(runs[-1]).read_text())


def check_gear1(case, summary):
    a = summary["accel"].get(case["vehicle"])
    seg = next((s for s in (a or {}).get("gear_segments", []) if s[0] == 1 and s[2] - s[1] > 1.5), None)
    if not seg:
        return f"no clean gear-1 segment for {case['vehicle']}"
    measured = seg[5] / model_physics.KMH_PER_MS
    model = model_physics.MODELS["gear1_accel"]({"force": a["force"], "mass": a["mass"]})
    if abs(model - measured) > case["rtol"] * measured:
        return f"model {model:.3f} m/s2, oracle {measured:.3f} m/s2 ({case['vehicle']}, force {a['force']}, mass {a['mass']})"
    return None


def check_ramp(case, summary):
    a = summary["accel"].get(case["vehicle"])
    if not a or a["throttle_ramp_updates"] is None:
        return f"no throttle ramp for {case['vehicle']}"
    model = model_physics.MODELS["throttle_ramp"]({})
    if abs(model - a["throttle_ramp_updates"]) > case["atol"]:
        return f"model {model} updates, oracle {a['throttle_ramp_updates']}"
    return None


def check_brake(case, summary):
    b = summary["brake"].get(case["tag"])
    if not b:
        return f"no braking record for {case['tag']}"
    low, high = model_physics.MODELS["brake_distance"]({"v0": b["v0"]})
    if not low <= b["distance"] <= high:
        return f"model {low:.2f} to {high:.2f} tiles, oracle {b['distance']:.2f} tiles from {b['v0']} km/h ({case['tag']})"
    return None


def check_engine_brake(case, summary):
    e = summary["engine_brake"].get(case["tag"])
    a = summary["accel"].get(case["vehicle"])
    if not e or not a:
        return f"no engine-braking record for {case['tag']}"
    low, high = model_physics.MODELS["engine_brake"]({"force": a["force"], "mass": a["mass"]})
    if not low <= e["decel"] <= high:
        return f"model {low:.2f} to {high:.2f} m/s2, oracle {e['decel']:.2f} m/s2 ({case['tag']})"
    return None


def check_impact(case, summary):
    i = summary["impacts"].get(case["tag"])
    if not i or not i.get("mass_mover"):
        return f"no impact record for {case['tag']}"
    low, high = model_physics.MODELS["impact_speed"](i)
    if not low <= i["mover_after"] <= high:
        return f"model {low:.1f} to {high:.1f} km/h, oracle {i['mover_after']:.1f} km/h after contact at {i['pre']:.1f} km/h ({case['tag']})"
    return None


CHECKS = {"impact_speed": check_impact, "gear1_accel": check_gear1, "throttle_ramp": check_ramp, "brake_distance": check_brake, "engine_brake": check_engine_brake}


def main(names):
    names = names or sorted(p.stem for p in CASES.glob("*.jsonl"))
    bad = total = 0
    for name in names:
        cases = [json.loads(l) for l in (CASES / f"{name}.jsonl").read_text().splitlines() if l.strip()]
        diffs = 0
        for c in cases:
            total += 1
            problem = CHECKS[c["model"]](c, latest_summary(c["golden"]))
            if problem:
                bad += 1
                diffs += 1
                print(f"  {c['id']}: {problem}")
        print(f"{name}: {len(cases) - diffs} of {len(cases)} agree")
    print(f"physics: {total - bad} of {total} agree, {bad} differ")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
