# Harness sim_combat_lua

The Lua path of [sim_combat](../sim_combat/README.md) and [sim_combat_engine](../sim_combat_engine/README.md): the 130 configuration and critical chance cases (`tests/sim/cases/combat/config` and `crit`), the same
golden results and the same compare logic, but the cases run through the game's Lua API.

The runner Lua is the one the stock server runs (`tests/oracle/sim/runner/sim_core.lua`, `reset_player.lua`, `run_main.lua`, joined as
`tools/oracle/sim.py` joins them), unchanged; a small driver (`tests/oracle/sim/engine_driver.lua`) stands in for the oracle's
driver mod and gives it `ctx`. The case files are turned into the Lua table the runner loads exactly as `sim.py` does. Every step of a
case is a call of the Lua API on a class of `pz-lua-classes` backed by a headless engine world: `IsoPlayer.new`, `getStats`, `getMoodles`,
`getXp`, `ItemContainer`, `InventoryItem` and its kinds, `FluidContainer`, `GameTime`, `getSandboxOptions():getOptionByName`,
`getCombatConfig`, the stub cell and `ZombRand`. Arguments are converted by the bridge rules (`spec/lua-bridge/lua-java-bridge.md`).
Reads are the runner's own (`tostring` of an object read), compared with the oracle's by the scenario format's rule.

The 49 jam cases are statistical (4,000 draws each, 5 sigma, against the spec and the oracle's count); their comparator is in the engine path's runner (`crates/plugins/simulation/actors/tests/scenario/jam.rs`) and is not ported to the Lua path yet (docs/plans/agent-queue.md).

```
python3 tools/parity.py run sim_combat_lua
```

Runs `cargo test -p pz-lua-classes --test sim_combat_lua` with `PZR_SIM_REPORT` naming `{engine_out}/sim/sim_combat_lua_report/`, then `compare.py`
(the definition of the older harness under another name; see `engine_variant` in `tools/parity/sim_report.py`). Exit status and
BLOCKED rules are those of the engine path. The test support is `crates/plugins/runtime/lua/tests/sim_lua/`; the classes it checks are
`crates/plugins/runtime/lua/src/`.
