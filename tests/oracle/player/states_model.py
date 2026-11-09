#!/usr/bin/env python3
"""Models of the player-state rules that a stock-server scenario can check (spec/sim/player-traversal.md, player-states.md, player-vehicles.md).

    python3 tests/oracle/player/states_check.py --fall .local/golden/sim/pf1_doland/<run>/out.jsonl [more files]
    python3 tests/oracle/player/states_check.py --climb <out.jsonl>

Pure functions only; no game material. Standard library.
"""
import math
import random

ACCEL = 5.0010414


def v_of_height(h):
    return math.sqrt(2.0 * ACCEL * h)


V_FALLING, V_NODAMAGE, V_HARD, V_SEVERE, V_LETHAL = (v_of_height(h) for h in (0.35, 0.5, 1.5, 2.5, 3.5))


def severity(speed):
    if speed < V_FALLING:
        return "none"
    if speed < V_HARD:
        return "light"
    if speed < V_SEVERE:
        return "hard"
    if speed < V_LETHAL:
        return "severe"
    return "lethal"


def fall_loss_request(speed, load, natural=False, nimble=0, fitness=0, trait_factor=1.0, limb_factor=1.0, rng=random):
    """The general health reduction a landing asks for (0 for no damage); load = carried weight / carrying limit."""
    if speed < V_NODAMAGE:
        return 0.0
    lethal = speed >= V_LETHAL
    lucky = rng.random() < 1.0 / (80 - nimble)
    if natural and not lucky:
        lucky = rng.random() < 1.0 / (65 - nimble)
    alpha = speed / V_HARD
    r = 115.0 * alpha * alpha * rng.uniform(0.5, 1.0) * min(1.8, load)
    if natural:
        r *= 0.8
    r *= trait_factor
    r *= max(0.1, 1.0 - 0.05 * fitness) * max(0.1, 1.0 - 0.05 * nimble)
    fatal = lethal and not lucky
    if fatal:
        return 1000.0
    if lethal:
        r *= 0.05
    elif lucky:
        r = 0.0
    return r * limb_factor


def climb_score(fitness=0, strength=0, nimble=0, endurance_lvl=0, drunk_lvl=0, heavy_lvl=0, pain_lvl=0, obese=False, overweight=False, clumsy=False,
                awkward_gloves=False, gloves=False, all_thumbs=False, dextrous=False, burglar=False, gymnast=False, zombie_term=0.0):
    s = 2.0 * (fitness + strength + nimble) - 5 * endurance_lvl - 8 * drunk_lvl - 8 * heavy_lvl - 5 * pain_lvl
    if obese:
        s -= 25
    elif overweight:
        s -= 15
    if clumsy:
        s /= 2
    if awkward_gloves:
        s /= 2
    elif gloves:
        s += 4
    if all_thumbs:
        s -= 4
    elif dextrous:
        s += 4
    if burglar:
        s += 4
    if gymnast:
        s += 4
    s += zombie_term
    return max(0.0, s)


def climb_int(score):
    return int(math.sqrt(score))


ROPE_TABLE = (0.02, 0.025, 0.03, 0.035, 0.08, 0.08, 0.09, 0.105, 0.115, 0.125, 0.14)


def rope_speed(strength=0, fitness=0, drunk_lvl=0, endurance_lvl=0, pain_lvl=0, heavy_lvl=0, obese=False, overweight=False, all_thumbs=False, dextrous=False,
               burglar=False, gymnast=False, awkward_gloves=False, gloves=False, down=False):
    s = max(strength, fitness) - (drunk_lvl + endurance_lvl + pain_lvl)
    if not down:
        s -= heavy_lvl
        if obese:
            s -= 2
        elif overweight:
            s -= 1
    if all_thumbs:
        s -= 1
    elif dextrous:
        s += 1
    if burglar:
        s += 1
    if gymnast:
        s += 1
    if awkward_gloves:
        s = int(s / 2)
    elif gloves:
        s += 1
    s = min(10, max(0, s))
    return ROPE_TABLE[s]
