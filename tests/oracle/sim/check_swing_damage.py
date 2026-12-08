#!/usr/bin/env python3
"""Checks the damage of a melee swing in our engine against the model (spec/sim/weapon-melee.md WM6, WM7, WM9; spec/sim/combat-hit.md H1).

Our engine's gate test `melee_damage_gate` (crates/plugins/simulation/animation/tests/melee_damage_gate.rs) runs 300 swings per weapon at a zombie and writes
the damage each swing applied to the file named by PZR_SWING_SAMPLES. This script compares the means of the non-critical and of the critical swings of each
weapon with `model_hit.swing_applied_moments` within 3 standard errors. Usage: check_swing_damage.py SAMPLES.json"""
import json, math, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
import model_hit

SIGMAS = 3.0


def group_checks(weapon):
    """Yields (label, n, sample mean, model mean, standard error) for each group (critical or not) that has enough swings."""
    for critical in (False, True):
        samples = [s["applied"] for s in weapon["swings"] if s["critical"] == critical]
        if len(samples) < 10:
            continue
        desc = dict(weapon["desc"], critical=critical)
        mean, variance = model_hit.swing_applied_moments(desc)
        sample_mean = sum(samples) / len(samples)
        error = math.sqrt(variance / len(samples))
        yield (f"{weapon['label']} {'critical' if critical else 'plain'}", len(samples), sample_mean, mean, error)


def main(path):
    weapons = json.load(open(path))
    bad = 0
    for weapon in weapons:
        for label, n, got, want, error in group_checks(weapon):
            distance = abs(got - want) / error if error else (0.0 if got == want else math.inf)
            verdict = "ok" if distance <= SIGMAS else "DIFFERS"
            bad += distance > SIGMAS
            print(f"{label:28s} n={n:3d} ours {got:.4f} model {want:.4f} se {error:.4f} ({distance:.1f} sigma) {verdict}")
    print(f"{bad} group(s) differ at {SIGMAS} sigma")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
