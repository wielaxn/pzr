# Harness sim_body_engine

The engine path of [sim_body](../sim_body/README.md): the same 670 cases (`tests/sim/cases/body/` and `skills/`), the same
golden results and the same compare logic, but the engine side is `pz-sim`, not the bare rules of `pz-actors`.

Each case runs on a real `World` (a dedicated-server world): the options of the case's `setup` go through `SimOptions`
(`StatsDecrease`, `SleepAllowed`, `SleepNeeded`, the day length, the experience multipliers), the clock and the raw multiplier
are set as the case asks, the scenario player is a character spawned through the entity store with its inventory, and
`player:update()` is `World::update_character`, the same function the Characters phase runs for every character in a tick.
Reads come back through the world's character methods. Expected: 670 of 670 agree.

```
python3 tools/parity.py run sim_body_engine
```

Runs `cargo test -p pz-sim --test sim_body_cases` with `PZR_SIM_REPORT` naming `.local/engine/sim/sim_body_engine_report/`, then
`compare.py` (the definition of `sim_body/compare.py` under another name; see `engine_variant` in `tools/parity/sim_report.py`).
Exit status and BLOCKED rules are those of sim_body. The runner is `crates/sim/tests/scenario/`; the older per-crate runner
`crates/actors/tests/sim_cases` stays until the engine path has been green for a while.
