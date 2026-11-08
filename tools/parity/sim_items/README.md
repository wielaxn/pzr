# Harness sim_items

Exact-tier harness for the item and container rules: ledger rows `sim.items.weight.001`, `sim.items.capacity.001`,
`sim.items.room.001`, `sim.items.transfer.001`, `sim.items.food.state.001`, `sim.items.food.aging.001`,
`sim.items.food.weight.001`, `sim.items.drain.001`, `sim.items.condition.001`, `sim.items.fluid.001` to `.004`.
Spec `spec/sim/items-containers.md`; case format `spec/sim/scenario-format.md`.

## What is compared

The 1,199 committed cases in `tests/sim/cases/items/` (eleven files) run on the oracle server (golden results under
`.local/golden/sim/items_<file>/`, made by `tools/oracle/sim.py`) and on the engine's Rust rules, directly and without
Lua (`cargo test -p pz-items --test sim_cases`). Every read must agree; numbers compare as 32-bit floats after the scenario
format's rule. No tolerance. Groups reported, and the rows they carry:

| Area | Case files | Cases | Rows |
|---|---|---|---|
| capacity | capacity | 145 | capacity.001 |
| weights | weights | 46 | weight.001 |
| room | room | 95 | room.001 |
| transfer | transfer | 47 | transfer.001 |
| food | food_state, food_weight, food_aging, food_fridge | 204 + 32 + 142 + 162 | food.state.001, food.weight.001, food.aging.001 |
| fluids | fluids | 194 | fluid.001 to fluid.004 |
| drainables | drainable | 80 | drain.001 |
| condition | condition | 52 | condition.001 |

## How it runs

```
python3 tools/parity.py run sim_items
```

1. `compare.py --clear` removes the old report.
2. `cargo test -p pz-items --test sim_cases` runs with `PZR_SIM_REPORT` naming `.local/engine/sim/sim_items_report.json`.
   With that variable the test writes a count per case file and leaves the verdict to the compare script (without it
   the test asserts by itself, as a plain `cargo test` does).
3. `compare.py` checks the golden runs, reads the report, prints one line per case file and per area, and checks the
   test ran as many cases as the committed files hold (and that those add up to the spec's 1,199).

Exit status of `compare.py`: 0 all agree; 1 a case differs, a count does not match, or the report is missing; 3 BLOCKED.

## BLOCKED, not a silent pass

The harness is BLOCKED (runner exit status 1, shown as `BLOCKED sim_items: ...`) when a golden run of any of the eleven
case files is missing or is not valid for the pinned build, or when the install's scripts the test needs (the oracle
install named in `.local/config.toml`) are missing. Nothing counts as compared then and no pass is recorded.

## Pass cache

No `[oracle]` table: the golden is eleven case-file runs, not one scenario. Instead `.local/golden/sim/items_*`, the
case files, the specs and `tools/parity/sim_report.py` are declared `inputs`, so a new golden run or a changed case file
reruns the harness. The install is not hashed (the pinned jar hash covers its content).

## Tolerances

None. A difference is never loosened; fix the rule or ask the spec writer.
