#!/usr/bin/env python3
"""Writes tests/sim/cases/noise/*.jsonl: the cases of spec/sim/noise-hearing.md checked by tests/oracle/sim/check_noise.py.
Usage: make_cases.py   (rerun when a rule or a golden changes; the checker compares the model with the golden summaries in .local/golden/noise/)"""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[3] / "tests" / "sim" / "cases" / "noise"
FORMAT = "pzr-noise-case/1"
PAIRS = [(30, 30), (30, 10), (10, 30), (60, 20), (7, 7), (100, 100), (20, 100), (100, 20)]
# per gait: tag of the golden, sounds per second of movement (lo, hi) with ~15 percent around the measurement (walk 1.64, run 1.82, sprint 2.20, sneak 0.83 and 0.98)
STEPS = [("walk", {"gait": "walk"}, (1.4, 1.9)), ("run", {"gait": "run"}, (1.5, 2.1)), ("sprint", {"gait": "sprint"}, (1.9, 2.5)),
         ("sneak_walk", {"gait": "walk", "sneaking": True}, (0.7, 1.0)), ("sneak_run", {"gait": "run", "sneaking": True}, (0.8, 1.15))]


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cases))
    print(name, len(cases))


def steps():
    cases = [{"format": FORMAT, "id": f"noise.footstep.{name}", "rule": "N1", "tier": "statistical", "model": "footstep_radius", "golden": "steps", "tag": f"steps_{name}",
              "input": inp, "min_share": 0.4 if name == "sprint" else 0.6, "per_second": list(rate)} for name, inp, rate in STEPS]
    cases.append({"format": FORMAT, "id": "noise.footstep.stand", "rule": "N1", "tier": "exact", "model": "footstep_silent", "golden": "steps", "tag": "steps_stand", "input": {}})
    return cases


VARIANTS = [("shod", (1.5, 2.2)), ("barefoot", (1.3, 1.9)), ("lightfoot5", (1.4, 2.0)), ("nimble5", (1.5, 2.2)), ("indoor", (1.2, 1.8))]
MAKERS = [("shout_callout_", "shout", "IsoPlayer"), ("shout_key_", "shout", "IsoPlayer"), ("gun_shot_", "pistol_shot", "IsoPlayer"), ("window_smash_", "window_smash", None),
          ("thump_", "zombie_thump", "IsoZombie")]


def variants():
    cases = [{"format": FORMAT, "id": f"noise.footstep.variant.{v}", "rule": "N1", "tier": "statistical", "model": "footstep_variant", "golden": "steps", "tag": f"steps_x_{v}_walk",
              "input": {"variant": v}, "min_share": 0.95, "per_second": list(rate)} for v, rate in VARIANTS]
    return cases


def makers():
    return [{"format": FORMAT, "id": f"noise.maker.{prefix.rstrip('_')}", "rule": "N10", "tier": "exact", "model": "maker", "golden": "actions", "prefix": prefix,
             "input": {"maker": maker}, "source": src, "near_player": 6.0} for prefix, maker, src in MAKERS]


def attract():
    cases = []
    for opt in (1, 2, 3):
        for r, v in PAIRS:
            cases.append({"format": FORMAT, "id": f"noise.attract.field.o{opt}.R{r}.V{v}", "rule": "N3-N4", "tier": "exact", "model": "attract_rows", "golden": "attract",
                          "select": {"tag": "field", "opt": opt, "R": r, "V": v, "place": "both outside"}, "space": "same", "atol": 0.001})
    for place, space in (("sound outside, zombie inside", "inside outside"), ("sound inside, zombie outside", "inside outside"),
                         ("other room, same building", "other room"), ("same room", "same"), ("other building", "other room")):
        cases.append({"format": FORMAT, "id": f"noise.attract.place.{place.replace(', ', '_').replace(' ', '_')}", "rule": "N4", "tier": "exact", "model": "attract_rows",
                      "golden": "attract", "select": {"place": place}, "space": space, "atol": 0.001, "skip_when_empty": True})
    cases.append({"format": FORMAT, "id": "noise.attract.level", "rule": "N4", "tier": "exact", "model": "attract_rows", "golden": "attract", "select": {"place": "other level"},
                  "space": None, "atol": 0.001, "skip_when_empty": True})
    return cases


def reaction():
    cases = []
    for opt in (1, 2, 3):
        cases.append({"format": FORMAT, "id": f"noise.react.o{opt}", "rule": "N5-N6", "tier": "statistical", "model": "reaction", "golden": "react", "prefix": f"react_o{opt}_",
                      "within_s": 1.3, "max_mismatch": 0.04, "latency_max_s": 0.9, "turn_s": [2.0, 3.9]})
    cases.append({"format": FORMAT, "id": "noise.react.lowvolume", "rule": "N5", "tier": "statistical", "model": "reaction", "golden": "react", "prefix": "lowvol_o2_",
                  "within_s": 1.3, "max_mismatch": 0.04, "latency_max_s": 0.9, "turn_s": [2.0, 3.9]})
    cases.append({"format": FORMAT, "id": "noise.react.shout", "rule": "N5", "tier": "statistical", "model": "reaction", "golden": "react", "prefix": "shout_r",
                  "within_s": 1.3, "max_mismatch": 0.04, "latency_max_s": 0.9, "turn_s": [2.0, 3.9]})
    cases.append({"format": FORMAT, "id": "noise.react.quiet", "rule": "N7", "tier": "statistical", "model": "baseline", "golden": "react", "prefix": "quiet_r", "within_s": 1.3, "share": [0.0, 0.1]})
    cases.append({"format": FORMAT, "id": "noise.react.busy", "rule": "N9", "tier": "statistical", "model": "busy", "golden": "actions", "min_share": 0.8})
    cases.append({"format": FORMAT, "id": "noise.react.control", "rule": "N7", "tier": "statistical", "model": "baseline", "golden": "react", "prefix": "control_o2_",
                  "within_s": 20.1, "share": [0.3, 0.7]})
    return cases


if __name__ == "__main__":
    write("steps", steps())
    write("footsteps_variants", variants())
    write("makers", makers())
    write("attract", attract())
    write("reaction", reaction())
