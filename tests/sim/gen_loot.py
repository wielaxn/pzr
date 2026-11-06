#!/usr/bin/env python3
"""Writes the case files of the loot and decay spec (spec/sim/loot-decay.md) under tests/sim/cases/loot from the sampler runs of the oracle
(local goldens, never committed): one line per sampled (room kind, container type), per option variant, per corpse outfit and per decay phase.
The cases need a room around the container, so they are run by the probes in tests/oracle/sim/probes (lo8, lo10, lo13, lo20 to lo23), which
enumerate the same list themselves; these files are the committed record of what was sampled and the unit of the catalogue.
  python3 tests/sim/gen_loot.py"""
import glob, json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sim" / "cases" / "loot"
GOLD = ROOT / ".local" / "golden" / "sim"


def lines(pattern):
    run = sorted(glob.glob(str(GOLD / pattern / "2026*")))[-1]
    return [json.loads(l) for l in open(Path(run) / "out.jsonl")]


def case(cid, rule, tier, note, setup, steps, repeat=1):
    return {"format": "pzr-sim-scenario/1", "id": cid, "area": "loot", "rule": rule, "tier": tier, "note": note, "setup": setup, "repeat": repeat, "steps": steps}


def write(name, cases, header):
    with open(OUT / name, "w") as f:
        f.write("# " + header + "\n")
        for c in cases:
            f.write(json.dumps(c, sort_keys=True) + "\n")
    print(name, len(cases))


def first_fill():
    cases = []
    for pattern, rule in (("loot_s1", "L1-L8"), ("loot_s2", "L1-L8")):
        for d in lines(pattern):
            if d.get("kind") == "pair":
                cases.append(case(f"loot.first.{pattern}.{d['room']}.{d['cont']}", rule, "statistical", "first fill of a container in a room whose list counters were cleared",
                                  {"place": {"room_kind": d["room"], "square_sprites": d["sprites"]}},
                                  [{"op": "fill_first", "container_type": d["cont"], "fills": d["n"], "read": "item_counts"}], repeat=d["n"]))
    return cases


def options():
    cases = []
    for pattern in ("loot_opt", "loot_rem"):
        for d in lines(pattern):
            if d.get("kind") == "pair":
                cases.append(case(f"loot.options.{d['variant']}.{d['room']}.{d['cont']}", "L9-L14", "statistical", "first fills under a loot option variant",
                                  {"variant": d["variant"], "place": {"room_kind": d["room"]}},
                                  [{"op": "fill_first", "container_type": d["cont"], "fills": d["n"], "read": "item_counts"}], repeat=d["n"]))
    return cases


def corpses():
    cases = []
    for d in lines("loot_corp"):
        if d.get("kind") == "corpse":
            cases.append(case(f"loot.corpse.{d['outfit']}.{'f' if d['female'] else 'm'}", "L15", "statistical", "fills of a corpse container",
                              {"corpse": {"outfit": d["outfit"], "female": d["female"]}},
                              [{"op": "fill_corpse", "fills": d["n"], "read": "item_counts"}], repeat=d["n"]))
    return cases


def decay():
    cases = []
    for name, labels in (("decay_d1", None), ("decay_d2", None)):
        seen = []
        for d in lines(name):
            if d.get("kind") == "age" and d["phase"] not in seen:
                seen.append(d["phase"])
        for ph in seen:
            cases.append(case(f"decay.world.{name}.{ph}", "D1-D4", "exact", "ages of foods placed in world containers after a clock jump (tolerance 0.03 days)",
                              {"containers": ["bin", "counter", "dresser", "freezer", "fridge", "microwave", "stove"], "foods": ["Base.Steak", "Base.Apple", "Base.Bread", "Base.Cheese"]},
                              [{"op": "read_ages", "phase": ph}]))
    for k in range(1, 7):
        cases.append(case(f"decay.fridge.option{k}", "D2", "exact", "powered fridge, 6 clock hours, FridgeFactor option", {"sandbox": {"FridgeFactor": k}}, [{"op": "jump_hours", "hours": 6}, {"op": "read_age", "container": "fridge"}]))
    return cases


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write("first_fill.jsonl", first_fill(), "pzr-sim-scenario/1, statistical; one line per sampled (room kind, container type); see spec/sim/loot-decay.md L1 to L8")
    write("options.jsonl", options(), "loot option variants; see spec/sim/loot-decay.md L9 to L14")
    write("corpses.jsonl", corpses(), "corpse containers by outfit and sex; see spec/sim/loot-decay.md L15")
    write("decay.jsonl", decay(), "ageing in world containers; see spec/sim/loot-decay.md D1 to D6")


if __name__ == "__main__":
    main()
