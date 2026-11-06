#!/usr/bin/env python3
"""Turns a client physics run (tests/oracle/physics/suite1.lua through tools/oracle/client_motion.py) into the golden summary the checker reads:
.local/golden/physics/<name>/<run-id>/{summary.json, mod_output.jsonl, result.json} (gitignored).
Usage: golden.py NAME RUN_DIR [--force]   (RUN_DIR is .local/motion/<label>-<run-id>; the run must be `valid` unless --force: a run in which a test
raised an error is flagged invalid by the runner, and its other tests are still usable, so a physics golden is accepted with --force after the
errors are read)."""
import json, math, shutil, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import readers

ROOT = Path(__file__).resolve().parents[3]
G = 9.80665


def vehicle_of(tag):
    parts = tag.split("_")
    for part in parts:
        if part in ("CarNormal", "SmallCar", "SportsCar", "StepVan", "VanSeats", "PickUpTruck"):
            return part
    return None


def accel_summary(tags, infos):
    out = {}
    for tag, rows in tags.items():
        if not tag.startswith("acc_"):
            continue
        name = tag[4:]
        series = readers.speed_series(rows)
        cut = next((i for i in range(10, len(series)) if series[i][1] < series[i - 1][1] - 0.5), len(series))   # first loss of speed: a collision, not the engine
        segs = [[round(x, 3) for x in g] for g in readers.gear_segments(series[:cut])]
        throttle_full = next((i for i, r in enumerate(rows) if r["thr"] >= 0.999), None)
        throttle_start = next((i for i, r in enumerate(rows) if r["thr"] > 0), None)
        info = infos.get(name, {})
        out[name] = {"mass": info.get("mass"), "force": info.get("pow"), "gear_segments": segs, "clean_updates": cut,
                     "throttle_ramp_updates": (throttle_full - throttle_start) if throttle_full is not None and throttle_start is not None else None,
                     "last_speed": round(series[cut - 1][1], 2)}
    return out


def brake_summary(tags):
    out = {}
    for tag, rows in tags.items():
        if not tag.startswith("brk_") or len(rows) < 5:
            continue
        end = next((i for i, r in enumerate(rows) if r["spd"] < 0.3), len(rows) - 1 if rows[-1]["spd"] < 1.0 else None)   # the script stops logging a tick after it sees 0.3
        if end is None:
            continue
        v0 = rows[0]["spd"]
        dist = math.hypot(rows[end]["x"] - rows[0]["x"], rows[end]["y"] - rows[0]["y"])
        pts = [(i / readers.UPDATES_PER_SECOND, r["spd"]) for i, r in enumerate(rows[:end]) if i >= 3]
        decel = -readers.slope(pts) / readers.KMH_PER_MS if len(pts) > 3 else None
        first_flag = next((i for i, r in enumerate(rows) if r["brk"]), None)
        out[tag] = {"v0": round(v0, 2), "distance": round(dist, 3), "seconds": round(end / readers.UPDATES_PER_SECOND, 3),
                    "decel": round(decel, 3) if decel else None, "brake_flag_after_updates": first_flag}
    return out


def engine_brake_summary(tags):
    """Deceleration (m/s2) of a car coasting with the throttle at 0, from the rows after the throttle closed, for runs where the driver let go."""
    out = {}
    for tag, rows in tags.items():
        if not (tag.startswith("hit_") or tag.startswith("coast_") or tag.startswith("zhit_")):
            continue
        k = next((i for i, r in enumerate(rows) if r["thr"] == 0 and i > 0 and rows[i - 1]["thr"] > 0), None)
        if k is None:
            continue
        seg = [(i / readers.UPDATES_PER_SECOND, r["spd"]) for i, r in enumerate(rows[k:k + 120]) if r["spd"] > 4]
        if len(seg) > 12:
            out[tag] = {"decel": round(-readers.slope(seg) / readers.KMH_PER_MS, 3), "from": round(seg[0][1], 1)}
    return out


def impact_summary(tags, events):
    """Vehicle into parked vehicle: the mover's speed before contact (first update that lost more than 2 km/h) and both speeds one update later."""
    masses = {}
    for e in events:
        if e["ev"] == "pair":
            masses[(e["mover"].replace("Base.", ""), e["target"].replace("Base.", ""), e.get("dist", e.get("kmh")))] = (e["mass_m"], e["mass_t"])
    out = {}
    for tag, rows in tags.items():
        if not tag.startswith("hit_") or tag.startswith("hitup_"):
            continue
        k = next((i for i in range(2, len(rows)) if rows[i - 1]["spd"] - rows[i]["spd"] > 2.0 and rows[i - 1]["spd"] > 5), None)
        if k is None or k + 1 >= len(rows):
            continue
        mover, target, dist = tag[4:].rsplit("_", 2)[0].split("_")[0], tag[4:].rsplit("_", 2)[1], int(tag.rsplit("_", 1)[1])
        m = masses.get((mover, target, dist))
        out[tag] = {"pre": round(rows[k - 1]["spd"], 2), "mover_after": round(rows[k + 1]["spd"], 2), "target_after": round(rows[k + 1]["tspd"], 2),
                    "mass_mover": m[0] if m else None, "mass_target": m[1] if m else None}
    return out


def main():
    name, run = sys.argv[1], Path(sys.argv[2])
    result = json.loads((run / "result.json").read_text())
    if not result.get("valid") and "--force" not in sys.argv:
        raise SystemExit(f"run {run} is not valid: {result.get('script_errors')} (use --force after reading the errors)")
    tags, events = readers.load(run / "mod_output.jsonl")
    infos = {e["name"].replace("Base.", ""): e for e in events if e["ev"] == "info"}
    summary = {"run": run.name, "valid": result.get("valid"), "accel": accel_summary(tags, infos), "brake": brake_summary(tags),
               "engine_brake": engine_brake_summary(tags), "impacts": impact_summary(tags, events), "tags": sorted(tags)}
    out = ROOT / ".local" / "golden" / "physics" / name / run.name
    out.mkdir(parents=True, exist_ok=True)
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    shutil.copy(run / "mod_output.jsonl", out / "mod_output.jsonl")
    shutil.copy(run / "result.json", out / "result.json")
    print(out, len(summary["accel"]), "accel,", len(summary["brake"]), "brake,", len(summary["engine_brake"]), "engine-brake tags")


main()
