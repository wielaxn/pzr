#!/usr/bin/env python3
"""Writes tests/sim/cases/population/*.jsonl (spec writer, our own code): the dynamic population cases of spec/sim/zombie-population.md rules
P12 to P22. Scenario lines of format pzr-sim-scenario/1 with the census extension of tests/sim/gen_zombies.py and these steps:
  {"op":"census","tag":T}                          list the loaded chunks and every real zombie
  {"op":"minutes_per_day","value":M}               set the day length of the running clock (1 makes a game hour 2.5 s)
  {"op":"stay","hours":H}                          stand still until H game hours have passed
  {"op":"goto","dx":DX,"dy":DY}                    walk (8 tiles per second) by DX, DY tiles from the start square, at the normal day length
  {"op":"remove_all_zombies"}                      remove every real zombie from the world
  {"op":"set_nights","value":N}                    set the clock to N nights survived before the player joins (first load at world day N)
`golden` is the label prefix of the run under .local/golden/zombies/ made by tests/oracle/population/prun.py; the checker is
tests/oracle/sim/check_population.py (rules P12 and later), the model tests/oracle/sim/model_population.py."""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parent / "cases" / "population"
TOWN = [10640, 9400]
EAST = {"dx": 300, "dy": 0}


def case(cid, rule, tier, note, sandbox, steps, golden, spawn=None):
    return {"format": "pzr-sim-scenario/1", "id": cid, "area": "population", "rule": rule, "tier": tier, "note": note,
            "setup": {"spawn": spawn or TOWN, "seed": "pzr", "sandbox": sandbox, "debug": False}, "steps": steps, "golden": golden}


def matrix(cid, rule, note, sandbox, golden, clear_hours=48, holds=(3, 12, 36)):
    steps = [{"op": "census", "tag": "home0"}, {"op": "minutes_per_day", "value": 1}]
    here = "home"
    for h in holds:
        steps += [{"op": "stay", "hours": h}, {"op": "census", "tag": f"{here}_leave"}, {"op": "goto", **(EAST if here == "home" else {"dx": 0, "dy": 0})}, {"op": "census", "tag": "arrive"}]
        here = "east" if here == "home" else "home"
    steps += [{"op": "goto", "dx": 0, "dy": 0}, {"op": "remove_all_zombies"}, {"op": "goto", **EAST}, {"op": "stay", "hours": clear_hours}, {"op": "goto", "dx": 0, "dy": 0}, {"op": "census", "tag": "refill"}]
    return case(cid, rule, "statistical", note, sandbox, steps, golden)


def main():
    NO_REDIST = {"ZombieConfig.RedistributeHours": 0}
    cases = [
        matrix("population.away.stock", "P12-P17", "leave and return with stays of 3, 12, 36 h, then empty the home area and stay 48 h away", {}, "PM_stock"),
        matrix("population.away.redistribute0", "P12-P17", "same with RedistributeHours 0", NO_REDIST, "PM_red0"),
        matrix("population.away.respawn", "P12-P17", "same with RedistributeHours 0 and respawn on (12 h, unseen 6 h, multiplier 1)",
               {**NO_REDIST, "ZombieConfig.RespawnHours": 12, "ZombieConfig.RespawnUnseenHours": 6, "ZombieConfig.RespawnMultiplier": 1}, "PM_resp"),
    ]
    for tag, extra in (("mult03", {"ZombieConfig.RespawnHours": 12, "ZombieConfig.RespawnUnseenHours": 6, "ZombieConfig.RespawnMultiplier": 0.3}),
                       ("unseen60", {"ZombieConfig.RespawnHours": 12, "ZombieConfig.RespawnUnseenHours": 60, "ZombieConfig.RespawnMultiplier": 1}),
                       ("h24", {"ZombieConfig.RespawnHours": 24, "ZombieConfig.RespawnUnseenHours": 6, "ZombieConfig.RespawnMultiplier": 1})):
        cases.append(matrix(f"population.respawn.{tag}", "P18", f"respawn variant {tag}: one 1 h stay, empty the home area, 48 h away", {**NO_REDIST, **extra}, f"PR_{tag}", holds=(1,)))
    for nights, mult, peak_day, tag in ((14, 3, 28, "n14_pk3"), (28, 3, 28, "n28_pk3"), (28, 0, 28, "n28_pk0"), (28, 1.5, 28, "n28_stock"), (7, 3, 28, "n7_pk3"), (56, 3, 28, "n56_pk3"),
                                         (14, 3, 14, "n14_pk3_day14"), (14, 1.5, 28, "n14_stock")):
        sb = {"ZombieConfig.PopulationPeakMultiplier": mult}
        if peak_day != 28:
            sb["ZombieConfig.PopulationPeakDay"] = peak_day
        cases.append(case(f"population.age.{tag}", "P19", "statistical", f"clock set to {nights} nights before the player joins, peak multiplier {mult}, peak day {peak_day}; census at the spawn", sb,
                          [{"op": "set_nights", "value": nights}, {"op": "census", "tag": "k0"}], f"PP_{tag}"))
    cases.append(case("population.players.two", "P21", "statistical", "a second bot joins at the spawn and walks 300 tiles east; census around both; it leaves; census", {},
                      [{"op": "census", "tag": "a0"}, {"op": "second_player_walk", "dx": 300, "dy": 0}, {"op": "census", "tag": "a1"}, {"op": "second_player_leaves"}, {"op": "census", "tag": "a2"}], "PT_two"))
    cases.append(case("population.events.console", "P22", "statistical", "console commands chopper, gunshot and alarm with a census after each", {},
                      [{"op": "census", "tag": "e0"}, {"op": "console", "text": "chopper"}, {"op": "census", "tag": "e_chopper"}, {"op": "console", "text": "gunshot"}, {"op": "console", "text": "alarm"}, {"op": "census", "tag": "e_late"}], "PT_two"))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "dynamic.jsonl").write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    print("dynamic.jsonl", len(cases))


if __name__ == "__main__":
    main()
