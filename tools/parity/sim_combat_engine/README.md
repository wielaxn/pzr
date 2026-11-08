# Harness sim_combat_engine

The combat configuration (C1), the critical chance of a swing (C3, F3) and the jam chance of a firearm (F1) of
[movement-combat](../../../spec/sim/movement-combat.md) through the engine: the 179 cases of `tests/sim/cases/combat/`
(config 60, crit 70, jam 49) run on the actors plugin's headless host and are compared with the recorded oracle results.

- config and crit are exact: the sixty keys with their defaults and clamped ranges, read and written through the world's
  live combat configuration; the critical chance of the weapon in the player's hand against a zombie made in a script.
- jam is statistical: each case draws 4,000 jam checks from the world's random stream. The engine's count must lie within
  5 standard deviations of the probability the spec states, and within 5 of the oracle's own count (a two-sample test);
  the three reads before the draws (script chance, maximum condition, condition) must be equal. The test is in
  `crates/plugins/simulation/actors/tests/scenario/jam.rs`.

Expected: 179 of 179 agree.

```
python3 tools/parity.py run sim_combat_engine
```

Runs `cargo test -p pz-actors --test sim_combat_cases` with `PZR_SIM_REPORT` naming
`{engine_out}/sim/sim_combat_engine_report/`, then `compare.py`. Needs the install's item scripts (the weapons); without them it
reports BLOCKED. The rules are in `crates/plugins/simulation/actors/src/` (the combat rules).
