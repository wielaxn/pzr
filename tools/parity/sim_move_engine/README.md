# Harness sim_move_engine

The movement speed variables of [movement-combat](../../../spec/sim/movement-combat.md) V1 to V9 through the engine: the
374 cases of `tests/sim/cases/move/` (endurance 36, load 23, sprint 22, shoes 3, bags 48, torso 58, legs 130, pain 30,
adrenaline 20, combined 4) run on the actors plugin's headless host (a dedicated-server world) and are compared with the recorded oracle
results, in 32-bit floats within the case's own tolerance (3e-5).

The scenario player is a character with injuries, worn shoes and bags and an inventory. `player:update()` is
the character update: the body update, then the movement update that sets the walk, run and walk-injury variables and
lets the added pain fall. Reads come back through the world's character methods (`calculate_base_speed`, `movement`).
Expected: 374 of 374 agree.

```
python3 tools/parity.py run sim_move_engine
```

Runs `cargo test -p pz-actors --test sim_move_cases` with `PZR_SIM_REPORT` naming
`{engine_out}/sim/sim_move_engine_report/`, then `compare.py`. Needs the install's item scripts (shoes, bags, load items); without
them it reports BLOCKED. The rules are in `crates/plugins/simulation/actors/src/` (the movement rules and the movement update).
