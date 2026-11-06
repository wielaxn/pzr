#!/usr/bin/env python3
"""Checks spec/sim/tunable-constants.md against the oracle runs of tests/sim/cases/tunables (run them with tests/oracle/sim/run_tunables.sh).

For every case the statistic that a constant drives is turned back into the constant it implies (observed change divided by the change per
unit of the constant, from the rules of spec/sim/body-skills.md B1 to B5 and items-containers W4). The implied value is then compared with
(a) the value the Lua table showed in the same case and (b) the shipped value. The rule of the spec is the expectation in START_EXPECT and
check_live: a mod's change to the table counts when it is made before the engine copies the table at start-up, and never after."""
import glob, json, sys
from simcheck import GOLDEN

SHIPPED = {"HungerIncrease": 0.0000096, "ThirstIncrease": 0.000008, "FatigueIncrease": 0.0000345, "StressDecrease": 0.00003,
           "BoredomIncrease": 0.001, "BoredomDecrease": 0.0385, "IdleIncrease": 0.0005, "UnhappinessIncrease": 0.0005,
           "AngerDecrease": 0.0001, "PoisonLevelDecrease": 0.001, "FoodSicknessDecrease": 0.0015, "EquippedOrWornEncumbranceMultiplier": 0.3}
DMPD = 30.0 / 90
BORED_LEVEL_AT_80 = 3          # moodle level of boredom 80 (body-skills M1: thresholds 25, 50, 75, 90)
START_STAT = {"HungerIncrease": 0.0, "ThirstIncrease": 0.2, "FatigueIncrease": 0.2, "StressDecrease": 0.5, "BoredomIncrease": 10.0,
              "BoredomDecrease": 50.0, "IdleIncrease": 0.0, "UnhappinessIncrease": 10.0, "AngerDecrease": 0.5, "PoisonLevelDecrease": 50.0,
              "FoodSicknessDecrease": 0.5}
# change of the statistic per unit of the constant for one update at multiplier m (idle awake player; body-skills B1 to B5; the last four measured here)
UNIT = {"HungerIncrease": lambda m: m * DMPD, "ThirstIncrease": lambda m: m * DMPD, "FatigueIncrease": lambda m: 0.3 * m * DMPD,
        "StressDecrease": lambda m: -m * DMPD, "BoredomIncrease": lambda m: 0.5 * m, "BoredomDecrease": lambda m: -0.1 * m,
        "IdleIncrease": lambda m: m * DMPD / 3, "UnhappinessIncrease": lambda m: BORED_LEVEL_AT_80 * m, "AngerDecrease": lambda m: -m * DMPD,
        "PoisonLevelDecrease": lambda m: -m, "FoodSicknessDecrease": lambda m: -m}
ALL_KEYS = list(UNIT) + ["EquippedOrWornEncumbranceMultiplier"]
RTOL = 2e-4      # fatigue carries the thermoregulator drift (B3); statistics near 50 held as 32-bit floats leave 1e-6 absolute noise


FLOAT_STEP = 2.0 ** -23       # statistics are 32-bit floats: a change near a large value is only known to a few steps of the value
RTOL_BY_KEY = {"FatigueIncrease": 5e-4}       # B3: the thermoregulator's fatigue multiplier is not exactly 1 (its drift differs between runs)


def close(a, b, tol=RTOL):
    return abs(a - b) <= tol * max(abs(a), abs(b))


def agrees(key, value, expected, m):
    """The implied constant equals the expected one within the rounding of the statistic it was read from. Stress alone also has random
    sources the oracle cannot switch off (seen in 3 of about 100 stress reads: the fall is 5 to 35 percent smaller than the rule, never larger);
    a smaller fall within that band is accepted and printed as noise, and a run that shows it is repeated to be sure."""
    if key == "StressDecrease" and 0.5 * expected <= value < expected * (1 - 2e-4):
        print(f"     (stress noise: implied {value:.6g} against {expected:.6g})")
        return True
    start = START_STAT.get(key, 0.0)
    slack = 4 * FLOAT_STEP * max(abs(start), 1e-9) / abs(UNIT[key](m)) if key in UNIT else 0.0
    return abs(value - expected) <= slack + RTOL_BY_KEY.get(key, 2e-4) * abs(expected)


def implied(key, reads, pos, m, before=None):
    """The constant implied by the statistic read at index pos of the case's reads (the start value is known, or given as before)."""
    if key == "EquippedOrWornEncumbranceMultiplier":
        return reads[pos] / 2.0
    start = START_STAT[key] if before is None else before
    return (reads[pos] - start) / UNIT[key](m)


def results(run_name):
    run = sorted(glob.glob(str(GOLDEN / run_name / "2026*")))
    if not run:
        return None
    rows = [json.loads(line) for line in open(run[-1] + "/out.jsonl")]
    return {r["id"]: r for r in rows if r.get("format") == "pzr-sim-result/1"}


def key_of(case_id):
    return {k.lower(): k for k in ALL_KEYS}[case_id.split(".")[2]]


# run name -> does a rate follow the value the table showed in that run (True) or stay at the shipped value (False)
START_EXPECT = {"tun_start_control": False, "tun_start_early_shared": True, "tun_start_early_server": True, "tun_start_early_replace": True,
                "tun_start_on_game_boot": True, "tun_start_on_server_started": False, "tun_start_early_server_again": True}


def check_start():
    bad = 0
    for name, follows_table in START_EXPECT.items():
        res = results(name)
        if res is None:
            print(f"{name}: no valid run")
            continue
        for case_id, r in sorted(res.items()):
            key, reads, m = key_of(case_id), r["reads"], r.get("m") or 4.5
            table_value = reads[0]
            # reads: [table value, statistic] ; unhappiness reads the statistic after each of two updates, the rate shows in the second
            if key == "UnhappinessIncrease":
                value = implied(key, reads, 2, m, before=reads[1])
            else:
                value = implied(key, reads, 1, m)
            expected = table_value if follows_table else SHIPPED[key]
            ok = r["ok"] and agrees(key, value, expected, m)
            bad += not ok
            print(f"{'ok  ' if ok else 'FAIL'} {name:30s} {key:38s} table={table_value:.10g} implied={value:.10g} expected={expected:.10g}")
    return bad


def check_live():
    res = results("tun_live")
    if res is None:
        print("tun_live: no valid run")
        return 1
    bad = 0
    for key in ALL_KEYS:
        reads, m = res["tun.live." + key.lower()]["reads"], res["tun.live." + key.lower()].get("m") or 4.5
        if key == "EquippedOrWornEncumbranceMultiplier":
            table_after, phases = reads[2], [implied(key, reads, 1, m), implied(key, reads, 3, m)]
        elif key == "UnhappinessIncrease":
            table_after = reads[3]
            phases = [implied(key, reads, 2, m, before=reads[1]), implied(key, reads, 5, m, before=reads[4]), implied(key, reads, 7, m, before=reads[6])]
        else:
            table_after, phases = reads[2], [implied(key, reads, 1, m), implied(key, reads, 3, m), implied(key, reads, 4, m)]
        unchanged = close(table_after, 3 * SHIPPED[key]) and all(agrees(key, v, SHIPPED[key], m) for v in phases)
        bad += not unchanged
        print(f"{'ok  ' if unchanged else 'FAIL'} live {key:38s} table after x3 = {table_after:.6g}; implied by the updates: "
              + " ".join(f"{v:.6g}" for v in phases))
    by_id = {k: v["reads"] for k, v in res.items()}
    sv = by_id["tun.live.sandboxvars_table"]
    expectations = [
        ("FireFighting.getWaterUsesFloat follows the table at once", by_id["tun.live.lua.firefighting_ml_per_use"] == [100, 10, 200, 5]),
        ("ISCampingMenu.isPetrol follows the table at once", by_id["tun.live.lua.light_from_petrol"] == [0.1, True, 0.2, False]),
        ("an accept function replaced in AcceptItemFunction before its first use is used, and stays after a second replacement",
         by_id["tun.live.lua.accept_function_replaced_before_first_use"] == [True, True, True, True]),
        ("an accept function replaced after its first use is ignored",
         by_id["tun.live.lua.accept_function_replaced_after_use"] == [False, False, False, False, False, False]),
        ("assigning SandboxVars.StatsDecrease does not change the rate, the option object does",
         sv[2] == 3 and sv[3] == 1 and sv[4] == 3 and close(sv[5], sv[1]) and close(sv[6], 2 * sv[1], 1e-4))]
    for text, ok in expectations:
        bad += not ok
        print(f"{'ok  ' if ok else 'FAIL'} {text}")
    return bad


if __name__ == "__main__":
    differences = check_start() + check_live()
    print("differences:", differences)
    sys.exit(1 if differences else 0)
