# Harness sim_items_engine

The engine path of [sim_items](../sim_items/README.md): the same 1,199 cases (`tests/sim/cases/items/`, eleven files), the same
golden results and the same compare logic, but the engine side is the actors plugin run over its headless host, not the bare rules of `pz-items`.

Each case runs on the plugin's headless host: items are made by the world from the loaded item scripts at the clock's world age, the scenario
player is a character with an inventory container in the world's item store, trait-dependent capacity reads use that character's
traits, food aging uses the world's `SimOptions` (`FoodRotSpeed`, `FridgeFactor`, `ElecShutModifier`), and fluid containers are the
world's free-standing tanks. Expected: 1,199 of 1,199 agree.

```
python3 tools/parity.py run sim_items_engine
```

Runs `cargo test -p pz-actors --test sim_items_cases` with `PZR_SIM_REPORT` naming `{engine_out}/sim/sim_items_engine_report/`, then
`compare.py` (the definition of `sim_items/compare.py` under another name, with one report file per case file). BLOCKED when a
golden run or the install's scripts are missing. The runner is `crates/plugins/simulation/actors/tests/scenario/`; the bare-rules runner is the harness sim_items.
