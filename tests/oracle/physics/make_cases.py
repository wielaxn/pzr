#!/usr/bin/env python3
"""Writes tests/sim/cases/physics/*.jsonl, the cases tests/oracle/sim/check_physics.py runs against the physics golden summary
(.local/golden/physics/<golden>/<run>/summary.json, made by golden.py). The inputs are the vehicle's script numbers and the speed read from the run;
the expected values come from the model, not from this file."""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[3] / "tests" / "sim" / "cases" / "physics"
VEHICLES = ["CarNormal", "SmallCar", "SportsCar", "StepVan"]


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cases))
    print(name, len(cases))


def main():
    accel = [{"format": "pzr-physics-case/1", "id": f"physics.accel.gear1.{v}", "rule": "A1", "tier": "statistical", "model": "gear1_accel", "golden": "drive",
              "vehicle": v, "rtol": 0.07} for v in VEHICLES]
    accel += [{"format": "pzr-physics-case/1", "id": f"physics.accel.throttle_ramp.{v}", "rule": "A2", "tier": "exact", "model": "throttle_ramp", "golden": "drive",
               "vehicle": v, "atol": 3} for v in VEHICLES]
    write("accel", accel)
    brake = []
    for tag in ["brk_space_CarNormal_20", "brk_s_CarNormal_20", "brk_space_CarNormal_40", "brk_s_CarNormal_40", "brk_space_SmallCar_40", "brk_space_StepVan_40", "brk_space_SportsCar_40"]:
        brake.append({"format": "pzr-physics-case/1", "id": f"physics.{tag}", "rule": "B1", "tier": "statistical", "model": "brake_distance", "golden": "drive", "tag": tag})
    write("brake", brake)
    eb = [{"format": "pzr-physics-case/1", "id": f"physics.engine_brake.{tag}", "rule": "E1", "tier": "statistical", "model": "engine_brake", "golden": "drive",
           "tag": tag, "vehicle": v} for tag, v in [("hit_CarNormal_CarNormal_30", "CarNormal"), ("hit_SmallCar_StepVan_30", "SmallCar"), ("hit_StepVan_SmallCar_30", "StepVan"),
                                                  ("zhit_30_1", "CarNormal"), ("zhit_30_2", "CarNormal")]]
    write("engine_brake", eb)
    impacts = []
    for golden, tags in (("crash", ["hit_CarNormal_CarNormal_8", "hit_CarNormal_CarNormal_14", "hit_CarNormal_CarNormal_26", "hit_SmallCar_StepVan_14", "hit_StepVan_SmallCar_14", "hit_SportsCar_StepVan_40"]),
                         ("crash2", ["hit_CarNormal_CarNormal_14", "hit_SportsCar_StepVan_40"])):
        for tag in tags:
            impacts.append({"format": "pzr-physics-case/1", "id": f"physics.impact.{golden}.{tag}", "rule": "I1", "tier": "statistical", "model": "impact_speed", "golden": golden, "tag": tag})
    write("impact", impacts)


main()
