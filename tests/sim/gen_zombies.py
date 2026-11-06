#!/usr/bin/env python3
"""Writes tests/sim/cases/zombies/*.jsonl (spec writer, our own code). The population and lore cases are scenario lines of format
pzr-sim-scenario/1 with the census extension of spec/sim/zombie-population.md: setup.spawn [x, y] (the bot's square, which decides which
chunks the server loads), setup.seed (world seed text), setup.sandbox {dotted option name: value}, steps [{"op":"census","warm_s":10}], and
`golden` = the label of the run under .local/golden/zombies/ made by tests/oracle/zombies/zrun.py census with the same settings."""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parent / "cases" / "zombies"
TOWN = [10640, 9400]
HIGH = ["14576,4960", "15176,1600", "16296,6760", "6456,14560", "18256,4600", "18176,3440", "14536,4280", "2896,12800"]


def line(cid, rule, tier, note, spawn, sandbox=None, golden=None, debug=False, seed="pzr"):
    return {"format": "pzr-sim-scenario/1", "id": cid, "area": "zombies", "rule": rule, "tier": tier, "note": note,
            "setup": {"spawn": spawn, "seed": seed, "sandbox": sandbox or {}, "debug": debug},
            "steps": [{"op": "census", "warm_s": 10}], "golden": golden or cid}


def write(name, cases):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(json.dumps(c, separators=(",", ":")) + "\n" for c in cases))
    print(name, len(cases))


def main():
    pop = []
    for i in (1, 2, 3):
        pop.append(line(f"zombies.population.base.{i}", "P1", "statistical", "stock settings in the town square", TOWN, golden=f"B_base_{i}"))
    for z in (1, 2, 3, 5, 6):
        pop.append(line(f"zombies.population.zombies{z}", "P3", "statistical", f"Zombies option {z}", TOWN, {"Zombies": z}, f"B_zombies{z}"))
    for i in (1, 2):
        pop.append(line(f"zombies.population.uniform.{i}", "P4", "statistical", "Distribution 2 (uniform)", TOWN, {"Distribution": 2}, f"B_dist2_{i}"))
    for tag, key, val in (("start0.5", "ZombieConfig.PopulationStartMultiplier", 0.5), ("start2", "ZombieConfig.PopulationStartMultiplier", 2.0),
                          ("pop0.3", "ZombieConfig.PopulationMultiplier", 0.3), ("pop1.3", "ZombieConfig.PopulationMultiplier", 1.3)):
        pop.append(line(f"zombies.population.{tag}", "P5", "statistical", f"{key} {val}", TOWN, {key: val}, f"B_{tag}"))
    pop.append(line("zombies.population.voronoi_off", "P2", "statistical", "intensity noise off", TOWN, {"ZombieVoronoiNoise": "false"}, "B_voronoi_off"))
    for sp in HIGH:
        pop.append(line(f"zombies.population.high.{sp.replace(',', '_')}", "P2", "statistical", "dense town", [int(v) for v in sp.split(",")], golden="H_" + sp.replace(",", "_")))
    write("population.jsonl", pop)

    lore = []
    for sp in (1, 2, 3):
        lore.append(line(f"zombies.lore.speed{sp}", "B2", "statistical", f"ZombieLore.Speed {sp}", TOWN, {"ZombieLore.Speed": sp}, f"B_speed{sp}"))
    lore.append(line("zombies.lore.speed4_sprint30", "B2", "statistical", "Speed 4 (random), SprinterPercentage 30", TOWN,
                     {"ZombieLore.Speed": 4, "ZombieLore.SprinterPercentage": 30}, "B_speed4_sp30"))
    allopts = {"Strength": 0, "Memory": 0, "Sight": 0, "Hearing": 0, "Cognition": 0, "Toughness": 0}
    for k in (1, 2, 3, 4):
        sb = {f"ZombieLore.{n}": k for n in allopts}
        if k == 4:
            sb["ZombieLore.DoorOpeningPercentage"] = 50
        lore.append(line(f"zombies.lore.stats_all{k}", "B3", "exact", f"all stat options {k} (debug server reads the per-zombie fields)", TOWN, sb, f"D_all{k}", debug=True))
    lore.append(line("zombies.lore.stats_default", "B3", "exact", "stock options, per-zombie fields", TOWN, {}, "D_default", debug=True))
    lore.append(line("zombies.lore.stats_rand56", "B3", "exact", "Memory 5, Sight 5, Hearing 5", TOWN, {"ZombieLore.Memory": 5, "ZombieLore.Sight": 5, "ZombieLore.Hearing": 5}, "D_all5", debug=True))
    lore.append(line("zombies.lore.stats_mem6", "B3", "exact", "Memory 6", TOWN, {"ZombieLore.Memory": 6}, "D_mem6", debug=True))
    write("lore.jsonl", lore)

    NOZ = {"ZombieConfig.PopulationMultiplier": 0, "ZombieConfig.PopulationStartMultiplier": 0, "ZombieConfig.PopulationPeakMultiplier": 0}
    dyn = []
    c = line("zombies.population.walk_away_back", "P8", "statistical", "bot walks 120 tiles east and back at 8 tiles per second; census every 6 s", TOWN, golden="W_walk")
    c["steps"] = [{"op": "census", "warm_s": 10}, {"op": "walk", "dx": 120, "dy": 0, "speed": 8, "census_every_s": 6}, {"op": "walk", "dx": -120, "dy": 0, "speed": 8, "census_every_s": 6}]
    dyn.append(c)
    c = line("zombies.population.horde30", "P10", "statistical", "createHordeFromTo 30 zombies from 150 tiles east to the bot, no other population", TOWN, NOZ, "HORDE_30")
    c["steps"] = [{"op": "census", "warm_s": 10}, {"op": "call", "fn": "createHordeFromTo", "args": ["x+150", "y", "x", "y", 30]}, {"op": "census_every", "seconds": 10, "count": 24}]
    dyn.append(c)
    for tag, sb in (("default", {}), ("on", {"ZombieRespawn": 1, "ZombieConfig.RespawnHours": 1, "ZombieConfig.RespawnUnseenHours": 0.1, "ZombieConfig.RespawnMultiplier": 1})):
        c = line(f"zombies.population.respawn_{tag}", "P11", "statistical", "remove every real zombie, move the clock 3 nights on, census every 10 s", TOWN, sb, f"RESP_{tag}")
        c["steps"] = [{"op": "census", "warm_s": 10}, {"op": "remove_all_zombies"}, {"op": "set_clock", "nights_plus": 3}, {"op": "census_every", "seconds": 10, "count": 6}]
        dyn.append(c)
    for tag, sb in (("default", {}), ("strength1", {"ZombieLore.Strength": 1})):
        c = line(f"zombies.thump.{tag}", "B5", "exact", "damage of one reported thump on a door, a window and a player-built wall by 1, 2, 3 thumpers", TOWN, {**NOZ, **sb}, f"THUMP_{'default' if tag == 'default' else 'str1'}")
        c["steps"] = [{"op": "script", "file": "tests/oracle/zombies/thump.lua"}]
        dyn.append(c)
    write("dynamic.jsonl", dyn)


if __name__ == "__main__":
    main()
