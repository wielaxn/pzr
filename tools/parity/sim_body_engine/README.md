# Harness sim_body_engine

The engine path of [sim_body](../sim_body/README.md): the same 670 cases (`tests/sim/cases/body/` and `skills/`), the same
golden results and the same compare logic, but the engine side is the actors plugin run over its headless host, not the bare rules.

Each case runs on the plugin's headless host (a dedicated-server world): the options of the case's `setup` go through `SimOptions`
(`StatsDecrease`, `SleepAllowed`, `SleepNeeded`, the day length, the experience multipliers), the clock and the raw multiplier
are set as the case asks, the scenario player is a character spawned through the entity store with its inventory, and
`player:update()` is the same update the Characters phase runs for every character in a tick.
Reads come back through the world's character methods. Expected: 670 of 670 agree.

```
python3 tools/parity.py run sim_body_engine
```

Runs `cargo test -p pz-actors --test sim_body_cases` with `PZR_SIM_REPORT` naming `{engine_out}/sim/sim_body_engine_report/`, then
`compare.py` (the definition of `sim_body/compare.py` under another name; see `engine_variant` in `tools/parity/sim_report.py`).
Exit status and BLOCKED rules are those of sim_body. The runner is `crates/plugins/simulation/actors/tests/scenario/`; the bare-rules runner
`crates/plugins/simulation/actors/tests/sim_cases` is the harness sim_body.
